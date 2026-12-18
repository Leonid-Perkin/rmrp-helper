use eframe::egui::{self, Id, Pos2, Rect, Vec2, containers::panel::PanelState};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub fn narrow_layout(width_points: f32) -> bool {
    width_points < 900.0
}

pub fn navigation_id(narrow: bool, width: f32, desired: f32) -> &'static str {
    if narrow {
        "navigation_compact"
    } else if desired > navigation_cap(width, false) {
        "navigation_constrained"
    } else {
        "navigation"
    }
}

pub fn navigation_cap(width: f32, narrow: bool) -> f32 {
    if narrow {
        (width * 0.35).max(96.0)
    } else {
        (width - 608.0).clamp(184.0, 360.0)
    }
}

pub fn details_cap(remaining_points: f32) -> f32 {
    (remaining_points - 320.0).max(288.0)
}

pub fn details_id(ctx: &egui::Context, cap: f32) -> &'static str {
    let desired =
        PanelState::load(ctx, Id::new("details")).map_or(400.0, |state| state.rect.width());
    if desired > cap {
        "details_constrained"
    } else {
        "details"
    }
}

/// Portable dimensions in egui points; window position is deliberately excluded.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct WindowLayout {
    pub inner_size: Option<[f32; 2]>,
    pub navigation_width: Option<f32>,
    pub details_width: Option<f32>,
    pub maximized: Option<bool>,
    pub fullscreen: Option<bool>,
}

impl WindowLayout {
    pub fn merge_from(&mut self, other: &Self) {
        self.inner_size = other.inner_size.or(self.inner_size);
        self.navigation_width = other.navigation_width.or(self.navigation_width);
        self.details_width = other.details_width.or(self.details_width);
        self.maximized = other.maximized.or(self.maximized);
        self.fullscreen = other.fullscreen.or(self.fullscreen);
    }

    pub fn valid(&self) -> bool {
        let valid =
            |value: f32, min: f32, max: f32| value.is_finite() && (min..=max).contains(&value);
        self.inner_size.is_none_or(|[width, height]| {
            valid(width, 320.0, 8192.0) && valid(height, 240.0, 8192.0)
        }) && self
            .navigation_width
            .is_none_or(|width| valid(width, 96.0, 4096.0))
            && self
                .details_width
                .is_none_or(|width| valid(width, 96.0, 4096.0))
    }

    pub fn capture(&mut self, ctx: &egui::Context, details_visible: bool) {
        // On Wayland the compositor need not expose the window position, so
        // viewport.inner_rect can be None even though the drawable size is known.
        let screen_size = ctx.screen_rect().size();
        let candidate = ctx.input(|input| {
            let viewport = input.viewport();
            if viewport.minimized != Some(true) {
                if let Some(fullscreen) = viewport.fullscreen {
                    self.fullscreen = Some(fullscreen);
                }
                if viewport.fullscreen != Some(true)
                    && let Some(maximized) = viewport.maximized
                {
                    self.maximized = Some(maximized);
                }
            }
            if viewport.maximized == Some(true)
                || viewport.fullscreen == Some(true)
                || viewport.minimized == Some(true)
            {
                None
            } else {
                let size = viewport.inner_rect.map_or(screen_size, |rect| rect.size());
                Some([size.x, size.y])
            }
        });
        if let Some(size) = candidate
            && (WindowLayout {
                inner_size: Some(size),
                ..Default::default()
            })
            .valid()
        {
            self.inner_size = Some(size);
        }
        if let Some(state) = PanelState::load(ctx, Id::new("navigation")) {
            let width = state.rect.width();
            if (WindowLayout {
                navigation_width: Some(width),
                ..Default::default()
            })
            .valid()
            {
                self.navigation_width = Some(width);
            }
        }
        if details_visible && let Some(state) = PanelState::load(ctx, Id::new("details")) {
            let width = state.rect.width();
            if (WindowLayout {
                details_width: Some(width),
                ..Default::default()
            })
            .valid()
            {
                self.details_width = Some(width);
            }
        }
    }

