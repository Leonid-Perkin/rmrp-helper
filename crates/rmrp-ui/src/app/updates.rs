use super::*;
use semver::Version;
use std::sync::mpsc;

const ENDPOINT: &str =
    "https://api.github.com/repos/Leonid-Perkin/rmrp-helper/releases?per_page=100";
const SITE: &str = "https://github.com/Leonid-Perkin/rmrp-helper/releases";
const OFFLINE: &str = "Не удалось связаться с GitHub. Проверьте сеть и повторите позже.";
type Check = Result<Option<Version>, &'static str>;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

fn newest(bytes: &[u8], current: &Version, previews: bool) -> Check {
    let releases: Vec<Release> =
        serde_json::from_slice(bytes).map_err(|_| "GitHub вернул неожиданные данные.")?;
    let mut matched = false;
    let mut best = None;
    for item in releases {
        if item.draft {
            continue;
        }
        let Some(version) = item
            .tag_name
            .strip_prefix('v')
            .and_then(|tag| Version::parse(tag).ok())
        else {
            continue;
        };
        matched = true;
        if !previews && (item.prerelease || !version.pre.is_empty()) {
            continue;
        }
        if version.cmp_precedence(current).is_gt()
            && best
                .as_ref()
                .is_none_or(|v| version.cmp_precedence(v).is_gt())
        {
            best = Some(version);
        }
    }
    if !matched {
        return Err("Нет опубликованных версий с корректным номером.");
    }
    Ok(best)
}

fn check(fetch: impl FnOnce() -> Result<Vec<u8>, &'static str>, previews: bool) -> Check {
    newest(
        &fetch()?,
        &Version::parse(env!("CARGO_PKG_VERSION")).expect("Cargo version"),
        previews,
    )
}

fn fetch() -> Result<Vec<u8>, &'static str> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .https_only(true)
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .max_redirects(0)
        .build()
        .into();
    let mut response = agent
        .get(ENDPOINT)
        .header("User-Agent", "RMRP-Helper")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(403 | 429) => "GitHub ограничил запросы. Повторите позже.",
            ureq::Error::Timeout(_) => "Время ожидания GitHub истекло.",
            _ => OFFLINE,
        })?;
    if response.status() != 200 {
        return Err("Неожиданный ответ GitHub.");
    }
    response
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_vec()
        .map_err(|_| "Не удалось прочитать список релизов.")
}

#[derive(Default)]
pub(super) struct Updates {
    stable_only: bool,
    pending: Option<mpsc::Receiver<Check>>,
    result: Option<Check>,
}
impl Updates {
    pub(super) fn controls(&mut self, ui: &mut egui::Ui) {
        ui.strong("Обновления приложения");
        ui.label("Только по запросу. GitHub получит запрос списка релизов без данных профиля. Установка вручную.");
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(value) => {
                    self.result = Some(value);
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.result = Some(Err(OFFLINE));
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.label("Проверяем GitHub…");
                    return;
                }
            }
        }
        if ui
            .checkbox(&mut self.stable_only, "Только стабильные версии")
            .changed()
        {
            self.result = None;
        }
        if ui.button("Проверить обновления").clicked() {
            self.result = None;
            let (tx, rx) = mpsc::channel();
            let ctx = ui.ctx().clone();
            let previews = !self.stable_only;
            if std::thread::Builder::new()
                .name("release-check".into())
                .spawn(move || {
                    let _ = tx.send(check(fetch, previews));
                    ctx.request_repaint();
                })
                .is_ok()
            {
                self.pending = Some(rx);
            } else {
                self.result = Some(Err("Не удалось запустить проверку."));
            }
        }
        match &self.result {
            Some(Ok(Some(v))) => {
                ui.hyperlink_to(
                    format!("Открыть выпуск v{v} на GitHub"),
                    format!("{SITE}/tag/v{v}"),
                );
            }
            Some(Ok(None)) => {
                ui.label("Более новых версий в списке нет.");
            }
            Some(Err(e)) => {
                ui.label(*e);
                ui.hyperlink_to("Открыть GitHub Releases", SITE);
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE:&[u8]=br#"[{"tag_name":"v9.0.0","draft":true,"prerelease":false},{"tag_name":"v1.0.0-rc.2","draft":false,"prerelease":false},{"tag_name":"v0.10.0","draft":false,"prerelease":true},{"tag_name":"v0.9.0","draft":false,"prerelease":false},{"tag_name":"v0.9.0/evil","draft":false,"prerelease":false}]"#;
    #[test]
    fn release_channels_and_numeric_order() {
        let v = Version::new(0, 8, 0);
        assert_eq!(
            newest(SAMPLE, &v, true).unwrap().unwrap().to_string(),
            "1.0.0-rc.2"
        );
        assert_eq!(newest(SAMPLE, &v, false), Ok(Some(Version::new(0, 9, 0))));
        assert_eq!(newest(SAMPLE, &Version::new(1, 0, 0), true), Ok(None));
        assert_eq!(newest(SAMPLE, &Version::new(0, 9, 0), false), Ok(None));
    }
    #[test]
    fn offline_or_bad_json_never_means_current() {
        assert_eq!(check(|| Err(OFFLINE), true), Err(OFFLINE));
        assert!(check(|| Ok(b"{}".to_vec()), true).is_err());
        assert!(check(|| Ok(b"[]".to_vec()), false).is_err());
    }
    #[test]
    #[ignore = "explicit network request to official GitHub API"]
    fn public_releases() {
        check(fetch, true).unwrap();
    }
}
