//! Offline, content-addressed updates. A checksum detects corruption, not authorship.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::Path,
};

const LIMIT: u64 = 32 * 1024 * 1024;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Package {
    schema: u32,
    sha256: String,
    dataset: Dataset,
}

pub struct Preview {
    before: String,
    package: Package,
    pub changes: Vec<String>,
    pub added: usize,
    pub removed: usize,
    pub changed: usize,
}
impl Preview {
    pub fn version(&self) -> &str {
        &self.package.sha256
    }
    pub fn current(&self) -> &str {
        &self.before
    }
    /// The preview owns the checked snapshot. Never reopen the incoming file on apply.
    pub fn apply(self, db: &mut Connection, backup: &Path) -> Result<()> {
        db.pragma_update(None, "foreign_keys", "ON")?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        storage::validate_current(&tx)?;
        storage::guard_replacement(&tx)?;
        let old = snapshot(&tx)?;
        if old.sha256 != self.before {
            return Err(invalid("Каталог изменился. Повторите проверку."));
        }
        validate_sources(&old.dataset, &Dataset::embedded()?)?;
        remember(&tx, &old.dataset)?;
        remember(&tx, &self.package.dataset)?;
        old.write_new(backup)?;
        if read(backup)?.sha256 != old.sha256 {
            return Err(invalid("Не удалось проверить резервную копию"));
        }
        replace_data(&tx, &self.package.dataset)?;
        if snapshot(&tx)?.sha256 != self.package.sha256 {
            return Err(invalid("Не совпадает контрольная сумма после записи"));
        }
        tx.commit()?;
        Ok(())
    }
}
// Retain the identity of removed articles, including additions from earlier packages.
// Otherwise an old bookmark could silently point at a different source after a rollback.
fn remember(db: &Connection, data: &Dataset) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS rmrp_catalog_history (
        stable_id TEXT PRIMARY KEY, doc TEXT NOT NULL, source TEXT NOT NULL, num TEXT NOT NULL
    )",
    )?;
    let mut insert = db.prepare(
        "INSERT INTO rmrp_catalog_history(stable_id,doc,source,num)
        VALUES (?1,?2,?3,?4) ON CONFLICT(stable_id) DO NOTHING",
    )?;
    for a in &data.articles {
        insert.execute(params![a.stable_id, a.doc_id, a.id, a.num])?;
    }
    check_history(db, data)
}
fn check_history(db: &Connection, data: &Dataset) -> Result<()> {
    if storage::object(db, "rmrp_catalog_history")?.is_none() {
        return Ok(());
    }
    let mut check=db.prepare("SELECT 1 FROM rmrp_catalog_history WHERE stable_id=?1 AND (doc<>?2 OR source<>?3 OR num<>?4)")?;
    for a in &data.articles {
        if check.exists(params![a.stable_id, a.doc_id, a.id, a.num])? {
            return Err(invalid("Стабильный ID ранее принадлежал другой статье"));
        }
    }
    Ok(())
}
fn invalid(s: &str) -> Error {
    Error::InvalidData(s.into())
}
fn digest(data: &Dataset) -> Result<String> {
    Ok(Sha256::digest(serde_json::to_vec(data)?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
fn snapshot(db: &Connection) -> Result<Package> {
    let mut stmt=db.prepare("SELECT a.source_index,a.data,i.stable_id FROM rmrp_articles a LEFT JOIN rmrp_article_ids i USING(doc_id,source_index) ORDER BY a.source_index")?;
    let articles = read_results(&mut stmt.query([])?)?
        .into_iter()
        .map(|r| r.article)
        .collect();
    let dataset = Dataset {
        documents: documents(db)?,
        articles,
    };
    dataset.validate()?;
    Ok(Package {
        schema: 1,
        sha256: digest(&dataset)?,
        dataset,
    })
}
pub fn version(db: &Connection) -> Result<String> {
    Ok(snapshot(db)?.sha256)
}
pub fn export(db: &Connection, path: &Path) -> Result<()> {
    snapshot(db)?.write_new(path)
}
impl Package {
    fn write_new(&self, path: &Path) -> Result<()> {
        let bytes = serde_json::to_vec(self)?;
        if bytes.len() as u64 > LIMIT {
            return Err(invalid("Пакет больше 32 МиБ"));
        }
        let mut f = OpenOptions::new().create_new(true).write(true).open(path)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        Ok(())
    }
}
fn read(path: &Path) -> Result<Package> {
    let mut bytes = Vec::new();
    if !path.is_file() {
        return Err(invalid("Выберите существующий обычный файл"));
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(invalid("Выберите обычный файл"));
    }
    file.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(invalid("Пакет больше 32 МиБ"));
    }
    let package: Package = serde_json::from_slice(&bytes)?;
    if package.schema != 1 || digest(&package.dataset)? != package.sha256 {
        return Err(invalid("Неверная схема или SHA-256 пакета"));
    }
    // Require every nested field, including stableId. Reject unknown fields too.
    if serde_json::from_slice::<serde_json::Value>(&bytes)? != serde_json::to_value(&package)? {
        return Err(invalid("Неизвестные или отсутствующие поля"));
    }
    package.dataset.validate()?;
    Ok(package)
}
fn ids(data: &Dataset) -> HashMap<&str, &Article> {
    data.articles
        .iter()
        .map(|a| (a.stable_id.as_str(), a))
        .collect()
}
fn validate_sources(new: &Dataset, base: &Dataset) -> Result<()> {
    let known = ids(base);
    let docs: HashMap<_, _> = base.documents.iter().map(|d| (&d.id, d)).collect();
    if new.documents.len() != docs.len() || new.articles.is_empty() {
        return Err(invalid("Неполный набор документов"));
    }
    let mut counts = HashMap::new();
    for a in &new.articles {
        let d = docs
            .get(&a.doc_id)
            .ok_or_else(|| invalid("Неизвестный документ"))?;
        if a.doc_title != d.title || a.doc_short != d.short || a.text.trim().is_empty() {
            return Err(invalid("Проверьте документ и текст статьи"));
        }
        if known
            .get(a.stable_id.as_str())
            .is_some_and(|old| old.doc_id != a.doc_id || old.id != a.id || old.num != a.num)
        {
            return Err(invalid("Попытка переназначить стабильный ID"));
        }
        *counts.entry(&a.doc_id).or_insert(0_u64) += 1;
    }
    for d in &new.documents {
        let mut check = d.clone();
        check.count = docs
            .get(&d.id)
            .ok_or_else(|| invalid("Новый источник не разрешён"))?
            .count;
        if &check != docs[&d.id] || d.count != counts.get(&d.id).copied().unwrap_or_default() {
            return Err(invalid("Изменены ссылки, метаданные или количество статей"));
        }
    }
    Ok(())
}

pub fn inspect(db: &Connection, path: &Path) -> Result<Preview> {
    let package = read(path)?;
    check_history(db, &package.dataset)?;
    let old = snapshot(db)?;
    let original = Dataset::embedded()?;
    validate_sources(&package.dataset, &original)?;
    validate_sources(&package.dataset, &old.dataset)?;
    let before = ids(&old.dataset);
    let after = ids(&package.dataset);
    let mut changes = Vec::new();
    let (mut added, mut removed, mut changed) = (0, 0, 0);
    for a in &package.dataset.articles {
        let marker = match before.get(a.stable_id.as_str()) {
            None => {
                added += 1;
                "+"
            }
            Some(x) if **x != *a => {
                changed += 1;
                "Δ"
            }
            _ => continue,
        };
        changes.push(format!(
            "{marker} {} · {} · {} · {}",
            a.doc_short, a.num, a.title, a.stable_id
        ));
    }
    for a in &old.dataset.articles {
        if !after.contains_key(a.stable_id.as_str()) {
            removed += 1;
            changes.push(format!("− {} · {} · {}", a.doc_short, a.num, a.stable_id));
        }
    }
    Ok(Preview {
        before: old.sha256,
        package,
        changes,
        added,
        removed,
        changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deleted_id_cannot_be_reassigned() {
        let db = Connection::open_in_memory().unwrap();
        let mut data = Dataset::embedded().unwrap();
        data.articles.truncate(1);
        data.articles[0].stable_id = "new-record".into();
        remember(&db, &data).unwrap();
        data.articles[0].num.push('X');
        assert!(check_history(&db, &data).is_err());
    }
    #[test]
    fn package_round_trip_errors_and_rollback() {
        let dir = crate::tests::test_path("packages");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("update.json");
        let backup = dir.join("old.json");
        let mut db = Connection::open_in_memory().unwrap();
        let mut data = Dataset::embedded().unwrap();
        import(&mut db, &data).unwrap();
        let original = version(&db).unwrap();
        data.articles[0].text.push_str(" тест");
        let mut p = Package {
            schema: 1,
            sha256: digest(&data).unwrap(),
            dataset: data,
        };
        p.write_new(&path).unwrap();
        let update = inspect(&db, &path).unwrap();
        assert_eq!(update.changed, 1);
        let stale = inspect(&db, &path).unwrap();
        assert!(inspect(&db, &path).unwrap().apply(&mut db, &path).is_err());
        assert_eq!(version(&db).unwrap(), original);
        assert!(storage::object(&db, "rmrp_catalog_history")
            .unwrap()
            .is_none());
        update.apply(&mut db, &backup).unwrap();
        assert_eq!(version(&db).unwrap(), p.sha256);
        assert!(stale.apply(&mut db, &dir.join("stale")).is_err());
        inspect(&db, &backup)
            .unwrap()
            .apply(&mut db, &dir.join("undo.json"))
            .unwrap();
        assert_eq!(version(&db).unwrap(), original);
        p.schema = 2;
        p.write_new(&dir.join("future")).unwrap();
        assert!(inspect(&db, &dir.join("future")).is_err());
        p.schema = 1;
        p.dataset.articles[0].num.push('X');
        p.write_new(&dir.join("bad")).unwrap();
        assert!(inspect(&db, &dir.join("bad")).is_err());
        p.sha256 = digest(&p.dataset).unwrap();
        p.write_new(&dir.join("reused")).unwrap();
        assert!(inspect(&db, &dir.join("reused")).is_err());
        p.dataset.articles[0].stable_id = p.dataset.articles[1].stable_id.clone();
        assert!(p.dataset.validate().is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
