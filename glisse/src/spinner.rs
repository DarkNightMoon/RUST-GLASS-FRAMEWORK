use egui::{Pos2, Response, Sense, Stroke, Ui, Vec2};

use crate::theme::{with_alpha_mul, GlisseTheme, Size};

/// Eight spokes that light in turn while something of unknown length goes on,
/// matching `glisse/src/spinner.tsx` (16, 20, or 32 px).
pub struct Spinner {
    pub size: Size,
    pub color: Option<egui::Color32>,
}

impl Default for Spinner {
    fn default() -> Self {
        Self {
            size: Size::Md,
            color: None,
        }
    }
}

impl Spinner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: egui::Color32) -> Self {
        self.color = Some(color);
        self
    }

    pub fn pixel_size(size: Size) -> f32 {
        match size {
            Size::Sm => 16.0,
            Size::Md => 20.0,
            Size::Lg => 32.0,
        }
    }

    pub fn paint_at(painter: &egui::Painter, center: Pos2, diameter: f32, color: egui::Color32, time: f64) {
        let spokes = 8;
        let inner = diameter * 0.24;
        let outer = diameter * 0.46;
        let stroke_w = (diameter * 0.1).max(1.5);
        let phase = (time * 1.25).fract() as f32; // ~0.8s per revolution

        for i in 0..spokes {
            let angle = (i as f32 / spokes as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let (sin_a, cos_a) = angle.sin_cos();
            let dir = Vec2::new(cos_a, sin_a);

            // Fade each spoke smoothly behind the active head
            let dist = (phase - i as f32 / spokes as f32).rem_euclid(1.0);
            let alpha = (1.0 - dist * 0.85).clamp(0.15, 1.0);
            let spoke_color = with_alpha_mul(color, alpha);

            painter.line_segment(
                [center + dir * inner, center + dir * outer],
                Stroke::new(stroke_w, spoke_color),
            );
        }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let dim = Self::pixel_size(self.size);
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(dim), Sense::hover());
        if ui.is_rect_visible(rect) {
            let theme = GlisseTheme::from_ctx(ui.ctx());
            let color = self.color.unwrap_or(theme.foreground);
            let time = ui.ctx().input(|i| i.time);
            Self::paint_at(ui.painter(), rect.center(), dim, color, time);
            ui.ctx().request_repaint();
        }
        response
    }
}
