use rmrp_core::{CharacterProfile, ProfileField, Template, TemplatePart};
use serde::{Deserialize, Serialize};
const LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct UserTemplate {
    pub title: String,
    pub category: String,
    pub text: String,
    pub favorite: bool,
}

pub fn import(path: &str) -> Result<Vec<UserTemplate>, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err("Файл больше 4 МиБ.".into());
    }
    let templates: Vec<UserTemplate> =
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    validate(&templates)?;
    Ok(templates)
}

fn validate(templates: &[UserTemplate]) -> Result<(), String> {
    if templates.len() > 1000
        || templates.iter().any(|item| {
            item.title.len() > 2048 || item.category.len() > 2048 || item.text.len() > 65536
        })
    {
        return Err("Превышен допустимый размер шаблонов.".into());
    }
    Ok(())
}

pub fn export(path: &str, templates: &[UserTemplate]) -> Result<(), String> {
    use std::io::Write;
    validate(templates)?;
    let bytes = serde_json::to_vec_pretty(templates).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > LIMIT {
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

/// Placeholders are parsed only from the template, never from profile values.
pub fn render(text: &str, profile: &CharacterProfile) -> Result<String, String> {
    let mut parts = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        if rest[..start].contains('}') {
            return Err("Лишний символ «}».".into());
        }
        parts.push(TemplatePart::Text(rest[..start].to_owned()));
        let tail = &rest[start + 1..];
        let end = tail.find('}').ok_or("Незакрытый заполнитель «{».")?;
        let field = match &tail[..end] {
            "имя" => ProfileField::Name,
            "организация" => ProfileField::Organization,
            "должность" => ProfileField::Role,
            "звание" => ProfileField::Rank,
            "жетон" => ProfileField::Badge,
            "статик" => ProfileField::StaticId,
            unknown => return Err(format!("Неизвестный заполнитель: {{{unknown}}}")),
        };
        parts.push(TemplatePart::Field(field));
        rest = &tail[end + 1..];
    }
    if rest.contains('}') {
        return Err("Лишний символ «}».".into());
    }
    parts.push(TemplatePart::Text(rest.to_owned()));
    Template { parts }.render(profile).map_err(|missing| {
        let fields = missing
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
        format!("Заполните поля профиля: {fields}.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_values_are_not_reinterpreted() {
        let profile = CharacterProfile {
            name: Some("{звание}".into()),
            rank: Some("майор".into()),
            ..Default::default()
        };
        assert_eq!(
            render("{имя}, {звание}", &profile).unwrap(),
            "{звание}, майор"
        );
        assert!(render("{жетон}", &profile).is_err());
        assert!(render("{ошибка}", &profile).is_err());
        assert!(render("{имя", &profile).is_err());
        assert!(render("ошибка}", &profile).is_err());
    }

    #[test]
    fn templates_export_and_import_without_overwriting() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "rmrp-templates-{}-{unique}.json",
            std::process::id()
        ));
        let filename = path.to_str().unwrap();
        let original = vec![UserTemplate {
            title: "Доклад".into(),
            text: "/me {имя}".into(),
            ..Default::default()
        }];
        export(filename, &original).unwrap();
        assert!(export(filename, &[]).is_err());
        let restored = import(filename).unwrap();
        assert_eq!(restored[0].text, original[0].text);
        std::fs::write(&path, "не JSON").unwrap();
        assert!(import(filename).is_err());
        std::fs::remove_file(&path).unwrap();

        let oversized = vec![UserTemplate {
            text: "x".repeat(65_537),
            ..Default::default()
        }];
        assert!(export(filename, &oversized).is_err());
        assert!(!std::path::Path::new(filename).exists());
    }

    #[test]
    fn copying_rendered_text_emits_exact_egui_clipboard_command() {
        let profile = CharacterProfile {
            name: Some("Иван".into()),
            ..Default::default()
        };
        let rendered = render("/me представился: {имя}", &profile).unwrap();
        let ctx = eframe::egui::Context::default();
        let output = ctx.run(eframe::egui::RawInput::default(), |ctx| {
            ctx.copy_text(rendered.clone());
        });
        assert!(output.platform_output.commands.iter().any(|command| {
            matches!(command, eframe::egui::OutputCommand::CopyText(text) if text == "/me представился: Иван")
        }));
    }
}
