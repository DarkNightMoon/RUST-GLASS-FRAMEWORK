use egui::{Context, Id, Pos2, Rect, Response, Vec2};

use crate::spring::Spring;

#[derive(Debug, Clone, Copy)]
pub struct Feel {
    /// How many pixels the longer side grows while pressed.
    pub grow: f32,
    pub press: (f32, f32),
    pub release: (f32, f32),
}

impl Feel {
    /// Subtle mouse press feel from `press.ts`.
    pub const POINTER: Self = Self {
        grow: 6.0,
        press: (417.6, 29.2),
        release: (230.0, 23.7),
    };

    /// iOS 26 glass button touch feel from `press.ts`.
    pub const TOUCH: Self = Self {
        grow: 15.0,
        press: (515.0, 27.3),
        release: (250.0, 11.8),
    };
}

/// Output of `PressState::update`: scale, translation, pointer UV, and pressed state.
#[derive(Debug, Clone, Copy)]
pub struct PressTransform {
    pub scale: Vec2,
    pub translate: Vec2,
    pub pointer_uv: Vec2,
    pub pressed: bool,
}

impl Default for PressTransform {
    fn default() -> Self {
        Self {
            scale: Vec2::ONE,
            translate: Vec2::ZERO,
            pointer_uv: Vec2::splat(0.5),
            pressed: false,
        }
    }
}

impl PressTransform {
    /// Apply scale & translation to a resting `Rect`.
    pub fn apply(&self, rect: Rect) -> Rect {
        let center = rect.center() + self.translate;
        let size = Vec2::new(rect.width() * self.scale.x, rect.height() * self.scale.y);
        Rect::from_center_size(center, size)
    }
}

#[derive(Debug, Clone)]
pub struct PressState {
    scale_x: Spring,
    scale_y: Spring,
    tx: Spring,
    ty: Spring,
    anchor: Option<Pos2>,
    pointer_uv: Vec2,
}

impl Default for PressState {
    fn default() -> Self {
        Self {
            scale_x: Spring::new(1.0, Feel::POINTER.release.0, Feel::POINTER.release.1),
            scale_y: Spring::new(1.0, Feel::POINTER.release.0, Feel::POINTER.release.1),
            tx: Spring::new(0.0, Feel::POINTER.release.0, Feel::POINTER.release.1),
            ty: Spring::new(0.0, Feel::POINTER.release.0, Feel::POINTER.release.1),
            anchor: None,
            pointer_uv: Vec2::splat(0.5),
        }
    }
}

impl PressState {
    fn set_targets(&mut self, targets: [f32; 4], (stiffness, damping): (f32, f32)) {
        for (spring, target) in [
            (&mut self.scale_x, targets[0]),
            (&mut self.scale_y, targets[1]),
            (&mut self.tx, targets[2]),
            (&mut self.ty, targets[3]),
        ] {
            spring.tune(stiffness, damping);
            spring.set(target, false, None);
        }
    }

    /// Update press & drag stretch springs for an `egui::Response` and return the current transform.
    pub fn update(
        ctx: &Context,
        id: Id,
        response: &Response,
        enabled: bool,
        stretches: bool,
        feel: Feel,
    ) -> PressTransform {
        let mut state = ctx.data_mut(|d| d.get_temp::<Self>(id).unwrap_or_default());
        let rect = response.rect;
        let width = rect.width().max(1.0);
        let height = rect.height().max(1.0);
        let is_down = enabled && response.is_pointer_button_down_on();

        if is_down {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                let anchor = *state.anchor.get_or_insert(pos);
                state.pointer_uv = Vec2::new(
                    ((pos.x - rect.left()) / width).clamp(0.0, 1.0),
                    ((pos.y - rect.top()) / height).clamp(0.0, 1.0),
                );
                let base = 1.0 + feel.grow / width.max(height);
                let aspect = width / height;
                let dx = (pos.x - anchor.x) / aspect;
                let dy = pos.y - anchor.y;
                let length = dx.hypot(dy);
                if length <= 1e-3 || !stretches {
                    state.set_targets([base, base, 0.0, 0.0], feel.press);
                } else {
                    let nx = dx / length;
                    let ny = dy / length;
                    let rubber = 1.0 - 1.0 / (1.0 + length / height / (5.0 * aspect));
                    let stretch = 1.0 + (6.0 / height) * rubber * (nx.abs() - ny.abs()).abs();
                    let horizontal = nx.abs() > ny.abs();
                    state.set_targets(
                        [
                            base * if horizontal { stretch } else { 1.0 / stretch },
                            base * if horizontal { 1.0 / stretch } else { stretch },
                            nx * 8.0 * rubber,
                            ny * 8.0 * rubber,
                        ],
                        feel.press,
                    );
                }
            }
        } else if state.anchor.take().is_some() {
            state.set_targets([1.0, 1.0, 0.0, 0.0], feel.release);
        }

        let sx = state.scale_x.tick(ctx);
        let sy = state.scale_y.tick(ctx);
        let tx = state.tx.tick(ctx);
        let ty = state.ty.tick(ctx);
        let pointer_uv = state.pointer_uv;
        ctx.data_mut(|d| d.insert_temp(id, state));

        PressTransform {
            scale: Vec2::new(sx, sy),
            translate: Vec2::new(tx, ty),
            pointer_uv,
            pressed: is_down,
        }
    }
}
