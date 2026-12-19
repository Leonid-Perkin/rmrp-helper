use super::*;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey},
};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem},
};

pub(super) struct Key(GlobalHotKeyManager, HotKey);
impl Drop for Key {
    fn drop(&mut self) {
        let _ = self.0.unregister(self.1);
    }
}
pub(super) fn register(shortcut: Shortcut, sink: Sink) -> Result<Key, String> {
    let code = match shortcut {
        Shortcut::F8 => Code::F8,
        Shortcut::F9 => Code::F9,
        Shortcut::F10 => Code::F10,
        Shortcut::F11 => Code::F11,
        Shortcut::F12 => Code::F12,
        Shortcut::Off => return Err("Отключено".into()),
    };
    let manager =
        GlobalHotKeyManager::new().map_err(|e| format!("Служба сочетаний недоступна: {e}"))?;
    let key = HotKey::new(None, code);
    manager
        .register(key)
        .map_err(|e| format!("Клавиша занята или регистрация запрещена: {e}"))?;
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            sink.send(Action::Toggle);
        }
    }));
    Ok(Key(manager, key))
}
pub(super) type Tray = TrayIcon;
pub(super) fn available(_: &Tray) -> bool {
    true
}
pub(super) fn tray(sink: Sink) -> Option<Tray> {
    let menu = Menu::new();
    for (id, label) in [
        ("show", "Показать"),
        ("hide", "Свернуть"),
        ("exit", "Завершить"),
    ] {
        menu.append(&MenuItem::with_id(id, label, true, None))
            .ok()?;
    }
    let mut rgba = Vec::new();
    for y in 0..32 {
        for x in 0..32 {
            let gold = (6..26).contains(&x) && [7, 8, 15, 16, 23, 24].contains(&y);
            rgba.extend_from_slice(if gold {
                &[228, 186, 108, 255]
            } else {
                &[25, 29, 36, 255]
            });
        }
    }
    let icon = Icon::from_rgba(rgba, 32, 32).ok()?;
    let tray = TrayIconBuilder::new()
        .with_tooltip("RMRP Helper")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .build()
        .ok()?;
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| match e.id.0.as_str() {
        "show" => sink.send(Action::Show),
        "hide" => sink.send(Action::Hide),
        "exit" => sink.send(Action::Quit),
        _ => {}
    }));
    Some(tray)
}
