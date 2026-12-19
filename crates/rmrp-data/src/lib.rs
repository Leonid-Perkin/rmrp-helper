//! Typed access to the bundled RMRP data and a searchable SQLite import.
//!
//! Use [`Dataset::embedded`] to parse the bundled JSON, then [`import`] to
//! replace the contents of a SQLite connection atomically. [`search`] performs
//! case-insensitive Unicode substring matching in article text, number or title.
pub mod catalog;
mod identity;
mod storage;

pub use identity::{digest as article_digest, historical_article_ids, historical_stable_id};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fmt, path::PathBuf};
pub use storage::{open_database, open_database_with_backup};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

const EMBEDDED: &str = include_str!("../../../rmrp_data.json");

#[derive(Debug)]
pub enum Error {
    Json(serde_json::Error),
    Sql(rusqlite::Error),
    InvalidData(String),
    Io(std::io::Error),
    /// An error after a verified pre-migration snapshot was written.
    Migration {
        backup: PathBuf,
        source: Box<Error>,
    },
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(e) => write!(f, "JSON: {e}"),
            Self::Sql(e) => write!(f, "SQLite: {e}"),
            Self::InvalidData(e) => write!(f, "invalid data: {e}"),
            Self::Io(e) => write!(f, "I/O: {e}"),
            Self::Migration { backup, source } => {
                write!(
                    f,
                    "migration failed ({source}); pre-migration backup: {}",
                    backup.display()
                )
            }
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(e) => Some(e),
            Self::Sql(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::Migration { source, .. } => Some(source.as_ref()),
            Self::InvalidData(_) => None,
        }
    }
}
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
    /// Persistent, globally unique identifier. Not derived from mutable
    /// content or the current source index. Carry it forward with revisions.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stable_id: String,
    /// Original source ID, which is not necessarily unique.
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
    /// Parse JSON (optionally with a UTF-8 BOM) and validate links and identity.
    /// Prefer explicit `stableId`; unlabelled entries can only be resolved from
    /// the frozen historical corpus. New entries must carry their own ID.
    pub fn from_json(json: &str) -> Result<Self> {
        let mut data: Self = serde_json::from_str(json.trim_start_matches('\u{feff}'))?;
        if data.articles.iter().any(|a| a.stable_id.is_empty()) {
            identity::attach_historical_ids(data.articles.iter_mut().enumerate())?;
        }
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
        let mut article_ids = HashSet::with_capacity(self.articles.len());
        for (index, article) in self.articles.iter().enumerate() {
            if !ids.contains(article.doc_id.as_str()) {
                return Err(Error::InvalidData(format!(
                    "article {index} references unknown document {:?}",
                    article.doc_id
                )));
            }
            if !identity::valid_stable_id(&article.stable_id)
                || !article_ids.insert(article.stable_id.as_str())
            {
                return Err(Error::InvalidData(format!(
                    "invalid or duplicate stable ID at article {index}: {:?}",
                    article.stable_id
                )));
            }
        }
        Ok(())
    }
}

/// An article and its zero-based source array index. Use
/// `article.stable_id`, not `source_index`, as a persistent identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub source_index: usize,
    pub article: Article,
}

impl SearchResult {
    pub fn stable_id(&self) -> &str {
        &self.article.stable_id
    }
}

/// Explicitly replace imported data atomically. For a legacy persistent
/// database, call [`open_database`] first to migrate it with a backup.
/// A replacement is refused if external tables reference the imported tables.
pub fn import(conn: &mut Connection, data: &Dataset) -> Result<()> {
    data.validate()?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    match storage::layout(&tx)? {
        storage::Layout::Fresh => storage::initialize(&tx, data)?,
        storage::Layout::Current => {
            storage::validate_current(&tx)?;
            storage::guard_replacement(&tx)?;
            replace_data(&tx, data)?;
        }
        storage::Layout::Legacy { .. } => {
            return Err(Error::InvalidData(
                "legacy database; migrate it using open_database before import".into(),
            ));
        }
    }
    tx.commit()?;
    Ok(())
}

const DOCS_TABLE: &str =
    "CREATE TABLE rmrp_documents (id TEXT PRIMARY KEY NOT NULL, data TEXT NOT NULL)";
const ARTICLES_TABLE: &str =
    "CREATE TABLE rmrp_articles (doc_id TEXT NOT NULL REFERENCES rmrp_documents(id), source_index INTEGER NOT NULL, data TEXT NOT NULL, search_text TEXT NOT NULL, search_num TEXT NOT NULL, search_title TEXT NOT NULL, PRIMARY KEY(doc_id, source_index))";

