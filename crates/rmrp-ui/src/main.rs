use eframe::egui;
use rmrp_data::{Article, Dataset, Document, SearchResult};
use rusqlite::Connection;

struct App {
    light: bool,
    scale: f32,
    db: Option<Connection>,
    documents: Vec<Document>,
    query: String,
    document: Option<String>,
    results: Vec<SearchResult>,
    selected: Option<Article>,
    error: Option<String>,
}

impl App {
    fn new() -> Self {
        let mut app = Self {
            light: false,
            scale: 1.0,
            db: None,
            documents: Vec::new(),
            query: String::new(),
            document: None,
            results: Vec::new(),
            selected: None,
            error: None,
        };
        match Self::load() {
            Ok((db, documents)) => {
                app.db = Some(db);
                app.documents = documents;
                app.search();
            }
            Err(error) => app.error = Some(error),
        }
        app
    }

    fn load() -> Result<(Connection, Vec<Document>), String> {
        let data = Dataset::embedded().map_err(|e| e.to_string())?;
        let mut db = Connection::open_in_memory().map_err(|e| e.to_string())?;
        rmrp_data::import(&mut db, &data).map_err(|e| e.to_string())?;
        let documents = rmrp_data::documents(&db).map_err(|e| e.to_string())?;
        Ok((db, documents))
    }

    fn search(&mut self) {
        if let Some(db) = &self.db {
            match rmrp_data::search(db, &self.query, self.document.as_deref()) {
                Ok(results) => {
                    self.results = results;
                    self.error = None;
                }
                Err(error) => self.error = Some(error.to_string()),
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        });
        ctx.set_zoom_factor(self.scale);
        let mut changed = false;
        egui::SidePanel::left("navigation")
            .resizable(true)
            .show(ctx, |ui| {
                ui.heading("RMRP-helper");
                ui.checkbox(&mut self.light, "Светлая тема");
                ui.add(egui::Slider::new(&mut self.scale, 0.75..=2.0).text("Масштаб"));
                ui.separator();
                ui.heading("Документы");
                if ui
                    .selectable_label(self.document.is_none(), "Все документы")
                    .clicked()
                {
                    self.document = None;
                    changed = true;
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for doc in &self.documents {
                        if ui
                            .selectable_label(self.document.as_deref() == Some(&doc.id), &doc.title)
                            .clicked()
                        {
                            self.document = Some(doc.id.clone());
                            changed = true;
                        }
                    }
                });
            });
        egui::SidePanel::right("details")
            .resizable(true)
            .default_width(400.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if let Some(article) = &self.selected {
                        ui.heading(format!("{} — {}", article.num, article.title));
                        ui.label(&article.doc_title);
                        ui.separator();
                        ui.label(&article.text);
                        if let Some(doc) =
                            self.documents.iter().find(|doc| doc.id == article.doc_id)
                        {
                            ui.hyperlink_to("Оригинальная публикация", &doc.url);
                        }
                        ui.separator();
                        ui.label("Санкции требуют ручной проверки по источнику.");
                    } else {
                        ui.heading("Выберите статью");
                    }
                    ui.separator();
                    ui.label(rmrp_platform::hotkey_status());
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Законодательство");
            changed |= ui.text_edit_singleline(&mut self.query).changed();
            if let Some(error) = &self.error {
                ui.colored_label(egui::Color32::RED, format!("Ошибка: {error}"));
            }
            ui.label(format!("Найдено: {}", self.results.len()));
            egui::ScrollArea::vertical().show(ui, |ui| {
                for result in &self.results {
                    let a = &result.article;
                    if ui
                        .button(format!("{} · {} — {}", a.doc_short, a.num, a.title))
                        .clicked()
                    {
                        self.selected = Some(a.clone());
                    }
                }
            });
        });
        if changed {
            self.search();
        }
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "RMRP-helper 2.0 — разработка",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(App::new()))),
    )
}
