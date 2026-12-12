//! Surface geometry descriptors.
//!
//! A `Surface` describes the shape and placement of a liquid-glass surface:
//! size, corner radius, corner shape (round / squircle), and an optional
//! transform. These descriptors are shared by the CPU core, the GPU renderer,
//! and UI integrations.

use crate::theme::LinearRgba;
use glisse_optics::Vec2;

/// Corner geometry: circular (`Round`, exponent 2.0) or continuous squircle
/// (`Squircle`, exponent > 2.0).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum CornerShape {
    #[default]
    Round,
    Squircle(f32),
}

impl CornerShape {
    /// Superellipse exponent `e` for `|x|^e + |y|^e = 1`.
    pub const fn exponent(self) -> f32 {
        match self {
            Self::Round => 2.0,
            Self::Squircle(e) => e,
        }
    }
}

/// A 2D affine transform applied to a surface (translation + uniform scale).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Transform {
    pub translation: Vec2,
    pub scale: f32,
}

impl Transform {
    pub const fn identity() -> Self {
        Self { translation: Vec2::ZERO, scale: 1.0 }
    }

    pub fn translate(x: f32, y: f32) -> Self {
        Self { translation: Vec2::new(x, y), scale: 1.0 }
    }

    pub fn scale(s: f32) -> Self {
        Self { translation: Vec2::ZERO, scale: s }
    }
}

/// Descriptor for a liquid-glass surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surface {
    /// Size in logical pixels.
    pub size: Vec2,
    /// Corner radius in logical pixels.
    pub corner_radius: f32,
    /// Corner shape.
    pub corner_shape: CornerShape,
    /// Optional transform (applied after size/corner computation).
    pub transform: Transform,
    /// Optional per-surface tint override (None = use material tint).
    pub tint: Option<LinearRgba>,
    /// Opacity override (None = use material opacity).
    pub opacity: Option<f32>,
}

impl Surface {
    pub fn new(size: Vec2) -> Self {
        Self {
            size,
            corner_radius: 16.0,
            corner_shape: CornerShape::Round,
            transform: Transform::identity(),
            tint: None,
            opacity: None,
        }
    }

    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.size = Vec2::new(width, height);
        self
    }

    pub fn with_corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = radius;
        self
    }

    pub fn with_corner_shape(mut self, shape: CornerShape) -> Self {
        self.corner_shape = shape;
        self
    }

    pub fn with_transform(mut self, transform: Transform) -> Self {
        self.transform = transform;
        self
    }

    pub fn with_tint(mut self, tint: LinearRgba) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = Some(opacity);
        self
    }

    /// Effective corner radius clamped to half the shorter side.
    pub fn effective_radius(&self) -> f32 {
        self.corner_radius
            .max(0.0)
            .min(self.size.x * 0.5)
            .min(self.size.y * 0.5)
    }

    /// Effective opacity (None => 1.0).
    pub fn effective_opacity(&self) -> f32 {
        self.opacity.unwrap_or(1.0).clamp(0.0, 1.0)
    }
}

impl Default for Surface {
    fn default() -> Self {
        Self::new(Vec2::new(600.0, 400.0))
    }
}

/// Optional tint specification for a material.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Tint {
    #[default]
    None,
    Color(LinearRgba),
    /// Tint blended at the given alpha (`0.0` = no tint, `1.0` = full tint).
    Blend { color: LinearRgba, alpha: f32 },
}

impl Tint {
    pub fn color(color: LinearRgba) -> Self {
        Self::Color(color)
    }

    pub fn blend(color: LinearRgba, alpha: f32) -> Self {
        Self::Blend { color, alpha: alpha.clamp(0.0, 1.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_defaults() {
        let s = Surface::default();
        assert!((s.size.x - 600.0).abs() < 1e-6);
        assert!((s.size.y - 400.0).abs() < 1e-6);
        assert!((s.corner_radius - 16.0).abs() < 1e-6);
        assert_eq!(s.corner_shape, CornerShape::Round);
        assert_eq!(s.effective_opacity(), 1.0);
    }

    #[test]
    fn effective_radius_clamps_to_half_side() {
        let s = Surface::new(Vec2::new(100.0, 200.0)).with_corner_radius(1000.0);
        assert!((s.effective_radius() - 50.0).abs() < 1e-6);
    }

    #[test]
    fn exponent_round_is_two() {
        assert!((CornerShape::Round.exponent() - 2.0).abs() < 1e-6);
        assert!((CornerShape::Squircle(4.0).exponent() - 4.0).abs() < 1e-6);
    }

    #[test]
    fn tint_blend_clamps_alpha() {
        let t = Tint::blend(LinearRgba::WHITE, 2.0);
        match t {
            Tint::Blend { alpha, .. } => assert!((alpha - 1.0).abs() < 1e-6),
            _ => panic!("expected Blend variant"),
        }
    }

    #[test]
    fn transform_identity() {
        let t = Transform::identity();
        assert_eq!(t.translation, Vec2::ZERO);
        assert!((t.scale - 1.0).abs() < 1e-6);
    }
}
