//! Material definitions and combined glass configuration.
//!
//! `Material` holds the optical material parameters. `GlassConfig` combines a
//! material, a surface, and an optical profile into a single renderable
//! descriptor used by both the CPU core and the GPU renderer.

use crate::error::GlisseError;
use crate::profile::OpticalProfile;
use crate::surface::Surface;
use crate::theme::{LinearRgba, Theme};
use crate::GlisseResult;
use glisse_optics::{bevel_pull, RefractionParams, RimLight};

/// Optical material parameters matching the Glisse `optics.ts` `RefractionParams`
/// plus higher-level controls (strength, dispersion, depth, ...).
#[derive(Debug, Clone, Copy)]
pub struct Material {
    /// Overall refraction strength multiplier (`>= 0.0`; `0.0` = no distortion).
    pub strength: f32,
    /// Chromatic dispersion split factor between red/green/blue (`0.0` = none).
    pub dispersion: f32,
    /// Bevel depth as a share of half the shorter side (`0.0..=1.0`).
    pub depth: f32,
    /// Maximum optical depth in pixels.
    pub max_depth: f32,
    /// Whether bezel refraction is enabled.
    pub bezel: bool,
    /// Mipmap frost blur level (`0.0` = crystal clear, `2.0..=3.0` = frosted).
    pub blur: f32,
    /// Color saturation multiplier (`1.0` = neutral).
    pub saturation: f32,
    /// Brightness gain before tinting.
    pub gain: f32,
    /// Optional tint blended at `tint_alpha`.
    pub tint: Option<LinearRgba>,
    /// Tint blend alpha (`0.0` = no tint, `1.0` = full tint).
    pub tint_alpha: f32,
    /// Rim lighting configuration.
    pub rim: RimLight,
}

impl Material {
    /// Liquid glass preset (vibrant Apple-style glass).
    pub fn liquid() -> Self {
        Self {
            strength: 2.0,
            dispersion: 0.6,
            depth: 0.65,
            max_depth: 36.0,
            bezel: true,
            blur: 2.1,
            saturation: 1.5,
            gain: 1.04,
            tint: None,
            tint_alpha: 0.55,
            rim: RimLight {
                line_width: 1.5,
                strength: 0.35,
                glow_width: 8.0,
            },
        }
    }

    /// Clear glass preset (minimal frost, crisp refraction).
    pub fn clear() -> Self {
        Self {
            strength: 2.1,
            dispersion: 0.68,
            depth: 0.65,
            max_depth: 36.0,
            bezel: true,
            blur: 0.25,
            saturation: 1.45,
            gain: 1.02,
            tint: None,
            tint_alpha: 0.35,
            rim: RimLight {
                line_width: 1.5,
                strength: 0.42,
                glow_width: 7.0,
            },
        }
    }

    /// Frosted glass preset (heavy blur, soft refraction).
    pub fn frosted() -> Self {
        Self {
            strength: 1.2,
            dispersion: 0.2,
            depth: 0.5,
            max_depth: 24.0,
            bezel: true,
            blur: 3.0,
            saturation: 1.1,
            gain: 1.0,
            tint: None,
            tint_alpha: 0.4,
            rim: RimLight {
                line_width: 2.0,
                strength: 0.2,
                glow_width: 10.0,
            },
        }
    }

    /// Build a `Material` from an `OpticalProfile`'s defaults.
    pub fn for_profile(profile: OpticalProfile) -> Self {
        let d = profile.defaults();
        Self {
            strength: d.strength,
            dispersion: d.dispersion,
            depth: d.depth,
            max_depth: d.max_depth,
            bezel: d.bezel,
            blur: d.blur,
            saturation: 1.5,
            gain: 1.04,
            tint: d.tint,
            tint_alpha: 0.55,
            rim: RimLight {
                line_width: 1.5,
                strength: d.rim_shine,
                glow_width: 8.0,
            },
        }
    }

    /// Convert to the low-level `glisse-optics::RefractionParams`.
    pub fn to_refraction_params(&self) -> RefractionParams {
        let depth = (self.depth * self.max_depth).max(1.0);
        let bend = self.strength * depth;
        RefractionParams {
            depth_share: self.depth,
            bend,
            split: self.dispersion,
            zoom: 1.0 + 0.05 * self.strength,
            soft: self.blur.max(0.0),
            saturation: self.saturation,
            gain: self.gain,
            light: self.rim,
        }
    }

    /// Apply an optional surface tint override.
    pub fn with_tint(mut self, tint: LinearRgba, alpha: f32) -> Self {
        self.tint = Some(tint);
        self.tint_alpha = alpha.clamp(0.0, 1.0);
        self
    }
}

impl Default for Material {
    fn default() -> Self {
        Self::liquid()
    }
}

/// Combined material + surface + profile configuration.
#[derive(Debug, Clone, Copy)]
pub struct GlassConfig {
    pub material: Material,
    pub surface: Surface,
    pub profile: OpticalProfile,
    pub theme: Theme,
}

