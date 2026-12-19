use super::*;
use eframe::egui::{self, Align2, Stroke, vec2};

pub const SECTIONS: [Section; 6] = [
    Section::Laws,
    Section::Favorites,
    Section::Calculator,
    Section::Binder,
    Section::Profiles,
    Section::Settings,
];

fn row(icons: bool, ui: &mut egui::Ui, section: Section, active: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(if icons { 40. } else { ui.available_width() }, 40.),
        egui::Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            true,
            active,
            section.label(),
        )
    });
    let style = ui.style().interact_selectable(&response, active);
    let p = ui.painter();
    let ink = if active {
        ui.visuals().selection.stroke.color
    } else {
        style.text_color()
    };
    p.rect_filled(rect, 7, style.weak_bg_fill);
    if response.has_focus() || response.hovered() {
        p.rect_stroke(
            rect,
            7,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Inside,
        );
    }
    let origin = rect.left_center() + vec2(20., 0.);
    let stroke = Stroke::new(1.6_f32, ink);
    let line = |points: &[(f32, f32)]| {
        p.add(egui::Shape::line(
            points.iter().map(|&(x, y)| origin + vec2(x, y)).collect(),
            stroke,
        ));
    };
    match section {
        Section::Laws => {
            line(&[
                (-8., -7.),
                (0., -5.),
                (8., -7.),
                (8., 6.),
                (0., 8.),
                (-8., 6.),
                (-8., -7.),
            ]);
            line(&[(0., -5.), (0., 8.)]);
        }
        Section::Favorites => line(&[
            (-6., 8.),
            (-6., -8.),
            (6., -8.),
            (6., 8.),
            (0., 4.),
            (-6., 8.),
        ]),
        Section::Calculator => {
            line(&[(-6., 8.), (-6., -8.), (6., -8.), (6., 8.), (-6., 8.)]);
            line(&[(-4., -3.), (4., -3.)]);
            for x in [-3., 0., 3.] {
                for y in [1., 4.] {
                    p.circle_filled(origin + vec2(x, y), 1., ink);
                }
            }
        }
        Section::Binder => line(&[
            (-8., -6.),
            (8., -6.),
            (8., 5.),
            (-1., 5.),
            (-6., 9.),
            (-6., 5.),
            (-8., 5.),
            (-8., -6.),
        ]),
        Section::Profiles => {
            p.circle_stroke(origin + vec2(0., -4.), 3.5, stroke);
            line(&[
                (-7., 8.),
                (-6., 4.),
                (-3., 2.),
                (3., 2.),
                (6., 4.),
                (7., 8.),
            ]);
        }
        Section::Settings => {
            for (x, y) in [(-3., -4.), (3., 4.)] {
                line(&[(-8., y), (x - 2., y)]);
                line(&[(x + 2., y), (8., y)]);
                p.circle_stroke(origin + vec2(x, y), 2., stroke);
            }
        }
    }
    if icons {
        return response.on_hover_text(section.label());
    }
    p.text(
        origin + vec2(18., 0.),
        Align2::LEFT_CENTER,
        section.label(),
        egui::TextStyle::Button.resolve(ui.style()),
        ink,
    );
    response
}

fn rail(width: f32, expanded: bool) -> bool {
    (900.0..1200.0).contains(&width) && !expanded
}

impl App {
    fn choose(&mut self, section: Section) {
        if self.section != section {
            self.details_open = false;
        }
        self.section = section;
    }

    pub(super) fn navigation(&mut self, ctx: &egui::Context, width: f32, saved: f32) {
        let narrow = self.compact || window_settings::narrow_layout(width);
        let icons = rail(width, self.rail_expanded);
        egui::TopBottomPanel::top("view_mode")
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.window_fill)
                    .inner_margin(8),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if narrow {
                        for &section in &SECTIONS[..4] {
                            if row(true, ui, section, self.section == section).clicked() {
                                self.choose(section);
                            }
                        }
                        ui.menu_button("Ещё", |ui| {
                            for section in SECTIONS {
                                if ui
                                    .selectable_label(section == self.section, section.label())
                                    .clicked()
                                {
                                    self.choose(section);
                                    ui.close_menu();
                                }
                            }
                        });
                    } else if width < 1200.
                        && ui
                            .button(if icons {
                                "Развернуть меню"
                            } else {
                                "Свернуть меню"
                            })
                            .clicked()
                    {
                        self.rail_expanded = !self.rail_expanded;
                    }
                    if ui
                        .button(if width < 600. {
                            "Вид"
                        } else if self.compact {
                            "Обычный · Shift+F10"
                        } else {
                            "Компакт · Shift+F10"
                        })
                        .on_hover_text("Переключить компактный вид в активном окне")
                        .clicked()
                    {
                        self.compact = !self.compact;
                    }
                    if !narrow {
                        theme::secondary(ui, "Ctrl / Cmd + F   Поиск");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let name = &self.profiles[self.active].name;
                            ui.add(
                                egui::Label::new(if name.is_empty() {
                                    "Профиль без имени"
                                } else {
                                    name
                                })
                                .truncate(),
                            );
                        });
                    }
                });
            });
        if narrow {
            return;
        }
        let panel = if icons {
            egui::SidePanel::left("rail")
                .exact_width(64.)
                .resizable(false)
                .frame(theme::surface(ctx).inner_margin(12))
        } else {
            egui::SidePanel::left(window_settings::navigation_id(false, width, saved))
                .resizable(true)
                .frame(theme::surface(ctx))
                .min_width(184.)
                .default_width(200.)
                .max_width(window_settings::navigation_cap(width, false))
        };
        panel.show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if !icons {
                    ui.heading("RMRP Helper");
                    theme::secondary(ui, concat!(env!("CARGO_PKG_VERSION"), " Preview"));
                    ui.add_space(8.);
                }
                for section in SECTIONS {
                    if row(icons, ui, section, section == self.section).clicked() {
                        self.choose(section);
                    }
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rail_is_limited_to_medium_windows() {
        for width in [899., 1200., 1440.] {
            assert!(!super::rail(width, false));
        }
        for width in [900., 1199.] {
            assert!(super::rail(width, false));
            assert!(!super::rail(width, true));
        }
    }
}
