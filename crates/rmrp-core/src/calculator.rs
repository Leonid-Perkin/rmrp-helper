//! Manual selection and review of articles. No combined penalty or bail is inferred.

use crate::{sanctions, ArticleSanction, CharacterProfile, Protocol, Sanction};

/// A selected source record. `id` is the stable dataset ID, not its display title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedArticle {
    id: String,
    document_id: Option<String>,
    pub article: String,
    /// Full source text, preserved verbatim; it is not automatically parsed.
    pub source: String,
    /// Explicit human input, including unresolved alternatives when appropriate.
    pub manual_sanction: Option<Sanction>,
    pub explanation: Option<String>,
}

impl SelectedArticle {
    pub fn document_id(&self) -> &str {
        self.document_id.as_deref().unwrap_or_default()
    }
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
            document_id: None,
            article: article.into(),
            source: source.into(),
            manual_sanction: None,
            explanation: None,
        }
    }

    /// Identify the source document, rather than guessing it from the display title.
    pub fn with_document_id(mut self, id: impl Into<String>) -> Self {
        self.document_id = Some(id.into());
        self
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

/// Review status, not a combined punishment or a bail calculation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReviewCounts {
    pub numeric: usize,
    pub requires_interpretation: usize,
    pub unconfirmed: usize,
}

/// Narrow calculation under RMRP Criminal Code article 30.2. The caller must
/// confirm that the selected records represent distinct applicable crimes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetentionEstimate {
    pub sum_years: u64,
    pub capped_years: u64,
}

pub const CRIMINAL_CODE_URL: &str =
    "https://forum.rmrp.ru/threads/ugolovnyj-kodeks-rossijskoj-federacii.58209/";
pub const CONCURRENT_DETENTION_CAP_YEARS: u64 = 15;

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

    /// Count selections by review state without applying any legal rules.
    /// A human-confirmed literal clause still requires interpretation.
    pub fn review_counts(&self) -> ReviewCounts {
        let mut counts = ReviewCounts::default();
        for article in &self.articles {
            match &article.manual_sanction {
                Some(Sanction::Fine { .. } | Sanction::Detention { .. }) => {
                    counts.numeric += 1;
                }
                Some(Sanction::Unparsed(_) | Sanction::Alternatives(_)) => {
                    counts.requires_interpretation += 1;
                }
                Some(Sanction::Unknown) | None => counts.unconfirmed += 1,
            }
        }
        counts
    }

    /// Estimate only multiple explicit, manually reviewed year-based criminal
    /// detention terms. Do not mix administrative detention, fines, alternative
    /// sanctions, unconfirmed terms or unknown source documents.
    /// This does not decide whether article 30.2 is applicable or determine bail.
    pub fn concurrent_detention_estimate(&self) -> Option<DetentionEstimate> {
        if self.articles.len() < 2 {
            return None;
        }
        let mut sum_years = 0u64;
        for article in &self.articles {
            if article.document_id.as_deref() != Some("uk_rf") {
                return None;
            }
            match &article.manual_sanction {
                Some(Sanction::Detention { duration, unit })
                    if *duration > 0 && matches!(unit.as_str(), "год" | "года" | "лет") =>
                {
                    sum_years = sum_years.checked_add(*duration)?;
                }
                _ => return None,
            }
        }
        Some(DetentionEstimate {
            sum_years,
            capped_years: sum_years.min(CONCURRENT_DETENTION_CAP_YEARS),
        })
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

    fn detention_entry(id: &str, doc: &str, duration: u64, unit: &str) -> SelectedArticle {
        let mut entry = SelectedArticle::new(id, id, "источник").with_document_id(doc);
        entry.manual_sanction = Some(Sanction::Detention {
            duration,
            unit: unit.into(),
        });
        entry
    }

    #[test]
    fn concurrent_detention_caps_explicit_years_at_fifteen() {
        let mut c = Calculator::default();
        c.add(detention_entry("a", "uk_rf", 7, "лет")).unwrap();
        assert_eq!(c.concurrent_detention_estimate(), None);
        c.add(detention_entry("b", "uk_rf", 2, "года")).unwrap();
        assert_eq!(
            c.concurrent_detention_estimate(),
            Some(DetentionEstimate {
                sum_years: 9,
                capped_years: 9,
            })
        );
        c.add(detention_entry("c", "uk_rf", 10, "лет")).unwrap();
        assert_eq!(
            c.concurrent_detention_estimate(),
            Some(DetentionEstimate {
                sum_years: 19,
                capped_years: 15,
            })
        );
    }

    #[test]
    fn concurrent_detention_refuses_incomplete_or_mixed_inputs() {
        for invalid in [
            detention_entry("b", "koap_rf", 1, "год"),
            detention_entry("b", "", 1, "год"),
            detention_entry("b", "uk_rf", 1, "день"),
            detention_entry("b", "uk_rf", 0, "лет"),
            detention_entry("b", "uk_rf", u64::MAX, "лет"),
            SelectedArticle::new("b", "b", "источник").with_document_id("uk_rf"),
        ] {
            let mut c = Calculator::default();
            c.add(detention_entry("a", "uk_rf", 4, "года")).unwrap();
            c.add(invalid).unwrap();
            assert_eq!(c.concurrent_detention_estimate(), None);
        }
        let mut c = Calculator::default();
        c.add(detention_entry("a", "uk_rf", 4, "года")).unwrap();
        let mut fine = SelectedArticle::new("b", "b", "источник").with_document_id("uk_rf");
        fine.manual_sanction = Some(Sanction::Fine {
            amount: 20,
            currency: "рублей".into(),
        });
        c.add(fine).unwrap();
        assert_eq!(c.concurrent_detention_estimate(), None);
    }

    #[test]
    fn review_counts_do_not_treat_literal_clauses_as_numeric() {
        let mut c = Calculator::default();
        assert_eq!(c.review_counts(), ReviewCounts::default());
        for id in ["numeric", "literal", "unknown", "none", "alternatives"] {
            c.add(SelectedArticle::new(id, id, "источник")).unwrap();
        }
        c.get_mut("numeric").unwrap().manual_sanction = Some(Sanction::Fine {
            amount: 25,
            currency: "рублей".into(),
        });
        c.get_mut("literal").unwrap().manual_sanction =
            Some(Sanction::Unparsed("от двух до пяти лет".into()));
        c.get_mut("unknown").unwrap().manual_sanction = Some(Sanction::Unknown);
        c.get_mut("alternatives").unwrap().manual_sanction = Some(Sanction::Alternatives(vec![]));
        assert_eq!(
            c.review_counts(),
            ReviewCounts {
                numeric: 1,
                requires_interpretation: 2,
                unconfirmed: 2,
            }
        );
        c.remove("literal");
        assert_eq!(c.review_counts().requires_interpretation, 1);
    }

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
