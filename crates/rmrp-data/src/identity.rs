use crate::{Article, Error, Result};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::OnceLock};

const HISTORY: &str = include_str!("history.tsv");

struct Row {
    doc: &'static str,
    old_id: &'static str,
    index: usize,
    stable_id: &'static str,
}

struct History {
    rows: Vec<Row>,
    by_digest: HashMap<&'static str, Vec<usize>>,
    by_legacy_id: HashMap<(&'static str, &'static str), Vec<&'static str>>,
}

fn parse_history() -> std::result::Result<History, String> {
    let mut rows = Vec::new();
    let mut by_digest: HashMap<_, Vec<_>> = HashMap::new();
    let mut by_legacy_id: HashMap<_, Vec<_>> = HashMap::new();
    let mut stable_ids = std::collections::HashSet::new();
    for (index, line) in HISTORY.lines().filter(|l| !l.starts_with('#')).enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        let [slot, doc, old_id, stable_id, digest] = fields.as_slice() else {
            return Err(format!("invalid historical row at {index}"));
        };
        if slot.parse::<usize>().ok() != Some(index)
            || !valid_stable_id(stable_id)
            || !stable_ids.insert(*stable_id)
            || digest.len() != 64
            || !digest.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(format!("invalid historical identity at {index}"));
        }
        rows.push(Row {
            doc,
            old_id,
            index,
            stable_id,
        });
        by_digest.entry(*digest).or_default().push(index);
        by_legacy_id
            .entry((*doc, *old_id))
            .or_default()
            .push(*stable_id);
    }
    Ok(History {
        rows,
        by_digest,
        by_legacy_id,
    })
}

fn history() -> Result<&'static History> {
    static CATALOG: OnceLock<std::result::Result<History, String>> = OnceLock::new();
    CATALOG
        .get_or_init(parse_history)
        .as_ref()
        .map_err(|e| Error::InvalidData(e.clone()))
}

pub(crate) fn valid_stable_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Translate `(doc_id, source_index)` **only** for the original bundled
/// snapshot. A source index from another ordering is not this historical key.
pub fn historical_stable_id(doc_id: &str, source_index: usize) -> Result<Option<&'static str>> {
    Ok(history()?
        .rows
        .get(source_index)
        .filter(|r| r.doc == doc_id)
        .map(|r| r.stable_id))
}

/// Return every historical match for a legacy article ID, in original source
/// order. Callers must not guess when more than one candidate is returned.
pub fn historical_article_ids(doc_id: &str, article_id: &str) -> Result<Vec<&'static str>> {
    Ok(history()?
        .by_legacy_id
        .get(&(doc_id, article_id))
        .cloned()
        .unwrap_or_default())
}

pub fn digest(article: &Article) -> Result<String> {
    // Frozen v1 fingerprint format: UTF-8 compact JSON array. Do not include
    // stable_id; the digest verifies old rows and is not their new identity.
    let json = serde_json::to_vec(&(
        &article.id,
        &article.doc_id,
        &article.doc_title,
        &article.doc_short,
        &article.cat,
        &article.subcat,
        &article.chapter,
        &article.num,
        &article.title,
        &article.text,
        &article.punishment,
        article.stars,
    ))?;
    const HEX: &[u8] = b"0123456789abcdef";
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(json) {
        hex.push(char::from(HEX[usize::from(byte >> 4)]));
        hex.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    Ok(hex)
}

/// Resolve unlabelled articles by verified historical content; do not infer
/// identity from order, text alone, or a duplicate legacy ID.
pub(crate) fn attach_historical_ids<'a>(
    articles: impl IntoIterator<Item = (usize, &'a mut Article)>,
) -> Result<()> {
    let history = history()?;
    let mut ambiguous: HashMap<&[usize], Vec<(usize, &mut Article)>> = HashMap::new();
    let mut exact_original_layout = true;
    let mut len = 0;
    for (index, article) in articles {
        len += 1;
        if !article.stable_id.is_empty() {
            exact_original_layout = false;
            continue;
        }
        let fingerprint = digest(article)?;
        let candidates = history.by_digest.get(fingerprint.as_str()).ok_or_else(|| {
            Error::InvalidData(format!(
                "no verified historical identity for {}/{} at source index {index}; supply stableId explicitly",
                article.doc_id, article.id
            ))
        })?;
        if !candidates.contains(&index) {
            exact_original_layout = false;
        }
        if let [slot] = candidates.as_slice() {
            let row = &history.rows[*slot];
            if row.doc != article.doc_id || row.old_id != article.id {
                return Err(Error::InvalidData(
                    "inconsistent historical manifest".into(),
                ));
            }
            article.stable_id = row.stable_id.to_owned();
        } else {
            ambiguous
                .entry(candidates)
                .or_default()
                .push((index, article));
        }
    }
    for (candidates, instances) in ambiguous {
        let mut slots: Vec<_> = instances.iter().map(|(index, _)| *index).collect();
        slots.sort_unstable();
        if !exact_original_layout || len != history.rows.len() || slots != candidates {
            let (_, article) = &instances[0];
            return Err(Error::InvalidData(format!(
                "indistinguishable historical rows for {}/{} outside the original snapshot; stableId must be assigned explicitly",
                article.doc_id, article.id
            )));
        }
        for (index, article) in instances {
            let row = &history.rows[index];
            debug_assert_eq!(row.index, index);
            article.stable_id = row.stable_id.to_owned();
        }
    }
    Ok(())
}
