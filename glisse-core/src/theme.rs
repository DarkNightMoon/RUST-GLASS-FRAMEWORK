//! Theme definitions — linear RGBA colors and theme presets.
//!
//! Core uses linear, premultiplied RGBA in `[0.0, 1.0]` so that optical
//! calculations (gain, saturation, tint, dispersion) operate in a linear
//! color space. UI-layer integrations (egui) convert to/from `egui::Color32`.

use core::ops::{Mul, MulAssign};

/// Linear RGBA color, all channels in `[0.0, 1.0]`, premultiplied alpha.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LinearRgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl LinearRgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn from_rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const fn from_rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Black, fully transparent.
    pub const TRANSPARENT: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

    /// White, fully opaque.
    pub const WHITE: Self = Self { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };

    /// Clamp all channels to `[0.0, 1.0]`.
    pub fn clamp(self) -> Self {
        Self {
            r: self.r.clamp(0.0, 1.0),
            g: self.g.clamp(0.0, 1.0),
            b: self.b.clamp(0.0, 1.0),
            a: self.a.clamp(0.0, 1.0),
        }
    }

    /// Linear interpolation between two colors.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }
}

impl Mul<f32> for LinearRgba {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self {
            r: self.r * s,
            g: self.g * s,
            b: self.b * s,
            a: self.a * s,
        }
    }
}

impl MulAssign<f32> for LinearRgba {
    fn mul_assign(&mut self, s: f32) {
        self.r *= s;
        self.g *= s;
        self.b *= s;
        self.a *= s;
    }
}

/// Named liquid-glass theme presets (light / dark).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeVariant {
    #[default]
    Light,
    Dark,
}

/// A complete theme: color tokens for glass surfaces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub variant: ThemeVariant,
    /// Base glass fill (light tint).
    pub glass: LinearRgba,
    /// Glass fill when active / pressed.
    pub glass_active: LinearRgba,
    /// Clear glass fill.
    pub glass_clear: LinearRgba,
    /// Clear glass fill when active / pressed.
    pub glass_clear_active: LinearRgba,
    /// Outer hairline edge.
    pub edge: LinearRgba,
    /// Drop shadow.
    pub drop: LinearRgba,
    /// Rim highlight base strength.
    pub rim_shine: f32,
    /// Keyboard focus ring.
    pub ring: LinearRgba,
    /// Surface behind glass (when no backdrop).
    pub surface: LinearRgba,
}

impl Theme {
    pub const LIGHT: Self = Self {
        variant: ThemeVariant::Light,
        glass: LinearRgba::from_rgba(0.60, 0.60, 0.60, 0.60),
        glass_active: LinearRgba::from_rgba(0.79, 0.79, 0.80, 0.85),
        glass_clear: LinearRgba::from_rgba(0.14, 0.14, 0.14, 0.14),
        glass_clear_active: LinearRgba::from_rgba(0.28, 0.28, 0.28, 0.28),
        edge: LinearRgba::from_rgba(0.0, 0.0, 0.0, 0.08),
        drop: LinearRgba::from_rgba(0.0, 0.0, 0.0, 0.06),
        rim_shine: 0.30,
        ring: LinearRgba::from_rgba(0.0, 0.0, 0.0, 0.40),
        surface: LinearRgba::from_rgba(0.84, 0.84, 0.85, 0.86),
    };

    pub const DARK: Self = Self {
        variant: ThemeVariant::Dark,
        glass: LinearRgba::from_rgba(0.10, 0.10, 0.10, 0.62),
        glass_active: LinearRgba::from_rgba(0.17, 0.17, 0.17, 0.62),
        glass_clear: LinearRgba::from_rgba(0.12, 0.12, 0.12, 0.12),
        glass_clear_active: LinearRgba::from_rgba(0.24, 0.24, 0.24, 0.24),
        edge: LinearRgba::from_rgba(0.08, 0.08, 0.08, 0.08),
        drop: LinearRgba::TRANSPARENT,
        rim_shine: 0.13,
        ring: LinearRgba::from_rgba(0.50, 0.50, 0.50, 0.50),
        surface: LinearRgba::from_rgba(0.09, 0.09, 0.11, 0.86),
    };

    pub fn resolve(variant: ThemeVariant) -> Self {
        match variant {
            ThemeVariant::Light => Self::LIGHT,
            ThemeVariant::Dark => Self::DARK,
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::resolve(ThemeVariant::default())
    }
}
