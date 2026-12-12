//! Specular rim lighting.
//!
//! Ported from `glisse/src/internal/optics.ts` `light` uniform
//! (`line_width`, `strength`, `glow_width`) and `rim_light_intensity`.
//!
//! Upper-left key light `(-0.7071, -0.7071)`, lower-right fill light
//! `(0.7071, 0.7071)`.

use crate::Vec2;

#[derive(Debug, Clone, Copy)]
pub struct RimLight {
    pub line_width: f32,
    pub strength: f32,
    pub glow_width: f32,
}

impl Default for RimLight {
    fn default() -> Self {
        Self {
            line_width: 1.5,
            strength: 0.3,
            glow_width: 8.0,
        }
    }
}

/// Rim key + fill highlight intensity at outward normal `out_dir` and SDF
/// distance `edge`.
#[inline]
pub fn rim_light_intensity(out_dir: Vec2, edge: f32, light: RimLight) -> f32 {
    if light.strength <= 0.0 {
        return 0.0;
    }
    let line = (1.0 + edge / light.line_width.max(1e-3)).clamp(0.0, 1.0);
    let glow = (1.0 + edge / light.glow_width.max(1e-3)).clamp(0.0, 1.0);
    let key = out_dir.dot(Vec2::new(-0.7071, -0.7071)).clamp(0.0, 1.0);
    let fill = out_dir.dot(Vec2::new(0.7071, 0.7071)).clamp(0.0, 1.0);
    light.strength * (0.3 + 0.7 * key.max(0.6 * fill)) * (line * line).max(0.45 * glow * glow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rim_key_brighter_than_fill_brighter_than_side() {
        let light = RimLight::default();
        let key = rim_light_intensity(Vec2::new(-0.7071, -0.7071), 0.0, light);
        let fill = rim_light_intensity(Vec2::new(0.7071, 0.7071), 0.0, light);
        let side = rim_light_intensity(Vec2::new(1.0, -1.0).normalized(), 0.0, light);
        assert!(key > fill && fill > side, "key={key} fill={fill} side={side}");
    }

    #[test]
    fn rim_zero_strength_is_zero() {
        let light = RimLight { strength: 0.0, ..RimLight::default() };
        assert!(rim_light_intensity(Vec2::new(-0.7071, -0.7071), 0.0, light).abs() < 1e-6);
    }
}
