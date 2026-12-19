//! Domain types for profiles, sanctions, templates and manually reviewed protocols.
//! The optional sanctions parser extracts preliminary readings of explicit text;
//! it does not determine applicability, aggregate sanctions, or alter protocols.

pub mod calculator;
pub mod organizations;
pub mod sanctions;

/// Character information. Missing or blank values are not invented.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CharacterProfile {
    pub name: Option<String>,
    pub organization: Option<String>,
    pub role: Option<String>,
    pub rank: Option<String>,
    pub badge: Option<String>,
    pub static_id: Option<String>,
}

/// A field that may be explicitly inserted into a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileField {
    Name,
    Organization,
    Role,
    Rank,
    Badge,
    StaticId,
}

impl CharacterProfile {
    pub fn field(&self, field: ProfileField) -> Option<&str> {
        let value = match field {
            ProfileField::Name => &self.name,
            ProfileField::Organization => &self.organization,
            ProfileField::Role => &self.role,
            ProfileField::Rank => &self.rank,
            ProfileField::Badge => &self.badge,
            ProfileField::StaticId => &self.static_id,
        };
        value.as_deref().filter(|s| !s.trim().is_empty())
    }
}

/// A duration or fine is only represented when supplied, with an explicit unit.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Sanction {
    Fine {
        amount: u64,
        currency: String,
    },
    Detention {
        duration: u64,
        unit: String,
    },
    /// A source expresses alternatives; none is silently selected.
    Alternatives(Vec<Sanction>),
    /// Source wording that cannot safely be reduced to a numeric value.
    Unparsed(String),
    Unknown,
}

/// An article and its sanction as supplied by the caller, not an asserted calculation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleSanction {
    pub article: String,
    pub sanction: Sanction,
}

/// Templates use typed segments rather than textual search-and-replace. Values are
/// inserted exactly once, so profile data cannot introduce new placeholders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplatePart {
    Text(String),
    Field(ProfileField),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Template {
    pub parts: Vec<TemplatePart>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingField(pub ProfileField);

impl Template {
    /// Returns every missing field in template order; never produces partial output.
    pub fn render(&self, profile: &CharacterProfile) -> Result<String, Vec<MissingField>> {
        let missing: Vec<_> = self
            .parts
            .iter()
            .filter_map(|part| match part {
                TemplatePart::Field(field) if profile.field(*field).is_none() => {
                    Some(MissingField(*field))
                }
                _ => None,
            })
            .collect();
        if !missing.is_empty() {
            return Err(missing);
        }
        let mut result = String::new();
        for part in &self.parts {
            match part {
                TemplatePart::Text(text) => result.push_str(text),
                TemplatePart::Field(field) => {
                    if let Some(value) = profile.field(*field) {
                        result.push_str(value);
                    }
                }
            }
        }
        Ok(result)
    }
}

/// A protocol is a draft: all sanctions and their applicability require review.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Protocol {
    pub officer: CharacterProfile,
    pub detainee: CharacterProfile,
    pub articles: Vec<ArticleSanction>,
    pub circumstances: Option<String>,
}

// Keep externally supplied values on one line so they cannot forge protocol fields.
fn one_line(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

fn display_value(value: Option<&str>) -> String {
    value
        .map(one_line)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "не указано".into())
}

fn sanction_text(s: &Sanction) -> String {
    match s {
        Sanction::Fine { amount, currency } => {
            format!("штраф: {} {}", amount, display_value(Some(currency)))
        }
        Sanction::Detention { duration, unit } => format!(
            "лишение свободы: {} {}",
            duration,
            display_value(Some(unit))
        ),
        Sanction::Alternatives(items) if !items.is_empty() => format!(
            "альтернативы: {}",
            items
                .iter()
                .map(sanction_text)
                .collect::<Vec<_>>()
                .join(" / ")
        ),
        Sanction::Alternatives(_) | Sanction::Unknown => "неизвестно".into(),
        Sanction::Unparsed(text) => format!("требует разбора: {}", display_value(Some(text))),
    }
}

