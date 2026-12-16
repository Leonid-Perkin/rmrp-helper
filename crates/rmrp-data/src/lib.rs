//! Typed access to the bundled RMRP data and a searchable SQLite import.
//!
//! Use [`Dataset::embedded`] to parse the bundled JSON, then [`import`] to
//! replace the contents of a SQLite connection atomically. [`search`] performs
//! case-insensitive Unicode substring matching in article text, number or title.
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fmt};

const EMBEDDED: &str = include_str!("../../../rmrp_data.json");

#[derive(Debug)]
pub enum Error {
    Json(serde_json::Error),
    Sql(rusqlite::Error),
    InvalidData(String),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(e) => write!(f, "JSON: {e}"),
            Self::Sql(e) => write!(f, "SQLite: {e}"),
            Self::InvalidData(e) => write!(f, "invalid data: {e}"),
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

/// An article and its stable key: document ID plus zero-based source array index.
/// Unlike the source article ID, this key does not collapse duplicates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub source_index: usize,
    pub article: Article,
}

/// Replace imported data atomically. Existing unrelated SQLite tables are untouched.
pub fn import(conn: &mut Connection, data: &Dataset) -> Result<()> {
    data.validate()?;
    let tx = conn.transaction()?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS rmrp_documents (id TEXT PRIMARY KEY NOT NULL, data TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS rmrp_articles (doc_id TEXT NOT NULL REFERENCES rmrp_documents(id), source_index INTEGER NOT NULL, data TEXT NOT NULL, search_text TEXT NOT NULL, search_num TEXT NOT NULL, search_title TEXT NOT NULL, PRIMARY KEY(doc_id, source_index));
        DELETE FROM rmrp_articles; DELETE FROM rmrp_documents;")?;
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
                article.text.to_lowercase(),
                article.num.to_lowercase(),
                article.title.to_lowercase()
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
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
    let rows = stmt.query_map(params![doc_id, query.to_lowercase()], |row| {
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

#[cfg(test)]
mod tests {
    use super::*;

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
