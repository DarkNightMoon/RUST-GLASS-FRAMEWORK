use egui::{Color32, CornerRadius, FontId, Pos2, Rect, Response, Sense, Ui, Vec2};

use crate::{
    optics::paint_lens,
    spring::Spring,
    theme::{GlisseTheme, Size},
};

#[derive(Debug, Clone)]
pub struct SegmentedControlItem<'a> {
    pub value: &'a str,
    pub label: &'a str,
}

impl<'a> SegmentedControlItem<'a> {
    pub fn new(value: &'a str, label: &'a str) -> Self {
        Self { value, label }
    }
}

#[derive(Debug, Clone)]
struct SegmentsState {
    pos: Spring,
    lift: Spring,
    dragging: bool,
}

impl SegmentsState {
    fn new(idx: f32) -> Self {
        Self {
            pos: Spring::new(idx, 600.0, 44.0),
            lift: Spring::new(0.0, 1400.0, 65.0),
            dragging: false,
        }
    }
}

/// iOS 26 segmented control with a spring-animated thumb that lifts into a glass lens on drag,
/// matching `glisse/src/segmented-control.tsx` and `src/internal/segments.tsx`.
pub struct SegmentedControl<'a> {
    pub items: &'a [SegmentedControlItem<'a>],
    pub selected: &'a mut Option<String>,
    pub size: Size,
    pub width: Option<f32>,
}

impl<'a> SegmentedControl<'a> {
    pub fn new(items: &'a [SegmentedControlItem<'a>], selected: &'a mut Option<String>) -> Self {
        Self {
            items,
            selected,
            size: Size::Md,
            width: None,
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let count = self.items.len().max(1);
        let height = self.size.height();
        let font = FontId::proportional(self.size.font_size());
        let galleys: Vec<_> = self
            .items
            .iter()
            .map(|it| ui.painter().layout_no_wrap(it.label.to_owned(), font.clone(), theme.segment_label))
            .collect();
        let max_label_w = galleys.iter().map(|g| g.size().x).fold(40.0_f32, f32::max);
        let seg_w = (max_label_w + 24.0).max(60.0);
        let total_w = self.width.unwrap_or(seg_w * count as f32).min(ui.available_width()).max(60.0);

        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(total_w, height), Sense::click_and_drag());
        let id = response.id;
        let selected_idx = self
            .selected
            .as_deref()
            .and_then(|v| self.items.iter().position(|it| it.value == v))
            .unwrap_or(0);

        let mut state = ui.ctx().data(|d| d.get_temp::<SegmentsState>(id).unwrap_or_else(|| SegmentsState::new(selected_idx as f32)));

        let inset = 3.0;
        let inner_w = (rect.width() - inset * 2.0).max(1.0);
        let slot_w = inner_w / count as f32;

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
            let cr = CornerRadius::same((height * 0.5).round() as u8);
            painter.rect_filled(rect, cr, theme.segment_track);

            if !self.items.is_empty() {
                let thumb_x = rect.left() + inset + pos_v * slot_w;
                let thumb_rect = Rect::from_min_size(
                    Pos2::new(thumb_x, rect.top() + inset),
                    Vec2::new(slot_w, height - inset * 2.0),
                )
                .expand(lift_v * 2.5);
                paint_lens(painter, thumb_rect, thumb_rect.height() * 0.5, &theme, lift_v, None);
            }

            for (i, galley) in galleys.into_iter().enumerate() {
                let cx = rect.left() + inset + (i as f32 + 0.5) * slot_w;
                let pos = Pos2::new(cx - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5);
                painter.galley(pos, galley, Color32::WHITE);
            }
        }

        response
    }
}
