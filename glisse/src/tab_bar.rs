use egui::{Color32, FontId, Pos2, Rect, Response, Sense, Ui, Vec2};

use crate::{
    optics::{paint_glass, paint_lens, GlassStyle},
    spring::Spring,
    theme::{GlisseTheme, GlassVariant},
};

#[derive(Debug, Clone)]
pub struct TabBarItem<'a> {
    pub value: &'a str,
    pub label: &'a str,
    pub icon: Option<&'a str>,
}

impl<'a> TabBarItem<'a> {
    pub fn new(value: &'a str, label: &'a str) -> Self {
        Self {
            value,
            label,
            icon: None,
        }
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[derive(Debug, Clone)]
struct TabBarState {
    pos: Spring,
    lift: Spring,
    dragging: bool,
}

impl TabBarState {
    fn new(idx: f32) -> Self {
        Self {
            pos: Spring::new(idx, 600.0, 44.0),
            lift: Spring::new(0.0, 1400.0, 65.0),
            dragging: false,
        }
    }
}

/// iOS 26 Liquid Glass tab bar matching `glisse/src/tab-bar.tsx`.
pub struct TabBar<'a> {
    pub items: &'a [TabBarItem<'a>],
    pub selected: &'a mut Option<String>,
    pub width: Option<f32>,
}

impl<'a> TabBar<'a> {
    pub fn new(items: &'a [TabBarItem<'a>], selected: &'a mut Option<String>) -> Self {
        Self {
            items,
            selected,
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let count = self.items.len().max(1);
        let has_icons = self.items.iter().any(|it| it.icon.is_some());
        let height = if has_icons { 54.0 } else { 42.0 };
        let total_w = self.width.unwrap_or((count as f32 * 84.0).max(160.0)).min(ui.available_width());

        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(total_w, height), Sense::click_and_drag());
        let id = response.id;
        let selected_idx = self
            .selected
            .as_deref()
            .and_then(|v| self.items.iter().position(|it| it.value == v))
            .unwrap_or(0);

        let mut state = ui.ctx().data(|d| d.get_temp::<TabBarState>(id).unwrap_or_else(|| TabBarState::new(selected_idx as f32)));
        let inset = 4.0;
        let slot_w = (rect.width() - inset * 2.0).max(1.0) / count as f32;

        if response.is_pointer_button_down_on() {
            state.dragging = true;
            state.lift.set(1.0, false, None);
            if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                let target_idx = (((pos.x - (rect.left() + inset)) / slot_w) - 0.5).clamp(0.0, (count - 1) as f32);
                state.pos.set(target_idx, false, None);
                let nearest = target_idx.round() as usize;
                if let Some(item) = self.items.get(nearest) {
                    if self.selected.as_deref() != Some(item.value) {
                        *self.selected = Some(item.value.to_owned());
                        response.mark_changed();
                    }
                }
            }
        } else {
            if state.dragging {
                state.dragging = false;
                state.lift.set(0.0, false, None);
            }
            if response.clicked() {
                if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                    let idx = ((pos.x - (rect.left() + inset)) / slot_w).floor().clamp(0.0, (count - 1) as f32) as usize;
                    if let Some(item) = self.items.get(idx) {
                        *self.selected = Some(item.value.to_owned());
                        response.mark_changed();
                    }
                }
            }
            let target = self
                .selected
                .as_deref()
                .and_then(|v| self.items.iter().position(|it| it.value == v))
                .unwrap_or(0) as f32;
            state.pos.set(target, false, None);
        }

        let pos_v = state.pos.tick(ui.ctx());
        let lift_v = state.lift.tick(ui.ctx()).clamp(0.0, 1.0);
        ui.ctx().data_mut(|d| d.insert_temp(id, state));

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            paint_glass(
                painter,
                rect,
                height * 0.5,
                &theme,
                GlassStyle {
                    variant: GlassVariant::Regular,
                    ..Default::default()
                },
            );

            if !self.items.is_empty() {
                let pill_x = rect.left() + inset + pos_v * slot_w;
                let pill_rect = Rect::from_min_size(
                    Pos2::new(pill_x, rect.top() + inset),
                    Vec2::new(slot_w, height - inset * 2.0),
                )
                .expand(lift_v * 3.0);
                paint_lens(painter, pill_rect, pill_rect.height() * 0.5, &theme, lift_v, Some(theme.selection));
            }

            for (i, item) in self.items.iter().enumerate() {
                let is_sel = self.selected.as_deref() == Some(item.value);
                let col = if is_sel { theme.fill } else { theme.foreground };
                let cx = rect.left() + inset + (i as f32 + 0.5) * slot_w;

                if let Some(icon) = item.icon {
                    let ig = painter.layout_no_wrap(icon.to_owned(), FontId::proportional(16.0), col);
                    painter.galley(Pos2::new(cx - ig.size().x * 0.5, rect.top() + 8.0), ig, Color32::WHITE);
                    let lg = painter.layout_no_wrap(item.label.to_owned(), FontId::proportional(11.0), col);
                    painter.galley(Pos2::new(cx - lg.size().x * 0.5, rect.bottom() - 18.0), lg, Color32::WHITE);
                } else {
                    let lg = painter.layout_no_wrap(item.label.to_owned(), FontId::proportional(13.0), col);
                    painter.galley(Pos2::new(cx - lg.size().x * 0.5, rect.center().y - lg.size().y * 0.5), lg, Color32::WHITE);
                }
            }
        }

        response
    }
}
