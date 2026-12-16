use eframe::egui;
use rmrp_core::{
    CharacterProfile,
    organizations::{ORGANIZATIONS, organization, rp_cards},
};
use rmrp_data::{Article, Document, SearchResult};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Deserialize, Serialize)]
#[serde(default)]
struct Appearance {
    light: bool,
    scale: f32,
    profiles: Vec<UserProfile>,
    active: usize,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            light: false,
            scale: 1.0,
            profiles: vec![UserProfile::default()],
            active: 0,
        }
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
struct UserProfile {
    name: String,
    organization: String,
    static_id: String,
    badge: String,
    rank: String,
    role: String,
}

impl UserProfile {
    fn character(&self) -> CharacterProfile {
        CharacterProfile {
            name: Some(self.name.clone()),
            organization: organization(&self.organization).map(|org| org.name.to_owned()),
            static_id: Some(self.static_id.clone()),
            badge: Some(self.badge.clone()),
            rank: Some(self.rank.clone()),
            role: Some(self.role.clone()),
        }
    }
}

#[derive(PartialEq)]
enum Section {
    Laws,
    Profiles,
    Binder,
}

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
    search_due: Option<Instant>,
    profiles: Vec<UserProfile>,
    active: usize,
    section: Section,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let appearance: Appearance = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, "appearance"))
            .unwrap_or_default();
        let mut app = Self {
            light: appearance.light,
            scale: if appearance.scale.is_finite() {
                appearance.scale.clamp(0.75, 2.0)
            } else {
                1.0
            },
            db: None,
            documents: Vec::new(),
            query: String::new(),
            document: None,
            results: Vec::new(),
            selected: None,
            error: None,
            search_due: None,
            active: appearance
                .active
                .min(appearance.profiles.len().saturating_sub(1)),
            profiles: if appearance.profiles.is_empty() {
                vec![UserProfile::default()]
            } else {
                appearance.profiles
            },
            section: Section::Laws,
        };
        cc.egui_ctx.set_visuals(if app.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        });
        cc.egui_ctx.set_zoom_factor(app.scale);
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
        let db = rmrp_data::open_default().map_err(|e| e.to_string())?;
        let documents = rmrp_data::documents(&db).map_err(|e| e.to_string())?;
        Ok((db, documents))
    }

    fn search(&mut self) {
        if let Some(db) = &self.db {
            let results = if self.query.trim().is_empty() {
                rmrp_data::search(db, "", self.document.as_deref())
            } else {
                rmrp_data::search_fts(db, &self.query, self.document.as_deref(), 500)
            };
            match results {
                Ok(results) => {
                    if self.selected.as_ref().is_some_and(|selected| {
                        !results.iter().any(|result| &result.article == selected)
                    }) {
                        self.selected = None;
                    }
                    self.results = results;
                    self.error = None;
                }
                Err(error) => self.error = Some(error.to_string()),
            }
        }
    }
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(
            storage,
            "appearance",
            &Appearance {
                light: self.light,
                scale: self.scale,
                profiles: self.profiles.clone(),
                active: self.active,
            },
        );
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut changed = false;
        egui::SidePanel::left("navigation")
            .resizable(true)
            .show(ctx, |ui| {
                ui.heading("RMRP-helper");
                ui.selectable_value(&mut self.section, Section::Laws, "Законодательство");
                ui.selectable_value(&mut self.section, Section::Profiles, "Профили персонажей");
                ui.selectable_value(&mut self.section, Section::Binder, "РП-биндер");
                if ui.checkbox(&mut self.light, "Светлая тема").changed() {
                    ctx.set_visuals(if self.light {
                        egui::Visuals::light()
                    } else {
                        egui::Visuals::dark()
                    });
                }
                if ui
                    .add(egui::Slider::new(&mut self.scale, 0.75..=2.0).text("Масштаб"))
                    .changed()
                {
                    ctx.set_zoom_factor(self.scale);
                }
                ui.separator();
                if self.section != Section::Laws {
                    return;
                }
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
            .show_animated(ctx, self.section == Section::Laws, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if let Some(article) = &self.selected {
                        ui.heading(format!("{} — {}", article.num, article.title));
                        ui.label(&article.doc_title);
                        if ui.button("Копировать номер").clicked() {
                            ui.ctx().copy_text(article.num.clone());
                        }
                        if ui.button("Копировать текст").clicked() {
                            ui.ctx().copy_text(article.text.clone());
                        }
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
            if self.section == Section::Profiles {
                ui.heading("Профили персонажей");
                egui::ComboBox::from_label("Активный профиль")
                    .selected_text(if self.profiles[self.active].name.is_empty() {
                        "Без имени"
                    } else {
                        &self.profiles[self.active].name
                    })
                    .show_ui(ui, |ui| {
                        for (index, profile) in self.profiles.iter().enumerate() {
                            let name = if profile.name.is_empty() {
                                "Без имени"
                            } else {
                                &profile.name
                            };
                            ui.selectable_value(
                                &mut self.active,
                                index,
                                format!("{} · {}", index + 1, name),
                            );
                        }
                    });
                if ui.button("Добавить персонажа").clicked() {
                    self.profiles.push(UserProfile::default());
                    self.active = self.profiles.len() - 1;
                }
                if self.profiles.len() > 1 && ui.button("Удалить персонажа").clicked()
                {
                    self.profiles.remove(self.active);
                    self.active = self.active.min(self.profiles.len() - 1);
                }
                let profile = &mut self.profiles[self.active];
                egui::ComboBox::from_label("Организация")
                    .selected_text(
                        organization(&profile.organization)
                            .map_or("Не выбрана", |o| o.name),
                    )
                    .show_ui(ui, |ui| {
                        for org in ORGANIZATIONS {
                            ui.selectable_value(
                                &mut profile.organization,
                                org.id.to_owned(),
                                org.name,
                            );
                        }
                    });
                ui.horizontal(|ui| {
                    ui.label("Имя и фамилия");
                    ui.text_edit_singleline(&mut profile.name);
                });
                ui.horizontal(|ui| {
                    ui.label("Статик");
                    ui.text_edit_singleline(&mut profile.static_id);
                });
                ui.horizontal(|ui| {
                    ui.label("Жетон");
                    ui.text_edit_singleline(&mut profile.badge);
                });
                ui.horizontal(|ui| {
                    ui.label("Звание");
                    ui.text_edit_singleline(&mut profile.rank);
                });
                ui.horizontal(|ui| {
                    ui.label("Должность");
                    ui.text_edit_singleline(&mut profile.role);
                });
                return;
            }
            if self.section == Section::Binder {
                ui.heading("РП-биндер");
                let profile = &self.profiles[self.active];
                if let Some(org) = organization(&profile.organization) {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for card in rp_cards(org) {
                            ui.separator();
                            ui.strong(card.title);
                            ui.label(card.description);
                            match card.render(&profile.character()) {
                                Ok(text) => {
                                    ui.label(&text);
                                    if ui.button("Копировать").clicked() {
                                        ui.ctx().copy_text(text);
                                    }
                                }
                                Err(_) => {
                                    ui.label("Заполните необходимые данные в профиле персонажа.");
                                }
                            }
                        }
                    });
                } else {
                    ui.label("Сначала выберите организацию в профиле.");
                }
                return;
            }
            ui.heading("Законодательство");
            changed |= ui.text_edit_singleline(&mut self.query).changed();
            if let Some(error) = &self.error {
                ui.colored_label(egui::Color32::RED, format!("Ошибка: {error}"));
            }
            ui.label(format!(
                "Показано: {}{}",
                self.results.len(),
                if !self.query.trim().is_empty() && self.results.len() == 500 {
                    " (не более 500 результатов)"
                } else {
                    ""
                }
            ));
            egui::ScrollArea::vertical().show_rows(ui, 24.0, self.results.len(), |ui, range| {
                for result in &self.results[range] {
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
            self.selected = None;
            self.search_due = Some(Instant::now() + Duration::from_millis(200));
        }
        if let Some(due) = self.search_due {
            if let Some(remaining) = due.checked_duration_since(Instant::now()) {
                ctx.request_repaint_after(remaining);
            } else {
                self.search_due = None;
                self.search();
            }
        }
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "RMRP-helper 2.0 — разработка",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
