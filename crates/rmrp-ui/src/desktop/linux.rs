use super::*;
use ksni::blocking::TrayMethods;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use x11rb::{
    connection::Connection,
    protocol::{
        Event,
        xproto::{ConnectionExt, GrabMode, ModMask},
    },
};

pub(super) struct TrayItem(Sink, Arc<AtomicBool>);
impl ksni::Tray for TrayItem {
    fn id(&self) -> String {
        "rmrp-helper".into()
    }
    fn title(&self) -> String {
        "RMRP Helper".into()
    }
    fn icon_name(&self) -> String {
        "accessories-dictionary".into()
    }
    fn activate(&mut self, _: i32, _: i32) {
        self.0.send(Action::Toggle);
    }
    fn watcher_online(&self) {
        self.1.store(true, Ordering::Release);
        self.0.1.request_repaint();
    }
    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        self.1.store(false, Ordering::Release);
        self.0.1.request_repaint();
        true
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        [
            ("Показать", Action::Show),
            ("Свернуть", Action::Hide),
            ("Завершить", Action::Quit),
        ]
        .into_iter()
        .map(|(label, event)| {
            ksni::menu::StandardItem {
                label: label.into(),
                activate: Box::new(move |this: &mut Self| this.0.send(event)),
                ..Default::default()
            }
            .into()
        })
        .collect()
    }
}
pub(super) struct Tray(ksni::blocking::Handle<TrayItem>, Arc<AtomicBool>);
impl Drop for Tray {
    fn drop(&mut self) {
        self.0.shutdown().wait();
    }
}
pub(super) fn available(t: &Tray) -> bool {
    !t.0.is_closed() && t.1.load(Ordering::Acquire)
}
pub(super) fn tray(sink: Sink) -> Option<Tray> {
    std::env::var_os("DBUS_SESSION_BUS_ADDRESS")?;
    let online = Arc::new(AtomicBool::new(true));
    TrayItem(sink, online.clone())
        .spawn()
        .ok()
        .map(|h| Tray(h, online))
}
pub(super) struct Key(mpsc::Sender<()>, Option<thread::JoinHandle<()>>);
impl Drop for Key {
    fn drop(&mut self) {
        let _ = self.0.send(());
        if let Some(h) = self.1.take() {
            let _ = h.join();
        }
    }
}
fn wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
        || std::env::var_os("WAYLAND_SOCKET").is_some()
        || std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v.eq_ignore_ascii_case("wayland"))
}
pub(super) fn register(shortcut: Shortcut, sink: Sink) -> Result<Key, String> {
    if wayland() {
        return Err("Wayland: назначьте в настройках системы команду запуска с --toggle-window. Композитор управляет фокусом.".into());
    }
    let sym = match shortcut {
        Shortcut::F8 => 0xffc5,
        Shortcut::F9 => 0xffc6,
        Shortcut::F10 => 0xffc7,
        Shortcut::F11 => 0xffc8,
        Shortcut::F12 => 0xffc9,
        Shortcut::Off => return Err("Отключено".into()),
    };
    let unavailable = |_| "Глобальные клавиши X11 недоступны.".to_string();
    let (conn, screen) = x11rb::connect(None).map_err(unavailable)?;
    let setup = conn.setup();
    let root = setup.roots[screen].root;
    let first = setup.min_keycode;
    let mapping = conn
        .get_keyboard_mapping(first, setup.max_keycode - first + 1)
        .map_err(|e| e.to_string())?
        .reply()
        .map_err(|e| e.to_string())?;
    let index = mapping
        .keysyms
        .chunks(mapping.keysyms_per_keycode as usize)
        .position(|k| k[0] == sym)
        .ok_or("Клавиша отсутствует в раскладке X11")?;
    let code = first + index as u8;
    // Register exactly one function key, with the usual Caps Lock/Num Lock variants.
    for mask in [
        ModMask::default(),
        ModMask::LOCK,
        ModMask::M2,
        ModMask::LOCK | ModMask::M2,
    ] {
        conn.grab_key(false, root, mask, code, GrabMode::ASYNC, GrabMode::ASYNC)
            .map_err(|e| e.to_string())?
            .check()
            .map_err(|_| {
                format!(
                    "{} занята или отклонена X11. Выберите другую клавишу.",
                    shortcut.label()
                )
            })?;
    }
    let (tx, rx) = mpsc::channel();
    let handle = thread::Builder::new()
        .name("rmrp-shortcut".into())
        .spawn(move || {
            let mut down = false;
            let mut released = None;
            while let Err(mpsc::RecvTimeoutError::Timeout) =
                rx.recv_timeout(Duration::from_millis(45))
            {
                loop {
                    match conn.poll_for_event() {
                        Ok(Some(Event::KeyPress(e))) if e.detail == code => {
                            if !down && released != Some(e.time) {
                                sink.send(Action::Toggle);
                            }
                            down = true;
                        }
                        Ok(Some(Event::KeyRelease(e))) if e.detail == code => {
                            released = Some(e.time);
                            down = false;
                        }
                        Ok(Some(_)) => {}
                        Ok(None) => break,
                        Err(_) => return,
                    }
                }
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(Key(tx, Some(handle)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires isolated Xvfb without session bus"]
    fn x11_conflict_change_disable_and_missing_tray() {
        let ctx = egui::Context::default();
        let mut first = Desktop::new(&ctx, Shortcut::F10);
        assert!(first.global_f10());
        assert!(first.tray.is_none());
        first.reconnect();
        assert!(first.global_f10());
        let mut second = Desktop::new(&ctx, Shortcut::F10);
        assert!(second.error.is_some() && !second.global_f10());
        first.configure(Shortcut::F9);
        assert!(first.key.is_some());
        second.configure(Shortcut::F10);
        assert!(second.global_f10());
        first.configure(Shortcut::Off);
        assert!(first.key.is_none());
        second.configure(Shortcut::F9);
        assert!(second.key.is_some());
    }
}