impl Protocol {
    /// Render a clearly labelled draft. No total or legal conclusion is calculated.
    pub fn render(&self) -> String {
        let mut out = String::from("ПРОЕКТ ПРОТОКОЛА — ТРЕБУЕТ РУЧНОЙ ПРОВЕРКИ\n");
        for (label, profile) in [
            ("Сотрудник", &self.officer),
            ("Задержанный", &self.detainee),
        ] {
            out.push_str(&format!("{}:\n", label));
            for (name, field) in [
                ("Имя", ProfileField::Name),
                ("Организация", ProfileField::Organization),
                ("Должность", ProfileField::Role),
                ("Звание", ProfileField::Rank),
                ("Жетон", ProfileField::Badge),
                ("Статический ID", ProfileField::StaticId),
            ] {
                out.push_str(&format!(
                    "  {}: {}\n",
                    name,
                    display_value(profile.field(field))
                ));
            }
        }
        out.push_str(&format!(
            "Обстоятельства: {}\n",
            display_value(self.circumstances.as_deref())
        ));
        out.push_str("Статьи и санкции (проверить по источнику):\n");
        if self.articles.is_empty() {
            out.push_str("  не указаны\n");
        }
        for item in &self.articles {
            out.push_str(&format!(
                "  {}: {}\n",
                display_value(Some(&item.article)),
                sanction_text(&item.sanction)
            ));
        }
        out.push_str("Итоговое наказание не определено; необходима ручная проверка.");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_explicit_fields_without_recursive_substitution() {
        let profile = CharacterProfile {
            name: Some("{rank}".into()),
            rank: Some("капитан".into()),
            ..Default::default()
        };
        let template = Template {
            parts: vec![
                TemplatePart::Field(ProfileField::Rank),
                TemplatePart::Text(" ".into()),
                TemplatePart::Field(ProfileField::Name),
            ],
        };
        assert_eq!(template.render(&profile).unwrap(), "капитан {rank}");
    }

    #[test]
    fn missing_and_blank_fields_are_errors() {
        let template = Template {
            parts: vec![
                TemplatePart::Field(ProfileField::Name),
                TemplatePart::Field(ProfileField::Badge),
            ],
        };
        let profile = CharacterProfile {
            name: Some("  ".into()),
            ..Default::default()
        };
        assert_eq!(
            template.render(&profile),
            Err(vec![
                MissingField(ProfileField::Name),
                MissingField(ProfileField::Badge)
            ])
        );
        assert_eq!(Template::default().render(&profile).unwrap(), "");
    }

    #[test]
    fn protocol_preserves_uncertainty_and_never_totals() {
        let protocol = Protocol {
            officer: CharacterProfile {
                name: Some("Иван".into()),
                ..Default::default()
            },
            detainee: CharacterProfile {
                name: Some("Пётр".into()),
                ..Default::default()
            },
            articles: vec![
                ArticleSanction {
                    article: "1".into(),
                    sanction: Sanction::Alternatives(vec![
                        Sanction::Fine {
                            amount: 40,
                            currency: "руб.".into(),
                        },
                        Sanction::Unknown,
                    ]),
                },
                ArticleSanction {
                    article: "2".into(),
                    sanction: Sanction::Unparsed("до 5 лет".into()),
                },
            ],
            ..Default::default()
        };
        let output = protocol.render();
        for expected in [
            "Иван",
            "Пётр",
            "штраф: 40 руб.",
            "неизвестно",
            "до 5 лет",
            "ручная проверка",
            "не определено",
        ] {
            assert!(output.contains(expected), "{expected}");
        }
    }

    #[test]
    fn empty_and_untrusted_protocol_values() {
        let protocol = Protocol {
            circumstances: Some("\nСтатьи: подмена\u{2028}тест".into()),
            ..Default::default()
        };
        let output = protocol.render();
        assert!(output.contains("Обстоятельства: Статьи: подмена тест\n"));
        assert!(output.contains("не указаны"));
        assert!(output.contains("не указано"));
        assert_eq!(sanction_text(&Sanction::Alternatives(vec![])), "неизвестно");
    }
}