fn replace_data(tx: &Connection, data: &Dataset) -> Result<()> {
    tx.execute_batch("DELETE FROM rmrp_articles; DELETE FROM rmrp_documents;")?;
    {
        let mut docs = tx.prepare("INSERT INTO rmrp_documents (id, data) VALUES (?1, ?2)")?;
        for doc in &data.documents {
            docs.execute(params![doc.id, serde_json::to_string(doc)?])?;
        }
        let mut articles = tx.prepare("INSERT INTO rmrp_articles (doc_id, source_index, data, search_text, search_num, search_title) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?;
        let mut identities = tx.prepare(storage::INSERT_ID)?;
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
            identities.execute(params![article.doc_id, index, article.stable_id])?;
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
fn rebuild_fts(conn: &Connection, normalize_existing: bool) -> Result<()> {
    // Validate and normalize the authoritative article JSON, not the old search cache.
    if normalize_existing {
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
    let mut stmt = conn.prepare(
        "SELECT a.source_index, a.data, i.stable_id FROM rmrp_articles a
        LEFT JOIN rmrp_article_ids i USING(doc_id, source_index)
        WHERE (?1 IS NULL OR a.doc_id=?1)
        AND (instr(search_text, ?2) > 0 OR instr(search_num, ?2) > 0 OR instr(search_title, ?2) > 0)
        ORDER BY a.source_index",
    )?;
    let mut rows = stmt.query(params![doc_id, normalize(query)])?;
    read_results(&mut rows)
}

fn read_result(row: &rusqlite::Row<'_>) -> Result<SearchResult> {
    let index: i64 = row.get(0)?;
    let source_index = usize::try_from(index)
        .map_err(|_| Error::InvalidData(format!("invalid source index: {index}")))?;
    let mut article: Article = serde_json::from_str(&row.get::<_, String>(1)?)?;
    let stable_id: String = row.get(2)?;
    if !identity::valid_stable_id(&stable_id)
        || (!article.stable_id.is_empty() && article.stable_id != stable_id)
    {
        return Err(Error::InvalidData(format!(
            "inconsistent stable ID at source index {index}"
        )));
    }
    article.stable_id = stable_id;
    Ok(SearchResult {
        source_index,
        article,
    })
}

fn read_results(rows: &mut rusqlite::Rows<'_>) -> Result<Vec<SearchResult>> {
    let mut results = Vec::new();
    while let Some(row) = rows.next()? {
        results.push(read_result(row)?);
    }
    Ok(results)
}

/// Fetch an article by its persistent ID without relying on search rank or
/// source order. Returns `None` if the ID is not in this database.
pub fn article_by_stable_id(conn: &Connection, stable_id: &str) -> Result<Option<SearchResult>> {
    let mut stmt = conn.prepare(
        "SELECT a.source_index, a.data, i.stable_id FROM rmrp_article_ids i
        JOIN rmrp_articles a USING(doc_id, source_index) WHERE i.stable_id=?1",
    )?;
    let mut rows = stmt.query([stable_id])?;
    rows.next()?.map(read_result).transpose()
}

/// Browse the first articles without loading the complete database into memory.
pub fn list_articles(
    conn: &Connection,
    doc_id: Option<&str>,
    limit: usize,
) -> Result<Vec<SearchResult>> {
    let mut stmt = conn.prepare(
        "SELECT a.source_index, a.data, i.stable_id FROM rmrp_articles a
         LEFT JOIN rmrp_article_ids i ON i.doc_id=a.doc_id AND i.source_index=a.source_index
         WHERE (?1 IS NULL OR a.doc_id=?1) ORDER BY a.source_index LIMIT ?2",
    )?;
    let mut rows = stmt.query(params![doc_id, limit.min(1000) as i64])?;
    read_results(&mut rows)
}

/// Browse a bounded page with optional source-data filters.
pub fn list_filtered(conn: &Connection, options: &SearchOptions<'_>) -> Result<Vec<SearchResult>> {
    let mut stmt = conn.prepare(
        "SELECT a.source_index, a.data, i.stable_id FROM rmrp_articles a
         LEFT JOIN rmrp_article_ids i ON i.doc_id=a.doc_id AND i.source_index=a.source_index
         WHERE (?1 IS NULL OR a.doc_id=?1)
           AND (?2 IS NULL OR json_extract(a.data,'$.cat')=?2)
           AND (?3 IS NULL OR json_extract(a.data,'$.subcat')=?3)
           AND (?4 IS NULL OR (length(trim(coalesce(json_extract(a.data,'$.punishment'),'')))>0)=?4)
         ORDER BY a.source_index LIMIT ?5",
    )?;
    let mut rows = stmt.query(params![
        options.doc_id,
        options.category,
        options.subcategory,
        options.has_punishment,
        options.limit.min(1000) as i64
    ])?;
    read_results(&mut rows)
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
        "SELECT a.source_index, a.data, i.stable_id FROM rmrp_fts
        JOIN rmrp_articles a ON a.rowid=rmrp_fts.rowid
        LEFT JOIN rmrp_article_ids i ON i.doc_id=a.doc_id AND i.source_index=a.source_index
        WHERE rmrp_fts MATCH ?1 AND (?2 IS NULL OR a.doc_id=?2)
        ORDER BY (a.search_num = ?3) DESC, bm25(rmrp_fts, 1.0, 3.0, 2.0), a.source_index
        LIMIT ?4",
    )?;
    let mut rows = stmt.query(params![
        expression,
        doc_id,
        normalized.trim(),
        limit.min(1000) as i64
    ])?;
    read_results(&mut rows)
}

/// Filters for [`search_extended`]. Category and subcategory are exact values;
/// `has_punishment` tests whether the trimmed punishment text is nonempty.
#[derive(Debug, Default, Clone)]
pub struct SearchOptions<'a> {
    pub doc_id: Option<&'a str>,
    pub category: Option<&'a str>,
    pub subcategory: Option<&'a str>,
    pub has_punishment: Option<bool>,
    pub limit: usize,
}

fn folded(value: &str) -> String {
    value
        .to_lowercase()
        .nfd()
        // Breve is part of the Russian letter «й», not an optional accent.
        .filter(|c| !is_combining_mark(*c) || *c == '\u{306}')
        .collect()
}

fn synonyms(q: &str) -> &'static [&'static str] {
    match q {
        "дм" => &["dm", "death match", "4.10"],
        "dm" => &["дм", "death match", "4.10"],
        "пг" => &["pg", "power gaming", "4.8"],
        "pg" => &["пг", "power gaming", "4.8"],
        "дб" => &["db", "driveby", "4.13"],
        "db" => &["дб", "driveby", "4.13"],
        "ск" => &["sk", "spawn kill", "4.14"],
        "sk" => &["ск", "spawn kill", "4.14"],
        "рк" => &["rk", "revenge kill", "4.9"],
        "rk" => &["рк", "revenge kill", "4.9"],
        "тк" => &["tk", "team kill", "4.15"],
        "tk" => &["тк", "team kill", "4.15"],
        "мг" => &["mg", "metagaming", "4.11"],
        "mg" => &["мг", "metagaming", "4.11"],
        "нрд" => &["nrd", "non rp drive", "4.12"],
        "nrd" => &["нрд", "non rp drive", "4.12"],
        "нрп" => &["nrp", "non rp", "4.1"],
        "nrp" => &["нрп", "non rp", "4.1"],
        "nonrp" => &["нрп", "nrp", "non rp", "4.1"],
        "лрп" => &["lrp", "leave rp", "4.19"],
        "lrp" => &["лрп", "leave rp", "4.19"],
        "ппо" => &["первого отката", "4.21"],
        "зз" => &["зеленая зона", "зеленой зоне", "4.1.4"],
        "зот" => &["закрытых и охраняемых", "86-фз", "охраняемых"],
        "пдд" => &["правила дорожного движения", "90-фз"],
        "фсин" => &["66-фз", "тюрьма"],
        "фсб" => &["78-фз", "безопасности"],
        "мвд" => &["полиции", "74-фз"],
        "полиция" => &["74-фз", "мвд"],
        "оружие" => &["34-фз", "оружии", "63"],
        "миранда" => &["права", "хранить молчание"],
        _ => &[],
    }
}

/// Read-only literal substring search over article text, number, title and its
/// document's title/short name. Whole-query synonyms mirror app.js. Unicode
/// case and optional combining marks are folded (including е/ё); the breve in
/// «й» is retained. Empty or
/// mark-only queries return no results; queries over 4096 bytes are rejected.
/// Exact article numbers rank first, then direct matches, then synonyms, with
/// source order as a tie-breaker. The limit is capped at 1000.
///
/// This deliberately scans authoritative JSON rather than modifying the v3
/// FTS schema or relying on potentially older normalized caches.
pub fn search_extended(
    conn: &Connection,
    query: &str,
    options: &SearchOptions<'_>,
) -> Result<Vec<SearchResult>> {
    if query.len() > 4096 {
        return Err(Error::InvalidData("search query is too long".into()));
    }
    let q = folded(query.trim());
    if q.is_empty() || !q.chars().any(char::is_alphanumeric) || options.limit == 0 {
        return Ok(Vec::new());
    }
    let alternatives: Vec<String> = synonyms(&q).iter().map(|s| folded(s)).collect();
    let mut stmt = conn.prepare(
        "SELECT a.source_index, a.data, i.stable_id, d.data FROM rmrp_articles a
         JOIN rmrp_documents d ON d.id=a.doc_id
         LEFT JOIN rmrp_article_ids i ON i.doc_id=a.doc_id AND i.source_index=a.source_index
         WHERE (?1 IS NULL OR a.doc_id=?1) ORDER BY a.source_index",
    )?;
    let mut rows = stmt.query([options.doc_id])?;
    let limit = options.limit.min(1000);
    let mut matches: [Vec<SearchResult>; 3] = Default::default();
    while let Some(row) = rows.next()? {
        let result = read_result(row)?;
        let article = &result.article;
        if options.category.is_some_and(|v| article.cat != v)
            || options.subcategory.is_some_and(|v| article.subcat != v)
            || options
                .has_punishment
                .is_some_and(|v| !article.punishment.trim().is_empty() != v)
        {
            continue;
        }
        let doc: Document = serde_json::from_str(&row.get::<_, String>(3)?)?;
        let fields = [
            &article.text,
            &article.num,
            &article.title,
            &doc.title,
            &doc.short,
        ]
        .map(|s| folded(s));
        if let Some(rank) =
            match_rank(&fields, &q, &alternatives).filter(|&rank| matches[rank].len() < limit)
        {
            matches[rank].push(result);
        }
    }
    Ok(matches.into_iter().flatten().take(limit).collect())
}

fn match_rank(fields: &[String; 5], q: &str, alternatives: &[String]) -> Option<usize> {
    if fields[1] == q {
        Some(0)
    } else if fields.iter().any(|f| f.contains(q)) {
        Some(1)
    } else if alternatives
        .iter()
        .any(|term| fields.iter().any(|f| f.contains(term)))
    {
        Some(2)
    } else {
        None
    }
}

/// Read-only snapshot for one GUI search worker. Rebuild when the dataset changes.
/// Substring matches, number priority and synonyms intentionally mirror search_extended.
pub struct SearchIndex(Vec<(SearchResult, [String; 5])>);

impl SearchIndex {
    pub fn load(conn: &Connection) -> Result<Self> {
        let mut stmt = conn.prepare(
            "SELECT a.source_index, a.data, i.stable_id, d.data FROM rmrp_articles a
            JOIN rmrp_documents d ON d.id=a.doc_id
            LEFT JOIN rmrp_article_ids i ON i.doc_id=a.doc_id AND i.source_index=a.source_index
            ORDER BY a.source_index",
        )?;
        let mut rows = stmt.query([])?;
        let mut entries = Vec::new();
        while let Some(row) = rows.next()? {
            let item = read_result(row)?;
            let doc: Document = serde_json::from_str(&row.get::<_, String>(3)?)?;
            let a = &item.article;
            let fields = [&a.text, &a.num, &a.title, &doc.title, &doc.short].map(|s| folded(s));
            entries.push((item, fields));
        }
        Ok(Self(entries))
    }

    pub fn search(&self, query: &str, options: &SearchOptions<'_>) -> Result<Vec<SearchResult>> {
        if query.len() > 4096 {
            return Err(Error::InvalidData("search query is too long".into()));
        }
        let q = folded(query.trim());
        let limit = options.limit.min(1000);
        if limit == 0 || !q.chars().any(char::is_alphanumeric) {
            return Ok(vec![]);
        }
        let alternatives: Vec<_> = synonyms(&q).iter().map(|s| folded(s)).collect();
        let mut matches: [Vec<&SearchResult>; 3] = Default::default();
        for (result, fields) in &self.0 {
            let a = &result.article;
            if options.doc_id.is_some_and(|v| a.doc_id != v)
                || options.category.is_some_and(|v| a.cat != v)
                || options.subcategory.is_some_and(|v| a.subcat != v)
                || options
                    .has_punishment
                    .is_some_and(|v| v == a.punishment.trim().is_empty())
            {
                continue;
            }
            if let Some(rank) =
                match_rank(fields, &q, &alternatives).filter(|&rank| matches[rank].len() < limit)
            {
                matches[rank].push(result);
            }
        }
        Ok(matches.into_iter().flatten().take(limit).cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::{HashMap, HashSet},
        path::Path,
    };

    #[test]
    fn snapshot_preserves_order_ids_and_filtered_results() {
        let mut db = Connection::open_in_memory().unwrap();
        import(&mut db, &Dataset::embedded().unwrap()).unwrap();
        let index = SearchIndex::load(&db).unwrap();
        for (query, options) in [
            (
                "30.2",
                SearchOptions {
                    limit: 500,
                    ..Default::default()
                },
            ),
            (
                "дм",
                SearchOptions {
                    limit: 25,
                    ..Default::default()
                },
            ),
            (
                "Й",
                SearchOptions {
                    limit: 3,
                    doc_id: Some("uk_rf"),
                    ..Default::default()
                },
            ),
            (
                "Ё",
                SearchOptions {
                    limit: 50,
                    category: Some("RP"),
                    has_punishment: Some(true),
                    ..Default::default()
                },
            ),
            (
                "39",
                SearchOptions {
                    limit: 10,
                    has_punishment: Some(false),
                    ..Default::default()
                },
            ),
        ] {
            assert_eq!(
                index.search(query, &options).unwrap(),
                search_extended(&db, query, &options).unwrap(),
                "{query}"
            );
        }
    }

    #[test]
    fn russian_breve_is_not_erased_by_search_normalization() {
        assert_ne!(folded("й"), folded("и"));
        assert_eq!(folded("ё"), folded("е\u{308}"));
        assert_eq!(folded("сё"), folded("се"));
        assert_eq!(folded("е\u{301}"), folded("е"));
    }

    #[test]
    fn extended_search_preserves_schema_and_handles_unicode_filters_and_synonyms() {
        let mut data = Dataset::embedded().unwrap();
        data.documents.truncate(1);
        let id = data.documents[0].id.clone();
        data.documents[0].title = "Докуме\u{301}нт Ёж".into();
        data.articles.retain(|a| a.doc_id == id);
        data.articles.truncate(2);
        assert_eq!(data.articles.len(), 2);
        data.articles[0].title = "Съёмка".into();
        data.articles[0].num = "4.10".into();
        data.articles[0].punishment = "штраф".into();
        data.articles[1].punishment = " ".into();
        let mut conn = Connection::open_in_memory().unwrap();
        import(&mut conn, &data).unwrap();
        let schema: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE name='rmrp_fts'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let opts = SearchOptions {
            limit: 10,
            ..Default::default()
        };
        assert_eq!(
            search_extended(&conn, "съе\u{308}мка", &opts)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            search_extended(&conn, "документ еж", &opts).unwrap().len(),
            2
        );
        assert!(search_extended(&conn, "дм", &opts)
            .unwrap()
            .iter()
            .any(|r| r.article.num == "4.10"));
        let filtered = SearchOptions {
            has_punishment: Some(true),
            category: Some(&data.articles[0].cat),
            limit: 10,
            ..Default::default()
        };
        assert_eq!(
            search_extended(&conn, "документ", &filtered).unwrap().len(),
            1
        );
        assert!(search_extended(&conn, "\u{301}", &opts).unwrap().is_empty());
        assert!(search_extended(&conn, &"a".repeat(4097), &opts).is_err());
        assert!(
            search_extended(&conn, "документ", &SearchOptions::default())
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            schema,
            conn.query_row(
                "SELECT sql FROM sqlite_master WHERE name='rmrp_fts'",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap()
        );
        storage::validate_current(&conn).unwrap();
    }

    pub(crate) fn legacy_db(
        path: &Path,
        data: &Dataset,
        version: Option<i64>,
        fts: bool,
    ) -> Connection {
        let mut conn = Connection::open(path).unwrap();
        let tx = conn.transaction().unwrap();
        tx.execute_batch(DOCS_TABLE).unwrap();
        tx.execute_batch(ARTICLES_TABLE).unwrap();
        for doc in &data.documents {
            tx.execute(
                "INSERT INTO rmrp_documents VALUES (?1, ?2)",
                params![doc.id, serde_json::to_string(doc).unwrap()],
            )
            .unwrap();
        }
        {
            let mut insert = tx
                .prepare("INSERT INTO rmrp_articles VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
                .unwrap();
            for (index, article) in data.articles.iter().enumerate() {
                let mut legacy = article.clone();
                legacy.stable_id.clear();
                insert
                    .execute(params![
                        article.doc_id,
                        index as i64,
                        serde_json::to_string(&legacy).unwrap(),
                        normalize(&article.text),
                        normalize(&article.num),
                        normalize(&article.title)
                    ])
                    .unwrap();
            }
        }
        if fts {
            rebuild_fts(&tx, false).unwrap();
        }
        if let Some(version) = version {
            tx.execute_batch("CREATE TABLE rmrp_meta (id INTEGER PRIMARY KEY CHECK(id=1), version INTEGER NOT NULL);").unwrap();
            tx.execute("INSERT INTO rmrp_meta VALUES (1, ?1)", [version])
                .unwrap();
        }
        tx.commit().unwrap();
        conn
    }

    fn version(conn: &Connection) -> i64 {
        conn.query_row("SELECT version FROM rmrp_meta WHERE id=1", [], |r| r.get(0))
            .unwrap()
    }

    fn count(conn: &Connection, table: &str) -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    fn no_backups(path: &Path) -> bool {
        std::fs::read_dir(path.parent().unwrap()).unwrap().all(|e| {
            !e.unwrap()
                .file_name()
                .to_string_lossy()
                .contains(".pre-v3-")
        })
    }

    #[test]
    fn migration_rejects_conflicting_table_without_changing_data() {
        let path = test_path("fts-conflict");
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(1);
        let mut conn = legacy_db(&path, &data, Some(1), false);
        conn.execute_batch(
            "CREATE TABLE rmrp_fts (value TEXT);
            INSERT INTO rmrp_fts VALUES ('do not overwrite');",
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
        assert_eq!(count(&conn, "rmrp_articles"), 1);
        assert!(no_backups(&path));
        drop(conn);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn current_rejects_missing_trigger_and_wrong_table_type() {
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
    fn fts_migrates_v1_and_rebuilds_stale_search_cache() {
        let path = test_path("fts-migration");
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(3);
        let conn = legacy_db(&path, &data, Some(1), false);
        conn.execute(
            "UPDATE rmrp_articles SET search_text='устаревший индекс'",
            [],
        )
        .unwrap();
        drop(conn);
        let (conn, backup) = open_database_with_backup(&path).unwrap();
        assert_eq!(version(&conn), 3);
        let backup = Connection::open(backup.unwrap()).unwrap();
        assert_eq!(version(&backup), 1);
        assert_eq!(
            backup
                .query_row(
                    "SELECT search_text FROM rmrp_articles WHERE source_index=0",
                    [],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
            "устаревший индекс"
        );
        assert!(!search_fts(&conn, "законодательство", None, 10)
            .unwrap()
            .is_empty());
        assert!(search_fts(&conn, "устаревший", None, 10)
            .unwrap()
            .is_empty());
        drop((conn, backup));
        assert!(open_database_with_backup(&path).unwrap().1.is_none());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn fts_normalizes_queries_ranks_numbers_and_tracks_rows() {
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(3);
        for article in &mut data.articles {
            article.text = "ЁЖ и СЪЁМКА".into();
            article.title.clear();
        }
        data.articles[0].num = "12.3".into();
        data.articles[1].num = "12".into();
        data.articles[2].num = "12.30".into();
        let mut conn = Connection::open_in_memory().unwrap();
        import(&mut conn, &data).unwrap();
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
        let mut extra = data.articles[1].clone();
        extra.stable_id = "extra".into();
        conn.execute("INSERT INTO rmrp_articles (doc_id, source_index, data, search_text, search_num, search_title) VALUES (?1, 9999, ?2, 'уникальноеслово', '', '')",
            params![extra.doc_id, serde_json::to_string(&extra).unwrap()]).unwrap();
        conn.execute(
            "INSERT INTO rmrp_article_ids VALUES (?1, 9999, 'extra')",
            [&extra.doc_id],
        )
        .unwrap();
        assert_eq!(
            search_fts(&conn, "уникальноеслово", None, 10)
                .unwrap()
                .len(),
            2
        );
        conn.execute("DELETE FROM rmrp_articles WHERE source_index=0", [])
            .unwrap();
        assert_eq!(search_fts(&conn, "еж", None, 10).unwrap().len(), 1);
    }

    pub(crate) fn test_path(name: &str) -> PathBuf {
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
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(2);
        let mut conn = legacy_db(&path, &data, None, true);
        assert!(import(&mut conn, &data).is_err());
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
    fn historical_catalog_covers_every_collision_without_merging() {
        let data = Dataset::embedded().unwrap();
        let mut legacy_groups = HashMap::<_, Vec<_>>::new();
        let mut structural_groups = HashMap::<_, Vec<_>>::new();
        let mut title_groups = HashMap::<_, Vec<_>>::new();
        let mut ids = HashSet::new();
        for (i, a) in data.articles.iter().enumerate() {
            assert!(ids.insert(a.stable_id.as_str()));
            assert_eq!(
                historical_stable_id(&a.doc_id, i).unwrap(),
                Some(a.stable_id.as_str())
            );
            legacy_groups.entry((&a.doc_id, &a.id)).or_default().push(a);
            structural_groups
                .entry((&a.doc_id, &a.id, &a.num, &a.chapter))
                .or_default()
                .push(a);
            title_groups
                .entry((&a.doc_id, &a.id, &a.num, &a.chapter, &a.title))
                .or_default()
                .push(a);
        }
        let totals = |sizes: Vec<usize>| (sizes.len(), sizes.iter().map(|n| n - 1).sum::<usize>());
        let dup_sizes =
            |groups: Vec<&Vec<_>>| groups.iter().map(|v| v.len()).filter(|n| *n > 1).collect();
        assert_eq!(ids.len(), 3293);
        assert_eq!(
            totals(dup_sizes(legacy_groups.values().collect())),
            (48, 83)
        );
        assert_eq!(
            totals(dup_sizes(structural_groups.values().collect())),
            (37, 66)
        );
        assert_eq!(totals(dup_sizes(title_groups.values().collect())), (4, 4));
        assert_eq!(
            title_groups
                .values()
                .filter(|v| v.iter().any(|a| a.text != v[0].text))
                .count(),
            3
        );
        for ((doc, old_id), rows) in legacy_groups {
            assert_eq!(
                historical_article_ids(doc, old_id).unwrap(),
                rows.iter()
                    .map(|a| a.stable_id.as_str())
                    .collect::<Vec<_>>()
            );
        }
        let mut identical_a = data.articles[879].clone();
        let mut identical_b = data.articles[882].clone();
        assert_eq!(identical_a.id, "fz_zot_24_08");
        assert_ne!(identical_a.stable_id, identical_b.stable_id);
        identical_a.stable_id.clear();
        identical_b.stable_id.clear();
        assert_eq!(identical_a, identical_b);
        assert_eq!(historical_stable_id("not the document", 879).unwrap(), None);
    }

    #[test]
    fn carried_ids_survive_permutation_insertions_and_text_changes() {
        let original = Dataset::embedded().unwrap();
        let mut conn = Connection::open_in_memory().unwrap();
        import(&mut conn, &original).unwrap();
        let mut revised = original.clone();
        // Edit one of each kind: ordinary row, structural collision and one
        // of the formerly identical records; then insert a new collision.
        for index in [0, 474, 879] {
            revised.articles[index].text.push_str(" Проверочныйтокен");
            revised.articles[index].title.push_str(" (поправка)");
        }
        let mut new = revised.articles[475].clone();
        new.stable_id = "new-article-0001".into();
        revised.articles.insert(0, new.clone());
        revised.articles.reverse();
        let round_trip = Dataset::from_json(&serde_json::to_string(&revised).unwrap()).unwrap();
        assert_eq!(round_trip, revised);
        import(&mut conn, &round_trip).unwrap();
        let all = search(&conn, "", None).unwrap();
        assert_eq!(all.len(), 3294);
        assert_eq!(
            all.iter().map(|r| &r.article).collect::<Vec<_>>(),
            revised.articles.iter().collect::<Vec<_>>()
        );
        assert_eq!(
            search_fts(&conn, "Проверочныйтокен", None, 10)
                .unwrap()
                .len(),
            3
        );
        for old_index in [0, 474, 475, 879, 882] {
            let old = &original.articles[old_index];
            let new = article_by_stable_id(&conn, &old.stable_id)
                .unwrap()
                .unwrap();
            assert_eq!(new.stable_id(), old.stable_id);
            assert_ne!(new.source_index, old_index);
            assert_eq!(new.article.id, old.id);
        }
        assert_eq!(
            article_by_stable_id(&conn, &new.stable_id)
                .unwrap()
                .unwrap()
                .article,
            new
        );
        assert!(article_by_stable_id(&conn, "unknown").unwrap().is_none());
        revised.articles[0].stable_id = revised.articles[1].stable_id.clone();
        assert!(import(&mut conn, &revised).is_err());
        assert_eq!(search(&conn, "", None).unwrap(), all);
    }

    #[test]
    fn v2_migrates_all_rows_and_preserves_a_wal_snapshot_without_reimport() {
        let path = test_path("v2-wal");
        let data = Dataset::embedded().unwrap();
        let legacy = legacy_db(&path, &data, Some(2), true);
        assert_eq!(
            legacy
                .query_row("PRAGMA journal_mode=WAL", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "wal"
        );
        legacy.execute_batch("PRAGMA wal_autocheckpoint=0;
            CREATE TABLE user_note (note TEXT, doc TEXT, slot INTEGER,
                FOREIGN KEY(doc, slot) REFERENCES rmrp_articles(doc_id, source_index) ON DELETE CASCADE);
            INSERT INTO user_note SELECT 'stored only in WAL', doc_id, source_index
                FROM rmrp_articles WHERE source_index=879;").unwrap();
        let wal = path.with_file_name("db.sqlite-wal");
        assert!(std::fs::metadata(wal).unwrap().len() > 32);
        let old_identity = |conn: &Connection| {
            conn.query_row(
                "SELECT rowid, data FROM rmrp_articles WHERE source_index=879",
                [],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
            )
            .unwrap()
        };
        let old_row = old_identity(&legacy);
        let (conn, backup) = open_database_with_backup(&path).unwrap();
        let backup_path = backup.unwrap();
        let backup =
            Connection::open_with_flags(&backup_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap();
        assert_eq!(version(&backup), 2);
        assert_eq!(version(&conn), 3);
        assert_eq!(count(&backup, "rmrp_articles"), 3293);
        assert_eq!(old_identity(&conn), old_row);
        assert_eq!(old_identity(&backup), old_row);
        for db in [&backup, &conn] {
            assert_eq!(
                db.query_row("SELECT note FROM user_note", [], |r| r.get::<_, String>(0))
                    .unwrap(),
                "stored only in WAL"
            );
        }
        assert!(!backup_path.with_file_name("backup.sqlite3-wal").exists());
        assert!(backup.prepare("SELECT * FROM rmrp_article_ids").is_err());
        assert_eq!(documents(&conn).unwrap(), data.documents);
        let migrated = search(&conn, "", None).unwrap();
        assert_eq!(
            migrated.into_iter().map(|r| r.article).collect::<Vec<_>>(),
            data.articles
        );
        let (mut second, no_backup) = open_database_with_backup(&path).unwrap();
        assert!(no_backup.is_none());
        assert!(import(&mut second, &data).is_err());
        assert_eq!(count(&second, "user_note"), 1);
        drop(second);
        drop((conn, legacy, backup));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn v2_matches_reordered_distinct_collisions_by_verified_content() {
        let path = test_path("v2-reordered");
        let mut data = Dataset::embedded().unwrap();
        data.articles = [1261, 475, 842, 1260, 474, 836]
            .iter()
            .map(|i| data.articles[*i].clone())
            .collect();
        drop(legacy_db(&path, &data, Some(2), true));
        let (conn, backup) = open_database_with_backup(&path).unwrap();
        assert!(backup.unwrap().is_file());
        assert_eq!(
            search(&conn, "", None)
                .unwrap()
                .into_iter()
                .map(|r| r.article)
                .collect::<Vec<_>>(),
            data.articles
        );
        drop(conn);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn v2_refuses_unverifiable_identities_without_writes() {
        let original = Dataset::embedded().unwrap();
        let mut partial = original.clone();
        partial.articles = [879, 882]
            .iter()
            .map(|i| original.articles[*i].clone())
            .collect();
        let mut edited = original;
        edited.articles.truncate(3);
        edited.articles[0].text.push_str(" local notes");
        for (name, data, error) in [
            ("v2-ambiguous", partial, "indistinguishable historical rows"),
            ("v2-unverified", edited, "no verified historical identity"),
        ] {
            let path = test_path(name);
            drop(legacy_db(&path, &data, Some(2), true));
            let bytes = std::fs::read(&path).unwrap();
            let err = open_database(&path).unwrap_err();
            assert!(err.to_string().contains(error), "{err}");
            assert!(no_backups(&path));
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }

    #[test]
    fn late_migration_error_rolls_back_schema_and_data_but_keeps_backup() {
        let path = test_path("migration-rollback");
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(3);
        let legacy = legacy_db(&path, &data, None, false);
        legacy.execute_batch("CREATE TABLE rmrp_meta (id INTEGER PRIMARY KEY, version INTEGER CHECK (version<=2));
            INSERT INTO rmrp_meta VALUES (1, 1);
            UPDATE rmrp_articles SET search_text='old-cache';").unwrap();
        drop(legacy);
        let bytes = std::fs::read(&path).unwrap();
        let err = open_database(&path).unwrap_err();
        let Error::Migration { backup, source } = err else {
            panic!("{err}")
        };
        assert!(source.to_string().contains("version<=2"), "{source}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        for file in [&path, &backup] {
            let db = Connection::open(file).unwrap();
            assert_eq!(version(&db), 1);
            assert_eq!(count(&db, "rmrp_articles"), 3);
            assert!(db.prepare("SELECT * FROM rmrp_fts").is_err());
            assert!(db.prepare("SELECT * FROM rmrp_article_ids").is_err());
            assert_eq!(
                db.query_row(
                    "SELECT search_text FROM rmrp_articles WHERE source_index=0",
                    [],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
                "old-cache"
            );
        }
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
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
