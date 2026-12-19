use super::*;
impl App {
    pub(in crate::app) fn favorites_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("favorites")
            .show(ui, |ui| {
                ui.heading(format!("Избранное · {}", self.favorites.len()));
                if self.favorites.is_empty() {
                    theme::secondary(ui, "Откройте статью и нажмите «В избранное».");
                }
                ui.collapsing("Импорт и экспорт", |ui| {
                    ui.label("Путь к JSON-файлу (экспорт не перезаписывает существующий файл).");
                    ui.text_edit_singleline(&mut self.favorites_path);
                    ui.label("Экспорт содержит ваши папки и комментарии.");
                    if ui.button("Экспортировать").clicked() {
                        self.favorites_message = Some(
                            match export_favorites(&self.favorites_path, &self.favorites) {
                                Ok(()) => "Закладки экспортированы.".into(),
                                Err(error) => format!("Ошибка экспорта: {error}"),
                            },
                        );
                    }
                    if ui.button("Импортировать, сохранив текущие").clicked()
                    {
                        self.favorites_message = Some(
                            match import_favorites(&self.favorites_path, &mut self.favorites) {
                                Ok(count) => format!("Добавлено закладок: {count}."),
                                Err(error) => format!("Ошибка импорта: {error}"),
                            },
                        );
                    }
                    if let Some(message) = &self.favorites_message {
                        ui.label(message);
                    }
                });
                if self.favorites.is_empty() {
                    if theme::primary(ui, "К справочнику").clicked() {
                        self.section = Section::Laws;
                    }
                    return;
                }
                if ui.button("Сортировать по папкам").clicked() {
                    self.favorites.sort_by_key(|favorite| {
                        (favorite.folder.to_lowercase(), favorite.stable_id.clone())
                    });
                }
                ui.label("Поиск по статье, папке и комментарию");
                ui.add(
                    egui::TextEdit::singleline(&mut self.favorite_query)
                        .hint_text("Папка, статья или заметка"),
                );
                let query = self.favorite_query.to_lowercase().replace('ё', "е");
                let mut remove = None;
                let mut shown = false;

                for (index, favorite) in self.favorites.iter_mut().enumerate() {
                    let article = self
                        .db
                        .as_ref()
                        .map(|db| rmrp_data::article_by_stable_id(db, &favorite.stable_id));
                    let article_text = match &article {
                        Some(Ok(Some(result))) => format!(
                            "{} {} {}",
                            result.article.doc_short, result.article.num, result.article.title
                        ),
                        _ => String::new(),
                    };
                    if !query.is_empty()
                        && !format!("{} {} {}", favorite.folder, favorite.comment, article_text)
                            .to_lowercase()
                            .replace('ё', "е")
                            .contains(&query)
                    {
                        continue;
                    }
                    shown = true;
                    ui.push_id(favorite.stable_id.clone(), |ui| {
                        ui.separator();
                        match article {
                            Some(Ok(Some(result))) => {
                                if components::result_row(
                                    self.dense,
                                    ui,
                                    &format!(
                                        "{} · {}",
                                        result.article.doc_short, result.article.num
                                    ),
                                    &result.article.title,
                                    self.selected.as_ref().is_some_and(|article| {
                                        article.stable_id == favorite.stable_id
                                    }),
                                )
                                .clicked()
                                {
                                    self.selected = Some(result.article);
                                    self.details_open = true;
                                }
                            }
                            Some(Ok(None)) => {
                                ui.label("Статья отсутствует в текущей базе. Закладка сохранена.");
                            }
                            Some(Err(error)) => {
                                ui.colored_label(
                                    egui::Color32::RED,
                                    format!("Ошибка чтения статьи: {error}"),
                                );
                            }
                            None => {
                                ui.label("База недоступна.");
                            }
                        }
                        ui.vertical(|ui| {
                            ui.label("Папка");
                            ui.text_edit_singleline(&mut favorite.folder);
                        });
                        ui.vertical(|ui| {
                            ui.label("Комментарий");
                            ui.text_edit_singleline(&mut favorite.comment);
                        });
                        if ui.button("Удалить закладку").clicked() {
                            remove = Some(index);
                        }
                    });
                }

                if !shown {
                    theme::secondary(ui, "Нет совпадений. Измените запрос.");
                }
                if let Some(index) = remove {
                    self.favorites.remove(index);
                    self.notice = Some((Instant::now(), "Закладка удалена".into()));
                }
            });
    }
}
