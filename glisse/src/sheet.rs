use egui::{Color32, Context, CornerRadius, Id, Key, Order, Pos2, Rect, Sense, Ui, Vec2};

use crate::{
    optics::{paint_glass, GlassStyle},
    spring::Spring,
    theme::{with_alpha_mul, GlisseTheme},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SheetSnapPoint {
    Fraction(f32),
    Pixels(f32),
}

impl SheetSnapPoint {
    pub fn resolve(self, viewport_height: f32) -> f32 {
        match self {
            Self::Fraction(f) => (f.clamp(0.1, 0.96) * viewport_height).max(80.0),
            Self::Pixels(px) => px.clamp(80.0, viewport_height * 0.96),
        }
    }
}

/// iOS-style bottom sheet with spring-animated snap points and drag-to-dismiss,
/// matching `glisse/src/sheet.tsx`.
pub struct Sheet<'a> {
    pub open: &'a mut bool,
    pub snap_points: Vec<SheetSnapPoint>,
    pub active_snap: usize,
    pub dismissible: bool,
    pub max_width: f32,
}

impl<'a> Sheet<'a> {
    pub fn new(open: &'a mut bool) -> Self {
        Self {
            open,
            snap_points: vec![SheetSnapPoint::Fraction(0.5), SheetSnapPoint::Fraction(0.9)],
            active_snap: 0,
            dismissible: true,
            max_width: 560.0,
        }
    }

    pub fn snap_points(mut self, snap_points: Vec<SheetSnapPoint>) -> Self {
        if !snap_points.is_empty() {
            self.snap_points = snap_points;
        }
        self
    }

    pub fn active_snap(mut self, index: usize) -> Self {
        self.active_snap = index;
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = max_width;
        self
    }

    pub fn show(
        self,
        ctx: &Context,
        id_source: impl egui::AsIdSalt,
        add_contents: impl FnOnce(&mut Ui),
    ) {
        let id = Id::NULL.with(id_source);
        let screen = ctx.input(|i| i.content_rect());
        let vh = screen.height().max(200.0);

        let snap_heights: Vec<f32> = self.snap_points.iter().map(|s| s.resolve(vh)).collect();
        let snap_idx_id = id.with("snap_idx");
        let mut snap_idx = ctx.data(|d| d.get_temp::<usize>(snap_idx_id).unwrap_or(self.active_snap));
        snap_idx = snap_idx.min(snap_heights.len().saturating_sub(1));

        let target_h = if *self.open { snap_heights[snap_idx] } else { 0.0 };
        let spring_id = id.with("h_spring");
        let mut h_spring = ctx.data(|d| d.get_temp::<Spring>(spring_id).unwrap_or_else(|| Spring::new(0.0, 380.0, 34.0)));
        let dragging_id = id.with("dragging");
        let is_dragging = ctx.data(|d| d.get_temp::<bool>(dragging_id).unwrap_or(false));
        if !is_dragging {
            h_spring.set(target_h, false, None);
        }
        let current_h = h_spring.tick(ctx).max(0.0);
        ctx.data_mut(|d| d.insert_temp(spring_id, h_spring));

        if !*self.open && current_h <= 1.0 {
            return;
        }

        if self.dismissible && *self.open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            *self.open = false;
        }

        let theme = GlisseTheme::from_ctx(ctx);
        let scrim_t = (current_h / snap_heights[0].max(1.0)).clamp(0.0, 1.0);

        egui::Area::new(id.with("scrim"))
            .order(Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (_, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    screen,
                    0.0,
                    with_alpha_mul(Color32::from_rgba_unmultiplied(0, 0, 0, 85), scrim_t),
                );
                if self.dismissible && resp.clicked() {
                    *self.open = false;
                }
            });

        let sheet_w = self.max_width.min(screen.width());
        let sheet_rect = Rect::from_min_max(
            Pos2::new(screen.center().x - sheet_w * 0.5, screen.bottom() - current_h),
            Pos2::new(screen.center().x + sheet_w * 0.5, screen.bottom()),
        );

        egui::Area::new(id.with("sheet"))
            .order(Order::Foreground)
            .fixed_pos(sheet_rect.min)
            .show(ctx, |ui| {
                ui.set_min_size(sheet_rect.size());
                ui.set_max_size(sheet_rect.size());

                paint_glass(
                    ui.painter(),
                    sheet_rect,
                    24.0,
                    &theme,
                    GlassStyle {
                        shadow_scale: scrim_t,
                        ..Default::default()
                    },
                );

                // Grabber handle
                let (grab_rect, grab_resp) = ui.allocate_exact_size(Vec2::new(sheet_w, 24.0), Sense::drag());
                let pill = Rect::from_center_size(grab_rect.center(), Vec2::new(36.0, 5.0));
                ui.painter().rect_filled(pill, CornerRadius::same(3), theme.muted);

                if grab_resp.dragged() {
                    ctx.data_mut(|d| d.insert_temp(dragging_id, true));
                    let dy = grab_resp.drag_delta().y;
                    let mut s = ctx.data(|d| d.get_temp::<Spring>(spring_id).unwrap_or(h_spring));
                    s.set((s.value - dy).clamp(0.0, vh * 0.96), true, None);
                    ctx.data_mut(|d| d.insert_temp(spring_id, s));
                } else if grab_resp.drag_stopped() {
                    ctx.data_mut(|d| d.insert_temp(dragging_id, false));
                    if self.dismissible && current_h < snap_heights[0] * 0.65 {
                        *self.open = false;
                    } else {
                        let best = snap_heights
                            .iter()
                            .enumerate()
                            .min_by(|(_, a), (_, b)| ((*a - current_h).abs()).total_cmp(&((*b - current_h).abs())))
                            .map(|(i, _)| i)
                            .unwrap_or(0);
                        snap_idx = best;
                        ctx.data_mut(|d| d.insert_temp(snap_idx_id, snap_idx));
                    }
                }

                egui::Frame::NONE.inner_margin(egui::Margin::symmetric(16, 4)).show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height((current_h - 32.0).max(40.0)).show(ui, add_contents);
                });
            });
    }
}
