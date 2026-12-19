use super::*;
use rmrp_data::catalog as data;
use std::{collections::HashSet, io::Write, path::Path};

#[derive(Default)]
pub(super) struct State {
    path: String,
    status: String,
    backup: String,
    version: Option<String>,
    preview: Option<data::Preview>,
    pub(super) rule_verified: bool,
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

#[derive(Serialize, Deserialize)]
struct Review {
    id: String,
    doc: String,
    title: String,
    source: String,
    clause: String,
    choice: String,
}
const KEY: &str = "confirmed_clauses_v1";
impl App {
    pub(super) fn save_reviews(&self, storage: &mut dyn eframe::Storage) {
        let reviews: Vec<_> = self
            .calculator
            .articles()
            .iter()
            .filter_map(|a| {
                let choice = sanction_label(a.manual_sanction.as_ref()?);
                let clause = self.calc_clauses.get(a.id())?.clone();
                if clause.trim().is_empty() || !a.source.contains(&clause) {
                    return None;
                }
                Some(Review {
                    id: a.id().into(),
                    doc: a.document_id().into(),
                    title: a.article.clone(),
                    source: a.source.clone(),
                    clause,
                    choice,
                })
            })
            .collect();
        eframe::set_value(storage, KEY, &reviews)
    }
    pub(super) fn restore_reviews(&mut self, storage: Option<&dyn eframe::Storage>) {
        let Some(reviews) = storage.and_then(|s| eframe::get_value::<Vec<Review>>(s, KEY)) else {
            return;
        };
        for r in reviews {
            if r.clause.trim().is_empty() || !r.source.contains(&r.clause) {
                continue;
            }
            let mut a = SelectedArticle::new(&r.id, r.title, r.source).with_document_id(r.doc);
            let mut candidates = match a.preview_clause(&r.clause).sanction {
                Sanction::Alternatives(v) => v,
                x => vec![x],
            };
            candidates.push(Sanction::Unparsed(r.clause.clone()));
            a.manual_sanction = candidates
                .into_iter()
                .find(|s| sanction_label(s) == r.choice);
            if self.calculator.add(a).is_ok() {
                self.calc_clauses.insert(r.id, r.clause);
            }
        }
    }
    pub(super) fn check_reviews(&mut self) {
        self.calc_confirm_concurrent = false;
        self.catalog.stale.clear();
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
                .is_some_and(|r| r.article.text == a.source && r.article.doc_id == a.document_id())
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
