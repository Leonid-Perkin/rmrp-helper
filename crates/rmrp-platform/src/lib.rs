//! Ограниченные интеграции с операционной системой.
//!
//! Блокировка экземпляра и простая кооперативная доставка запроса окна.
//! Системный трей и нативная регистрация глобальных клавиш не реализованы.

use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

/// Удерживает системную блокировку файла до своего уничтожения или завершения
/// процесса, в том числе аварийного.
///
/// Все экземпляры приложения должны использовать один и тот же путь в
/// защищённом от записи другими пользователями каталоге. Каталог должен уже
/// существовать. Файл намеренно не удаляется: удаление позволило бы разным
/// процессам заблокировать разные файлы с одним именем. Не размещайте его в
/// ненадёжном общем каталоге и не меняйте файл, пока работает приложение.
///
/// Блокировка является кооперативной и зависит от поддержки файловой системой;
/// для сетевых файловых систем гарантии могут отличаться.
#[derive(Debug)]
pub struct SingleInstance {
    file: File,
}

/// Причина, по которой не удалось получить блокировку.
#[derive(Debug)]
pub enum SingleInstanceError {
    /// Другой держатель уже заблокировал файл.
    AlreadyRunning,
    /// Не удалось открыть или заблокировать файл.
    Io(io::Error),
}

impl std::fmt::Display for SingleInstanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyRunning => write!(f, "другой экземпляр уже удерживает блокировку"),
            Self::Io(error) => write!(f, "не удалось получить блокировку экземпляра: {error}"),
        }
    }
}

impl std::error::Error for SingleInstanceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::AlreadyRunning => None,
            Self::Io(error) => Some(error),
        }
    }
}

impl SingleInstance {
    /// Немедленно пытается получить блокировку, не дожидаясь другого процесса.
    /// Держите возвращённое значение живым всё время работы приложения.
    pub fn try_acquire(path: impl AsRef<Path>) -> Result<Self, SingleInstanceError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(SingleInstanceError::Io)?;
        match file.try_lock() {
            Ok(()) => Ok(Self { file }),
            Err(TryLockError::WouldBlock) => Err(SingleInstanceError::AlreadyRunning),
            Err(TryLockError::Error(error)) => Err(SingleInstanceError::Io(error)),
        }
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        // Release explicitly on a normal exit. In a multithreaded process on Unix,
        // a concurrently spawned child can briefly inherit the open descriptor
        // before exec closes it; closing only our descriptor can delay release.
        // On abrupt process exit the OS still closes the descriptors.
        let _ = self.file.unlock();
    }
}

/// A coalescing, payload-free request in the application's private data directory.
/// No executable instructions, network listener, or external file contents are read.
pub fn request_window_toggle(path: &Path) -> io::Result<()> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}

/// Consume one pending request. Never read or follow the request file.
pub fn consume_window_toggle(path: &Path) -> io::Result<bool> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Глобальная горячая клавиша пока недоступна на всех платформах.
pub fn hotkey_status() -> &'static str {
    if cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some() {
        "В GNOME можно назначить сочетание на запуск приложения с --toggle-window; оконная среда решает, разрешено ли восстановление фокуса."
    } else {
        "Нативная глобальная клавиша не реализована; доступен внешний вызов --toggle-window."
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_path() -> std::path::PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "rmrp-platform-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn window_requests_coalesce_and_can_be_consumed() {
        let path = test_path();
        assert!(!consume_window_toggle(&path).unwrap());
        request_window_toggle(&path).unwrap();
        request_window_toggle(&path).unwrap();
        assert!(consume_window_toggle(&path).unwrap());
        assert!(!consume_window_toggle(&path).unwrap());
        request_window_toggle(&path).unwrap();
        assert!(consume_window_toggle(&path).unwrap());
    }

    #[test]
    fn lock_conflicts_and_releases() {
        let path = test_path();
        let guard = SingleInstance::try_acquire(&path).unwrap();
        assert!(matches!(
            SingleInstance::try_acquire(&path),
            Err(SingleInstanceError::AlreadyRunning)
        ));
        drop(guard);
        drop(SingleInstance::try_acquire(&path).unwrap());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn reports_open_failure() {
        let path = test_path().join("missing").join("lock");
        let error = SingleInstance::try_acquire(path).unwrap_err();
        assert!(matches!(error, SingleInstanceError::Io(_)));
        assert!(std::error::Error::source(&error).is_some());
    }

    // The child exits without dropping its guard, mimicking abrupt process exit.
    #[test]
    fn child_abrupt_exit() {
        if let Some(path) = std::env::var_os("RMRP_TEST_CHILD_LOCK") {
            let _guard = SingleInstance::try_acquire(path).unwrap();
            std::process::exit(0);
        }
    }

    #[test]
    fn releases_after_process_exit() {
        let path = test_path();
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::child_abrupt_exit"])
            .env("RMRP_TEST_CHILD_LOCK", &path)
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
        drop(SingleInstance::try_acquire(&path).unwrap());
        std::fs::remove_file(path).unwrap();
    }
}
