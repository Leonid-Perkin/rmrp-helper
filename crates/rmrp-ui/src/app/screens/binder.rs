use super::*;
impl App {
    pub(in crate::app) fn binder_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("binder")
            .show(ui, |ui| {
                ui.heading("РП-биндер");
                theme::secondary(
                    ui,
                    &format!(
                        "Персонаж · {}",
                        if self.profiles[self.active].name.is_empty() {
                            "Без имени"
                        } else {
                            &self.profiles[self.active].name
                        }
                    ),
                );
                ui.collapsing(
                    "Импорт и экспорт своих шаблонов",
                    |ui| {
                        ui.label("Путь к JSON-файлу; экспорт не перезаписывает существующий файл.");
                        ui.text_edit_singleline(&mut self.templates_path);
                        if ui.button("Экспортировать шаблоны").clicked() {
                            self.templates_message = Some(
                                match user_templates::export(&self.templates_path, &self.templates)
                                {
                                    Ok(()) => "Шаблоны экспортированы.".into(),
                                    Err(error) => format!("Ошибка экспорта: {error}"),
                                },
                            );
                        }
                        if ui.button("Добавить шаблоны из файла").clicked() {
                            self.templates_message =
                                Some(match user_templates::import(&self.templates_path) {
                                    Ok(imported) => {
                                        let count = imported.len();
                                        self.templates.extend(imported);
                                        format!("Добавлено шаблонов: {count}.")
                                    }
                                    Err(error) => format!("Ошибка импорта: {error}"),
                                });
                        }
                        if let Some(message) = &self.templates_message {
                            ui.label(message);
                        }
                    },
                );
                ui.label("Поиск по шаблонам и отыгровкам");
                ui.add(
                    egui::TextEdit::singleline(&mut self.binder_query)
                        .hint_text("Название, категория или текст"),
                );
                if ui.button("Добавить свой шаблон").clicked() {
                    self.binder_query.clear();
                    self.templates
                        .insert(0, user_templates::UserTemplate::default());
                }
                let profile = self.profiles[self.active].character();
                let organization_id = self.profiles[self.active].organization.clone();

                ui.label("Поля: {имя}, {организация}, {должность}, {звание}, {жетон}, {статик}");
                let mut duplicate = None;
                let mut shown = false;
                let query = self.binder_query.to_lowercase().replace('ё', "е");
                for (index, template) in self.templates.iter_mut().enumerate() {
                    if !query.is_empty()
                        && !format!("{} {} {}", template.title, template.category, template.text)
                            .to_lowercase()
                            .replace('ё', "е")
                            .contains(&query)
                    {
                        continue;
                    }
                    shown = true;
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.label("Название");
                        ui.text_edit_singleline(&mut template.title);
                        ui.checkbox(&mut template.favorite, "Избранное");
                    });
                    ui.vertical(|ui| {
                        ui.label("Категория");
                        ui.add(
                            egui::TextEdit::singleline(&mut template.category)
                                .hint_text("Например, патруль"),
                        );
                    });
                    ui.add(
                        egui::TextEdit::multiline(&mut template.text)
                            .hint_text("/me представился: {имя}"),
                    );
                    match user_templates::render(&template.text, &profile) {
                        Ok(rendered) => {
                            ui.label(&rendered);
                            if ui.button("Копировать отыгровку").clicked() {
                                components::copy(ui, &mut self.notice, rendered);
                            }
                        }
                        Err(error) => {
                            ui.label(error);
                        }
                    }
                    if ui.button("Дублировать").clicked() {
                        duplicate = Some(template.clone());
                    }
                    if ui.button("Удалить шаблон").clicked() {
                        self.confirm_delete_template = Some(index);
                    }
                }
                if let Some(template) = duplicate {
                    self.templates.push(template);
                }
                if let Some(org) = organization(&organization_id) {
                    let query = self.binder_query.to_lowercase().replace('ё', "е");
                    for card in rp_cards(org) {
                        if !query.is_empty()
                            && !format!("{} {}", card.title, card.description)
                                .to_lowercase()
                                .replace('ё', "е")
                                .contains(&query)
                        {
                            continue;
                        }
                        shown = true;
                        ui.separator();
                        ui.strong(card.title);
                        ui.label(card.description);
                        match card.render(&profile) {
                            Ok(text) => {
                                ui.label(&text);
                                if ui.button("Копировать").clicked() {
                                    components::copy(ui, &mut self.notice, text);
                                }
                            }
                            Err(fields) => {
                                let missing = fields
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
                                ui.label(format!("Заполните поля профиля: {missing}."));
                            }
                        }
                    }
                } else {
                    ui.label("Для встроенных отыгровок выберите организацию в профиле.");
                    if ui.button("К профилям").clicked() {
                        self.section = Section::Profiles;
                    }
                }
                if !shown && !self.binder_query.is_empty() {
                    theme::secondary(
                        ui,
                        "Нет совпадений. Проверьте текст или выбранную организацию.",
                    );
                }
            });
    }
}
