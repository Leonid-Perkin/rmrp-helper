use eframe::egui;
use serde::{Deserialize, Serialize};
use std::sync::mpsc;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as backend;
#[cfg(any(target_os = "windows", target_os = "macos"))]
mod native;
#[cfg(any(target_os = "windows", target_os = "macos"))]
use native as backend;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shortcut {
    Off,
    F8,
    F9,
    #[default]
    F10,
    F11,
    F12,
}
impl Shortcut {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Выкл.",
            Self::F8 => "F8",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
            Self::F12 => "F12",
        }
    }
}
#[derive(Clone, Copy)]
pub enum Action {
    Show,
    Hide,
    Toggle,
    Quit,
}
#[derive(Clone)]
struct Sink(mpsc::Sender<Action>, egui::Context);
impl Sink {
    fn send(&self, event: Action) {
        if self.0.send(event).is_ok() {
            self.1.request_repaint();
        }
    }
}

pub struct Desktop {
    pub shortcut: Shortcut,
    key: Option<backend::Key>,
    tray: Option<backend::Tray>,
    error: Option<String>,
    events: mpsc::Receiver<Action>,
    sink: Sink,
}
impl Desktop {
    pub fn new(ctx: &egui::Context, shortcut: Shortcut) -> Self {
        let (tx, events) = mpsc::channel();
        let sink = Sink(tx, ctx.clone());
        let tray = backend::tray(sink.clone());
        let mut this = Self {
            shortcut,
            key: None,
            tray,
            error: None,
            events,
            sink,
        };
        this.configure(shortcut);
        this
    }
    pub fn configure(&mut self, shortcut: Shortcut) {
        self.shortcut = shortcut;
        self.key.take();
        self.error = None;
        if shortcut != Shortcut::Off {
            match backend::register(shortcut, self.sink.clone()) {
                Ok(key) => self.key = Some(key),
                Err(e) => self.error = Some(e),
            }
        }
    }
    pub fn reconnect(&mut self) {
        if self.key.is_some() {
            self.configure(self.shortcut);
        }
        if !self.tray.as_ref().is_some_and(backend::available) {
            self.tray.take();
            self.tray = backend::tray(self.sink.clone());
        }
    }
    pub fn global_f10(&self) -> bool {
        self.key.is_some() && self.shortcut == Shortcut::F10
    }
    pub fn controls(&mut self, ui: &mut egui::Ui) {
        ui.strong("Глобальная клавиша окна");
        let mut key = self.shortcut;
        ui.horizontal_wrapped(|ui| {
            for shortcut in [
                Shortcut::Off,
                Shortcut::F8,
                Shortcut::F9,
                Shortcut::F10,
                Shortcut::F11,
                Shortcut::F12,
            ] {
                ui.selectable_value(&mut key, shortcut, shortcut.label());
            }
        });
        if key != self.shortcut {
            self.configure(key);
        }
        if let Some(error) = &self.error {
            ui.label(error);
            if ui.button("Повторить регистрацию").clicked() {
                self.configure(key);
            }
        } else if self.key.is_some() {
            ui.label(format!(
                "{} зарегистрирована для сворачивания и восстановления.",
                key.label()
            ));
        } else {
            ui.label("Глобальная клавиша отключена.");
        }
        if self.tray.as_ref().is_some_and(backend::available) {
            ui.label("Трей зарегистрирован. Отображение зависит от системы.");
        } else {
            ui.label("Трей недоступен. Используйте панель задач или --toggle-window.");
        }
        if ui.button("Обновить клавишу и трей").clicked() {
            self.tray.take();
            self.configure(self.shortcut);
            self.tray = backend::tray(self.sink.clone());
        }
        if ui.button("Свернуть окно").clicked() {
            self.sink.send(Action::Hide);
        }
    }
    pub fn dispatch(&self, ctx: &egui::Context, external: Option<Action>) {
        for action in self.events.try_iter().chain(external) {
            if matches!(action, Action::Quit) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                break;
            }
            let hide = matches!(action, Action::Hide)
                || matches!(action, Action::Toggle)
                    && ctx.input(|i| i.viewport().minimized == Some(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(hide));
            if !hide {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
    }
}
