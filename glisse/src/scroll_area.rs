use egui::{InnerResponse, Pos2, Rect, Stroke, Ui};

use crate::theme::{with_alpha_mul, GlisseTheme};

/// A view that scrolls under a bar or above a foot, drawing edge fades and hairlines
/// when content scrolls past them, matching `glisse/src/scroll-area.tsx`.
pub struct ScrollArea {
    pub bar: Option<f32>,
    pub foot: Option<f32>,
    pub max_height: f32,
}

impl Default for ScrollArea {
    fn default() -> Self {
        Self {
            bar: None,
            foot: None,
            max_height: 320.0,
        }
    }
}

impl ScrollArea {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bar(mut self, bar_height: f32) -> Self {
        self.bar = Some(bar_height);
        self
    }

    pub fn foot(mut self, foot_height: f32) -> Self {
        self.foot = Some(foot_height);
        self
    }

    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height;
        self
    }

    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let scroll_out = egui::ScrollArea::vertical()
            .max_height(self.max_height)
            .show(ui, |ui| {
                if let Some(bar_h) = self.bar {
                    ui.add_space(bar_h);
                }
                let res = add_contents(ui);
                if let Some(foot_h) = self.foot {
                    ui.add_space(foot_h);
                }
                res
            });

        let rect = scroll_out.inner_rect;
        let offset_y = scroll_out.state.clamped_offset().y;
        let max_scroll = (scroll_out.content_size.y - rect.height()).max(0.0);
        let painter = ui.painter();

        if let Some(bar_h) = self.bar {
            if offset_y > 1.0 {
                let y = rect.top() + bar_h;
                let fade_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), y));
                painter.rect_filled(fade_rect, 0.0, with_alpha_mul(theme.surface, 0.65));
                painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0, theme.separator));
            }
        }

        if let Some(foot_h) = self.foot {
            if offset_y < max_scroll - 1.0 {
                let y = rect.bottom() - foot_h;
                let fade_rect = Rect::from_min_max(Pos2::new(rect.left(), y), rect.max);
                painter.rect_filled(fade_rect, 0.0, with_alpha_mul(theme.surface, 0.65));
                painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0, theme.separator));
            }
        }

        InnerResponse::new(scroll_out.inner, ui.interact(rect, ui.next_auto_id(), egui::Sense::hover()))
    }
}
