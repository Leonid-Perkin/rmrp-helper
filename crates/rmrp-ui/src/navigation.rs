use super::Section;
use eframe::egui::{self, Align2, Stroke, vec2};

pub const SECTIONS: [Section; 6] = [
    Section::Laws,
    Section::Favorites,
    Section::Calculator,
    Section::Binder,
    Section::Profiles,
    Section::Settings,
];

pub fn row(ui: &mut egui::Ui, section: Section, active: bool) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 40.), egui::Sense::click());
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
    p.text(
        origin + vec2(18., 0.),
        Align2::LEFT_CENTER,
        section.label(),
        egui::TextStyle::Button.resolve(ui.style()),
        ink,
    );
    response
}
