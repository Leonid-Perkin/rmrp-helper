mod navigation;
mod search_worker;
mod theme;
mod user_templates;
mod window_settings;

use eframe::egui;
use rmrp_core::{
    CharacterProfile, ProfileField, Sanction,
    calculator::{CRIMINAL_CODE_URL, Calculator, SelectedArticle},
    organizations::{ORGANIZATIONS, organization, rp_cards},
};
use rmrp_data::{Article, Document, SearchResult};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Deserialize, Serialize)]
#[serde(default)]
struct Appearance {
    system_theme: bool,
    light: bool,
    scale: f32,
    profiles: Vec<UserProfile>,
    active: usize,
    favorites: Vec<Favorite>,
    templates: Vec<user_templates::UserTemplate>,
    window_layout: window_settings::WindowLayout,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            system_theme: false,
            light: false,
            scale: 1.0,
            profiles: vec![UserProfile::default()],
            active: 0,
            favorites: Vec::new(),
            templates: Vec::new(),
            window_layout: Default::default(),
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SettingsArchive {
    format: String,
    version: u32,
    settings: Appearance,
}

fn validate_settings(settings: &Appearance) -> Result<(), String> {
    if !settings.scale.is_finite()
        || !(0.75..=2.0).contains(&settings.scale)
        || settings.profiles.is_empty()
        || settings.active >= settings.profiles.len()
        || !settings.window_layout.valid()
    {
        return Err("Некорректные настройки масштаба, окна или профиля.".into());
    }
    Ok(())
}

fn read_settings(path: &str) -> Result<Appearance, String> {
    use std::io::Read;
    const LIMIT: u64 = 4 * 1024 * 1024;
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err("Файл больше 4 МиБ.".into());
    }
    let archive: SettingsArchive =
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if archive.format != "rmrp-helper-settings" || archive.version != 1 {
        return Err("Неподдерживаемый формат или версия файла.".into());
    }
    let settings = archive.settings;
    validate_settings(&settings)?;
    Ok(settings)
}

fn write_settings(path: &str, settings: Appearance) -> Result<(), String> {
    use std::io::Write;
    validate_settings(&settings)?;
    let archive = SettingsArchive {
        format: "rmrp-helper-settings".into(),
        version: 1,
        settings,
    };
    let bytes = serde_json::to_vec_pretty(&archive).map_err(|error| error.to_string())?;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("Файл больше 4 МиБ.".into());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    file.write_all(&bytes).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())
}

