use super::*;
use egui::FontId;
pub fn result_height(dense: bool) -> f32 {
    if dense { 38. } else { 56. }
}

pub fn result_row(
    dense: bool,
    ui: &mut egui::Ui,
    reference: &str,
    title: &str,
    active: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), result_height(dense)),
        egui::Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            true,
            active,
            format!("{reference} — {title}"),
        )
    });
    let style = ui.style().interact_selectable(&response, active);
    let painter = ui.painter();
    let accent = ui.visuals().selection.stroke;
    let stroke = if response.has_focus() || response.hovered() || active {
        accent
    } else {
        style.bg_stroke
    };
    painter.rect(
        rect,
        7,
        style.weak_bg_fill,
        stroke,
        egui::StrokeKind::Inside,
    );
    let mut truncated = false;
    let merged;
    let lines = if dense {
        merged = format!("{reference} · {title}");
        vec![(merged.as_str(), 9., 14., ui.visuals().text_color())]
    } else {
        vec![
            (reference, 6., 13., accent.color),
            (title, 26., 15., ui.visuals().text_color()),
        ]
    };
    for (text, offset, size, color) in lines {
        let w = (rect.width() - 32.).max(1.);
        let mut job =
            egui::text::LayoutJob::simple(text.to_owned(), FontId::proportional(size), color, w);
        job.wrap = egui::text::TextWrapping::truncate_at_width(w);
        let galley = ui.fonts(|fonts| fonts.layout_job(job));
        truncated |= galley.elided;
        painter.galley(rect.min + egui::vec2(16., offset), galley, color);
    }
    if truncated {
        response.on_hover_text(format!("{reference} — {title}"))
    } else {
        response
    }
}

pub(super) fn copy(ui: &egui::Ui, notice: &mut Option<(Instant, String)>, text: String) {
    if text.trim().is_empty() {
        *notice = Some((Instant::now(), "Нет текста для копирования".into()));
        return;
    }
    ui.ctx().copy_text(text);
    *notice = Some((Instant::now(), "Запрос копирования отправлен".into()));
}

impl App {
    pub(super) fn show_notice(&mut self, ctx: &egui::Context) {
        let Some((at, message)) = &self.notice else {
            return;
        };
        let Some(left) = Duration::from_secs(2).checked_sub(at.elapsed()) else {
            self.notice = None;
            return;
        };
        ctx.request_repaint_after(left);
        egui::Area::new("notice".into())
            .anchor(egui::Align2::CENTER_BOTTOM, [0., -12.])
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_max_width((ctx.screen_rect().width() - 48.).min(420.));
                    ui.label(message);
                });
            });
    }
}
