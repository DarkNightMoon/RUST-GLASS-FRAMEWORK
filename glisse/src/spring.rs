use egui::Context;

/// Analytical damped harmonic oscillator spring, faithfully ported from `glisse/src/internal/spring.ts`.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    pub const fn new(value: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value,
            target: value,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    /// Heads for `target`: at once if `instant`, or with an optional initial `velocity` (units/sec).
    pub fn set(&mut self, target: f32, instant: bool, velocity: Option<f32>) {
        self.target = target;
        if let Some(v) = velocity {
            self.velocity = v;
        }
        if instant {
            self.value = target;
            self.velocity = 0.0;
        }
    }

    #[inline]
    pub fn tune(&mut self, stiffness: f32, damping: f32) {
        self.stiffness = stiffness;
        self.damping = damping;
    }

    #[inline]
    pub fn is_moving(&self) -> bool {
        (self.value - self.target).abs() >= 1e-4 || self.velocity.abs() >= 1e-3
    }

    /// Advance the spring by `dt` seconds (clamped to `[0, 0.1]`). Returns `true` if still moving.
    pub fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.1);
        if !self.is_moving() {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }

        let x = self.value - self.target;
        let v = self.velocity;
        let half = self.damping * 0.5;
        let discriminant = half * half - self.stiffness;

        if discriminant.abs() < 1e-4 {
            let decay = (-half * dt).exp();
            let b = v + half * x;
            self.value = self.target + decay * (x + b * dt);
            self.velocity = decay * (v - half * b * dt);
        } else if discriminant > 0.0 {
            let root = discriminant.sqrt();
            let r1 = -half + root;
            let r2 = -half - root;
            let a = (v - r2 * x) / (r1 - r2);
            let b = x - a;
            let e1 = (r1 * dt).exp();
            let e2 = (r2 * dt).exp();
            self.value = self.target + a * e1 + b * e2;
            self.velocity = a * r1 * e1 + b * r2 * e2;
        } else {
            let omega = (-discriminant).sqrt();
            let decay = (-half * dt).exp();
            let (sin, cos) = (omega * dt).sin_cos();
            self.value = self.target + decay * (x * cos + ((v + half * x) / omega) * sin);
            self.velocity = decay * (v * cos - ((half * v + self.stiffness * x) / omega) * sin);
        }

        if (self.value - self.target).abs() < 1e-4 && self.velocity.abs() < 1e-3 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }

    /// Step the spring using `ctx.input(|i| i.stable_dt)` and request a repaint if still in flight.
    pub fn tick(&mut self, ctx: &Context) -> f32 {
        if self.is_moving() {
            let dt = ctx.input(|i| i.stable_dt);
            if self.advance(dt) {
                ctx.request_repaint();
            }
        }
        self.value
    }

    pub fn stop(&mut self) {
        self.target = self.value;
        self.velocity = 0.0;
    }
}