fn sanction_label(sanction: &Sanction) -> String {
    match sanction {
        Sanction::Fine { amount, currency } => format!("Штраф: {amount} {currency}"),
        Sanction::Detention { duration, unit } => format!("Лишение свободы: {duration} {unit}"),
        Sanction::Alternatives(items) => format!(
            "Альтернативы: {}",
            items
                .iter()
                .map(sanction_label)
                .collect::<Vec<_>>()
                .join(" / ")
        ),
        Sanction::Unparsed(_) => "Не распознано — нужна ручная проверка".into(),
        Sanction::Unknown => "Не определено".into(),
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
    validate_favorites(&imported)?;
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

fn validate_favorites(favorites: &[Favorite]) -> Result<(), String> {
    let mut ids = std::collections::HashSet::new();
    for favorite in favorites {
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
    Ok(())
}

fn export_favorites(path: &str, favorites: &[Favorite]) -> Result<(), String> {
    use std::io::Write;
    validate_favorites(favorites)?;
    let bytes = serde_json::to_vec_pretty(favorites).map_err(|error| error.to_string())?;
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("Файл больше 2 МиБ.".into());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    file.write_all(&bytes).map_err(|error| error.to_string())?;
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
    pending: std::sync::Arc<std::sync::atomic::AtomicBool>,
    stop: std::sync::mpsc::Sender<()>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl WindowRequests {
    fn start(path: std::path::PathBuf, ctx: egui::Context) -> std::io::Result<Self> {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::mpsc::{self, RecvTimeoutError};
        let pending = std::sync::Arc::new(AtomicBool::new(false));
        let producer = pending.clone();
        let (stop, receiver) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("window-request".into())
            .spawn(move || {
                while let Err(RecvTimeoutError::Timeout) =
                    receiver.recv_timeout(Duration::from_millis(300))
                {
                    match rmrp_platform::consume_window_toggle(&path) {
                        Ok(true) => {
                            producer.store(true, Ordering::Release);
                            ctx.request_repaint();
                        }
                        Ok(false) => {}
                        Err(error) => {
                            eprintln!("Window request failed: {error}");
                            break;
                        }
                    }
                }
            })?;
        Ok(Self {
            pending,
            stop,
            thread: Some(thread),
        })
    }

    fn take(&self) -> bool {
        self.pending
            .swap(false, std::sync::atomic::Ordering::AcqRel)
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

struct App {
    window_requests: Option<WindowRequests>,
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
    calculator: Calculator,
    calc_clauses: std::collections::HashMap<String, String>,
    detainee_name: String,
    detainee_static: String,
    circumstances: String,
    compact: bool,
    calc_message: Option<String>,
    calc_confirm_concurrent: bool,
    window_layout: window_settings::WindowLayout,
    details_open: bool,
    pending_window_apply: Option<window_settings::WindowRestore>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, request_path: std::path::PathBuf) -> Self {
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
            window_requests,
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
            calculator: Calculator::default(),
            calc_clauses: std::collections::HashMap::new(),
            detainee_name: String::new(),
            detainee_static: String::new(),
            circumstances: String::new(),
            compact: false,
            calc_message: None,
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

    fn article_details(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt(("detail", self.selected.as_ref().map(|a| &a.stable_id)))
            .show(ui, |ui| {
                if let Some(article) = &self.selected {
                    ui.heading(format!("{} — {}", article.num, article.title));
                    theme::secondary(ui, &article.doc_title);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .button("Копировать номер")
                            .on_hover_text("Ctrl / Cmd + Shift + N")
                            .clicked()
                            || ui.input_mut(|input| {
                                input.consume_key(
                                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                                    egui::Key::N,
                                )
                            })
                        {
                            ui.ctx().copy_text(article.num.clone());
                        }
                        if theme::primary(ui, "Копировать текст").clicked() {
                            ui.ctx().copy_text(article.text.clone());
                        }
                    });
                    let confirmed = self
                        .calculator
                        .articles()
                        .iter()
                        .find(|entry| entry.id() == article.stable_id)
                        .and_then(|entry| entry.manual_sanction.as_ref());
                    if let Some(value @ (Sanction::Fine { .. } | Sanction::Detention { .. })) =
                        confirmed
                    {
                        ui.strong(format!("Подтверждено вручную · {}", sanction_label(value)));
                    } else {
                        theme::secondary(
                            ui,
                            "Санкция не подтверждена. Сверьте текст с источником.",
                        );
                    }
                    ui.add_space(8.0);
                    let added = self
                        .calculator
                        .articles()
                        .iter()
                        .any(|entry| entry.id() == article.stable_id);
                    if !added && ui.button("Добавить в калькулятор").clicked() {
                        let entry = SelectedArticle::new(
                            &article.stable_id,
                            format!(
                                "{} · {} — {}",
                                article.doc_short, article.num, article.title
                            ),
                            &article.text,
                        )
                        .with_document_id(&article.doc_id);
                        self.calc_message = Some(match self.calculator.add(entry) {
                            Ok(()) => {
                                self.calc_confirm_concurrent = false;
                                "Статья добавлена в калькулятор.".into()
                            }
                            Err(_) => "Статья уже добавлена или не имеет устойчивого ID.".into(),
                        });
                    }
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
                    if added && ui.button("Перейти к проверке").clicked() {
                        self.section = Section::Calculator;
                    }
                    ui.separator();
                    ui.label(&article.text);
                    if let Some(doc) = self.documents.iter().find(|doc| doc.id == article.doc_id) {
                        ui.hyperlink_to("Оригинальная публикация", &doc.url);
                    }
                } else {
                    ui.heading("Выберите статью");
                    theme::secondary(
                        ui,
                        "Откройте строку списка для чтения и копирования. Ctrl / Cmd + F — поиск.",
                    );
                }
            });
    }
}

impl App {
    fn calculator_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("calculator_page").show(ui, |ui| {
                ui.heading("Калькулятор наказаний");
                ui.label("Протокол остаётся черновиком. Залог, административный арест и дополнительные санкции автоматически не рассчитываются.");
                ui.heading("Выбранные статьи");
                if self.calculator.articles().is_empty(){theme::secondary(ui,"Добавьте статьи из справочника.");}
                let mut remove = None;
                let entries = self.calculator.articles().to_vec();
                for entry in entries {
                        ui.separator();
                        ui.strong(&entry.article);
                        ui.push_id(entry.id(),|ui|ui.collapsing("Исходный текст", |ui| { ui.label(&entry.source); }));
                        ui.label("Скопируйте точную формулировку санкции из текста выше:");
                        let clause = self.calc_clauses.entry(entry.id().to_owned()).or_default();
                        if ui.text_edit_multiline(clause).changed()
                            && let Some(item) = self.calculator.get_mut(entry.id())
                        {
                            item.manual_sanction = None;
                            self.calc_confirm_concurrent = false;
                        }
                        let preview = entry.preview_clause(clause);
                        let matches_source = !clause.trim().is_empty() && entry.source.contains(clause.as_str());
                        if !matches_source {
                            ui.label("Формулировка должна точно совпадать с частью исходного текста.");
                        } else {
                            ui.label(format!("Предварительно: {}", sanction_label(&preview.sanction)));
                            let candidates = match preview.sanction {
                                Sanction::Alternatives(options) => options,
                                other => vec![other],
                            };
                            if ui.button("Сохранить формулировку без числового расчёта").clicked()
                                && let Some(item) = self.calculator.get_mut(entry.id())
                            {
                                item.manual_sanction = Some(Sanction::Unparsed(clause.clone()));
                                self.calc_confirm_concurrent = false;
                            }
                            for candidate in candidates {
                                if matches!(candidate, Sanction::Unknown | Sanction::Unparsed(_) | Sanction::Alternatives(_)) {
                                    continue;
                                }
                                if ui.button(format!("Подтвердить вручную: {}", sanction_label(&candidate))).clicked()
                                    && let Some(item) = self.calculator.get_mut(entry.id())
                                {
                                    item.manual_sanction = Some(candidate);
                                    self.calc_confirm_concurrent = false;
                                }
                            }
                        }
                        ui.label(format!(
                            "Выбрано: {}",
                            entry.manual_sanction.as_ref().map_or_else(
                                || "не определено".to_owned(), sanction_label
                            )
                        ));
                        if entry.manual_sanction.is_some()
                            && ui.button("Сбросить выбранную санкцию").clicked()
                            && let Some(item) = self.calculator.get_mut(entry.id())
                        {
                            item.manual_sanction = None;
                            self.calc_confirm_concurrent = false;
                        }
                        if ui.button("Удалить статью").clicked() { remove = Some(entry.id().to_owned()); }
                    }
                if let Some(id) = remove {
                    self.calc_confirm_concurrent = false;
                    self.calculator.remove(&id);
                    self.calc_clauses.remove(&id);
                }
                ui.separator();
                ui.heading("Итог и подтверждение");
                let counts = self.calculator.review_counts();
                ui.label(format!(
                    "Статей: {} · Числовая санкция: {} · Требуют разбора: {} · Не подтверждены: {}",
                    self.calculator.articles().len(), counts.numeric, counts.requires_interpretation, counts.unconfirmed
                ));
                ui.collapsing("Предварительный расчёт срока по ст. 30.2 УК РФ", |ui| {
                    ui.hyperlink_to("Источник: законодательство RMRP", CRIMINAL_CODE_URL);
                    ui.label("Для нескольких преступлений по УК РФ: сумма подтверждённых сроков в годах ограничивается 15 годами. Применимость статьи и иные основания проверяются вручную.");
                    let estimate = self.calculator.concurrent_detention_estimate();
                    if let Some(estimate) = estimate {
                        ui.checkbox(&mut self.calc_confirm_concurrent, "Подтверждаю, что все выбранные статьи применимы к отдельным преступлениям по совокупности.");
                        if self.calc_confirm_concurrent {
                            ui.label(format!(
                                "Сумма: {} лет. С учётом ограничения ст. 30.2: {} лет.",
                                estimate.sum_years, estimate.capped_years
                            ));
                        }
                    } else {
                        self.calc_confirm_concurrent = false;
                        ui.label("Нужно не менее двух статей УК РФ с вручную подтверждёнными сроками в годах; смешанные или неразобранные санкции исключают расчёт.");
                    }
                });
                if let Some(message) = &self.calc_message { ui.label(message); }
                ui.horizontal_wrapped(|ui| {
                    ui.label("Имя задержанного");
                    ui.text_edit_singleline(&mut self.detainee_name);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Статический ID задержанного");
                    ui.text_edit_singleline(&mut self.detainee_static);
                });
                ui.collapsing("Обстоятельства", |ui| {
                    ui.text_edit_multiline(&mut self.circumstances);
                });
                let detainee = CharacterProfile {
                    name: Some(self.detainee_name.clone()),
                    static_id: Some(self.detainee_static.clone()),
                    ..Default::default()
                };
                let protocol = self.calculator.protocol(
                    self.profiles[self.active].character(),
                    detainee,
                    Some(self.circumstances.clone())
                ).render();
                if ui.add_enabled(!self.calculator.articles().is_empty(), egui::Button::new("Копировать проект протокола")).clicked() {
                    ui.ctx().copy_text(protocol.clone());
                }
                ui.collapsing("Предпросмотр протокола", |ui| {
                    egui::ScrollArea::vertical().id_salt("protocol_preview").max_height(180.0).show(ui, |ui| { ui.label(&protocol); });
                });
                });
    }
    fn settings_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Настройки");
                ui.strong("Внешний вид");
                ui.horizontal_wrapped(|ui|{
                    for (title,system,light) in [("Graphite",false,false),("Светлая",false,true),("Системная",true,false)]{
                        if ui.selectable_label(self.system_theme==system && (system || self.light==light),title).clicked(){
                            self.system_theme=system;
                            self.light=light;
                            self.apply_theme(&ctx);
                        }
                    }
                });
                if ui
                    .add(egui::Slider::new(&mut self.scale, 0.75..=2.0).text("Масштаб"))
                    .changed()
                {
                    ctx.set_zoom_factor(self.scale);
                }
                ui.separator();
                ui.strong("Окно");
                ui.label("F10 меняет вид в активном окне. Для системного сочетания назначьте запуск с --toggle-window. На Wayland сворачивание и возврат фокуса зависят от композитора.");
                ui.collapsing("Open Sans · лицензия Apache 2.0",|ui|{ui.label(include_str!("../fonts/LICENSE.txt"));});
                ui.label("Размеры окна заданы в пунктах интерфейса; оконная среда может изменить или отклонить запрос.");
                ui.horizontal_wrapped(|ui| {
                    for (width, height) in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
                        if ui.button(format!("{width:.0} × {height:.0}")).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(width, height)));
                        }
                    }
                });
                let fullscreen = ctx.input(|input| input.viewport().fullscreen == Some(true));
                if ui.button(if fullscreen { "Выйти из полноэкранного режима" } else { "Полноэкранный режим" }).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
                }
                ui.separator();
                ui.strong("Резервная копия");
                ui.label("Резервная копия содержит профили, избранное и пользовательские шаблоны.");
                ui.label("Путь к файлу JSON:");
                ui.text_edit_singleline(&mut self.settings_path);
                if ui.button("Экспортировать настройки").clicked() {
                    self.settings_message = Some(match write_settings(&self.settings_path, self.appearance()) {
                        Ok(()) => "Настройки сохранены в новый файл.".into(),
                        Err(error) => format!("Ошибка экспорта: {error}"),
                    });
                }
                if ui.button("Проверить файл для импорта").clicked() {
                    self.pending_settings = None;
                    match read_settings(&self.settings_path) {
                        Ok(settings) => {
                            self.pending_settings = Some(settings);
                            self.settings_message = None;
                        }
                        Err(error) => self.settings_message = Some(format!("Ошибка импорта: {error}")),
                    }
                }
                if let Some(message) = &self.settings_message {
                    ui.label(message);
                }
                });
    }
    fn favorites_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("favorites")
            .show(ui, |ui| {
                ui.heading(format!("Избранное · {}", self.favorites.len()));
                if self.favorites.is_empty() {
                    theme::secondary(ui, "Откройте статью и нажмите «В избранное».");
                }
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
                            if theme::result_row(
                                ui,
                                &format!("{} · {}", result.article.doc_short, result.article.num),
                                &result.article.title,
                                self.selected
                                    .as_ref()
                                    .is_some_and(|article| article.stable_id == favorite.stable_id),
                            )
                            .clicked()
                            {
                                self.selected = Some(result.article);
                                self.details_open = true;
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
                    ui.vertical(|ui| {
                        ui.label("Папка");
                        ui.text_edit_singleline(&mut favorite.folder);
                    });
                    ui.vertical(|ui| {
                        ui.label("Комментарий");
                        ui.text_edit_singleline(&mut favorite.comment);
                    });
                    if ui.button("Удалить закладку").clicked() {
                        remove = Some(index);
                    }
                }

                if let Some(index) = remove {
                    self.favorites.remove(index);
                }
            });
    }
    fn profiles_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("profiles")
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(560.));
                ui.heading("Профили персонажей");
                theme::secondary(ui, "Активный профиль заполняет поля отыгровок и протокола.");
                ui.label("Активный профиль");
                egui::ComboBox::from_id_salt("Активный профиль")
                    .width(ui.available_width())
                    .truncate()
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
                ui.label("Организация");
                egui::ComboBox::from_id_salt("Организация")
                    .width(ui.available_width())
                    .truncate()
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
                ui.vertical(|ui| {
                    ui.label("Имя и фамилия");
                    ui.text_edit_singleline(&mut profile.name);
                });
                ui.vertical(|ui| {
                    ui.label("Статик");
                    ui.text_edit_singleline(&mut profile.static_id);
                });
                ui.vertical(|ui| {
                    ui.label("Жетон");
                    ui.text_edit_singleline(&mut profile.badge);
                });
                ui.vertical(|ui| {
                    ui.label("Звание");
                    ui.text_edit_singleline(&mut profile.rank);
                });
                ui.vertical(|ui| {
                    ui.label("Должность");
                    ui.text_edit_singleline(&mut profile.role);
                });
            });
    }
    fn binder_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("binder")
            .show(ui, |ui| {
                ui.heading("РП-биндер");
                theme::secondary(
                    ui,
                    &format!("Персонаж · {}", self.profiles[self.active].name),
                );
                ui.collapsing(
                    "Импорт и экспорт своих шаблонов",
                    |ui| {
                        ui.label("Путь к JSON-файлу; экспорт не перезаписывает существующий файл.");
                        ui.text_edit_singleline(&mut self.templates_path);
                        if ui.button("Экспортировать шаблоны").clicked() {
                            self.templates_message = Some(
                                match user_templates::export(&self.templates_path, &self.templates)
                                {
                                    Ok(()) => "Шаблоны экспортированы.".into(),
                                    Err(error) => format!("Ошибка экспорта: {error}"),
                                },
                            );
                        }
                        if ui.button("Добавить шаблоны из файла").clicked() {
                            self.templates_message =
                                Some(match user_templates::import(&self.templates_path) {
                                    Ok(imported) => {
                                        let count = imported.len();
                                        self.templates.extend(imported);
                                        format!("Добавлено шаблонов: {count}.")
                                    }
                                    Err(error) => format!("Ошибка импорта: {error}"),
                                });
                        }
                        if let Some(message) = &self.templates_message {
                            ui.label(message);
                        }
                    },
                );
                ui.label("Поиск по названию и описанию");
                ui.text_edit_singleline(&mut self.binder_query);
                if ui.button("Добавить свой шаблон").clicked() {
                    self.binder_query.clear();
                    self.templates
                        .insert(0, user_templates::UserTemplate::default());
                }
                let profile = self.profiles[self.active].character();
                let organization_id = self.profiles[self.active].organization.clone();

                ui.label("Поля: {имя}, {организация}, {должность}, {звание}, {жетон}, {статик}");
                let mut duplicate = None;
                let query = self.binder_query.to_lowercase().replace('ё', "е");
                for (index, template) in self.templates.iter_mut().enumerate() {
                    if !query.is_empty()
                        && !format!("{} {} {}", template.title, template.category, template.text)
                            .to_lowercase()
                            .replace('ё', "е")
                            .contains(&query)
                    {
                        continue;
                    }
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.label("Название");
                        ui.text_edit_singleline(&mut template.title);
                        ui.checkbox(&mut template.favorite, "Избранное");
                    });
                    ui.vertical(|ui| {
                        ui.label("Категория");
                        ui.text_edit_singleline(&mut template.category);
                    });
                    ui.text_edit_multiline(&mut template.text);
                    match user_templates::render(&template.text, &profile) {
                        Ok(rendered) => {
                            ui.label(&rendered);
                            if ui.button("Копировать отыгровку").clicked() {
                                ui.ctx().copy_text(rendered);
                            }
                        }
                        Err(error) => {
                            ui.label(error);
                        }
                    }
                    if ui.button("Дублировать").clicked() {
                        duplicate = Some(template.clone());
                    }
                    if ui.button("Удалить шаблон").clicked() {
                        self.confirm_delete_template = Some(index);
                    }
                }
                if let Some(template) = duplicate {
                    self.templates.push(template);
                }
                if let Some(org) = organization(&organization_id) {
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
                        match card.render(&profile) {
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
                } else {
                    ui.label("Для встроенных отыгровок выберите организацию в профиле.");
                }
            });
    }
    fn reference_page(&mut self, ui: &mut egui::Ui, narrow: bool, find: bool, changed: &mut bool) {
        egui::ScrollArea::vertical()
            .id_salt("reference")
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.heading("Справочник");
                    if (!self.query.is_empty()
                        || self.document.is_some()
                        || !self.category.is_empty()
                        || self.has_punishment)
                        && ui.button("Сбросить").clicked()
                    {
                        self.query.clear();
                        self.document = None;
                        self.category.clear();
                        self.has_punishment = false;
                        *changed = true;
                    }
                });
                if narrow
                    && self.selected.is_some()
                    && ui.button("Показать выбранную статью").clicked()
                {
                    self.details_open = true;
                }
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Статья или документ")
                        .desired_width(f32::INFINITY),
                );
                *changed |= search.changed();
                if !*changed
                    && search.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && let Some(first) = self.results.first()
                {
                    self.selected = Some(first.article.clone());
                    self.details_open = true;
                }
                if find {
                    search.request_focus();
                }
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("compact_document")
                        .width(ui.available_width())
                        .truncate()
                        .selected_text(
                            self.documents
                                .iter()
                                .find(|doc| Some(doc.id.as_str()) == self.document.as_deref())
                                .map_or("Все документы", |doc| doc.short.as_str()),
                        )
                        .show_ui(ui, |ui| {
                            *changed |= ui
                                .selectable_value(&mut self.document, None, "Все документы")
                                .changed();
                            for doc in &self.documents {
                                *changed |= ui
                                    .selectable_value(
                                        &mut self.document,
                                        Some(doc.id.clone()),
                                        &doc.title,
                                    )
                                    .changed();
                            }
                        });
                });
                ui.collapsing("Быстрый поиск", |ui| {
                    if let Some(org) = organization(&self.profiles[self.active].organization) {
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
                                    *changed = true;
                                }
                            }
                        });
                    } else {
                        ui.label("Выберите организацию в профиле.");
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Категория");
                    *changed |= ui
                        .selectable_value(&mut self.category, String::new(), "Все")
                        .changed();
                    *changed |= ui
                        .selectable_value(&mut self.category, "RP".into(), "RP")
                        .changed();
                    *changed |= ui
                        .selectable_value(&mut self.category, "OOC".into(), "OOC")
                        .changed();
                    *changed |= ui
                        .checkbox(&mut self.has_punishment, "Есть санкция в источнике")
                        .changed();
                });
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
                if self.results.is_empty() && !self.searching && self.search_due.is_none() {
                    ui.label("Нет результатов. Измените запрос или фильтры.");
                }
                egui::ScrollArea::vertical()
                    .id_salt(self.search_generation)
                    .max_height(ui.available_height().max(168.))
                    .show_rows(ui, theme::RESULT_HEIGHT, self.results.len(), |ui, range| {
                        for result in &self.results[range] {
                            let a = &result.article;
                            let label = format!("{} · {}", a.doc_short, a.num);
                            let active = self
                                .selected
                                .as_ref()
                                .is_some_and(|selected| selected.stable_id == a.stable_id);
                            if theme::result_row(ui, &label, &a.title, active).clicked() {
                                self.selected = Some(a.clone());
                                self.details_open = true;
                            }
                        }
                    });
            });
    }
}
impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "appearance", &self.appearance());
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self
            .window_requests
            .as_ref()
            .is_some_and(WindowRequests::take)
        {
            // The compositor owns focus and minimization, especially on Wayland.
            // If visibility is unknown, prefer requesting restore over hiding.
            let minimized = ctx.input(|input| input.viewport().minimized);
            if minimized == Some(false) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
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
        let find = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F));
        if find {
            self.section = Section::Laws;
            self.details_open = false;
        }
        let width = ctx.screen_rect().width();
        let saved_navigation =
            egui::containers::panel::PanelState::load(ctx, egui::Id::new("navigation"))
                .map_or(200.0, |state| state.rect.width());
        if ctx.input(|input| input.key_pressed(egui::Key::F10)) {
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
        egui::TopBottomPanel::top("view_mode")
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.window_fill)
                    .inner_margin(8),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(if self.compact {
                            "Обычный · F10"
                        } else {
                            "Компакт · F10"
                        })
                        .on_hover_text("F10 работает только в активном окне приложения")
                        .clicked()
                    {
                        self.compact = !self.compact;
                        ctx.request_repaint();
                    }
                    if self.compact || window_settings::narrow_layout(width) {
                        let before = self.section;
                        egui::ComboBox::from_id_salt("compact_section")
                            .selected_text(self.section.label())
                            .show_ui(ui, |ui| {
                                for section in navigation::SECTIONS {
                                    ui.selectable_value(
                                        &mut self.section,
                                        section,
                                        section.label(),
                                    );
                                }
                            });
                        if self.section != before {
                            self.details_open = false;
                        }
                    } else {
                        ui.separator();
                        theme::secondary(ui, "Ctrl / Cmd + F   Поиск");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let name = &self.profiles[self.active].name;
                            ui.add(
                                egui::Label::new(if name.is_empty() {
                                    "Профиль без имени"
                                } else {
                                    name
                                })
                                .truncate(),
                            );
                        });
                    }
                });
            });
        let narrow = self.compact || window_settings::narrow_layout(width);
        if !narrow {
            egui::SidePanel::left(window_settings::navigation_id(
                narrow,
                width,
                saved_navigation,
            ))
            .resizable(true)
            .frame(theme::surface(ctx))
            .min_width(184.)
            .default_width(200.0)
            .max_width(window_settings::navigation_cap(width, narrow))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("RMRP Helper");
                    theme::secondary(ui, concat!(env!("CARGO_PKG_VERSION"), " Preview"));
                    ui.add_space(12.0);
                    for section in navigation::SECTIONS {
                        if navigation::row(ui, section, self.section == section).clicked() {
                            if self.section != section {
                                self.details_open = false;
                            }
                            self.section = section;
                        }
                    }
                });
            });
        }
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
                ui.spacing_mut().text_edit_width = ui.available_width().min(480.);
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
        if self.pending_settings.is_some() {
            egui::Window::new("Заменить текущие настройки?")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Текущие профили, избранное и шаблоны будут заменены. Сначала сохраните резервную копию.");
                    if ui.button("Отмена").clicked() {
                        self.pending_settings = None;
                    }
                    if ui.button("Заменить").clicked()
                        && let Some(settings) = self.pending_settings.take()
                    {
                            self.system_theme=settings.system_theme;
                            self.light = settings.light;
                            self.scale = settings.scale;
                            self.profiles = settings.profiles;
                            self.active = settings.active;
                            self.favorites = settings.favorites;
                            self.templates = settings.templates;
                            self.apply_theme(ctx);
                            ctx.set_zoom_factor(self.scale);
                            self.window_layout.merge_from(&settings.window_layout);
                            self.pending_window_apply = (settings.window_layout != window_settings::WindowLayout::default())
                                .then(|| window_settings::WindowRestore::new(settings.window_layout));
                            ctx.request_repaint();
                            self.settings_message = Some("Настройки импортированы.".into());
                    }
                });
        }
        if let Some(index) = self.confirm_delete_template {
            egui::Window::new("Удалить шаблон?")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Пользовательская отыгровка будет удалена.");
                    if ui.button("Отмена").clicked() {
                        self.confirm_delete_template = None;
                    }
                    if ui.button("Удалить").clicked() {
                        if index < self.templates.len() {
                            self.templates.remove(index);
                        }
                        self.confirm_delete_template = None;
                    }
                });
        }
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

