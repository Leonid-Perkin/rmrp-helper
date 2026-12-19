use super::*;
impl App {
    pub(in crate::app) fn settings_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            self.appearance_controls(ui, &ctx);
            self.window_controls(ui, &ctx);
            self.archive_controls(ui);
            ui.separator();
            self.desktop.controls(ui);
            ui.separator();
            self.catalog_controls(ui);
            ui.separator();
            self.updates.controls(ui);
        });
    }

    fn appearance_controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading("Настройки");
        ui.strong("Внешний вид");
        ui.horizontal_wrapped(|ui| {
            for (title, system, light) in [
                ("Graphite", false, false),
                ("Светлая", false, true),
                ("Системная", true, false),
            ] {
                if ui
                    .selectable_label(
                        self.system_theme == system && (system || self.light == light),
                        title,
                    )
                    .clicked()
                {
                    self.system_theme = system;
                    self.light = light;
                    self.apply_theme(ctx);
                }
            }
        });
        if ui
            .add(egui::Slider::new(&mut self.scale, 0.75..=2.0).text("Масштаб"))
            .changed()
        {
            ctx.set_zoom_factor(self.scale);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("Плотность списка");
            ui.selectable_value(&mut self.dense, false, "Обычная");
            ui.selectable_value(&mut self.dense, true, "Компактная");
        });
        ui.separator();
    }
    fn window_controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.strong("Окно");
        ui.label("Shift+F10 меняет компактный вид. Для системного сочетания назначьте запуск с --toggle-window. На Wayland сворачивание и возврат фокуса зависят от композитора.");
        ui.collapsing("Open Sans · лицензия Apache 2.0", |ui| {
            ui.label(include_str!("../../../fonts/LICENSE.txt"));
        });
        ui.label("Размеры окна заданы в пунктах интерфейса; оконная среда может изменить или отклонить запрос.");
        ui.horizontal_wrapped(|ui| {
            for (width, height) in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
                if ui.button(format!("{width:.0} × {height:.0}")).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                        width, height,
                    )));
                }
            }
        });
        let fullscreen = ctx.input(|input| input.viewport().fullscreen == Some(true));
        if ui
            .button(if fullscreen {
                "Выйти из полноэкранного режима"
            } else {
                "Полноэкранный режим"
            })
            .clicked()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
        }
        ui.separator();
    }
    fn archive_controls(&mut self, ui: &mut egui::Ui) {
        ui.strong("Резервная копия");
        ui.label("Архив включает профили, избранное, шаблоны и решения по статьям.");
        ui.label("Путь к файлу JSON");
        ui.add(
            egui::TextEdit::singleline(&mut self.settings_path).hint_text("Путь к архиву .json"),
        );
        if ui.button("Экспортировать настройки").clicked() {
            self.settings_message = Some(
                match write_settings(
                    &self.settings_path,
                    Appearance {
                        reviews: self.reviews(),
                        ..self.appearance()
                    },
                ) {
                    Ok(()) => "Настройки сохранены в новый файл.".into(),
                    Err(error) => format!("Ошибка экспорта: {error}"),
                },
            );
        }
        if ui.button("Проверить файл для импорта").clicked() {
            self.pending_settings = None;
            match read_settings(&self.settings_path) {
                Ok(settings) => {
                    self.pending_settings = Some(settings);
                    self.settings_message = None;
                }
                Err(error) => self.settings_message = Some(format!("Ошибка импорта: {error}")),
            }
        }
        if let Some(message) = &self.settings_message {
            ui.label(message);
        }
    }
}
