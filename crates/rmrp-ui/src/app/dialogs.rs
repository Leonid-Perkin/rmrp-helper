use super::*;
impl App {
    fn restore_settings(&mut self, ctx: &egui::Context, settings: Appearance) {
        let total = settings.reviews.len();
        let count = self.merge_reviews(settings.reviews);
        self.check_reviews();
        self.desktop.configure(settings.shortcut);
        self.dense = settings.dense;
        self.system_theme = settings.system_theme;
        self.light = settings.light;
        self.scale = settings.scale;
        self.profiles = settings.profiles;
        self.active = settings.active;
        self.favorites = settings.favorites;
        self.templates = settings.templates;
        self.apply_theme(ctx);
        ctx.set_zoom_factor(self.scale);
        self.window_layout.merge_from(&settings.window_layout);
        self.pending_window_apply = (settings.window_layout
            != window_settings::WindowLayout::default())
        .then(|| window_settings::WindowRestore::new(settings.window_layout));
        ctx.request_repaint();
        self.settings_message = Some(format!(
            "Настройки импортированы. Решений добавлено {count} из {total}. Совпадающие ID сохранены без замены."
        ));
    }

    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        if self.pending_settings.is_some() {
            egui::Modal::new("Заменить текущие настройки?".into()).show(ctx, |ui| {
                ui.set_width((ctx.screen_rect().width()-48.).clamp(128.,384.));
                ui.strong("Заменить текущие настройки?");
                    ui.label("Текущие профили, избранное и шаблоны будут заменены. Сначала сохраните резервную копию.");
                    if ui.button("Отмена").clicked() || ui.input(|i|i.key_pressed(egui::Key::Escape)) {
                        self.pending_settings = None;
                    }
                    if ui.button("Заменить").clicked()
                        && let Some(settings) = self.pending_settings.take()
                    {
self.restore_settings(ctx,settings);
                    }
                });
        }
        if let Some(index) = self.confirm_delete_template {
            egui::Modal::new("Удалить шаблон?".into()).show(ctx, |ui| {
                ui.set_width((ctx.screen_rect().width() - 48.).clamp(128., 384.));
                ui.strong("Удалить шаблон?");
                ui.label("Пользовательская отыгровка будет удалена.");
                if ui.button("Отмена").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    self.confirm_delete_template = None;
                }
                if ui.button("Удалить").clicked() {
                    if index < self.templates.len() {
                        self.templates.remove(index);
                    }
                    self.confirm_delete_template = None;
                }
            });
        }
        if let Some(index) = self.confirm_delete_profile {
            egui::Modal::new("Удалить персонажа?".into()).show(ctx, |ui| {
                ui.set_width((ctx.screen_rect().width() - 48.).clamp(128., 384.));
                ui.strong("Удалить персонажа?");
                ui.label("Данные этого персонажа будут удалены из настроек.");
                if ui.button("Отмена").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    self.confirm_delete_profile = None;
                }
                if ui.button("Удалить").clicked() {
                    if self.profiles.len() > 1 && index < self.profiles.len() {
                        self.profiles.remove(index);
                        if self.active > index {
                            self.active -= 1;
                        }
                        self.active = self.active.min(self.profiles.len() - 1);
                    }
                    self.confirm_delete_profile = None;
                }
            });
        }
    }
}
