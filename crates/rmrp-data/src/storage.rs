use crate::{
    identity, rebuild_fts, replace_data, schema_sql, validate_fts, Article, Dataset, Document,
    Error, Result, ARTICLES_TABLE, DOCS_TABLE,
};
use rusqlite::{
    backup::{Backup, StepResult},
    params, Connection, OpenFlags, OptionalExtension, TransactionBehavior,
};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: i64 = 3;
const META_TABLE: &str =
    "CREATE TABLE rmrp_meta (id INTEGER PRIMARY KEY CHECK(id=1), version INTEGER NOT NULL)";
// Additive migration: preserve the old article rowids, their original JSON,
// FTS positions, and any external foreign keys to the article primary key.
const IDS_TABLE: &str = "CREATE TABLE rmrp_article_ids (
    doc_id TEXT NOT NULL, source_index INTEGER NOT NULL,
    stable_id TEXT NOT NULL UNIQUE CHECK(length(stable_id) BETWEEN 1 AND 128 AND stable_id NOT GLOB '*[^a-zA-Z0-9_-]*'),
    PRIMARY KEY(doc_id, source_index),
    FOREIGN KEY(doc_id, source_index) REFERENCES rmrp_articles(doc_id, source_index)
        ON DELETE CASCADE
)";
pub(crate) const INSERT_ID: &str =
    "INSERT INTO rmrp_article_ids(doc_id, source_index, stable_id) VALUES (?1, ?2, ?3)";

pub(crate) enum Layout {
    Fresh,
    Legacy { version: Option<i64>, fts: bool },
    Current,
}

pub(super) fn object(conn: &Connection, name: &str) -> Result<Option<(String, String)>> {
    Ok(conn
        .query_row(
            "SELECT type, coalesce(sql, '') FROM main.sqlite_master WHERE name=?1 COLLATE NOCASE",
            [name],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?)
}

fn is_table(object: &Option<(String, String)>, sql: &str) -> bool {
    matches!(object, Some((kind, definition)) if kind == "table" && schema_sql(definition) == schema_sql(sql))
}

pub(crate) fn layout(conn: &Connection) -> Result<Layout> {
    let docs = object(conn, "rmrp_documents")?;
    let articles = object(conn, "rmrp_articles")?;
    let ids = object(conn, "rmrp_article_ids")?;
    let meta = object(conn, "rmrp_meta")?;
    let fts = object(conn, "rmrp_fts")?.is_some();
    if docs.is_none() && articles.is_none() && ids.is_none() && meta.is_none() && !fts {
        expect_no_fts(conn)?;
        return Ok(Layout::Fresh);
    }
    if !is_table(&docs, DOCS_TABLE) || !is_table(&articles, ARTICLES_TABLE) {
        return Err(Error::InvalidData(
            "incomplete or conflicting article schema".into(),
        ));
    }
    let version = match meta {
        Some((kind, _)) if kind == "table" => {
            let version = conn.query_row("SELECT version FROM rmrp_meta WHERE id=1", [], |r| {
                r.get::<_, i64>(0)
            })?;
            if conn.query_row("SELECT count(*) FROM rmrp_meta", [], |r| r.get::<_, i64>(0))? != 1 {
                return Err(Error::InvalidData("invalid rmrp_meta row count".into()));
            }
            Some(version)
        }
        Some(_) => return Err(Error::InvalidData("conflicting rmrp_meta object".into())),
        None => None,
    };
    match version {
        Some(VERSION) => Ok(Layout::Current),
        None | Some(1 | 2) => {
            if ids.is_some() {
                return Err(Error::InvalidData(
                    "conflicting rmrp_article_ids object".into(),
                ));
            }
            if version == Some(2) || (version.is_none() && fts) {
                validate_fts(conn)?;
            } else {
                expect_no_fts(conn)?;
                expect_no_triggers(conn, "rmrp_articles")?;
            }
            if version.is_some() {
                expect_no_triggers(conn, "rmrp_meta")?;
            }
            if conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master s JOIN pragma_foreign_key_list(s.name) f
                WHERE s.type='table' AND (
                    (?1 AND lower(f.[table])='rmrp_meta') OR
                    (?2 AND lower(f.[table])='rmrp_articles'
                        AND lower(f.[to]) IN ('search_text', 'search_num', 'search_title'))
                ))",
                params![version.is_some(), !fts],
                |r| r.get(0),
            )? {
                return Err(Error::InvalidData(
                    "migration would update an externally referenced field".into(),
                ));
            }
            Ok(Layout::Legacy { version, fts })
        }
        Some(other) => Err(Error::InvalidData(format!(
            "unsupported database schema version: {other}"
        ))),
    }
}

fn expect_no_fts(conn: &Connection) -> Result<()> {
    if conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='rmrp_fts' COLLATE NOCASE OR lower(name) GLOB 'rmrp_fts_*')", [], |r| r.get(0))? {
        return Err(Error::InvalidData("conflicting rmrp_fts schema".into()));
    }
    Ok(())
}

