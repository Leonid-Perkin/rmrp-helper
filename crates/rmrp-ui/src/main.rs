mod search_worker;

use eframe::egui;
use rmrp_core::{
    CharacterProfile, ProfileField,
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
    favorites: Vec<Favorite>,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            light: false,
            scale: 1.0,
            profiles: vec![UserProfile::default()],
            active: 0,
            favorites: Vec::new(),
        }
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
struct Favorite {
    stable_id: String,
    folder: String,
    comment: String,
}

fn toggle_favorite(favorites: &mut Vec<Favorite>, stable_id: &str) {
    if stable_id.is_empty() {
        return;
    }
    if favorites.iter().any(|entry| entry.stable_id == stable_id) {
        favorites.retain(|entry| entry.stable_id != stable_id);
    } else {
        favorites.push(Favorite {
            stable_id: stable_id.to_owned(),
            ..Default::default()
        });
    }
}

fn import_favorites(path: &str, favorites: &mut Vec<Favorite>) -> Result<usize, String> {
    use std::io::Read;
    const MAX_BYTES: u64 = 2 * 1024 * 1024;
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Файл больше 2 МиБ.".into());
    }
    let imported: Vec<Favorite> =
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let mut ids = std::collections::HashSet::new();
    for favorite in &imported {
        if favorite.stable_id.is_empty()
            || favorite.stable_id.len() > 128
            || !favorite
                .stable_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            || !ids.insert(&favorite.stable_id)
        {
            return Err("Некорректный или повторяющийся ID закладки.".into());
        }
    }
    let before = favorites.len();
    let existing: std::collections::HashSet<_> = favorites
        .iter()
        .map(|favorite| favorite.stable_id.clone())
        .collect();
    favorites.extend(
        imported
            .into_iter()
            .filter(|favorite| !existing.contains(&favorite.stable_id)),
    );
    Ok(favorites.len() - before)
}