impl GlassConfig {
    pub fn new(material: Material, surface: Surface, profile: OpticalProfile) -> Self {
        Self {
            material,
            surface,
            profile,
            theme: Theme::default(),
        }
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Effective tint: surface override > material tint > theme default.
    pub fn effective_tint(&self) -> Option<LinearRgba> {
        self.surface.tint.or(self.material.tint)
    }

    /// Effective opacity (surface override > material default 1.0).
    pub fn effective_opacity(&self) -> f32 {
        self.surface.effective_opacity()
    }

    /// Validate the configuration, returning a `GlisseError` if invalid.
    pub fn validate(&self) -> GlisseResult<()> {
        if self.surface.size.x <= 0.0 || self.surface.size.y <= 0.0 {
            return Err(GlisseError::invalid_config(
                "surface.size",
                "size must be positive in both dimensions",
            ));
        }
        if self.material.max_depth <= 0.0 {
            return Err(GlisseError::invalid_config(
                "material.max_depth",
                "max_depth must be positive",
            ));
        }
        if self.material.blur < 0.0 {
            return Err(GlisseError::invalid_config(
                "material.blur",
                "blur must be non-negative",
            ));
        }
        if !self.profile.is_glisse_compatible() {
            return Err(GlisseError::profile_unavailable(self.profile.name().to_string()));
        }
        Ok(())
    }
}

impl Default for GlassConfig {
    fn default() -> Self {
        Self::new(Material::default(), Surface::default(), OpticalProfile::default())
    }
}

/// Bevel refraction pull helper exposed for UI/renderer layers.
///
/// `x` is normalized depth in `[0, 1]` from the edge; `bend` is the max pull.
pub fn bevel_refraction_pull(x: f32, bend: f32) -> f32 {
    bevel_pull(x, bend)
}

/// Corner shape convenience re-export.
pub use crate::surface::CornerShape;

#[cfg(test)]
mod tests {
    use super::*;
    use glisse_optics::Vec2;

    #[test]
    fn liquid_material_defaults_are_valid() {
        let m = Material::liquid();
        assert!((m.strength - 2.0).abs() < 1e-6);
        assert!((m.dispersion - 0.6).abs() < 1e-6);
        assert!((m.depth - 0.65).abs() < 1e-6);
        assert!(m.bezel);
        assert!(m.blur > 0.0);
        assert!(m.tint.is_none());
    }

    #[test]
    fn clear_material_has_minimal_blur() {
        let m = Material::clear();
        assert!((m.blur - 0.25).abs() < 1e-6);
    }

    #[test]
    fn frosted_material_has_heavy_blur() {
        let m = Material::frosted();
        assert!(m.blur > 2.0);
    }

    #[test]
    fn to_refraction_params_clamps_depth() {
        let m = Material::liquid();
        let p = m.to_refraction_params();
        assert!(p.bend > 0.0);
        assert!((p.split - 0.6).abs() < 1e-6);
        assert!(p.soft > 0.0);
    }

    #[test]
    fn glass_config_validation_accepts_valid() {
        let cfg = GlassConfig::new(Material::liquid(), Surface::new(Vec2::new(600.0, 400.0)), OpticalProfile::GlisseBezelMap);
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn glass_config_validation_rejects_zero_size() {
        let cfg = GlassConfig::new(
            Material::liquid(),
            Surface::new(Vec2::new(0.0, 400.0)),
            OpticalProfile::GlisseBezelMap,
        );
        assert!(matches!(cfg.validate(), Err(GlisseError::InvalidConfig { .. })));
    }

    #[test]
    fn glass_config_validation_rejects_non_glisse_profile() {
        let cfg = GlassConfig::new(
            Material::liquid(),
            Surface::new(Vec2::new(600.0, 400.0)),
            OpticalProfile::Experimental,
        );
        assert!(matches!(cfg.validate(), Err(GlisseError::ProfileUnavailable { .. })));
    }

    #[test]
    fn effective_tint_prefers_surface_override() {
        let mat = Material::liquid().with_tint(LinearRgba::from_rgb(1.0, 0.0, 0.0), 0.5);
        let surf = Surface::new(Vec2::new(600.0, 400.0)).with_tint(LinearRgba::from_rgb(0.0, 1.0, 0.0));
        let cfg = GlassConfig::new(mat, surf, OpticalProfile::GlisseBezelMap);
        let tint = cfg.effective_tint().unwrap();
        assert!((tint.g - 1.0).abs() < 1e-6);
    }

    #[test]
    fn profile_defaults_are_glisse_compatible() {
        for p in [
            OpticalProfile::GlisseBezelMap,
            OpticalProfile::GlisseDomeSplay,
            OpticalProfile::GlisseOpticFace,
        ] {
            assert!(p.is_glisse_compatible());
        }
        assert!(!OpticalProfile::Experimental.is_glisse_compatible());
    }
}