fn expect_no_triggers(conn: &Connection, table: &str) -> Result<()> {
    if conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='trigger' AND tbl_name=?1 COLLATE NOCASE)", [table], |r| r.get(0))? {
        return Err(Error::InvalidData(format!("unexpected trigger on {table}")));
    }
    Ok(())
}

pub(crate) fn validate_current(conn: &Connection) -> Result<()> {
    if !matches!(object(conn, "rmrp_article_ids")?, Some((kind, sql)) if kind == "table" && sql == IDS_TABLE)
    {
        return Err(Error::InvalidData(
            "missing or conflicting stable ID table".into(),
        ));
    }
    if conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM rmrp_articles a LEFT JOIN rmrp_article_ids i
        ON i.doc_id=a.doc_id AND i.source_index=a.source_index WHERE i.stable_id IS NULL)",
        [],
        |r| r.get(0),
    )? {
        return Err(Error::InvalidData("article missing a stable ID".into()));
    }
    validate_fts(conn)
}

pub(crate) fn guard_replacement(conn: &Connection) -> Result<()> {
    if conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master s JOIN pragma_foreign_key_list(s.name) f
            WHERE s.type='table'
            AND lower(s.name) NOT IN ('rmrp_documents', 'rmrp_articles', 'rmrp_article_ids')
            AND lower(f.[table]) IN ('rmrp_documents', 'rmrp_articles', 'rmrp_article_ids'))",
        [],
        |r| r.get(0),
    )? {
        return Err(Error::InvalidData(
            "import would replace externally referenced articles or documents".into(),
        ));
    }
    for table in ["rmrp_documents", "rmrp_article_ids"] {
        expect_no_triggers(conn, table)?;
    }
    if conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='trigger'
            AND tbl_name='rmrp_articles' COLLATE NOCASE
            AND lower(name) NOT IN ('rmrp_fts_insert', 'rmrp_fts_update', 'rmrp_fts_delete'))",
        [],
        |r| r.get(0),
    )? {
        return Err(Error::InvalidData(
            "unexpected trigger on rmrp_articles".into(),
        ));
    }
    Ok(())
}

fn create_meta(conn: &Connection) -> Result<()> {
    conn.execute_batch(META_TABLE)?;
    conn.execute("INSERT INTO rmrp_meta VALUES (1, ?1)", [VERSION])?;
    Ok(())
}

pub(crate) fn initialize(conn: &Connection, data: &Dataset) -> Result<()> {
    for sql in [DOCS_TABLE, ARTICLES_TABLE, IDS_TABLE] {
        conn.execute_batch(sql)?;
    }
    replace_data(conn, data)?;
    rebuild_fts(conn, false)?;
    create_meta(conn)
}

fn verified_legacy_ids(conn: &Connection) -> Result<Vec<(usize, Article)>> {
    let mut docs = conn.prepare("SELECT id, data FROM rmrp_documents")?;
    for doc in docs.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, json) = doc?;
        if serde_json::from_str::<Document>(&json)?.id != id {
            return Err(Error::InvalidData(format!(
                "inconsistent document ID: {id}"
            )));
        }
    }
    let mut stmt = conn.prepare("SELECT doc_id, source_index, data FROM rmrp_articles")?;
    let mut rows = stmt.query([])?;
    let mut articles = Vec::new();
    while let Some(row) = rows.next()? {
        let doc: String = row.get(0)?;
        let index: i64 = row.get(1)?;
        let index = usize::try_from(index)
            .map_err(|_| Error::InvalidData(format!("invalid source index: {index}")))?;
        let article: Article = serde_json::from_str(&row.get::<_, String>(2)?)?;
        if article.doc_id != doc || !article.stable_id.is_empty() {
            return Err(Error::InvalidData(format!(
                "unexpected identity at old location {doc}/{index}"
            )));
        }
        articles.push((index, article));
    }
    identity::attach_historical_ids(articles.iter_mut().map(|(i, a)| (*i, a)))?;
    let mut seen = HashSet::new();
    if articles
        .iter()
        .any(|(_, a)| !seen.insert(a.stable_id.as_str()))
    {
        return Err(Error::InvalidData(
            "multiple old article rows claim the same historical identity".into(),
        ));
    }
    Ok(articles)
}

fn migrate(
    conn: &Connection,
    version: Option<i64>,
    fts: bool,
    articles: Vec<(usize, Article)>,
) -> Result<()> {
    conn.execute_batch(IDS_TABLE)?;
    {
        let mut insert = conn.prepare(INSERT_ID)?;
        for (index, article) in articles {
            insert.execute(params![article.doc_id, index as i64, article.stable_id])?;
        }
    }
    if !fts {
        rebuild_fts(conn, true)?;
    }
    if version.is_some() {
        conn.execute("UPDATE rmrp_meta SET version=?1 WHERE id=1", [VERSION])?;
    } else {
        create_meta(conn)?;
    }
    validate_current(conn)?;
    check_database(conn)
}

fn check_database(conn: &Connection) -> Result<()> {
    let check: String = conn.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(Error::InvalidData(format!("SQLite quick_check: {check}")));
    }
    if conn
        .query_row("PRAGMA foreign_key_check", [], |_| Ok(()))
        .optional()?
        .is_some()
    {
        return Err(Error::InvalidData("SQLite foreign key violation".into()));
    }
    Ok(())
}

