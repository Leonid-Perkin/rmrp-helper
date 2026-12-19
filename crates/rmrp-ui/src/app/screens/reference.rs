use super::*;
impl App {
    pub(in crate::app) fn reference_page(
        &mut self,
        ui: &mut egui::Ui,
        narrow: bool,
        find: bool,
        changed: &mut bool,
    ) {
        egui::ScrollArea::vertical()
            .id_salt("reference")
            .show(ui, |ui| {
                let filtered = !self.query.is_empty()
                    || self.document.is_some()
                    || !self.category.is_empty()
                    || self.has_punishment;
                if !narrow || filtered || self.selected.is_some() {
                    ui.horizontal_wrapped(|ui| {
                        if !narrow {
                            ui.heading("Справочник");
                        }
                        if filtered && ui.button("Сбросить").clicked() {
                            self.query.clear();
                            self.document = None;
                            self.category.clear();
                            self.has_punishment = false;
                            *changed = true;
                        }
                        if narrow && self.selected.is_some() && ui.button("К статье").clicked()
                        {
                            self.details_open = true;
                        }
                    });
                }
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .id(egui::Id::new("reference_query"))
                        .hint_text("Статья или документ")
                        .desired_width(f32::INFINITY),
                );
                *changed |= search.changed();
                if !*changed
                    && search.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && let Some(first) = self.results.first()
                {
                    self.selected = Some(first.article.clone());
                    self.details_open = true;
                }
                if find {
                    search.scroll_to_me(Some(egui::Align::Center));
                    search.request_focus();
                }
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("compact_document")
                        .width(ui.available_width())
                        .truncate()
                        .selected_text(
                            self.documents
                                .iter()
                                .find(|doc| Some(doc.id.as_str()) == self.document.as_deref())
                                .map_or("Все документы", |doc| doc.short.as_str()),
                        )
                        .show_ui(ui, |ui| {
                            *changed |= ui
                                .selectable_value(&mut self.document, None, "Все документы")
                                .changed();
                            for doc in &self.documents {
                                *changed |= ui
                                    .selectable_value(
                                        &mut self.document,
                                        Some(doc.id.clone()),
                                        &doc.title,
                                    )
                                    .changed();
                            }
                        });
                });
                ui.collapsing("Быстрый поиск", |ui| {
                    if let Some(org) = organization(&self.profiles[self.active].organization) {
                        ui.horizontal_wrapped(|ui| {
                            for chip in org.chips {
                                if ui.small_button(chip.label).clicked() {
                                    let query = chip.query.to_lowercase().replace('ё', "е");
                                    let doc = self.documents.iter().find(|doc| {
                                        doc.title.to_lowercase().replace('ё', "е") == query
                                            || doc.short.to_lowercase().replace('ё', "е") == query
                                    });
                                    if let Some(doc) = doc {
                                        self.document = Some(doc.id.clone());
                                        self.query.clear();
                                    } else {
                                        self.query = chip.query.to_owned();
                                        self.document = None;
                                    }
                                    *changed = true;
                                }
                            }
                        });
                    } else {
                        ui.label("Выберите организацию в профиле.");
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.available_width() > 400. {
                        ui.label("Категория");
                    }
                    *changed |= ui
                        .selectable_value(&mut self.category, String::new(), "Все")
                        .changed();
                    *changed |= ui
                        .selectable_value(&mut self.category, "RP".into(), "RP")
                        .changed();
                    *changed |= ui
                        .selectable_value(&mut self.category, "OOC".into(), "OOC")
                        .changed();
                    *changed |= ui
                        .checkbox(&mut self.has_punishment, "Заполнено поле санкции")
                        .changed();
                });
                if self.searching || self.search_due.is_some() {
                    ui.label("Поиск…");
                }
                if let Some(error) = &self.error {
                    ui.colored_label(egui::Color32::RED, format!("Ошибка: {error}"));
                }
                ui.label(format!(
                    "Показано: {}{}",
                    self.results.len(),
                    if self.results.len() == 500 {
                        " (не более 500 результатов)"
                    } else {
                        ""
                    }
                ));
                if self.results.is_empty() && !self.searching && self.search_due.is_none() {
                    ui.label("Нет результатов. Измените запрос или фильтры.");
                }
                egui::ScrollArea::vertical()
                    .id_salt(self.search_generation)
                    .max_height(ui.available_height().max(168.))
                    .show_rows(
                        ui,
                        components::result_height(self.dense),
                        self.results.len(),
                        |ui, range| {
                            for result in &self.results[range] {
                                let a = &result.article;
                                let label = format!("{} · {}", a.doc_short, a.num);
                                let active = self
                                    .selected
                                    .as_ref()
                                    .is_some_and(|selected| selected.stable_id == a.stable_id);
                                if components::result_row(self.dense, ui, &label, &a.title, active)
                                    .clicked()
                                {
                                    self.selected = Some(a.clone());
                                    self.details_open = true;
                                }
                            }
                        },
                    );
            });
    }
}
fn review_label(field: &str, manual: Option<&Sanction>) -> String {
    match manual {
        Some(value @ (Sanction::Fine { .. } | Sanction::Detention { .. })) => {
            format!("Подтверждено вручную · {}", sanction_label(value))
        }
        Some(Sanction::Unparsed(text)) => format!("Сохранено для ручной проверки · {text}"),
        _ if field.trim().is_empty() => "Поле санкции не заполнено. Проверьте текст статьи.".into(),
        _ => format!("В источнике · {}. Требует подтверждения.", field.trim()),
    }
}