struct LaunchError(String);

impl eframe::App for LaunchError {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Приложение не запущено");
            ui.label(&self.0);
            ui.label("Если приложение уже работает, вернитесь к его окну.");
        });
    }
}

fn instance_directory() -> Result<std::path::PathBuf, String> {
    let path = rmrp_data::default_database_path().map_err(|error| error.to_string())?;
    let dir = path.parent().ok_or("Каталог данных недоступен.")?;
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    Ok(dir.to_owned())
}

fn show_launch_error(error: String) -> eframe::Result {
    eframe::run_native(
        "RMRP-helper — ошибка запуска",
        eframe::NativeOptions::default(),
        Box::new(move |_| Ok(Box::new(LaunchError(error)))),
    )
}

/// Validate the packaged executable and its embedded database without opening
/// a window or touching any user's data directory.
fn self_check() -> Result<(), Box<dyn std::error::Error>> {
    let dataset = rmrp_data::Dataset::embedded()?;
    let mut db = Connection::open_in_memory()?;
    rmrp_data::import(&mut db, &dataset)?;
    let count: i64 = db.query_row("SELECT COUNT(*) FROM rmrp_articles", [], |row| row.get(0))?;
    if rmrp_data::documents(&db)?.len() != dataset.documents.len()
        || usize::try_from(count)? != dataset.articles.len()
        || rmrp_data::search_fts(&db, "полиция", None, 1)?.is_empty()
    {
        return Err("Проверка встроенной базы не пройдена".into());
    }
    println!(
        "RMRP-helper self-check: {} documents, {} articles",
        dataset.documents.len(),
        dataset.articles.len()
    );
    Ok(())
}

