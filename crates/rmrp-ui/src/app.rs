mod catalog;
mod components;
mod dialogs;
mod layout;
mod screens;
mod state;
mod updates;
use crate::{search_worker, theme, user_templates, window_settings};
use eframe::egui;
use rmrp_core::{
    CharacterProfile, ProfileField, Sanction,
    calculator::{CRIMINAL_CODE_URL, Calculator, SelectedArticle},
    organizations::{ORGANIZATIONS, organization, rp_cards},
};
use rmrp_data::{Article, Document, SearchResult};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use state::*;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
enum Section {
    Laws,
    Favorites,
    Profiles,
    Binder,
    Settings,
    Calculator,
}

impl Section {
    fn label(self) -> &'static str {
        match self {
            Self::Laws => "Справочник",
            Self::Favorites => "Избранное",
            Self::Profiles => "Профили",
            Self::Binder => "РП-биндер",
            Self::Settings => "Настройки",
            Self::Calculator => "Калькулятор",
        }
    }
}

struct WindowRequests {
    wake: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pending: std::sync::Arc<std::sync::atomic::AtomicU8>,
    stop: std::sync::mpsc::Sender<()>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl WindowRequests {
    fn start(path: std::path::PathBuf, ctx: egui::Context) -> std::io::Result<Self> {
        use std::sync::atomic::{AtomicU8, Ordering};
        use std::sync::mpsc::{self, RecvTimeoutError};
        let pending = std::sync::Arc::new(AtomicU8::new(0));
        let producer = pending.clone();
        let wake = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let wake_signal = wake.clone();
        let (stop, receiver) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("window-request".into())
            .spawn(move || {
                let mut last = std::time::SystemTime::now();
                let show = path.with_file_name("window-show.request");
                while let Err(RecvTimeoutError::Timeout) =
                    receiver.recv_timeout(Duration::from_millis(300))
                {
                    let now = std::time::SystemTime::now();
                    if now
                        .duration_since(last)
                        .is_ok_and(|gap| gap > Duration::from_secs(10))
                    {
                        wake_signal.store(true, Ordering::Release);
                        ctx.request_repaint();
                    }
                    last = now;
                    for (request, code) in [(&path, 1), (&show, 2)] {
                        match rmrp_platform::consume_window_toggle(request) {
                            Ok(true) => {
                                producer.store(code, Ordering::Release);
                                ctx.request_repaint();
                            }
                            Ok(false) => {}
                            Err(error) => {
                                eprintln!("Window request failed: {error}");
                                return;
                            }
                        }
                    }
                }
            })?;
        Ok(Self {
            pending,
            wake,
            stop,
            thread: Some(thread),
        })
    }

    fn take(&self) -> Option<crate::desktop::Action> {
        match self.pending.swap(0, std::sync::atomic::Ordering::AcqRel) {
            1 => Some(crate::desktop::Action::Toggle),
            2 => Some(crate::desktop::Action::Show),
            _ => None,
        }
    }
}

impl Drop for WindowRequests {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub(super) struct App {
    updates: updates::Updates,
    desktop: crate::desktop::Desktop,
    window_requests: Option<WindowRequests>,
    dense: bool,
    system_theme: bool,
    light: bool,
    scale: f32,
    db: Option<Connection>,
    documents: Vec<Document>,
    query: String,
    document: Option<String>,
    category: String,
    has_punishment: bool,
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
    templates: Vec<user_templates::UserTemplate>,
    confirm_delete_template: Option<usize>,
    settings_path: String,
    settings_message: Option<String>,
    pending_settings: Option<Appearance>,
    templates_path: String,
    templates_message: Option<String>,
    catalog: catalog::State,
    draft_path: String,
    draft_status: String,
    calculator: Calculator,
    calc_clauses: std::collections::HashMap<String, String>,
    detainee_name: String,
    detainee_static: String,
    circumstances: String,
    rail_expanded: bool,
    notice: Option<(Instant, String)>,
    compact: bool,
    summary: bool,
    calc_confirm_concurrent: bool,
    window_layout: window_settings::WindowLayout,
    details_open: bool,
    pending_window_apply: Option<window_settings::WindowRestore>,
}

impl App {
    pub(super) fn new(cc: &eframe::CreationContext<'_>, request_path: std::path::PathBuf) -> Self {
        let appearance: Appearance = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, "appearance"))
            .unwrap_or_default();
        // Complete initialization before the worker opens its own connection.
        // This avoids racing two first-run schema migrations.
        let loaded = Self::load();
        let database_ready = loaded.is_ok();
        let window_requests = WindowRequests::start(request_path, cc.egui_ctx.clone())
            .map_err(|error| eprintln!("Window shortcuts unavailable: {error}"))
            .ok();
        let mut app = Self {
            updates: Default::default(),
            desktop: crate::desktop::Desktop::new(&cc.egui_ctx, appearance.shortcut),
            window_requests,
            dense: appearance.dense,
            system_theme: appearance.system_theme,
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
            category: String::new(),
            has_punishment: false,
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
            templates: appearance.templates,
            confirm_delete_template: None,
            settings_path: String::new(),
            settings_message: None,
            pending_settings: None,
            templates_path: String::new(),
            templates_message: None,
            catalog: Default::default(),
            draft_path: String::new(),
            draft_status: String::new(),
            calculator: Calculator::default(),
            calc_clauses: std::collections::HashMap::new(),
            detainee_name: String::new(),
            detainee_static: String::new(),
            circumstances: String::new(),
            rail_expanded: false,
            notice: None,
            compact: false,
            summary: false,
            calc_confirm_concurrent: false,
            window_layout: if appearance.window_layout.valid() {
                appearance.window_layout
            } else {
                Default::default()
            },
            details_open: false,
            pending_window_apply: None,
        };
        theme::install_fonts(&cc.egui_ctx);
        app.apply_theme(&cc.egui_ctx);
        cc.egui_ctx.set_zoom_factor(app.scale);
        match loaded {
            Ok((db, documents)) => {
                app.db = Some(db);
                app.documents = documents;
                app.restore_reviews(cc.storage);
                app.check_reviews();
                app.search();
            }
            Err(error) => app.error = Some(error),
        }
        app
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let light = if self.system_theme {
            ctx.system_theme() == Some(egui::Theme::Light)
        } else {
            self.light
        };
        theme::apply(ctx, light);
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
                (!self.category.is_empty()).then(|| self.category.clone()),
                self.has_punishment,
            );
            if !self.searching {
                self.error = Some("Рабочий поток поиска недоступен.".into());
            }
        }
    }

    fn appearance(&self) -> Appearance {
        Appearance {
            reviews: vec![],
            shortcut: self.desktop.shortcut,
            dense: self.dense,
            system_theme: self.system_theme,
            light: self.light,
            scale: self.scale,
            profiles: self.profiles.clone(),
            active: self.active,
            favorites: self.favorites.clone(),
            templates: self.templates.clone(),
            window_layout: self.window_layout.clone(),
        }
    }
}
impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "appearance", &self.appearance());
        self.save_reviews(storage);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self
            .window_requests
            .as_ref()
            .is_some_and(|w| w.wake.swap(false, std::sync::atomic::Ordering::AcqRel))
        {
            self.desktop.reconnect();
        }
        self.desktop.dispatch(
            ctx,
            self.window_requests.as_ref().and_then(WindowRequests::take),
        );
        // Zoom changes take effect on the next pass. Issue size requests only
        // then so egui-winit converts points using the imported zoom.
        let applying_layout = if let Some(restore) = &mut self.pending_window_apply {
            match restore.advance(ctx) {
                window_settings::RestoreProgress::Waiting => {}
                window_settings::RestoreProgress::Requested => {
                    self.pending_window_apply = None;
                    self.settings_message = Some(
                        "Настройки импортированы; оконной среде отправлен запрос изменения окна."
                            .into(),
                    );
                }
                window_settings::RestoreProgress::TimedOut => {
                    self.pending_window_apply = None;
                    self.settings_message = Some(
                        "Оконная среда не подтвердила выход из развёрнутого режима; размер не запрошен.".into(),
                    );
                }
            }
            true
        } else {
            false
        };
        if self.system_theme
            && (ctx.system_theme() == Some(egui::Theme::Light)) == ctx.style().visuals.dark_mode
        {
            self.apply_theme(ctx);
        }
        let editing = ctx
            .memory(|m| m.focused())
            .is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some());
        let dialog = self.pending_settings.is_some()
            || self.confirm_delete_profile.is_some()
            || self.confirm_delete_template.is_some();
        let find = !dialog
            && (!editing || self.section == Section::Laws)
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F));
        if find {
            self.section = Section::Laws;
            self.details_open = false;
        }
        let width = ctx.screen_rect().width();
        let saved_navigation =
            egui::containers::panel::PanelState::load(ctx, egui::Id::new("navigation"))
                .map_or(200.0, |state| state.rect.width());
        if !dialog
            && ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::SHIFT, egui::Key::F10)
                    || (!self.desktop.global_f10()
                        && input.consume_key(egui::Modifiers::NONE, egui::Key::F10))
            })
        {
            self.compact = !self.compact;
        }
        let narrow = self.compact || window_settings::narrow_layout(width);
        if !applying_layout {
            self.window_layout.capture(
                ctx,
                !narrow && matches!(self.section, Section::Laws | Section::Favorites),
            );
        }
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
        self.navigation(ctx, width, saved_navigation);
        let narrow = self.compact || window_settings::narrow_layout(width);
        if self.section == Section::Favorites
            && self.selected.as_ref().is_some_and(|article| {
                !self
                    .favorites
                    .iter()
                    .any(|f| f.stable_id == article.stable_id)
            })
        {
            self.selected = None;
            self.details_open = false;
        }
        // Keep at least 320 points for the centre. Use a separate temporary
        // panel state when constrained so resizing does not erase the user's
        // preferred wide-screen width.
        let details_cap = window_settings::details_cap(ctx.available_rect().width());
        if !narrow && matches!(self.section, Section::Laws | Section::Favorites) {
            egui::SidePanel::right(window_settings::details_id(ctx, details_cap))
                .resizable(true)
                .frame(theme::surface(ctx))
                .min_width(288.)
                .default_width(if width < 1200. { 320. } else { 400. })
                .max_width(details_cap)
                .show(ctx, |ui| self.article_details(ui));
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style()).inner_margin(if width < 600. {
                    8
                } else {
                    16
                }),
            )
            .show(ctx, |ui| {
                if width < 600. {
                    ui.spacing_mut().item_spacing = egui::vec2(6., 5.);
                }
                ui.spacing_mut().text_edit_width = (ui.available_width() - 12.).min(480.);
                if narrow
                    && self.details_open
                    && self.selected.is_some()
                    && matches!(self.section, Section::Laws | Section::Favorites)
                {
                    if ui.button("К списку").clicked()
                        || ctx.input(|input| input.key_pressed(egui::Key::Escape))
                    {
                        self.details_open = false;
                    } else {
                        self.article_details(ui);
                        return;
                    }
                }
                match self.section {
                    Section::Calculator => self.calculator_page(ui),
                    Section::Settings => self.settings_page(ui),
                    Section::Favorites => self.favorites_page(ui),
                    Section::Profiles => self.profiles_page(ui),
                    Section::Binder => self.binder_page(ui),
                    Section::Laws => self.reference_page(ui, narrow, find, &mut changed),
                }
            });
        self.dialogs(ctx);
        self.show_notice(ctx);
        if changed {
            self.selected = None;
            self.details_open = false;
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
        assert!(!old.system_theme);
        assert!(!old.dense);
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
        std::fs::remove_file(&path).unwrap();
        let oversized = vec![Favorite {
            stable_id: "id-1".into(),
            comment: "x".repeat(2 * 1024 * 1024),
            ..Default::default()
        }];
        assert!(export_favorites(name, &oversized).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn settings_archive_round_trip_and_refuses_overwrite() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "rmrp-settings-{}-{unique}.json",
            std::process::id()
        ));
        let name = path.to_str().unwrap();
        let settings = Appearance {
            dense: true,
            system_theme: true,
            light: true,
            templates: vec![user_templates::UserTemplate {
                title: "Тест".into(),
                text: "/me {имя}".into(),
                ..Default::default()
            }],
            window_layout: window_settings::WindowLayout {
                inner_size: Some([1280.0, 720.0]),
                navigation_width: Some(240.0),
                details_width: Some(400.0),
                maximized: Some(false),
                fullscreen: Some(true),
            },
            ..Default::default()
        };
        write_settings(name, settings).unwrap();
        assert!(write_settings(name, Appearance::default()).is_err());
        let restored = read_settings(name).unwrap();
        assert!(restored.light);
        assert!(restored.system_theme);
        assert!(restored.dense);
        assert_eq!(restored.templates[0].text, "/me {имя}");
        assert_eq!(restored.window_layout.inner_size, Some([1280.0, 720.0]));
        assert_eq!(restored.window_layout.navigation_width, Some(240.0));
        assert_eq!(restored.window_layout.fullscreen, Some(true));
        std::fs::write(&path, r#"{"format":"rmrp-helper-settings","version":1,"settings":{"window_layout":{"inner_size":[1,2]}}}"#).unwrap();
        assert!(read_settings(name).is_err());
        std::fs::write(
            &path,
            r#"{"format":"rmrp-helper-settings","version":1,"settings":{}}"#,
        )
        .unwrap();
        assert_eq!(read_settings(name).unwrap().window_layout.inner_size, None);
        std::fs::write(
            &path,
            r#"{"format":"rmrp-helper-settings","version":1,"settings":{"light":true,"scale":1.5,"profiles":[{"name":"Тест"}],"active":0,"favorites":[{"stable_id":"id-1","folder":"Папка"}],"templates":[{"title":"Отыгровка","text":"/me {имя}"}]}}"#,
        )
        .unwrap();
        let legacy = read_settings(name).unwrap();
        assert_eq!(legacy.profiles[0].name, "Тест");
        assert_eq!(legacy.favorites[0].stable_id, "id-1");
        assert_eq!(legacy.templates[0].text, "/me {имя}");
        assert_eq!(legacy.window_layout, Default::default());
        std::fs::write(&path, "{}").unwrap();
        assert!(read_settings(name).is_err());
        std::fs::remove_file(&path).unwrap();
        let oversized = Appearance {
            profiles: vec![UserProfile {
                name: "x".repeat(4 * 1024 * 1024),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(write_settings(name, oversized).is_err());
        assert!(!path.exists());
    }
}