impl App {
    pub(in crate::app) fn article_details(&mut self, ui: &mut egui::Ui) {
        let Some(a) = &self.selected else {
            ui.heading("Выберите статью");
            theme::secondary(ui, "Откройте строку для чтения и копирования.");
            return;
        };
        let added = self
            .calculator
            .articles()
            .iter()
            .any(|e| e.id() == a.stable_id);
        let marked = self.favorites.iter().any(|f| f.stable_id == a.stable_id);
        ui.horizontal_wrapped(|ui| {
            if theme::primary(ui, "Копировать текст").clicked() {
                components::copy(ui, &mut self.notice, a.text.clone());
            }
            if ui
                .button("Номер")
                .on_hover_text("Копировать номер · Ctrl / Cmd + Shift + N")
                .clicked()
                || (!ui.ctx().wants_keyboard_input()
                    && ui.input_mut(|i| {
                        i.consume_key(
                            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                            egui::Key::N,
                        )
                    }))
            {
                components::copy(ui, &mut self.notice, a.num.clone());
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if marked {
                    "Из избранного"
                } else {
                    "В избранное"
                })
                .clicked()
            {
                toggle_favorite(&mut self.favorites, &a.stable_id);
                self.notice = Some((
                    Instant::now(),
                    if marked {
                        "Закладка удалена"
                    } else {
                        "Закладка добавлена"
                    }
                    .into(),
                ));
            }
            if added {
                if ui.button("К проверке").clicked() {
                    self.summary = false;
                    self.section = Section::Calculator;
                }
            } else if ui.button("В калькулятор").clicked() {
                let entry = SelectedArticle::new(
                    &a.stable_id,
                    format!("{} · {} — {}", a.doc_short, a.num, a.title),
                    &a.text,
                )
                .with_document_id(&a.doc_id);
                let message = match self.calculator.add(entry) {
                    Ok(()) => {
                        self.catalog.tariff_confirmed = false;
                        self.summary = false;
                        self.calc_confirm_concurrent = false;
                        "Статья добавлена в калькулятор"
                    }
                    Err(_) => "Не удалось добавить статью. Проверьте ID и список.",
                };
                self.notice = Some((Instant::now(), message.into()));
            }
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt(("article", &a.stable_id))
            .show(ui, |ui| {
                ui.heading(format!("{} — {}", a.num, a.title));
                theme::secondary(ui, &a.doc_title);
                let manual = self
                    .calculator
                    .articles()
                    .iter()
                    .find(|e| e.id() == a.stable_id && !self.catalog.stale.contains(e.id()))
                    .and_then(|e| e.manual_sanction.as_ref());
                ui.label(review_label(&a.punishment, manual));
                if let Some(warning) = catalog::source_warning(&a.stable_id) {
                    ui.label(warning);
                }
                ui.separator();
                ui.label(&a.text);
                if let Some(doc) = self.documents.iter().find(|d| d.id == a.doc_id) {
                    ui.hyperlink_to("Оригинальная публикация", &doc.url);
                    ui.label(format!("ID · {}", a.stable_id));
                    if let Some(db) = &self.db {
                        ui.label(format!("SHA-256 · {}", self.catalog.version(db)));
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_field_does_not_mean_no_penalty() {
        assert!(review_label(" ", None).contains("не заполнено"));
        assert!(review_label("штраф", None).contains("Требует подтверждения"));
        assert!(review_label("", Some(&Sanction::Unparsed("цитата".into()))).contains("цитата"));
        assert!(
            review_label(
                "",
                Some(&Sanction::Detention {
                    duration: 2,
                    unit: "года".into()
                })
            )
            .contains("Подтверждено вручную")
        );
    }
}
