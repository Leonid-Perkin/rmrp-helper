mod app;
mod desktop;
mod search_worker;
mod theme;
mod user_templates;
mod window_settings;
use app::App;
use eframe::egui;
use rusqlite::Connection;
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
        Err(rmrp_platform::SingleInstanceError::AlreadyRunning) => {
            let request_path = if argument.as_deref() == Some("--toggle-window") {
                request_path
            } else {
                dir.join("window-show.request")
            };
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
    let _ = rmrp_platform::consume_window_toggle(&dir.join("window-show.request"));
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
