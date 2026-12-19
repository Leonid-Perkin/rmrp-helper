use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke, TextStyle};

fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

pub fn apply(ctx: &egui::Context, light: bool) {
    let mut visuals = if light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    let (background, surface, control, border, ink, accent, selected) = if light {
        (
            0xf3f4f6, 0xffffff, 0xe9ebef, 0xc3c8d0, 0x20242a, 0x79501b, 0xf0dfc2,
        )
    } else {
        (
            0x111419, 0x191d24, 0x252b34, 0x303744, 0xf1f3f5, 0xe4ba6c, 0x453924,
        )
    };
    visuals.panel_fill = rgb(background);
    visuals.window_fill = rgb(surface);
    visuals.extreme_bg_color = rgb(surface);
    visuals.faint_bg_color = rgb(control);
    visuals.hyperlink_color = rgb(accent);
    visuals.selection.bg_fill = rgb(selected);
    visuals.selection.stroke = Stroke::new(1.0_f32, rgb(accent));
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, rgb(border));
    visuals.window_stroke = Stroke::new(1.0_f32, rgb(border));
    visuals.widgets.noninteractive.bg_fill = rgb(surface);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, rgb(ink));
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.bg_fill = rgb(control);
        widget.weak_bg_fill = rgb(control);
        widget.bg_stroke = Stroke::new(1.0_f32, rgb(border));
        widget.fg_stroke = Stroke::new(1.0_f32, rgb(ink));
        widget.corner_radius = CornerRadius::same(7);
    }
    visuals.widgets.hovered.bg_stroke = Stroke::new(2.0_f32, rgb(accent));
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, rgb(accent));
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, rgb(accent));
    let mut style = egui::Style {
        visuals,
        ..Default::default()
    };
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size = egui::vec2(36.0, 30.0);
    style.text_styles.extend([
        (
            TextStyle::Heading,
            FontId::new(22.0, egui::FontFamily::Name("heading".into())),
        ),
        (TextStyle::Body, FontId::proportional(15.0)),
        (TextStyle::Button, FontId::proportional(14.0)),
        (TextStyle::Small, FontId::proportional(12.0)),
    ]);
    ctx.set_theme(if light {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    });
    ctx.set_style(style);
}

pub fn primary(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let (fill, ink) = if ui.visuals().dark_mode {
        (rgb(0xe4ba6c), rgb(0x111419))
    } else {
        (rgb(0x79501b), Color32::WHITE)
    };
    let response = ui.add(
        egui::Button::new(egui::RichText::new(label).color(ink).strong())
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, fill)),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.),
            8,
            Stroke::new(2.0_f32, ui.visuals().text_color()),
            egui::StrokeKind::Outside,
        );
    }
    response
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, data) in [
        (
            "Open Sans",
            include_bytes!("../fonts/OpenSans-Regular.ttf").as_slice(),
        ),
        (
            "Semibold",
            include_bytes!("../fonts/OpenSans-Semibold.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(data).into());
    }
    let body = fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap();
    body.insert(0, "Open Sans".into());
    let mut heading = body.clone();
    heading.insert(0, "Semibold".into());
    fonts
        .families
        .insert(egui::FontFamily::Name("heading".into()), heading);
    ctx.set_fonts(fonts);
}

pub fn surface(ctx: &egui::Context) -> egui::Frame {
    egui::Frame::new()
        .fill(ctx.style().visuals.window_fill)
        .inner_margin(16)
}
pub fn secondary(ui: &mut egui::Ui, text: &str) {
    ui.colored_label(
        if ui.visuals().dark_mode {
            rgb(0xa4adba)
        } else {
            rgb(0x505963)
        },
        text,
    );
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphite_theme_keeps_light_and_dark_preferences_distinct() {
        let ctx = egui::Context::default();
        apply(&ctx, false);
        assert!(ctx.style().visuals.dark_mode);
        assert_eq!(ctx.style().visuals.panel_fill, rgb(0x111419));
        assert_eq!(ctx.style().visuals.selection.stroke.color, rgb(0xe4ba6c));
        apply(&ctx, true);
        assert!(!ctx.style().visuals.dark_mode);
        assert_eq!(ctx.style().visuals.panel_fill, rgb(0xf3f4f6));
        apply(&ctx, false);
        assert_eq!(ctx.style().visuals.panel_fill, rgb(0x111419));
    }
}
