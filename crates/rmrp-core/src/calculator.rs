//! Manual selection and review of articles. No combined penalty or bail is inferred.

use crate::{sanctions, ArticleSanction, CharacterProfile, Protocol, Sanction};

/// A selected source record. `id` is the stable dataset ID, not its display title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedArticle {
    id: String,
    pub article: String,
    /// Full source text, preserved verbatim; it is not automatically parsed.
    pub source: String,
    /// Explicit human input, including unresolved alternatives when appropriate.
    pub manual_sanction: Option<Sanction>,
    pub explanation: Option<String>,
}

impl SelectedArticle {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn new(
        id: impl Into<String>,
        article: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            article: article.into(),
            source: source.into(),
            manual_sanction: None,
            explanation: None,
        }
    }

    /// Parse only a clause manually isolated by the caller, never the whole article
    /// or a shortened dataset punishment field. The preview is not applied.
    pub fn preview_clause<'a>(&self, clause: &'a str) -> sanctions::SanctionPreview<'a> {
        sanctions::parse_sanction(clause)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddArticleError {
    EmptyId,
    DuplicateId,
}

/// Insertion order is retained; distinct IDs may have the same title.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Calculator {
    articles: Vec<SelectedArticle>,
}

impl Calculator {
    pub fn articles(&self) -> &[SelectedArticle] {
        &self.articles
    }

    pub fn add(&mut self, article: SelectedArticle) -> Result<(), AddArticleError> {
        if article.id.trim().is_empty() {
            return Err(AddArticleError::EmptyId);
        }
        if self.articles.iter().any(|item| item.id == article.id) {
            return Err(AddArticleError::DuplicateId);
        }
        self.articles.push(article);
        Ok(())
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut SelectedArticle> {
        self.articles.iter_mut().find(|item| item.id == id)
    }

    pub fn remove(&mut self, id: &str) -> Option<SelectedArticle> {
        let index = self.articles.iter().position(|item| item.id == id)?;
        Some(self.articles.remove(index))
    }

    /// Build a draft with only manually supplied sanctions; previews never become
    /// conclusions implicitly. Source and explanations remain available on entries.
    pub fn protocol(
        &self,
        officer: CharacterProfile,
        detainee: CharacterProfile,
        circumstances: Option<String>,
    ) -> Protocol {
        Protocol {
            officer,
            detainee,
            circumstances,
            articles: self
                .articles
                .iter()
                .map(|item| ArticleSanction {
                    article: item.article.clone(),
                    sanction: item.manual_sanction.clone().unwrap_or(Sanction::Unknown),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_is_keyed_by_id_and_preserves_order() {
        let mut c = Calculator::default();
        assert_eq!(
            c.add(SelectedArticle::new(" ", "x", "")),
            Err(AddArticleError::EmptyId)
        );
        c.add(SelectedArticle::new("uk_39", "39", "источник"))
            .unwrap();
        c.add(SelectedArticle::new("other_39", "39", "другой"))
            .unwrap();
        assert_eq!(
            c.add(SelectedArticle::new("uk_39", "новый", "")),
            Err(AddArticleError::DuplicateId)
        );
        assert_eq!(c.remove("absent"), None);
        assert_eq!(c.remove("uk_39").unwrap().source, "источник");
        assert_eq!(c.articles()[0].id, "other_39");
        c.add(SelectedArticle::new("uk_39", "39", "снова")).unwrap();
        assert_eq!(c.articles()[1].id, "uk_39");
    }

    #[test]
    fn preview_is_not_a_manual_selection_and_stars_are_not_years() {
        let mut c = Calculator::default();
        let source = "Угроза — наказывается лишением свободы на срок четырех лет (СПРП «★★★»).";
        c.add(SelectedArticle::new("uk_rf_39", "39", source))
            .unwrap();
        let entry = &c.articles()[0];
        assert_eq!(entry.source, source);
        assert_eq!(
            entry
                .preview_clause("наказывается лишением свободы на срок четырех лет (СПРП «★★★»).")
                .sanction,
            Sanction::Detention {
                duration: 4,
                unit: "лет".into()
            }
        );
        assert!(matches!(
            entry.preview_clause("(СПРП «★★★»)").sanction,
            Sanction::Unparsed(_)
        ));
        let draft = c.protocol(Default::default(), Default::default(), None);
        assert_eq!(draft.articles[0].sanction, Sanction::Unknown);
        assert!(draft.render().contains("ручная проверка"));
    }

    #[test]
    fn alternatives_uncertainty_and_manual_notes_are_preserved() {
        let mut c = Calculator::default();
        c.add(SelectedArticle::new("uk_rf_43", "43", "полный текст"))
            .unwrap();
        let entry = c.get_mut("uk_rf_43").unwrap();
        let clause = "штраф 20000 рублей или лишение свободы на срок трех лет";
        let alternatives = entry.preview_clause(clause).sanction;
        assert!(matches!(alternatives, Sanction::Alternatives(ref xs) if xs.len() == 2));
        entry.manual_sanction = Some(alternatives.clone());
        entry.explanation = Some("Проверить часть статьи".into());
        c.add(SelectedArticle::new("range", "77.3", "от трёх до семи лет"))
            .unwrap();
        assert_eq!(
            c.get_mut("uk_rf_43").unwrap().explanation.as_deref(),
            Some("Проверить часть статьи")
        );
        let draft = c.protocol(Default::default(), Default::default(), None);
        assert_eq!(draft.articles[0].sanction, alternatives);
        assert_eq!(draft.articles[1].sanction, Sanction::Unknown);
        let text = draft.render();
        assert!(text.contains("альтернативы"));
        assert!(text.contains("неизвестно"));
        assert!(text.contains("не определено"));
        assert!(!text.contains("залог"));
    }
}