/// Open or create a persistent database. Existing (pre-ID) supported layouts
/// migrate atomically after a verified SQLite snapshot. No legacy rows are
/// reimported from the bundle. Unknown identities or schema conflicts fail
/// closed rather than replacing the data.
pub fn open_database(path: impl AsRef<Path>) -> Result<Connection> {
    open_database_with_backup(path).map(|(conn, _)| conn)
}

/// Like [`open_database`], also return the backup path if this call wrote one.
/// A failure after the snapshot is reported as [`Error::Migration`], with the
/// backup kept. Reopening an already migrated database does not create backups.
pub fn open_database_with_backup(path: impl AsRef<Path>) -> Result<(Connection, Option<PathBuf>)> {
    open_with_snapshot(path.as_ref(), backup_database)
}

fn open_with_snapshot(
    path: &Path,
    backup: impl FnOnce(&Path, &Path) -> Result<PathBuf>,
) -> Result<(Connection, Option<PathBuf>)> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let existed = path.try_exists()?;
    let mut conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    // Hold the writer reservation across preflight, backup and migration. A
    // different read-only connection can see the same committed snapshot, even
    // with an uncheckpointed WAL. No other writer can invalidate that snapshot.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    check_database(&tx)?;
    let mut snapshot = None;
    let result = match layout(&tx)? {
        Layout::Current => validate_current(&tx),
        Layout::Fresh => {
            let data = Dataset::embedded()?;
            let has_objects =
                tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master)", [], |r| {
                    r.get::<_, bool>(0)
                })?;
            if existed || has_objects {
                snapshot = Some(backup(path, parent)?);
            }
            initialize(&tx, &data)
        }
        Layout::Legacy { version, fts } => {
            let articles = verified_legacy_ids(&tx)?;
            snapshot = Some(backup(path, parent)?);
            migrate(&tx, version, fts, articles)
        }
    };
    let result = result.and_then(|()| tx.commit().map_err(Error::from));
    if let Err(source) = result {
        return Err(match snapshot {
            Some(backup) => Error::Migration {
                backup,
                source: Box::new(source),
            },
            None => source,
        });
    }
    Ok((conn, snapshot))
}

fn backup_database(path: &Path, parent: &Path) -> Result<PathBuf> {
    let filename = path
        .file_name()
        .ok_or_else(|| Error::InvalidData("database path has no file name".into()))?;
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    // Reserve a new private directory atomically so publishing the final name
    // never replaces a prior backup, even across interrupted/retried upgrades.
    #[cfg(unix)]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder
    };
    #[cfg(not(unix))]
    let builder = fs::DirBuilder::new();
    let mut backup_dir = None;
    for serial in 0..128 {
        let mut name = filename.to_os_string();
        name.push(format!(
            ".pre-v{VERSION}-{time}-{}-{serial}",
            std::process::id()
        ));
        let dir = parent.join(name);
        match builder.create(&dir) {
            Ok(()) => {
                backup_dir = Some(dir);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    let dir = backup_dir
        .ok_or_else(|| Error::InvalidData("could not reserve a backup directory".into()))?;
    let backup_path = dir.join("backup.sqlite3");
    let result = (|| {
        let tmp = dir.join("backup.partial");
        let source = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut target = Connection::open(&tmp)?;
        {
            let backup = Backup::new(&source, &mut target)?;
            if !matches!(backup.step(-1)?, StepResult::Done) {
                return Err(Error::InvalidData("SQLite backup did not complete".into()));
            }
        }
        // A self-contained snapshot, independent of the source's WAL mode.
        let mode: String = target.query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))?;
        if !mode.eq_ignore_ascii_case("delete") {
            return Err(Error::InvalidData(format!(
                "unexpected SQLite backup journal mode {mode}"
            )));
        }
        check_database(&target)?;
        target.close().map_err(|(_, e)| e)?;
        fs::OpenOptions::new().write(true).open(&tmp)?.sync_all()?;
        fs::rename(&tmp, &backup_path)?;
        #[cfg(unix)]
        {
            fs::File::open(&dir)?.sync_all()?;
            fs::File::open(parent)?.sync_all()?;
        }
        Ok(())
    })();
    if result.is_err() && !backup_path.exists() {
        // Best effort: no verified backup has been published. A crash may
        // still leave a directory with a partial rather than a final name.
        let _ = fs::remove_dir_all(&dir);
    }
    result.map(|()| backup_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_to_write_if_backup_fails() {
        let path = crate::tests::test_path("backup-failure");
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(3);
        drop(crate::tests::legacy_db(&path, &data, Some(2), true));
        let before = fs::read(&path).unwrap();
        let err = open_with_snapshot(&path, |source, parent| {
            assert_eq!(source, path);
            assert_eq!(Some(parent), path.parent());
            assert_eq!(fs::read(source).unwrap(), before);
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied).into())
        })
        .unwrap_err();
        assert!(matches!(err, Error::Io(e) if e.kind() == std::io::ErrorKind::PermissionDenied));
        assert_eq!(fs::read(&path).unwrap(), before);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