    fn apply_panels(&self, ctx: &egui::Context) {
        for (name, width) in [
            ("navigation", self.navigation_width),
            ("details", self.details_width),
        ] {
            if let Some(width) = width {
                let state = PanelState {
                    rect: Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 1.0)),
                };
                ctx.data_mut(|data| data.insert_persisted(Id::new(name), state));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RestoreProgress {
    Waiting,
    Requested,
    TimedOut,
}

/// Requests the normal window state before applying a saved normal size.
/// A compositor may still refuse any request.
pub struct WindowRestore {
    layout: WindowLayout,
    started: Option<Instant>,
    target_maximized: Option<bool>,
    target_fullscreen: Option<bool>,
    last_maximized: Option<bool>,
    last_fullscreen: Option<bool>,
}

impl WindowRestore {
    pub fn new(layout: WindowLayout) -> Self {
        Self {
            layout,
            started: None,
            target_maximized: None,
            target_fullscreen: None,
            last_maximized: None,
            last_fullscreen: None,
        }
    }

    pub fn advance(&mut self, ctx: &egui::Context) -> RestoreProgress {
        let (maximized, fullscreen) =
            ctx.input(|input| (input.viewport().maximized, input.viewport().fullscreen));
        if self.started.is_none() {
            self.layout.apply_panels(ctx);
            self.target_maximized = self
                .layout
                .maximized
                .or_else(|| self.layout.inner_size.and(maximized));
            self.target_fullscreen = self
                .layout
                .fullscreen
                .or_else(|| self.layout.inner_size.and(fullscreen));
            self.last_maximized = maximized;
            self.last_fullscreen = fullscreen;
            if self.layout.inner_size.is_some()
                && (maximized == Some(true) || fullscreen == Some(true))
            {
                if fullscreen == Some(true) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                }
                if maximized == Some(true) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                }
                self.started = Some(Instant::now());
                ctx.request_repaint_after(Duration::from_millis(100));
                return RestoreProgress::Waiting;
            }
        } else if maximized == Some(true) || fullscreen == Some(true) {
            // Some compositors restore a fullscreen window into its former
            // maximized state. Ask for the new state to be cleared as well.
            if maximized == Some(true) && self.last_maximized != Some(true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            }
            if fullscreen == Some(true) && self.last_fullscreen != Some(true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            }
            self.last_maximized = maximized;
            self.last_fullscreen = fullscreen;
            if self
                .started
                .is_some_and(|start| start.elapsed() < Duration::from_secs(3))
            {
                ctx.request_repaint_after(Duration::from_millis(100));
                return RestoreProgress::Waiting;
            }
            self.request_modes(ctx);
            return RestoreProgress::TimedOut;
        }

        if let Some([width, height]) = self.layout.inner_size {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(width, height)));
        }
        self.request_modes(ctx);
        RestoreProgress::Requested
    }

    fn request_modes(&self, ctx: &egui::Context) {
        if let Some(maximized) = self.target_maximized {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(maximized));
        }
        if let Some(fullscreen) = self.target_fullscreen {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(fullscreen));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_dimensions_and_restores_panels() {
        let layout = WindowLayout {
            inner_size: Some([1280.0, 720.0]),
            navigation_width: Some(260.0),
            details_width: Some(420.0),
            maximized: Some(false),
            fullscreen: Some(true),
        };
        assert!(layout.valid());
        let ctx = egui::Context::default();
        layout.apply_panels(&ctx);
        assert_eq!(
            PanelState::load(&ctx, Id::new("navigation"))
                .unwrap()
                .size()
                .x,
            260.0
        );
        assert_eq!(
            PanelState::load(&ctx, Id::new("details")).unwrap().size().x,
            420.0
        );
        assert!(
            !WindowLayout {
                inner_size: Some([f32::NAN, 720.0]),
                ..Default::default()
            }
            .valid()
        );
        assert!(
            !WindowLayout {
                navigation_width: Some(1.0),
                ..Default::default()
            }
            .valid()
        );
        assert!(WindowLayout::default().valid());
    }

    #[test]
    fn desktop_panels_leave_room_for_filters_and_actions() {
        for width in [900., 960., 1199., 1200., 1920.] {
            let navigation = navigation_cap(width, false);
            let details = details_cap(width - navigation);
            assert!(navigation >= 184.);
            assert!(details >= 288.);
            assert!(width - navigation - details >= 320.);
        }
    }

    #[test]
    fn responsive_breakpoint_uses_logical_not_physical_width() {
        for (physical, zoom, expected) in [
            (1280.0, 1.0, false),
            (1280.0, 1.25, false),
            (1280.0, 1.5, true),
            (1280.0, 2.0, true),
            (1920.0, 2.0, false),
            (2560.0, 2.0, false),
        ] {
            assert_eq!(narrow_layout(physical / zoom), expected);
        }
        assert!(!narrow_layout(960.0));
        assert_eq!(navigation_id(false, 960.0, 700.0), "navigation_constrained");
    }

    #[test]
    fn capture_uses_drawable_size_without_wayland_window_position() {
        let ctx = egui::Context::default();
        let mut layout = WindowLayout::default();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1024.0, 768.0))),
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| layout.capture(ctx, false));
        assert_eq!(layout.inner_size, Some([1024.0, 768.0]));
    }

    #[test]
    fn archive_requests_window_size_and_modes() {
        let layout = WindowLayout {
            inner_size: Some([1280.0, 720.0]),
            maximized: Some(false),
            fullscreen: Some(true),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        let mut restore = WindowRestore::new(layout);
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            assert!(restore.advance(ctx) == RestoreProgress::Requested);
        });
        let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
        assert!(commands.iter().any(|command| matches!(command, egui::ViewportCommand::InnerSize(size) if *size == Vec2::new(1280.0, 720.0))));
        assert!(
            commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::Maximized(false)))
        );
        assert!(
            commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::Fullscreen(true)))
        );
    }

    #[test]
    fn constrained_panel_states_do_not_replace_wide_preferences() {
        let ctx = egui::Context::default();
        let layout = WindowLayout {
            navigation_width: Some(350.0),
            details_width: Some(600.0),
            ..Default::default()
        };
        layout.apply_panels(&ctx);
        assert_eq!(
            navigation_id(narrow_layout(650.0), 650.0, 350.0),
            "navigation_compact"
        );
        let cap = details_cap(960.0 - 350.0);
        assert_eq!(cap, 290.0);
        assert_eq!(details_id(&ctx, cap), "details_constrained");
        assert!(960.0 - 350.0 - cap >= 320.0);
        assert_eq!(details_id(&ctx, details_cap(1600.0 - 350.0)), "details");
        assert_eq!(
            PanelState::load(&ctx, Id::new("navigation"))
                .unwrap()
                .size()
                .x,
            350.0
        );
        assert_eq!(
            PanelState::load(&ctx, Id::new("details")).unwrap().size().x,
            600.0
        );
    }

    #[test]
    fn resize_after_zoom_uses_updated_pixels_per_point() {
        let ctx = egui::Context::default();
        let layout = WindowLayout {
            inner_size: Some([1000.0, 600.0]),
            ..Default::default()
        };
        let _ = ctx.run(egui::RawInput::default(), |ctx| ctx.set_zoom_factor(2.0));
        let mut restore = WindowRestore::new(layout);
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            assert_eq!(ctx.zoom_factor(), 2.0);
            assert_eq!(ctx.pixels_per_point(), 2.0);
            assert!(restore.advance(ctx) == RestoreProgress::Requested);
        });
        assert!(output.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .any(|command| matches!(command, egui::ViewportCommand::InnerSize(size) if *size == Vec2::new(1000.0, 600.0))));
    }

    #[test]
    fn maximized_window_waits_before_requesting_normal_size() {
        let ctx = egui::Context::default();
        let mut restore = WindowRestore::new(WindowLayout {
            inner_size: Some([1000.0, 600.0]),
            maximized: Some(false),
            ..Default::default()
        });
        let mut maximized_input = egui::RawInput::default();
        maximized_input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .maximized = Some(true);
        let first = ctx.run(maximized_input, |ctx| {
            assert!(restore.advance(ctx) == RestoreProgress::Waiting);
        });
        let commands = &first.viewport_output[&egui::ViewportId::ROOT].commands;
        assert!(
            commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Maximized(false)))
        );
        assert!(
            !commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::InnerSize(_)))
        );
        let mut normal_input = egui::RawInput::default();
        normal_input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .maximized = Some(false);
        let second = ctx.run(normal_input, |ctx| {
            assert!(restore.advance(ctx) == RestoreProgress::Requested);
        });
        assert!(second.viewport_output[&egui::ViewportId::ROOT].commands.iter().any(
            |c| matches!(c, egui::ViewportCommand::InnerSize(size) if *size == Vec2::new(1000.0, 600.0))
        ));
    }

    #[test]
    fn compositor_that_never_unmaximizes_times_out_without_resize() {
        let ctx = egui::Context::default();
        let mut restore = WindowRestore::new(WindowLayout {
            inner_size: Some([1000.0, 600.0]),
            maximized: Some(false),
            ..Default::default()
        });
        let mut input = egui::RawInput::default();
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .maximized = Some(true);
        let _ = ctx.run(input.clone(), |ctx| {
            assert!(restore.advance(ctx) == RestoreProgress::Waiting);
        });
        restore.started = Some(Instant::now() - Duration::from_secs(4));
        let output = ctx.run(input, |ctx| {
            assert!(restore.advance(ctx) == RestoreProgress::TimedOut);
        });
        assert!(
            !output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::InnerSize(_)))
        );
    }

    #[test]
    fn fullscreen_may_return_to_maximized_before_normal_size() {
        let ctx = egui::Context::default();
        let mut restore = WindowRestore::new(WindowLayout {
            inner_size: Some([1000.0, 600.0]),
            fullscreen: Some(false),
            maximized: Some(false),
            ..Default::default()
        });
        let input = |fullscreen, maximized| {
            let mut raw = egui::RawInput::default();
            let viewport = raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
            viewport.fullscreen = Some(fullscreen);
            viewport.maximized = Some(maximized);
            raw
        };
        let first = ctx.run(input(true, false), |ctx| {
            assert!(restore.advance(ctx) == RestoreProgress::Waiting);
        });
        assert!(
            first.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::Fullscreen(false)))
        );
        let second = ctx.run(input(false, true), |ctx| {
            assert!(restore.advance(ctx) == RestoreProgress::Waiting);
        });
        let commands = &second.viewport_output[&egui::ViewportId::ROOT].commands;
        assert!(
            commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::Maximized(false)))
        );
        assert!(
            !commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::InnerSize(_)))
        );
        let third = ctx.run(input(false, false), |ctx| {
            assert!(restore.advance(ctx) == RestoreProgress::Requested);
        });
        assert!(third.viewport_output[&egui::ViewportId::ROOT].commands.iter().any(
            |command| matches!(command, egui::ViewportCommand::InnerSize(size) if *size == Vec2::new(1000.0, 600.0))
        ));
    }

    #[test]
    fn legacy_archive_does_not_clear_saved_dimensions() {
        let mut current = WindowLayout {
            inner_size: Some([1200.0, 700.0]),
            navigation_width: Some(300.0),
            ..Default::default()
        };
        current.merge_from(&WindowLayout::default());
        assert_eq!(current.inner_size, Some([1200.0, 700.0]));
        assert_eq!(current.navigation_width, Some(300.0));
    }
}
