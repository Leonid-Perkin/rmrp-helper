use super::*;
#[derive(Deserialize, Serialize)]
#[serde(default)]
pub(super) struct Appearance {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) reviews: Vec<catalog::Review>,
    pub(super) shortcut: crate::desktop::Shortcut,
    pub(super) dense: bool,
    pub(super) system_theme: bool,
    pub(super) light: bool,
    pub(super) scale: f32,
    pub(super) profiles: Vec<UserProfile>,
    pub(super) active: usize,
    pub(super) favorites: Vec<Favorite>,
    pub(super) templates: Vec<user_templates::UserTemplate>,
    pub(super) window_layout: window_settings::WindowLayout,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            reviews: vec![],
            shortcut: Default::default(),
            dense: false,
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
pub(super) struct SettingsArchive {
    pub(super) format: String,
    pub(super) version: u32,
    pub(super) settings: Appearance,
}

pub(super) fn validate_settings(settings: &Appearance) -> Result<(), String> {
    if !settings.scale.is_finite()
        || !(0.75..=2.0).contains(&settings.scale)
        || settings.profiles.is_empty()
        || settings.active >= settings.profiles.len()
        || !settings.window_layout.valid()
    {
        return Err("Некорректные настройки масштаба, окна или профиля.".into());
    }
    catalog::validate(&settings.reviews)
}

pub(super) fn read_settings(path: &str) -> Result<Appearance, String> {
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
    if archive.format != "rmrp-helper-settings"
        || !matches!(archive.version, 1 | 2)
        || (archive.version == 1 && !archive.settings.reviews.is_empty())
    {
        return Err("Неподдерживаемый формат или версия файла.".into());
    }
    let settings = archive.settings;
    validate_settings(&settings)?;
    Ok(settings)
}

pub(super) fn write_settings(path: &str, settings: Appearance) -> Result<(), String> {
    use std::io::Write;
    validate_settings(&settings)?;
    let archive = SettingsArchive {
        format: "rmrp-helper-settings".into(),
        version: if settings.reviews.is_empty() { 1 } else { 2 },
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

pub(super) fn sanction_label(sanction: &Sanction) -> String {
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
pub(super) struct Favorite {
    pub(super) stable_id: String,
    pub(super) folder: String,
    pub(super) comment: String,
}

pub(super) fn toggle_favorite(favorites: &mut Vec<Favorite>, stable_id: &str) {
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

pub(super) fn import_favorites(path: &str, favorites: &mut Vec<Favorite>) -> Result<usize, String> {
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

pub(super) fn validate_favorites(favorites: &[Favorite]) -> Result<(), String> {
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

pub(super) fn export_favorites(path: &str, favorites: &[Favorite]) -> Result<(), String> {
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
pub(super) struct UserProfile {
    pub(super) name: String,
    pub(super) organization: String,
    pub(super) static_id: String,
    pub(super) badge: String,
    pub(super) rank: String,
    pub(super) role: String,
}

impl UserProfile {
    pub(super) fn character(&self) -> CharacterProfile {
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
