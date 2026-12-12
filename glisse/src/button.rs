use egui::{Color32, FontId, Response, Sense, Ui, Vec2};

use crate::{
    optics::{paint_glass, GlassStyle},
    press::{Feel, PressState},
    spinner::Spinner,
    theme::{lerp_color, with_alpha_mul, CornerShape, GlassVariant, GlisseTheme, Size},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Glass,
    Filled,
}

/// Liquid Glass button matching `glisse/src/button.tsx`.
pub struct Button<'a> {
    pub label: Option<&'a str>,
    pub icon: Option<&'a str>,
    pub variant: ButtonVariant,
    pub destructive: bool,
    pub tint: Option<Color32>,
    pub loading: bool,
    pub disabled: bool,
    pub size: Size,
    pub corner_shape: CornerShape,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label: Some(label),
            icon: None,
            variant: ButtonVariant::Glass,
            destructive: false,
            tint: None,
            loading: false,
            disabled: false,
            size: Size::Md,
            corner_shape: CornerShape::Round,
        }
    }

    pub fn icon_only(icon: &'a str) -> Self {
        Self {
            label: None,
            icon: Some(icon),
            variant: ButtonVariant::Glass,
            destructive: false,
            tint: None,
            loading: false,
            disabled: false,
            size: Size::Md,
            corner_shape: CornerShape::Round,
        }
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn tint(mut self, tint: Color32) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let height = self.size.height();
        let font_id = FontId::proportional(self.size.font_size());
        let pad_x = self.size.padding_x();

        let text_galley = self.label.map(|t| {
            ui.painter().layout_no_wrap(t.to_owned(), font_id.clone(), Color32::WHITE)
        });
        let icon_galley = if !self.loading {
            self.icon.map(|ic| ui.painter().layout_no_wrap(ic.to_owned(), font_id.clone(), Color32::WHITE))
        } else {
            None
        };

        let spinner_w = if self.loading { Spinner::pixel_size(Size::Sm) } else { 0.0 };
        let icon_w = icon_galley.as_ref().map_or(0.0, |g| g.size().x);
        let leading_w = spinner_w.max(icon_w);
        let gap = if leading_w > 0.0 && text_galley.is_some() { 6.0 } else { 0.0 };
        let text_w = text_galley.as_ref().map_or(0.0, |g| g.size().x);

        let is_circle = text_galley.is_none();
        let desired_w = if is_circle {
            height
        } else {
            (pad_x * 2.0 + leading_w + gap + text_w).max(height)
        };

        let id = ui.next_auto_id();
        let width_spring_id = id.with("w_spring");
        let mut width_spring = ui.ctx().data(|d| {
            d.get_temp::<crate::spring::Spring>(width_spring_id)
                .unwrap_or_else(|| crate::spring::Spring::new(desired_w, 600.0, 46.0))
        });
        if (width_spring.target - desired_w).abs() > 0.5 {
            width_spring.set(desired_w, false, None);
        }
        let anim_w = width_spring.tick(ui.ctx()).max(height);
        ui.ctx().data_mut(|d| d.insert_temp(width_spring_id, width_spring));

        let enabled = !self.disabled && !self.loading;
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let (rect, response) = ui.allocate_exact_size(Vec2::new(anim_w, height), sense);

        if ui.is_rect_visible(rect) {
            let xform = PressState::update(ui.ctx(), id.with("press"), &response, enabled, true, Feel::POINTER);
            let drawn_rect = xform.apply(rect);
            let radius = drawn_rect.height() * 0.5;
            let painter = ui.painter();

            let (fg_color, glass_tint, fill_override) = if self.destructive {
                let tint = self.tint.unwrap_or(theme.destructive);
                (Color32::WHITE, Some(tint), Some(tint))
            } else if self.variant == ButtonVariant::Filled {
                let fill = self.tint.unwrap_or(theme.fill);
                (Color32::WHITE, Some(fill), Some(fill))
            } else {
                let fg = self.tint.unwrap_or(theme.foreground);
                (fg, self.tint, None)
            };

            let alpha_mul = if self.disabled { 0.45 } else { 1.0 };

            if let Some(fill) = fill_override {
                let fill = with_alpha_mul(
                    if xform.pressed {
                        lerp_color(fill, Color32::BLACK, 0.14)
                    } else if response.hovered() && enabled {
                        lerp_color(fill, Color32::WHITE, 0.10)
                    } else {
                        fill
                    },
                    alpha_mul,
                );
                let cr = egui::CornerRadius::same((radius.round()).clamp(0.0, 255.0) as u8);
                if theme.drop != Color32::TRANSPARENT {
                    painter.rect_filled(drawn_rect.translate(Vec2::new(0.0, 2.0)).expand(1.5), cr, theme.drop);
                }
                painter.rect_filled(drawn_rect, cr, fill);
                crate::optics::paint_specular_rim(painter, drawn_rect, radius, self.corner_shape.exponent(), theme.rim_shine, theme.dark);
                if response.has_focus() {
                    painter.rect_stroke(drawn_rect.expand(2.5), cr, egui::Stroke::new(2.0, theme.ring), egui::StrokeKind::Outside);
                }
            } else {
                paint_glass(
                    painter,
                    drawn_rect,
                    radius,
                    &theme,
                    GlassStyle {
                        variant: GlassVariant::Regular,
                        corner_shape: self.corner_shape,
                        tint: glass_tint.map(|c| with_alpha_mul(c, 0.35)),
                        hovered: enabled && response.hovered(),
                        pressed: xform.pressed,
                        focused: response.has_focus(),
                        pointer_uv: xform.pointer_uv,
                        shadow_scale: alpha_mul,
                        ..Default::default()
                    },
                );
            }

            let content_fg = with_alpha_mul(fg_color, alpha_mul);
            let total_content_w = leading_w + gap + text_w;
            let mut cursor_x = drawn_rect.center().x - total_content_w * 0.5;
            let cy = drawn_rect.center().y;

            if self.loading {
                let spinner_center = egui::pos2(cursor_x + spinner_w * 0.5, cy);
                Spinner::paint_at(painter, spinner_center, spinner_w, content_fg, ui.ctx().input(|i| i.time));
                ui.ctx().request_repaint();
                cursor_x += spinner_w + gap;
            } else if let Some(ig) = icon_galley {
                let pos = egui::pos2(cursor_x, cy - ig.size().y * 0.5);
                painter.galley(pos, ig, content_fg);
                cursor_x += icon_w + gap;
            }

            if let Some(tg) = text_galley {
                let pos = egui::pos2(cursor_x, cy - tg.size().y * 0.5);
                painter.galley(pos, tg, content_fg);
            }
        }

        response
    }
}
