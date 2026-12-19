use super::*;
impl App {
    pub(in crate::app) fn calculator_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                &mut self.summary,
                false,
                format!("Статьи · {}", self.calculator.articles().len()),
            );
            ui.selectable_value(&mut self.summary, true, "Итог и протокол");
        });
        egui::ScrollArea::vertical()
            .id_salt(("calculator", self.summary))
            .show(ui, |ui| {
                if self.summary {
                    self.protocol_page(ui);
                    return;
                }
                if self.calculator.articles().is_empty() {
                    ui.heading("Список пуст");
                    theme::secondary(ui, "Откройте статью и нажмите «В калькулятор».");
                    if theme::primary(ui, "К справочнику").clicked() {
                        self.section = Section::Laws;
                        self.details_open = false;
                    }
                    return;
                }
                let mut remove = None;
                let entries = self.calculator.articles().to_vec();
                for entry in entries {
                    ui.separator();
                    ui.strong(&entry.article);
                    ui.push_id(entry.id(), |ui| {
                        ui.collapsing("Исходный текст", |ui| {
                            ui.label(&entry.source);
                        });
                        if self.catalog.stale.contains(entry.id()){
                            ui.label("Версия изменилась. Прежняя цитата сохранена. Для новой проверки удалите статью и добавьте заново.");
                            ui.label(self.calc_clauses.get(entry.id()).cloned().unwrap_or_default());
                            if ui.button("Удалить старую запись").clicked(){remove=Some(entry.id().to_owned());}
                            return;
                        }
                        ui.label("Скопируйте точную формулировку санкции из текста выше:");
                        let clause = self.calc_clauses.entry(entry.id().to_owned()).or_default();
                        if ui
                            .add(
                                egui::TextEdit::multiline(clause)
                                    .desired_rows(2)
                                    .hint_text("Дословная цитата из статьи"),
                            )
                            .changed()
                            && let Some(item) = self.calculator.get_mut(entry.id())
                        {
                            item.manual_sanction = None;
                            self.calc_confirm_concurrent = false;
                        }
                        let preview = entry.preview_clause(clause);
                        let matches_source =
                            !clause.trim().is_empty() && entry.source.contains(clause.as_str());
                        if clause.is_empty() {
                            theme::secondary(ui, "Требуется ручная проверка.");
                        } else if !matches_source {
                            ui.label(
                                "Формулировка должна точно совпадать с частью исходного текста.",
                            );
                        } else {
                            ui.label(format!(
                                "Предварительно: {}",
                                sanction_label(&preview.sanction)
                            ));
                            let candidates = match preview.sanction {
                                Sanction::Alternatives(options) => options,
                                other => vec![other],
                            };
                            if ui
                                .button("Сохранить формулировку без числового расчёта")
                                .clicked()
                                && let Some(item) = self.calculator.get_mut(entry.id())
                            {
                                item.manual_sanction = Some(Sanction::Unparsed(clause.clone()));
                                self.calc_confirm_concurrent = false;
                            }
                            for candidate in candidates {
                                if matches!(
                                    candidate,
                                    Sanction::Unknown
                                        | Sanction::Unparsed(_)
                                        | Sanction::Alternatives(_)
                                ) {
                                    continue;
                                }
                                if ui
                                    .button(format!(
                                        "Подтвердить вручную: {}",
                                        sanction_label(&candidate)
                                    ))
                                    .clicked()
                                    && let Some(item) = self.calculator.get_mut(entry.id())
                                {
                                    item.manual_sanction = Some(candidate);
                                    self.calc_confirm_concurrent = false;
                                }
                            }
                        }
                        ui.label(format!(
                            "Выбрано: {}",
                            entry
                                .manual_sanction
                                .as_ref()
                                .map_or_else(|| "не определено".to_owned(), sanction_label)
                        ));
                        if entry.manual_sanction.is_some()
                            && ui.button("Сбросить выбранную санкцию").clicked()
                            && let Some(item) = self.calculator.get_mut(entry.id())
                        {
                            item.manual_sanction = None;
                            self.calc_confirm_concurrent = false;
                        }
                        if ui.button("Удалить статью").clicked() {
                            remove = Some(entry.id().to_owned());
                        }
                    });
                }
                if let Some(id) = remove {
                    self.calc_confirm_concurrent = false;
                    self.calculator.remove(&id);
                    self.catalog.stale.remove(&id);
                    self.calc_clauses.remove(&id);
                    self.notice = Some((Instant::now(), "Статья удалена".into()));
                }
                if theme::primary(ui, "К итогу и протоколу").clicked() {
                    self.summary = true;
                }
            });
    }

    fn protocol_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Черновик протокола");
        if !self.catalog.stale.is_empty() {
            ui.label(
                "Каталог изменился. Перепроверьте устаревшие статьи перед составлением протокола.",
            );
            return;
        }
        theme::secondary(
            ui,
            "Залог, административный арест и дополнительные санкции проверяются вручную.",
        );
        let counts = self.calculator.review_counts();
        ui.label(format!(
            "Статей: {} · Числовая санкция: {} · Требуют разбора: {} · Не подтверждены: {}",
            self.calculator.articles().len(),
            counts.numeric,
            counts.requires_interpretation,
            counts.unconfirmed
        ));
        ui.collapsing("Расчёт по ст. 30.2 УК РФ", |ui| {
                    if !self.catalog.rule_verified{ui.label("Текст п. 30.2 изменён или отсутствует. Расчёт отключён.");return;}
                    ui.hyperlink_to("Источник: законодательство RMRP", CRIMINAL_CODE_URL);
                    ui.label("Для нескольких преступлений по УК РФ: сумма подтверждённых сроков в годах ограничивается 15 годами. Применимость статьи и иные основания проверяются вручную.");
                    let estimate = self.calculator.concurrent_detention_estimate();
                    if let Some(estimate) = estimate {
                        ui.checkbox(&mut self.calc_confirm_concurrent, "Подтверждаю, что все выбранные статьи применимы к отдельным преступлениям по совокупности.");
                        if self.calc_confirm_concurrent {
                            ui.label(format!(
                                "Сумма: {} лет. С учётом ограничения ст. 30.2: {} лет.",
                                estimate.sum_years, estimate.capped_years
                            ));
                        }
                    } else {
                        self.calc_confirm_concurrent = false;
                        ui.label("Нужно не менее двух статей УК РФ с вручную подтверждёнными сроками в годах; смешанные или неразобранные санкции исключают расчёт.");
                    }
                });

        ui.horizontal_wrapped(|ui| {
            ui.label("Имя задержанного");
            ui.text_edit_singleline(&mut self.detainee_name);
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Статический ID задержанного");
            ui.text_edit_singleline(&mut self.detainee_static);
        });
        ui.collapsing("Обстоятельства", |ui| {
            ui.text_edit_multiline(&mut self.circumstances);
        });
        let detainee = CharacterProfile {
            name: Some(self.detainee_name.clone()),
            static_id: Some(self.detainee_static.clone()),
            ..Default::default()
        };
        let mut protocol = self
            .calculator
            .protocol(
                self.profiles[self.active].character(),
                detainee,
                Some(self.circumstances.clone()),
            )
            .render();
        if let Some(db) = &self.db {
            protocol.push_str(&format!("\nКаталог SHA-256 {} ", self.catalog.version(db)));
        }
        for entry in self.calculator.articles() {
            protocol.push_str(&format!("\nID {}", entry.id()));
        }
        if ui
            .add_enabled(
                !self.calculator.articles().is_empty(),
                egui::Button::new("Копировать проект протокола"),
            )
            .clicked()
        {
            components::copy(ui, &mut self.notice, protocol.clone());
        }
        ui.label("Текст содержит данные персонажей. Проверьте получателя и путь перед передачей.");
        if ui
            .add(egui::TextEdit::singleline(&mut self.draft_path).hint_text("Новый файл .txt"))
            .changed()
        {
            self.draft_status.clear();
        }
        if ui
            .add_enabled(
                !self.calculator.articles().is_empty(),
                egui::Button::new("Сохранить черновик"),
            )
            .clicked()
        {
            self.draft_status = match catalog::save_draft(self.draft_path.trim(), &protocol) {
                Ok(()) => "Сохранено в новый файл".into(),
                Err(e) => format!("Не удалось сохранить: {e}"),
            };
        }
        ui.label(&self.draft_status);
        ui.collapsing("Предпросмотр протокола", |ui| {
            egui::ScrollArea::vertical()
                .id_salt("protocol_preview")
                .max_height(180.0)
                .show(ui, |ui| {
                    ui.label(&protocol);
                });
        });
    }
}
