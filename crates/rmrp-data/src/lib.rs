//! Typed access to the bundled RMRP data and a searchable SQLite import.
//!
//! Use [`Dataset::embedded`] to parse the bundled JSON, then [`import`] to
//! replace the contents of a SQLite connection atomically. [`search`] performs
//! case-insensitive Unicode substring matching in article text, number or title.
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fmt,
    path::{Path, PathBuf},
};

const EMBEDDED: &str = include_str!("../../../rmrp_data.json");

#[derive(Debug)]
pub enum Error {
    Json(serde_json::Error),
    Sql(rusqlite::Error),
    InvalidData(String),
    Io(std::io::Error),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(e) => write!(f, "JSON: {e}"),
            Self::Sql(e) => write!(f, "SQLite: {e}"),
            Self::InvalidData(e) => write!(f, "invalid data: {e}"),
            Self::Io(e) => write!(f, "I/O: {e}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Document {
    pub id: String,
    pub title: String,
    pub short: String,
    pub cat: String,
    pub subcat: String,
    pub icon: String,
    pub url: String,
    pub count: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub id: String,
    pub doc_id: String,
    pub doc_title: String,
    pub doc_short: String,
    pub cat: String,
    pub subcat: String,
    pub chapter: String,
    pub num: String,
    pub title: String,
    pub text: String,
    pub punishment: String,
    pub stars: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Dataset {
    pub documents: Vec<Document>,
    pub articles: Vec<Article>,
}
impl Dataset {
    /// Parse JSON, accepting an optional UTF-8 BOM, and validate document links.
    pub fn from_json(json: &str) -> Result<Self> {
        let data: Self = serde_json::from_str(json.trim_start_matches('\u{feff}'))?;
        data.validate()?;
        Ok(data)
    }
    pub fn embedded() -> Result<Self> {
        Self::from_json(EMBEDDED)
    }
    pub fn validate(&self) -> Result<()> {
        let mut ids = HashSet::new();
        for doc in &self.documents {
            if doc.id.is_empty() || !ids.insert(doc.id.as_str()) {
                return Err(Error::InvalidData(format!(
                    "empty or duplicate document id: {:?}",
                    doc.id
                )));
            }
        }
        for (index, article) in self.articles.iter().enumerate() {
            if !ids.contains(article.doc_id.as_str()) {
                return Err(Error::InvalidData(format!(
                    "article {index} references unknown document {:?}",
                    article.doc_id
                )));
            }
        }
        Ok(())
    }
}

/// An article and its zero-based source array index. Together with the document
/// ID this distinguishes duplicates within an import, but can change if the
/// source array is reordered or articles are inserted or removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub source_index: usize,
    pub article: Article,
}

/// Replace imported data atomically. Existing unrelated SQLite tables are untouched.
pub fn import(conn: &mut Connection, data: &Dataset) -> Result<()> {
    data.validate()?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    let tx = conn.transaction()?;
    create_tables(&tx)?;
    let indexed = has_fts(&tx)?;
    if indexed {
        validate_fts(&tx)?;
    }
    replace_data(&tx, data)?;
    if !indexed {
        rebuild_fts(&tx)?;
    }
    tx.commit()?;
    Ok(())
}

fn create_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch("CREATE TABLE IF NOT EXISTS rmrp_documents (id TEXT PRIMARY KEY NOT NULL, data TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS rmrp_articles (doc_id TEXT NOT NULL REFERENCES rmrp_documents(id), source_index INTEGER NOT NULL, data TEXT NOT NULL, search_text TEXT NOT NULL, search_num TEXT NOT NULL, search_title TEXT NOT NULL, PRIMARY KEY(doc_id, source_index));
    ")?;
    Ok(())
}

fn replace_data(tx: &Connection, data: &Dataset) -> Result<()> {
    tx.execute_batch("DELETE FROM rmrp_articles; DELETE FROM rmrp_documents;")?;
    {
        let mut docs = tx.prepare("INSERT INTO rmrp_documents (id, data) VALUES (?1, ?2)")?;
        for doc in &data.documents {
            docs.execute(params![doc.id, serde_json::to_string(doc)?])?;
        }
        let mut articles = tx.prepare("INSERT INTO rmrp_articles (doc_id, source_index, data, search_text, search_num, search_title) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?;
        for (index, article) in data.articles.iter().enumerate() {
            let index =
                i64::try_from(index).map_err(|_| Error::InvalidData("too many articles".into()))?;
            articles.execute(params![
                article.doc_id,
                index,
                serde_json::to_string(article)?,
                normalize(&article.text),
                normalize(&article.num),
                normalize(&article.title)
            ])?;
        }
    }
    Ok(())
}

fn normalize(value: &str) -> String {
    value.to_lowercase().replace('ё', "е")
}

const FTS_TABLE: &str =
    "CREATE VIRTUAL TABLE rmrp_fts USING fts5(search_text, search_num, search_title)";
const FTS_TRIGGERS: [(&str, &str); 3] = [
    ("rmrp_fts_insert", "CREATE TRIGGER rmrp_fts_insert AFTER INSERT ON rmrp_articles BEGIN
            INSERT INTO rmrp_fts(rowid, search_text, search_num, search_title) VALUES (new.rowid, new.search_text, new.search_num, new.search_title);
        END"),
    ("rmrp_fts_delete", "CREATE TRIGGER rmrp_fts_delete AFTER DELETE ON rmrp_articles BEGIN
            DELETE FROM rmrp_fts WHERE rowid=old.rowid;
        END"),
    ("rmrp_fts_update", "CREATE TRIGGER rmrp_fts_update AFTER UPDATE ON rmrp_articles BEGIN
            DELETE FROM rmrp_fts WHERE rowid=old.rowid;
            INSERT INTO rmrp_fts(rowid, search_text, search_num, search_title) VALUES (new.rowid, new.search_text, new.search_num, new.search_title);
        END"),
];

fn schema_sql(sql: &str) -> String {
    sql.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase()
        .trim_end_matches(';')
        .replace("ifnotexists", "")
}

fn has_fts(conn: &Connection) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name=?1 COLLATE NOCASE)",
        ["rmrp_fts"],
        |r| r.get(0),
    )?)
}

fn validate_fts(conn: &Connection) -> Result<()> {
    let table: Option<(String, String)> = conn
        .query_row(
            "SELECT type, sql FROM sqlite_master WHERE name=?1 COLLATE NOCASE",
            ["rmrp_fts"],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if !matches!(table, Some((ref kind, ref sql)) if kind == "table" && schema_sql(sql) == schema_sql(FTS_TABLE))
    {
        return Err(Error::InvalidData(
            "missing or conflicting FTS5 table".into(),
        ));
    }
    for (name, expected) in FTS_TRIGGERS {
        let trigger: Option<(String, String, String)> = conn
            .query_row(
                "SELECT type, tbl_name, sql FROM sqlite_master WHERE name=?1 COLLATE NOCASE",
                [name],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        if !matches!(trigger, Some((ref kind, ref table, ref sql))
            if kind == "trigger" && table == "rmrp_articles" && schema_sql(sql) == schema_sql(expected))
        {
            return Err(Error::InvalidData(format!(
                "missing or invalid FTS trigger: {name}"
            )));
        }
    }
    Ok(())
}

// Only create a new index; never overwrite a pre-existing object with this name.
// The indexed columns are pre-normalized in Rust (SQLite lower() is ASCII-only).
fn rebuild_fts(conn: &Connection) -> Result<()> {
    if has_fts(conn)? {
        return Err(Error::InvalidData("conflicting rmrp_fts object".into()));
    }
    // Validate and normalize the authoritative article JSON, not the old search cache.
    let rows = {
        let mut stmt = conn.prepare("SELECT rowid, data FROM rmrp_articles")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        rows.collect::<std::result::Result<Vec<_>, _>>()?
    };
    for (rowid, json) in rows {
        let article: Article = serde_json::from_str(&json)?;
        conn.execute("UPDATE rmrp_articles SET search_text=?1, search_num=?2, search_title=?3 WHERE rowid=?4",
            params![normalize(&article.text), normalize(&article.num), normalize(&article.title), rowid])?;
    }
    conn.execute_batch(FTS_TABLE)?;
    conn.execute_batch(
        "INSERT INTO rmrp_fts(rowid, search_text, search_num, search_title)
        SELECT rowid, search_text, search_num, search_title FROM rmrp_articles;",
    )?;
    for (_, sql) in FTS_TRIGGERS {
        conn.execute_batch(sql)?;
    }
    Ok(())
}

/// Platform-specific application data location. No directory is created here.
pub fn default_database_path() -> Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "rmrp-helper")
        .ok_or_else(|| Error::InvalidData("application data directory unavailable".into()))?;
    Ok(dirs.data_dir().join("rmrp.sqlite3"))
}

/// Open the default persistent database, importing bundled data on first use.
pub fn open_default() -> Result<Connection> {
    open_database(default_database_path()?)
}

/// Open or create a persistent database. Migrations and the initial import are
/// atomic. Existing databases are checked before any schema/data writes; errors
/// are returned without deleting, replacing, or silently rebuilding the file.
/// Existing databases created by `import` are adopted without reimporting.
pub fn open_database(path: impl AsRef<Path>) -> Result<Connection> {
    let path = path.as_ref();
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let mut conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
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
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let has_meta: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='rmrp_meta')",
        [],
        |r| r.get(0),
    )?;
    if has_meta {
        let version: i64 =
            tx.query_row("SELECT version FROM rmrp_meta WHERE id=1", [], |r| r.get(0))?;
        if version != 1 && version != 2 {
            return Err(Error::InvalidData(format!(
                "unsupported database schema version: {version}"
            )));
        }
        // Check expected columns before accepting the database.
        tx.prepare("SELECT id, data FROM rmrp_documents LIMIT 0")?;
        tx.prepare("SELECT doc_id, source_index, data, search_text, search_num, search_title FROM rmrp_articles LIMIT 0")?;
        if version == 1 {
            rebuild_fts(&tx)?;
            tx.execute("UPDATE rmrp_meta SET version=2 WHERE id=1", [])?;
        } else {
            validate_fts(&tx)?;
        }
    } else {
        let docs: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='rmrp_documents')", [], |r| r.get(0))?;
        let articles: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='rmrp_articles')", [], |r| r.get(0))?;
        if docs != articles {
            return Err(Error::InvalidData("incomplete legacy schema".into()));
        }
        if docs {
            tx.prepare("SELECT id, data FROM rmrp_documents LIMIT 0")?;
            tx.prepare("SELECT doc_id, source_index, data, search_text, search_num, search_title FROM rmrp_articles LIMIT 0")?;
        } else {
            let data = Dataset::embedded()?;
            create_tables(&tx)?;
            replace_data(&tx, &data)?;
        }
        if has_fts(&tx)? {
            validate_fts(&tx)?;
        } else {
            rebuild_fts(&tx)?;
        }
        tx.execute_batch("CREATE TABLE rmrp_meta (id INTEGER PRIMARY KEY CHECK(id=1), version INTEGER NOT NULL); INSERT INTO rmrp_meta VALUES (1, 2);")?;
    }
    tx.commit()?;
    Ok(conn)
}

