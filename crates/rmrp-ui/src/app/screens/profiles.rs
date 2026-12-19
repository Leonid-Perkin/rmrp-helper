use super::*;
impl App {
    pub(in crate::app) fn profiles_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("profiles")
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(560.));
                ui.heading("Профили");
                theme::secondary(ui, "Активный профиль заполняет поля отыгровок и протокола.");
                ui.label("Активный профиль");
                egui::ComboBox::from_id_salt("Активный профиль")
                    .width(ui.available_width())
                    .truncate()
                    .selected_text(if self.profiles[self.active].name.is_empty() {
                        "Без имени"
                    } else {
                        &self.profiles[self.active].name
                    })
                    .show_ui(ui, |ui| {
                        for (index, profile) in self.profiles.iter().enumerate() {
                            let name = if profile.name.is_empty() {
                                "Без имени"
                            } else {
                                &profile.name
                            };
                            ui.selectable_value(
                                &mut self.active,
                                index,
                                format!("{} · {}", index + 1, name),
                            );
                        }
                    });
                if ui.button("Добавить персонажа").clicked() {
                    self.profiles.push(UserProfile::default());
                    self.active = self.profiles.len() - 1;
                }
                if self.profiles.len() > 1 && ui.button("Удалить персонажа").clicked()
                {
                    self.confirm_delete_profile = Some(self.active);
                }
                ui.push_id(("profile", self.active), |ui| {
                    let profile = &mut self.profiles[self.active];
                    ui.label("Организация");
                    egui::ComboBox::from_id_salt("Организация")
                        .width(ui.available_width())
                        .truncate()
                        .selected_text(
                            organization(&profile.organization).map_or("Не выбрана", |o| o.name),
                        )
                        .show_ui(ui, |ui| {
                            for org in ORGANIZATIONS {
                                ui.selectable_value(
                                    &mut profile.organization,
                                    org.id.to_owned(),
                                    org.name,
                                );
                            }
                        });
                    ui.vertical(|ui| {
                        ui.label("Имя и фамилия");
                        ui.add(
                            egui::TextEdit::singleline(&mut profile.name)
                                .hint_text("Имя персонажа"),
                        );
                    });
                    ui.vertical(|ui| {
                        ui.label("Статик");
                        ui.text_edit_singleline(&mut profile.static_id);
                    });
                    ui.vertical(|ui| {
                        ui.label("Жетон");
                        ui.text_edit_singleline(&mut profile.badge);
                    });
                    ui.vertical(|ui| {
                        ui.label("Звание");
                        ui.text_edit_singleline(&mut profile.rank);
                    });
                    ui.vertical(|ui| {
                        ui.label("Должность");
                        ui.text_edit_singleline(&mut profile.role);
                    });
                });
            });
    }
}
