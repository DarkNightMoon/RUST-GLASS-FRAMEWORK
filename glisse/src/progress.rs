use egui::{CornerRadius, Rect, Response, Sense, Ui, Vec2};

use crate::theme::GlisseTheme;

/// A bar that fills as something gets done, matching `glisse/src/progress.tsx`.
/// When `value` is `None`, renders an indeterminate sliding pill.
pub struct Progress {
    pub value: Option<f32>,
    pub max: f32,
    pub width: f32,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            value: None,
            max: 1.0,
            width: 200.0,
        }
    }
}

impl Progress {
    pub fn determinate(value: f32, max: f32) -> Self {
        Self {
            value: Some(value),
            max,
            width: 200.0,
        }
    }

    pub fn indeterminate() -> Self {
        Self::default()
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let height = 6.0;
        let width = self.width.min(ui.available_width()).max(40.0);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

        if ui.is_rect_visible(rect) {
            let theme = GlisseTheme::from_ctx(ui.ctx());
            let painter = ui.painter();
            let cr = CornerRadius::same(3);

            painter.rect_filled(rect, cr, theme.rail);

            match self.value {
                Some(v) => {
                    let frac = if self.max > 0.0 {
                        (v / self.max).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    if frac > 0.0 {
                        let fill_w = (rect.width() * frac).max(height.min(rect.width()));
                        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w, height));
                        painter.rect_filled(fill_rect, cr, theme.fill);
                    }
                }
                None => {
                    let time = ui.ctx().input(|i| i.time);
                    let t = ((time * 0.75).fract()) as f32;
                    let pill_w = rect.width() * 0.35;
                    let travel = rect.width() + pill_w;
                    let x = rect.left() - pill_w + travel * t;
                    let pill_rect = Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(pill_w, height))
                        .intersect(rect);
                    if pill_rect.is_positive() {
                        painter.rect_filled(pill_rect, cr, theme.fill);
                    }
                    ui.ctx().request_repaint();
                }
            }
        }

        response
    }
}