fn main() -> eframe::Result {
    let argument = std::env::args().nth(1);
    match argument.as_deref() {
        Some("--version") => {
            println!("RMRP-helper {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some("--self-check") => {
            if let Err(error) = self_check() {
                eprintln!("Self-check failed: {error}");
                std::process::exit(1);
            }
            return Ok(());
        }
        _ => {}
    }
    let dir = match instance_directory() {
        Ok(dir) => dir,
        Err(error) => return show_launch_error(error),
    };
    let request_path = dir.join("window-toggle.request");
    let _guard = match rmrp_platform::SingleInstance::try_acquire(dir.join("instance.lock")) {
        Ok(guard) => guard,
        Err(rmrp_platform::SingleInstanceError::AlreadyRunning)
            if argument.as_deref() == Some("--toggle-window") =>
        {
            if let Err(error) = rmrp_platform::request_window_toggle(&request_path) {
                eprintln!("Window request failed: {error}");
                std::process::exit(1);
            }
            return Ok(());
        }
        Err(error) => return show_launch_error(error.to_string()),
    };
    // Discard requests left by a previous process; the new window is visible.
    let _ = rmrp_platform::consume_window_toggle(&request_path);
    eframe::run_native(
        // eframe derives the persistence directory from this legacy app id.
        "RMRP-helper 0.1.0 — Preview",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title(concat!(
                    "RMRP-helper ",
                    env!("CARGO_PKG_VERSION"),
                    " — Preview"
                ))
                .with_inner_size([1280., 760.]),
            ..Default::default()
        },
        Box::new(move |cc| Ok(Box::new(App::new(cc, request_path)))),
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
        assert!(!old.system_theme);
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
