//! Ограниченные интеграции с операционной системой.
//!
//! Блокировка единственного экземпляра не активирует окно уже запущенного
//! процесса и не предоставляет трей или глобальные горячие клавиши.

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
    _file: File,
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
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(SingleInstanceError::AlreadyRunning),
            Err(TryLockError::Error(error)) => Err(SingleInstanceError::Io(error)),
        }
    }
}

/// Глобальная горячая клавиша пока недоступна на всех платформах.
pub fn hotkey_status() -> &'static str {
    if cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some() {
        "Глобальная клавиша пока не реализована. В GNOME можно настроить сочетание для запуска приложения."
    } else {
        "Глобальная горячая клавиша пока не реализована."
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_path() -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "rmrp-platform-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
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