/// Retrieve all documents in source order. The stored count is source metadata,
/// not necessarily the actual number of articles.
pub fn documents(conn: &Connection) -> Result<Vec<Document>> {
    let mut stmt = conn.prepare("SELECT data FROM rmrp_documents ORDER BY rowid")?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(serde_json::from_str(&row?)?);
    }
    Ok(out)
}

/// Search by literal substring (not SQL wildcards), optionally within a document.
/// An empty query matches all articles; results retain the source order.
pub fn search(conn: &Connection, query: &str, doc_id: Option<&str>) -> Result<Vec<SearchResult>> {
    let mut stmt = conn.prepare("SELECT source_index, data FROM rmrp_articles WHERE (?1 IS NULL OR doc_id = ?1) AND (instr(search_text, ?2) > 0 OR instr(search_num, ?2) > 0 OR instr(search_title, ?2) > 0) ORDER BY source_index")?;
    let rows = stmt.query_map(params![doc_id, normalize(query)], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (index, json) = row?;
        let source_index = usize::try_from(index)
            .map_err(|_| Error::InvalidData(format!("invalid source index: {index}")))?;
        out.push(SearchResult {
            source_index,
            article: serde_json::from_str(&json)?,
        });
    }
    Ok(out)
}

/// Full-text token search. All alphanumeric tokens must match; punctuation is
/// treated as a separator, never as FTS syntax. Empty/tokenless queries return
/// no results. Exact normalized article numbers rank first, then FTS5 BM25,
/// then source order. `limit` is capped at 1000; zero returns no results.
/// Queries exceeding 4096 bytes or 64 tokens return `InvalidData`.
pub fn search_fts(
    conn: &Connection,
    query: &str,
    doc_id: Option<&str>,
    limit: usize,
) -> Result<Vec<SearchResult>> {
    if query.len() > 4096 {
        return Err(Error::InvalidData("FTS query is too long".into()));
    }
    let normalized = normalize(query);
    let tokens: Vec<_> = normalized
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| format!("\"{s}\""))
        .collect();
    if tokens.len() > 64 {
        return Err(Error::InvalidData("too many FTS query tokens".into()));
    }
    if tokens.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let expression = tokens.join(" AND ");
    let mut stmt = conn.prepare(
        "SELECT a.source_index, a.data FROM rmrp_fts
        JOIN rmrp_articles a ON a.rowid=rmrp_fts.rowid
        WHERE rmrp_fts MATCH ?1 AND (?2 IS NULL OR a.doc_id=?2)
        ORDER BY (a.search_num = ?3) DESC, bm25(rmrp_fts, 1.0, 3.0, 2.0), a.source_index
        LIMIT ?4",
    )?;
    let rows = stmt.query_map(
        params![
            expression,
            doc_id,
            normalized.trim(),
            limit.min(1000) as i64
        ],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
    )?;
    let mut results = Vec::new();
    for row in rows {
        let (index, json) = row?;
        results.push(SearchResult {
            source_index: usize::try_from(index)
                .map_err(|_| Error::InvalidData(format!("invalid source index: {index}")))?,
            article: serde_json::from_str(&json)?,
        });
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_rejects_conflicting_table_without_changing_data() {
        let path = test_path("fts-conflict");
        let mut conn = Connection::open(&path).unwrap();
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(1);
        import(&mut conn, &data).unwrap();
        conn.execute_batch(
            "DROP TRIGGER rmrp_fts_insert; DROP TRIGGER rmrp_fts_delete;
            DROP TRIGGER rmrp_fts_update; DROP TABLE rmrp_fts;
            CREATE TABLE rmrp_fts (value TEXT);
            INSERT INTO rmrp_fts VALUES ('do not overwrite');
            CREATE TABLE rmrp_meta (id INTEGER PRIMARY KEY, version INTEGER NOT NULL);
            INSERT INTO rmrp_meta VALUES (1, 1);",
        )
        .unwrap();
        assert!(import(&mut conn, &data).is_err());
        drop(conn);
        assert!(open_database(&path).is_err());
        let conn = Connection::open(&path).unwrap();
        assert_eq!(
            conn.query_row("SELECT value FROM rmrp_fts", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "do not overwrite"
        );
        assert_eq!(
            conn.query_row("SELECT version FROM rmrp_meta", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(search(&conn, "", None).unwrap().len(), 1);
        drop(conn);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn v2_rejects_missing_trigger_and_wrong_table_type() {
        for trigger in ["rmrp_fts_insert", "rmrp_fts_delete", "rmrp_fts_update"] {
            let path = test_path(trigger);
            let conn = open_database(&path).unwrap();
            conn.execute_batch(&format!("DROP TRIGGER {trigger}"))
                .unwrap();
            drop(conn);
            assert!(open_database(&path).is_err());
            std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
        let path = test_path("fts-wrong-type");
        let conn = open_database(&path).unwrap();
        conn.execute_batch(
            "DROP TABLE rmrp_fts;
            CREATE TABLE rmrp_fts(search_text TEXT, search_num TEXT, search_title TEXT);",
        )
        .unwrap();
        drop(conn);
        assert!(open_database(&path).is_err());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn fts_migrates_v1_reopens_and_ranks_numbers() {
        let path = test_path("fts-migration");
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(3);
        for article in &mut data.articles {
            article.text = "ЁЖ и СЪЁМКА".into();
            article.title.clear();
        }
        data.articles[0].num = "12.3".into();
        data.articles[1].num = "12".into();
        data.articles[2].num = "12.30".into();
        let mut conn = Connection::open(&path).unwrap();
        import(&mut conn, &data).unwrap();
        conn.execute_batch(
            "DROP TRIGGER rmrp_fts_insert; DROP TRIGGER rmrp_fts_update;
            DROP TRIGGER rmrp_fts_delete; DROP TABLE rmrp_fts;
            CREATE TABLE rmrp_meta (id INTEGER PRIMARY KEY, version INTEGER NOT NULL);
            INSERT INTO rmrp_meta VALUES (1, 1);
            UPDATE rmrp_articles SET search_text='устаревший индекс';",
        )
        .unwrap();
        drop(conn);
        let conn = open_database(&path).unwrap();
        assert_eq!(
            conn.query_row("SELECT version FROM rmrp_meta", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(search_fts(&conn, "Еж СЪЕМКА", None, 10).unwrap().len(), 3);
        // A decomposed combining acute currently splits the FTS query token.
        assert!(search_fts(&conn, "е\u{301}ж", None, 10).unwrap().is_empty());
        assert_eq!(search(&conn, "ЕЖ", None).unwrap().len(), 3);
        let ranked = search_fts(&conn, "12", None, 10).unwrap();
        assert_eq!(ranked[0].article.num, "12");
        assert_eq!(search_fts(&conn, "еж", None, 1).unwrap().len(), 1);
        assert!(search_fts(&conn, "еж", None, 0).unwrap().is_empty());
        assert!(search_fts(&conn, "\" * OR )", None, 10).unwrap().is_empty());
        assert!(search_fts(&conn, "*%_()", None, 10).unwrap().is_empty());
        assert!(search_fts(&conn, &"word ".repeat(65), None, 10).is_err());
        assert!(search_fts(&conn, &"a".repeat(4097), None, 10).is_err());
        assert!(search_fts(&conn, "еж", Some("missing"), 10)
            .unwrap()
            .is_empty());
        drop(conn);
        let conn = open_database(&path).unwrap();
        assert_eq!(search_fts(&conn, "ЁЖ", None, 10).unwrap().len(), 3);
        conn.execute(
            "UPDATE rmrp_articles SET search_text='уникальноеслово' WHERE source_index=1",
            [],
        )
        .unwrap();
        assert_eq!(
            search_fts(&conn, "уникальноеслово", None, 10)
                .unwrap()
                .len(),
            1
        );
        conn.execute("INSERT INTO rmrp_articles SELECT doc_id, 9999, data, search_text, search_num, search_title FROM rmrp_articles WHERE source_index=1", []).unwrap();
        assert_eq!(
            search_fts(&conn, "уникальноеслово", None, 10)
                .unwrap()
                .len(),
            2
        );
        conn.execute("DELETE FROM rmrp_articles WHERE source_index=0", [])
            .unwrap();
        assert_eq!(search_fts(&conn, "еж", None, 10).unwrap().len(), 1);
        drop(conn);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    fn test_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rmrp-data-{}-{}-{}",
            name,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("db.sqlite")
    }

    #[test]
    fn persistent_reopen_preserves_data_and_keys() {
        let path = test_path("reopen");
        let conn = open_database(&path).unwrap();
        let all = search(&conn, "", None).unwrap();
        assert_eq!(all.len(), 3293);
        assert_eq!(
            documents(&conn).unwrap(),
            Dataset::embedded().unwrap().documents
        );
        assert!(conn
            .execute(
                "INSERT INTO rmrp_articles VALUES ('missing', 99999, '{}', '', '', '')",
                []
            )
            .is_err());
        conn.execute("DELETE FROM rmrp_articles WHERE source_index=0", [])
            .unwrap();
        drop(conn);
        let conn = open_database(&path).unwrap();
        let reopened = search(&conn, "", None).unwrap();
        assert_eq!(reopened, all[1..]);
        assert_eq!(reopened[0].source_index, 1);
        drop(conn);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn corrupt_file_is_not_replaced() {
        let path = test_path("corrupt");
        let bytes = b"not a sqlite database";
        std::fs::write(&path, bytes).unwrap();
        assert!(open_database(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn legacy_import_is_adopted_and_future_version_rejected() {
        let path = test_path("legacy");
        let mut conn = Connection::open(&path).unwrap();
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(2);
        import(&mut conn, &data).unwrap();
        drop(conn);
        let conn = open_database(&path).unwrap();
        assert_eq!(search(&conn, "", None).unwrap().len(), 2);
        conn.execute("UPDATE rmrp_meta SET version=99", []).unwrap();
        drop(conn);
        assert!(open_database(&path).is_err());
        let conn = Connection::open(&path).unwrap();
        assert_eq!(search(&conn, "", None).unwrap().len(), 2);
        drop(conn);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn embedded_import_preserves_counts_and_duplicates() {
        let data = Dataset::embedded().unwrap();
        assert_eq!(data.documents.len(), 50);
        assert_eq!(data.articles.len(), 3293);
        let mut conn = Connection::open_in_memory().unwrap();
        import(&mut conn, &data).unwrap();
        assert_eq!(documents(&conn).unwrap(), data.documents);
        let all = search(&conn, "", None).unwrap();
        assert_eq!(all.len(), data.articles.len());
        for (i, result) in all.iter().enumerate() {
            assert_eq!(result.source_index, i);
            assert_eq!(result.article, data.articles[i]);
        }
        assert_eq!(
            all.iter().filter(|a| a.article.id == "upk_rf_22").count(),
            10
        );
        import(&mut conn, &data).unwrap();
        assert_eq!(search(&conn, "", None).unwrap().len(), 3293);
    }

    #[test]
    fn search_fields_filter_unicode_and_literals() {
        let data = Dataset::embedded().unwrap();
        let mut conn = Connection::open_in_memory().unwrap();
        import(&mut conn, &data).unwrap();
        let first = &data.articles[0];
        for query in [
            "ЗАКОНОДАТЕЛЬСТВО",
            first.num.as_str(),
            first.text.split_whitespace().next().unwrap(),
        ] {
            let matches = search(&conn, query, Some(&first.doc_id)).unwrap();
            assert!(matches.iter().any(|a| a.source_index == 0));
            assert!(matches.iter().all(|a| a.article.doc_id == first.doc_id));
        }
        assert!(search(&conn, "%_", None).unwrap().is_empty());
        assert!(search(&conn, "", Some("missing")).unwrap().is_empty());
    }

    #[test]
    fn invalid_links_and_duplicate_documents_do_not_replace_data() {
        let mut data = Dataset::embedded().unwrap();
        let mut conn = Connection::open_in_memory().unwrap();
        import(&mut conn, &data).unwrap();
        data.articles[0].doc_id = "missing".into();
        assert!(matches!(
            import(&mut conn, &data),
            Err(Error::InvalidData(_))
        ));
        assert_eq!(search(&conn, "", None).unwrap().len(), 3293);
        data.articles[0].doc_id = data.documents[0].id.clone();
        data.documents.push(data.documents[0].clone());
        assert!(data.validate().is_err());
        assert!(Dataset::from_json("\u{feff}{bad}").is_err());
    }
}
