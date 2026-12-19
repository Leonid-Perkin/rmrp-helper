use super::*;
use rmrp_data::catalog as data;
use std::{collections::HashSet, io::Write, path::Path};

#[derive(Default)]
pub(super) struct State {
    pub(super) evidence: std::collections::HashMap<String, Evidence>,
    path: String,
    status: String,
    backup: String,
    version: Option<String>,
    preview: Option<data::Preview>,
    pub(super) rule_verified: bool,
    pub(super) bail_rule: bool,
    pub(super) tariff: std::collections::HashMap<String, String>,
    pub(super) tariff_confirmed: bool,
    pub(super) stale: HashSet<String>,
}
impl State {
    pub(super) fn version(&mut self, db: &Connection) -> &str {
        self.version
            .get_or_insert_with(|| data::version(db).unwrap_or_else(|_| "не определена".into()))
    }
}
pub(super) fn save_draft(path: &str, text: &str) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.write(true).create_new(true).open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Evidence {
    article_sha256: String,
    pub(super) checked_utc: String,
    pub(super) catalog_sha256: String,
    pub(super) source_url: String,
    sanction: Sanction,
}
impl State {
    pub(super) fn confirm(
        &mut self,
        db: Option<&Connection>,
        documents: &[Document],
        entry: &SelectedArticle,
    ) {
        self.evidence.remove(entry.id());
        let Some(db) = db else { return };
        let Some(sanction) = entry.manual_sanction.clone() else {
            return;
        };
        let Some(doc) = documents.iter().find(|doc| doc.id == entry.document_id()) else {
            return;
        };
        let Some(article_sha256) = rmrp_data::article_by_stable_id(db, entry.id())
            .ok()
            .flatten()
            .and_then(|r| rmrp_data::article_digest(&r.article).ok())
        else {
            return;
        };
        let catalog_sha256 = self.version(db).to_owned();
        let checked_utc = time::OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap_or_default();
        self.evidence.insert(
            entry.id().into(),
            Evidence {
                article_sha256,
                checked_utc,
                catalog_sha256,
                source_url: doc.url.clone(),
                sanction,
            },
        );
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Review {
    id: String,
    doc: String,
    title: String,
    source: String,
    clause: String,
    choice: String,
    #[serde(default)]
    proof: Option<Evidence>,
}
impl Review {
    fn verified(&self) -> Option<SelectedArticle> {
        if self.id.trim().is_empty()
            || self.clause.trim().is_empty()
            || !self.source.contains(&self.clause)
        {
            return None;
        }
        let mut a =
            SelectedArticle::new(&self.id, &self.title, &self.source).with_document_id(&self.doc);
        let mut candidates = match a.preview_clause(&self.clause).sanction {
            Sanction::Alternatives(v) => v,
            x => vec![x],
        };
        candidates.retain(|v| matches!(v, Sanction::Fine { .. } | Sanction::Detention { .. }));
        candidates.push(Sanction::Unparsed(self.clause.clone()));
        let value = candidates
            .into_iter()
            .find(|s| sanction_label(s) == self.choice)?;
        if let Some(proof) = &self.proof
            && (value != proof.sanction
                || proof.article_sha256.len() != 64
                || !proof.article_sha256.bytes().all(|b| b.is_ascii_hexdigit())
                || proof.catalog_sha256.len() != 64
                || !proof.catalog_sha256.bytes().all(|b| b.is_ascii_hexdigit())
                || time::OffsetDateTime::parse(
                    &proof.checked_utc,
                    &time::format_description::well_known::Rfc3339,
                )
                .is_err())
        {
            return None;
        }
        a.manual_sanction = Some(value);
        Some(a)
    }
}
pub(super) fn validate(reviews: &[Review]) -> Result<(), String> {
    if reviews.is_empty() {
        return Ok(());
    }
    let mut ids = HashSet::new();
    let data = rmrp_data::Dataset::embedded().map_err(|e| e.to_string())?;
    for r in reviews {
        if !ids.insert(&r.id)
            || r.verified().is_none()
            || !data
                .documents
                .iter()
                .any(|d| d.id == r.doc && r.proof.as_ref().is_none_or(|p| p.source_url == d.url))
        {
            return Err("Повтор ID, неверная цитата, санкция или источник решения.".into());
        }
    }
    Ok(())
}
fn matches_review(entry: &SelectedArticle, a: &Article, proof: Option<&Evidence>) -> bool {
    a.stable_id == entry.id()
        && a.text == entry.source
        && a.doc_id == entry.document_id()
        && entry.article == format!("{} · {} — {}", a.doc_short, a.num, a.title)
        && proof
            .is_none_or(|p| rmrp_data::article_digest(a).is_ok_and(|hash| hash == p.article_sha256))
}

pub(super) fn source_warning(id: &str) -> Option<&'static str> {
    if id == "19729c40-ab50-50eb-bd34-b98b9a727370" {
        return Some(
            "Пункт 5.3 на форуме отличается от встроенной редакции. Проверьте конфискацию по ссылке на оригинал.",
        );
    }
    include_str!("../../../../docs/preview40/unresolved.txt").lines().any(|line|line==id)
        .then_some("Встроенную редакцию не удалось полностью сопоставить с публикацией. Сверьте номер, часть и меру с оригиналом.")
}
const KEY: &str = "confirmed_clauses_v1";
impl App {
    pub(super) fn reviews(&self) -> Vec<Review> {
        self.calculator
            .articles()
            .iter()
            .filter_map(|a| {
                let choice = sanction_label(a.manual_sanction.as_ref()?);
                let clause = self.calc_clauses.get(a.id())?.clone();
                Some(Review {
                    id: a.id().into(),
                    doc: a.document_id().into(),
                    title: a.article.clone(),
                    source: a.source.clone(),
                    clause,
                    choice,
                    proof: self.catalog.evidence.get(a.id()).cloned(),
                })
            })
            .collect()
    }
    pub(super) fn save_reviews(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, KEY, &self.reviews())
    }
    pub(super) fn restore_reviews(&mut self, storage: Option<&dyn eframe::Storage>) {
        if let Some(reviews) = storage.and_then(|s| eframe::get_value::<Vec<Review>>(s, KEY)) {
            self.merge_reviews(reviews);
        }
    }
    pub(super) fn merge_reviews(&mut self, reviews: Vec<Review>) -> usize {
        let mut count = 0;
        for r in reviews {
            if let Some(entry) = r.verified()
                && self.calculator.add(entry).is_ok()
            {
                if let Some(proof) = r.proof {
                    self.catalog.evidence.insert(r.id.clone(), proof);
                }
                self.calc_clauses.insert(r.id, r.clause);
                count += 1;
            }
        }
        count
    }
    pub(super) fn check_reviews(&mut self) {
        self.calc_confirm_concurrent = false;
        self.catalog.stale.clear();
        self.catalog.tariff_confirmed = false;
        self.catalog.tariff.clear();
        const BAIL_ID: &str = "7e2db223-65ac-515e-be58-7e72e86e8bc9";
        self.catalog.bail_rule = self
            .db
            .as_ref()
            .and_then(|db| rmrp_data::article_by_stable_id(db, BAIL_ID).ok().flatten())
            .is_some_and(|r| {
                r.article.doc_id == "uk_rf"
                    && r.article
                        .text
                        .lines()
                        .eq(include_str!("bail-rule.txt").lines())
            });
        const RULE_ID: &str = "a74b8475-c303-5907-a936-f387ef4982d3";
        const RULE: &str = "30.2. При совокупности нескольких преступлений срок наказания за каждое суммируется, но не может превышать пятнадцати лет лишения свободы.";
        self.catalog.rule_verified = self
            .db
            .as_ref()
            .and_then(|db| rmrp_data::article_by_stable_id(db, RULE_ID).ok().flatten())
            .is_some_and(|r| {
                r.article.doc_id == "uk_rf" && r.article.text.lines().any(|line| line == RULE)
            });
        for a in self.calculator.articles() {
            let found = self
                .db
                .as_ref()
                .and_then(|db| rmrp_data::article_by_stable_id(db, a.id()).ok().flatten());
            if !found
                .is_some_and(|r| matches_review(a, &r.article, self.catalog.evidence.get(a.id())))
            {
                self.catalog.stale.insert(a.id().to_owned());
            }
        }
    }
    pub(super) fn catalog_controls(&mut self, ui: &mut egui::Ui) {
        let Some(db) = self.db.as_mut() else { return };
        let c = &mut self.catalog;
        ui.strong("Локальный каталог");
        ui.label(format!("SHA-256 · {}", c.version(db)));
        ui.label("Только доверенные пакеты. Сумма проверяет целостность, но не автора. Для отката выберите резервную копию.");
        if ui
            .add(egui::TextEdit::singleline(&mut c.path).hint_text("Путь к пакету .json"))
            .changed()
        {
            c.preview = None;
            c.status.clear();
        }
        if !c.backup.is_empty() && ui.button("Выбрать последнюю копию").clicked()
        {
            c.path.clone_from(&c.backup);
            c.preview = None;
            c.status.clear();
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Экспорт каталога").clicked() {
                c.status = match data::export(db, Path::new(c.path.trim())) {
                    Ok(()) => "Создан новый пакет".into(),
                    Err(e) => format!("Ошибка экспорта: {e}"),
                };
            }
            if ui.button("Сверить пакет").clicked() {
                c.preview = None;
                c.status.clear();
                match data::inspect(db, Path::new(c.path.trim())) {
                    Ok(p) => c.preview = Some(p),
                    Err(e) => c.status = format!("Пакет отклонён: {e}"),
                }
            }
        });
        ui.label(&c.status);
        let Some(p) = &c.preview else { return };
        ui.label(format!("Пакет SHA-256 · {}", p.version()));
        ui.label(format!(
            "Добавлено {} · Изменено {} · Удалено {}",
            p.added, p.changed, p.removed
        ));
        egui::ScrollArea::vertical()
            .id_salt("changes")
            .max_height(180.)
            .show(ui, |ui| {
                for row in &p.changes {
                    ui.label(row);
                }
            });
        if p.current() == p.version() {
            ui.label("Каталог уже совпадает.");
            return;
        }
        if ui.button("Создать копию и применить пакет").clicked() {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let result = rmrp_data::default_database_path().and_then(|path| {
                let backup = path.with_file_name(format!("catalog-{stamp}.json"));
                c.preview.take().unwrap().apply(db, &backup)?;
                Ok(backup)
            });
            match result {
                Err(e) => c.status = format!("Изменения не применены: {e}"),
                Ok(path) => {
                    c.backup = path.display().to_string();
                    c.status = format!("Применено. Копия: {}", c.backup);
                    c.version = None;
                    match rmrp_data::documents(db) {
                        Ok(d) => self.documents = d,
                        Err(e) => self.error = Some(e.to_string()),
                    }
                    self.check_reviews();
                    self.results.clear();
                    self.selected = None;
                    self.details_open = false;
                    self.worker = search_worker::SearchWorker::new(ui.ctx().clone(), true);
                    self.search();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn draft_never_overwrites() {
        let path = std::env::temp_dir().join(format!("rmrp-draft-{}", std::process::id()));
        let name = path.to_str().unwrap();
        super::save_draft(name, "Черновик").unwrap();
        assert!(super::save_draft(name, "замена").is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "Черновик");
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;
    fn fixture() -> (Review, Article) {
        let data = rmrp_data::Dataset::embedded().unwrap();
        let a = data
            .articles
            .iter()
            .find(|a| a.stable_id == "a74b8475-c303-5907-a936-f387ef4982d3")
            .unwrap();
        let clause = "пятнадцати лет лишения свободы".to_string();
        let sanction = Sanction::Unparsed(clause.clone());
        let r = Review {
            id: a.stable_id.clone(),
            doc: a.doc_id.clone(),
            title: format!("{} · {} — {}", a.doc_short, a.num, a.title),
            source: a.text.clone(),
            clause,
            choice: sanction_label(&sanction),
            proof: Some(Evidence {
                checked_utc: "2026-12-19T13:00:00Z".into(),
                catalog_sha256: "d".repeat(64),
                article_sha256: rmrp_data::article_digest(a).unwrap(),
                source_url: data
                    .documents
                    .iter()
                    .find(|d| d.id == a.doc_id)
                    .unwrap()
                    .url
                    .clone(),
                sanction,
            }),
        };
        (r, a.clone())
    }
    #[test]
    fn text_or_field_change_blocks_review_until_rollback() {
        let (r, a) = fixture();
        let entry = r.verified().unwrap();
        let mut changed = a.clone();
        changed.text.push('!');
        assert!(!matches_review(&entry, &changed, r.proof.as_ref()));
        changed = a.clone();
        changed.punishment.push('!');
        assert!(!matches_review(&entry, &changed, r.proof.as_ref()));
        assert!(matches_review(&entry, &a, r.proof.as_ref()));
    }
    #[test]
    fn legacy_review_no_fabricated_date_or_source() {
        let (r, _) = fixture();
        let mut v = serde_json::to_value(r).unwrap();
        v.as_object_mut().unwrap().remove("proof");
        let old: Review = serde_json::from_value(v).unwrap();
        assert!(old.proof.is_none() && old.verified().is_some());
    }
    #[test]
    fn review_archive_round_trip_and_tamper_checks() {
        let (mut r, _) = fixture();
        let path = std::env::temp_dir().join(format!("rmrp-reviews-{}.json", std::process::id()));
        let path = path.to_str().unwrap();
        write_settings(
            path,
            Appearance {
                reviews: vec![r.clone()],
                ..Default::default()
            },
        )
        .unwrap();
        let a = read_settings(path).unwrap();
        assert_eq!(a.reviews[0].verified(), r.verified());
        assert_eq!(
            a.reviews[0].proof.as_ref().unwrap().checked_utc,
            "2026-12-19T13:00:00Z"
        );
        std::fs::remove_file(path).unwrap();
        assert!(validate(&[r.clone(), r.clone()]).is_err());
        r.proof.as_mut().unwrap().sanction = Sanction::Unknown;
        assert!(r.verified().is_none());
        r.proof = None;
        r.clause = "несуществующая цитата".into();
        assert!(r.verified().is_none());
    }
}
