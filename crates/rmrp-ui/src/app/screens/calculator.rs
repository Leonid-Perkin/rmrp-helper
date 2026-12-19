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
                        if let Some(warning)=catalog::source_warning(entry.id()){
                            ui.label(warning);
                            if let Some(doc)=self.documents.iter().find(|d|d.id==entry.document_id()){
                                ui.hyperlink_to("Оригинал на форуме",&doc.url);
                            }
                        }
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
                            self.catalog.evidence.remove(entry.id());
                            self.calc_confirm_concurrent = false;
                            self.catalog.tariff_confirmed = false;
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
                                self.catalog.confirm(self.db.as_ref(), &self.documents, item);
                                self.calc_confirm_concurrent = false;
                                self.catalog.tariff_confirmed = false;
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
                                    self.catalog.confirm(self.db.as_ref(), &self.documents, item);
                                    self.calc_confirm_concurrent = false;
                                    self.catalog.tariff_confirmed = false;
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
                        if let Some(proof)=self.catalog.evidence.get(entry.id()){
                            ui.label(format!("Проверено пользователем · {} · SHA-256 {}",proof.checked_utc,proof.catalog_sha256));
                            if let Some(doc)=self.documents.iter().find(|d|d.id==entry.document_id()){
                                ui.hyperlink_to("Сверить оригинал",&doc.url);
                            }
                        }else if entry.manual_sanction.is_some(){ui.label("Решение без даты и версии из старого хранилища. Повторите проверку.");}
                        if entry.manual_sanction.is_some()
                            && ui.button("Сбросить выбранную санкцию").clicked()
                            && let Some(item) = self.calculator.get_mut(entry.id())
                        {
                            item.manual_sanction = None;
                            self.catalog.evidence.remove(entry.id());
                            self.calc_confirm_concurrent = false;
                            self.catalog.tariff_confirmed = false;
                        }
                        if ui.button("Удалить статью").clicked() {
                            remove = Some(entry.id().to_owned());
                        }
                    });
                }
                if let Some(id) = remove {
                    self.calc_confirm_concurrent = false;
                    self.catalog.tariff_confirmed = false;
                    self.calculator.remove(&id);
                    self.catalog.stale.remove(&id);
                    self.catalog.evidence.remove(&id);
                    self.calc_clauses.remove(&id);
                    self.catalog.tariff.remove(&id);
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
                    ui.label("Пункты 30.3–30.4 об отдельных дополнительных мерах и замене административного ареста требуют ручного разбора.");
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
        if self.calc_confirm_concurrent
            && self.catalog.rule_verified
            && let Some(estimate) = self.calculator.concurrent_detention_estimate()
        {
            protocol.push_str(&format!("\nОценка по п. 30.2 УК РФ после подтверждения — {} лет (сумма до ограничения — {}).",estimate.capped_years,estimate.sum_years));
        }
        if let Some(total) = self.bail_total() {
            protocol.push_str(&format!("\nВведённые вручную тарифы по п. 33.3 УК РФ — {total} руб. Право на освобождение проверяется отдельно."));
        }
        for entry in self.calculator.articles() {
            if let Some(proof) = self.catalog.evidence.get(entry.id()) {
                protocol.push_str(&format!(
                    "\n{} · {} · SHA-256 {}",
                    proof.source_url, proof.checked_utc, proof.catalog_sha256
                ));
            }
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
        ui.collapsing(
            "Залог · ручная сверка по ст. 33",
            |ui| self.bail_controls(ui),
        );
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

// Article 33.3 allows adding article-specific prices. Their actual values
// come from a separate resolution, never from stars, durations or a midpoint.
fn tariff_sum<'a>(amounts: impl Iterator<Item = &'a str>) -> Option<u64> {
    let mut total = 0_u64;
    for input in amounts {
        let value = input.trim().parse::<u64>().ok()?;
        if !matches!(value,20_000..=40_000|50_000..=90_000|100_000..=300_000) {
            return None;
        }
        total = total.checked_add(value)?;
    }
    (total > 0).then_some(total)
}

impl App {
    fn bail_controls(&mut self, ui: &mut egui::Ui) {
        ui.hyperlink_to("Сверить статью 33 УК РФ", CRIMINAL_CODE_URL);
        if !self.catalog.bail_rule {
            ui.label("Текст статьи 33 изменён. Проверьте залог вручную.");
            return;
        }
        if self.calculator.articles().is_empty()
            || self.calculator.articles().iter().any(|a| {
                a.document_id() != "uk_rf"
                    || !matches!(a.manual_sanction, Some(Sanction::Detention { .. }))
            })
        {
            ui.label("Для сверки нужны только статьи УК с подтверждёнными сроками.");
            return;
        }
        ui.label("Введите утверждённые тарифы Особой части по постановлению палаты (п. 33.4). Тарифы не встроены. Без постановления оставьте поля пустыми.");
        ui.label("Диапазоны по тяжести в тыс. ₽ по п. 33.2 — 20–40, 50–90, 100–200, 200–300. Категорию проверьте вручную.");
        ui.label("Проверьте договор и публикацию, полномочия адвоката, пороги 8 и 15 лет, запрет суда и ограничение сокращения до 2 лет по пп. 33.1 и 33.5–33.9. Сумма не определяет право на освобождение.");
        for a in self.calculator.articles() {
            ui.label(&a.article);
            let input = self.catalog.tariff.entry(a.id().to_owned()).or_default();
            if ui
                .add(egui::TextEdit::singleline(input).hint_text("Тариф в рублях"))
                .changed()
            {
                self.catalog.tariff_confirmed = false;
            }
        }
        ui.checkbox(
            &mut self.catalog.tariff_confirmed,
            "Проверил применимость, категории и каждый тариф по актуальному постановлению",
        );
        if self.catalog.tariff_confirmed {
            if let Some(total) = self.bail_total() {
                ui.label(format!("Сумма введённых тарифов по п. 33.3 — {total} руб."));
            } else {
                ui.label("Проверьте все суммы. Введите целые рубли в пределах диапазонов.");
            }
        }
    }
    fn bail_total(&self) -> Option<u64> {
        if !self.catalog.bail_rule
            || !self.catalog.tariff_confirmed
            || !self.catalog.stale.is_empty()
        {
            return None;
        }
        tariff_sum(self.calculator.articles().iter().map(|a| {
            if a.document_id() != "uk_rf"
                || !matches!(a.manual_sanction, Some(Sanction::Detention { .. }))
            {
                return "";
            }
            self.catalog.tariff.get(a.id()).map_or("", String::as_str)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_explicit_prices_in_statutory_ranges() {
        assert_eq!(
            tariff_sum(
                [
                    "20000", "40000", "50000", "90000", "100000", "200000", "300000"
                ]
                .into_iter()
            ),
            Some(800000)
        );
        for value in [
            "",
            "0",
            "19999",
            "40001",
            "99999",
            "300001",
            "18446744073709551616",
            "-20000",
        ] {
            assert_eq!(tariff_sum(["30000", value].into_iter()), None);
        }
        assert_eq!(tariff_sum(std::iter::empty()), None);
    }
}