fn export_favorites(path: &str, favorites: &[Favorite]) -> Result<(), String> {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    serde_json::to_writer_pretty(&file, favorites).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())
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
    Favorites,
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
    search_generation: u64,
    searching: bool,
    worker: search_worker::SearchWorker,
    profiles: Vec<UserProfile>,
    active: usize,
    section: Section,
    confirm_delete_profile: Option<usize>,
    binder_query: String,
    favorites: Vec<Favorite>,
    favorite_query: String,
    favorites_path: String,
    favorites_message: Option<String>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let appearance: Appearance = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, "appearance"))
            .unwrap_or_default();
        // Complete initialization before the worker opens its own connection.
        // This avoids racing two first-run schema migrations.
        let loaded = Self::load();
        let database_ready = loaded.is_ok();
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
            search_generation: 0,
            searching: false,
            worker: search_worker::SearchWorker::new(cc.egui_ctx.clone(), database_ready),
            active: appearance
                .active
                .min(appearance.profiles.len().saturating_sub(1)),
            profiles: if appearance.profiles.is_empty() {
                vec![UserProfile::default()]
            } else {
                appearance.profiles
            },
            section: Section::Laws,
            confirm_delete_profile: None,
            binder_query: String::new(),
            favorites: appearance.favorites,
            favorite_query: String::new(),
            favorites_path: String::new(),
            favorites_message: None,
        };
        cc.egui_ctx.set_visuals(if app.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        });
        cc.egui_ctx.set_zoom_factor(app.scale);
        match loaded {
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
        if self.db.is_some() {
            self.searching = self.worker.search(
                self.search_generation,
                self.query.clone(),
                self.document.clone(),
            );
            if !self.searching {
                self.error = Some("Рабочий поток поиска недоступен.".into());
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
                favorites: self.favorites.clone(),
            },
        );
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        for response in self.worker.responses.try_iter() {
            if response.generation != self.search_generation {
                continue;
            }
            self.searching = false;
            match response.result {
                Ok(results) => {
                    if self.section == Section::Laws
                        && self.selected.as_ref().is_some_and(|selected| {
                            !results.iter().any(|result| &result.article == selected)
                        })
                    {
                        self.selected = None;
                    }
                    self.results = results;
                    self.error = None;
                }
                Err(error) => self.error = Some(error),
            }
        }
        let mut changed = false;
        egui::SidePanel::left("navigation")
            .resizable(true)
            .show(ctx, |ui| {
                ui.heading("RMRP-helper");
                ui.selectable_value(&mut self.section, Section::Laws, "Законодательство");
                ui.selectable_value(&mut self.section, Section::Favorites, "Избранное");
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
                if let Some(org) = organization(&self.profiles[self.active].organization) {
                    ui.heading("Быстрый поиск");
                    ui.horizontal_wrapped(|ui| {
                        for chip in org.chips {
                            if ui.small_button(chip.label).clicked() {
                                let query = chip.query.to_lowercase().replace('ё', "е");
                                let doc = self.documents.iter().find(|doc| {
                                    doc.title.to_lowercase().replace('ё', "е") == query
                                        || doc.short.to_lowercase().replace('ё', "е") == query
                                });
                                if let Some(doc) = doc {
                                    self.document = Some(doc.id.clone());
                                    self.query.clear();
                                } else {
                                    self.query = chip.query.to_owned();
                                    self.document = None;
                                }
                                changed = true;
                            }
                        }
                    });
                    ui.separator();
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
            .show_animated(
                ctx,
                matches!(self.section, Section::Laws | Section::Favorites),
                |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if let Some(article) = &self.selected {
                            ui.heading(format!("{} — {}", article.num, article.title));
                            ui.label(&article.doc_title);
                            let bookmarked = self
                                .favorites
                                .iter()
                                .any(|f| f.stable_id == article.stable_id);
                            if ui
                                .button(if bookmarked {
                                    "Убрать из избранного"
                                } else {
                                    "В избранное"
                                })
                                .clicked()
                            {
                                toggle_favorite(&mut self.favorites, &article.stable_id);
                            }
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
                },
            );
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.section == Section::Favorites {
                ui.heading("Избранное");
                ui.collapsing("Импорт и экспорт", |ui| {
                    ui.label("Путь к JSON-файлу (экспорт не перезаписывает существующий файл).");
                    ui.text_edit_singleline(&mut self.favorites_path);
                    ui.label("Экспорт содержит ваши папки и комментарии.");
                    if ui.button("Экспортировать").clicked() {
                        self.favorites_message = Some(
                            match export_favorites(&self.favorites_path, &self.favorites) {
                                Ok(()) => "Закладки экспортированы.".into(),
                                Err(error) => format!("Ошибка экспорта: {error}"),
                            },
                        );
                    }
                    if ui.button("Импортировать, сохранив текущие").clicked()
                    {
                        self.favorites_message = Some(
                            match import_favorites(&self.favorites_path, &mut self.favorites) {
                                Ok(count) => format!("Добавлено закладок: {count}."),
                                Err(error) => format!("Ошибка импорта: {error}"),
                            },
                        );
                    }
                    if let Some(message) = &self.favorites_message {
                        ui.label(message);
                    }
                });
                if ui.button("Сортировать по папкам").clicked() {
                    self.favorites.sort_by_key(|favorite| {
                        (favorite.folder.to_lowercase(), favorite.stable_id.clone())
                    });
                }
                ui.label("Поиск по статье, папке и комментарию");
                ui.text_edit_singleline(&mut self.favorite_query);
                let query = self.favorite_query.to_lowercase().replace('ё', "е");
                let mut remove = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (index, favorite) in self.favorites.iter_mut().enumerate() {
                        let article = self
                            .db
                            .as_ref()
                            .map(|db| rmrp_data::article_by_stable_id(db, &favorite.stable_id));
                        let article_text = match &article {
                            Some(Ok(Some(result))) => format!(
                                "{} {} {}",
                                result.article.doc_short, result.article.num, result.article.title
                            ),
                            _ => String::new(),
                        };
                        if !query.is_empty()
                            && !format!("{} {} {}", favorite.folder, favorite.comment, article_text)
                                .to_lowercase()
                                .replace('ё', "е")
                                .contains(&query)
                        {
                            continue;
                        }
                        ui.separator();
                        match article {
                            Some(Ok(Some(result))) => {
                                if ui
                                    .button(format!(
                                        "{} · {} — {}",
                                        result.article.doc_short,
                                        result.article.num,
                                        result.article.title
                                    ))
                                    .clicked()
                                {
                                    self.selected = Some(result.article);
                                }
                            }
                            Some(Ok(None)) => {
                                ui.label("Статья отсутствует в текущей базе. Закладка сохранена.");
                            }
                            Some(Err(error)) => {
                                ui.colored_label(
                                    egui::Color32::RED,
                                    format!("Ошибка чтения статьи: {error}"),
                                );
                            }
                            None => {
                                ui.label("База недоступна.");
                            }
                        }
                        ui.horizontal(|ui| {
                            ui.label("Папка");
                            ui.text_edit_singleline(&mut favorite.folder);
                        });
                        ui.horizontal(|ui| {
                            ui.label("Комментарий");
                            ui.text_edit_singleline(&mut favorite.comment);
                        });
                        if ui.button("Удалить закладку").clicked() {
                            remove = Some(index);
                        }
                    }
                });
                if let Some(index) = remove {
                    self.favorites.remove(index);
                }
                return;
            }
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
                    self.confirm_delete_profile = Some(self.active);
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
                ui.label("Поиск по названию и описанию");
                ui.text_edit_singleline(&mut self.binder_query);
                let profile = &self.profiles[self.active];
                if let Some(org) = organization(&profile.organization) {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let query = self.binder_query.to_lowercase().replace('ё', "е");
                        for card in rp_cards(org) {
                            if !query.is_empty()
                                && !format!("{} {}", card.title, card.description)
                                    .to_lowercase()
                                    .replace('ё', "е")
                                    .contains(&query)
                            {
                                continue;
                            }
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
                                Err(fields) => {
                                    let missing = fields
                                        .iter()
                                        .map(|field| match field.0 {
                                            ProfileField::Name => "имя",
                                            ProfileField::Organization => "организация",
                                            ProfileField::Role => "должность",
                                            ProfileField::Rank => "звание",
                                            ProfileField::Badge => "жетон",
                                            ProfileField::StaticId => "статик",
                                        })
                                        .collect::<Vec<_>>()
                                        .join(", ");
                                    ui.label(format!("Заполните поля профиля: {missing}."));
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
            if self.searching || self.search_due.is_some() {
                ui.label("Поиск…");
            }
            if let Some(error) = &self.error {
                ui.colored_label(egui::Color32::RED, format!("Ошибка: {error}"));
            }
            ui.label(format!(
                "Показано: {}{}",
                self.results.len(),
                if self.results.len() == 500 {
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
        if let Some(index) = self.confirm_delete_profile {
            egui::Window::new("Удалить персонажа?")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Данные этого персонажа будут удалены из настроек.");
                    if ui.button("Отмена").clicked() {
                        self.confirm_delete_profile = None;
                    }
                    if ui.button("Удалить").clicked() {
                        if self.profiles.len() > 1 && index < self.profiles.len() {
                            self.profiles.remove(index);
                            if self.active > index {
                                self.active -= 1;
                            }
                            self.active = self.active.min(self.profiles.len() - 1);
                        }
                        self.confirm_delete_profile = None;
                    }
                });
        }
        if changed {
            self.selected = None;
            self.search_generation = self.search_generation.wrapping_add(1);
            self.results.clear();
            self.searching = false;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_uses_entered_data_without_placeholder_defaults() {
        let empty = UserProfile::default().character();
        assert_eq!(empty.field(ProfileField::Name), None);
        assert_eq!(empty.field(ProfileField::Organization), None);

        let user = UserProfile {
            name: "Тестовый персонаж".into(),
            organization: "army".into(),
            badge: "42".into(),
            ..Default::default()
        };
        let profile = user.character();
        assert_eq!(profile.field(ProfileField::Name), Some("Тестовый персонаж"));
        assert!(profile.field(ProfileField::Organization).is_some());
        assert_eq!(profile.field(ProfileField::Badge), Some("42"));
        assert_eq!(profile.field(ProfileField::StaticId), None);
    }

    #[test]
    fn favorite_settings_round_trip_and_old_settings_load() {
        let appearance = Appearance {
            favorites: vec![Favorite {
                stable_id: "stable-1".into(),
                folder: "Папка".into(),
                comment: "Заметка".into(),
            }],
            ..Appearance::default()
        };
        let encoded = serde_json::to_string(&appearance).unwrap();
        let restored: Appearance = serde_json::from_str(&encoded).unwrap();
        assert_eq!(restored.favorites[0].stable_id, "stable-1");
        assert_eq!(restored.favorites[0].folder, "Папка");
        let old: Appearance = serde_json::from_str("{\"light\":true}").unwrap();
        assert!(old.light);
        assert!(old.favorites.is_empty());
    }

    #[test]
    fn favorites_toggle_by_stable_id_and_ignore_missing_ids() {
        let mut favorites = Vec::new();
        toggle_favorite(&mut favorites, "");
        assert!(favorites.is_empty());
        toggle_favorite(&mut favorites, "id-1");
        toggle_favorite(&mut favorites, "id-2");
        assert_eq!(favorites.len(), 2);
        toggle_favorite(&mut favorites, "id-1");
        assert_eq!(favorites.len(), 1);
        assert_eq!(favorites[0].stable_id, "id-2");
    }

    #[test]
    fn favorite_file_import_merges_and_export_never_overwrites() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "rmrp-favorites-{}-{unique}.json",
            std::process::id()
        ));
        let name = path.to_str().unwrap();
        let source = vec![Favorite {
            stable_id: "id-1".into(),
            folder: "Папка".into(),
            comment: "Заметка".into(),
        }];
        export_favorites(name, &source).unwrap();
        assert!(export_favorites(name, &[]).is_err());
        let mut existing = vec![Favorite {
            stable_id: "id-2".into(),
            ..Default::default()
        }];
        assert_eq!(import_favorites(name, &mut existing).unwrap(), 1);
        assert_eq!(import_favorites(name, &mut existing).unwrap(), 0);
        assert_eq!(existing.len(), 2);
        std::fs::write(&path, "[{\"stable_id\":\"\"}]").unwrap();
        assert!(import_favorites(name, &mut existing).is_err());
        assert_eq!(existing.len(), 2);
        std::fs::remove_file(path).unwrap();
    }
}
