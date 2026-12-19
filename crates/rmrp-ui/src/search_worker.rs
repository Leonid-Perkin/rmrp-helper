use eframe::egui;
use rmrp_data::SearchResult;
use std::sync::mpsc::{self, Receiver, Sender};

struct Request {
    generation: u64,
    query: String,
    document: Option<String>,
    category: Option<String>,
    has_punishment: bool,
}

pub struct Response {
    pub generation: u64,
    pub result: Result<Vec<SearchResult>, String>,
}

pub struct SearchWorker {
    requests: Sender<Request>,
    pub responses: Receiver<Response>,
}

impl SearchWorker {
    pub fn new(ctx: egui::Context, database_ready: bool) -> Self {
        let (requests, incoming) = mpsc::channel::<Request>();
        let (outgoing, responses) = mpsc::channel();
        std::thread::spawn(move || {
            let db = if database_ready {
                rmrp_data::open_default().map_err(|error| error.to_string())
            } else {
                Err("База данных недоступна.".to_owned())
            };
            let index = db
                .as_ref()
                .ok()
                .and_then(|db| rmrp_data::SearchIndex::load(db).ok());
            while let Ok(mut request) = incoming.recv() {
                // Discard requests superseded before the worker became available.
                while let Ok(newer) = incoming.try_recv() {
                    request = newer;
                }
                let result = match &db {
                    Ok(db) if request.query.trim().is_empty() => rmrp_data::list_filtered(
                        db,
                        &rmrp_data::SearchOptions {
                            doc_id: request.document.as_deref(),
                            category: request.category.as_deref(),
                            has_punishment: request.has_punishment.then_some(true),
                            limit: 500,
                            ..Default::default()
                        },
                    )
                    .map_err(|error| error.to_string()),
                    Ok(db) => {
                        let options = rmrp_data::SearchOptions {
                            doc_id: request.document.as_deref(),
                            category: request.category.as_deref(),
                            has_punishment: request.has_punishment.then_some(true),
                            limit: 500,
                            ..Default::default()
                        };
                        match &index {
                            Some(index) => index.search(&request.query, &options),
                            None => rmrp_data::search_extended(db, &request.query, &options),
                        }
                        .map_err(|error| error.to_string())
                    }
                    Err(error) => Err(error.clone()),
                };
                if outgoing
                    .send(Response {
                        generation: request.generation,
                        result,
                    })
                    .is_err()
                {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Self {
            requests,
            responses,
        }
    }

    pub fn search(
        &self,
        generation: u64,
        query: String,
        document: Option<String>,
        category: Option<String>,
        has_punishment: bool,
    ) -> bool {
        self.requests
            .send(Request {
                generation,
                query,
                document,
                category,
                has_punishment,
            })
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn empty_query_list_is_limited_and_respects_document() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE rmrp_articles (doc_id TEXT, source_index INTEGER, data TEXT);
             CREATE TABLE rmrp_article_ids (doc_id TEXT, source_index INTEGER, stable_id TEXT);",
        )
        .unwrap();
        let mut article = rmrp_data::Dataset::embedded().unwrap().articles.remove(0);
        article.stable_id.clear();
        let json = serde_json::to_string(&article).unwrap();
        for index in 0..550 {
            db.execute(
                "INSERT INTO rmrp_articles VALUES (?1, ?2, ?3)",
                rusqlite::params![article.doc_id, index, json],
            )
            .unwrap();
            db.execute(
                "INSERT INTO rmrp_article_ids VALUES (?1, ?2, ?3)",
                rusqlite::params![article.doc_id, index, format!("id-{index}")],
            )
            .unwrap();
        }
        let results = rmrp_data::list_articles(&db, None, 500).unwrap();
        assert_eq!(results.len(), 500);
        assert_eq!(results[0].article.stable_id, "id-0");
        assert_eq!(
            rmrp_data::list_articles(&db, Some("not-a-document"), 500)
                .unwrap()
                .len(),
            0
        );
        assert_eq!(
            rmrp_data::list_filtered(
                &db,
                &rmrp_data::SearchOptions {
                    category: Some(&article.cat),
                    limit: 500,
                    ..Default::default()
                }
            )
            .unwrap()
            .len(),
            500
        );
        assert!(
            rmrp_data::list_filtered(
                &db,
                &rmrp_data::SearchOptions {
                    category: Some("категория отсутствует"),
                    limit: 500,
                    ..Default::default()
                }
            )
            .unwrap()
            .is_empty()
        );
    }
}
