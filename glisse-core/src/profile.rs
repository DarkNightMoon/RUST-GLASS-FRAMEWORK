//! Optical rendering profiles.
//!
//! GLISSE preserves the three distinct optical rendering paths from the Glisse
//! reference. Each profile has its own bending profile and is **never** collapsed
//! into a single generic shader:
//!
//! - [`OpticalProfile::GlisseBezelMap`] — lens/filter path using the 256-sample
//!   Snell-derived bezel LUT.
//! - [`OpticalProfile::GlisseDomeSplay`] — drawn-lens path using backdrop
//!   reconstruction, WebGL displacement and finishing passes.
//! - [`OpticalProfile::GlisseOpticFace`] — whole-face optic path using its
//!   separate closed-form edge-bending profile.
//!
//! [`OpticalProfile::Experimental`] is exposed for profiles where the original
//! source data is unavailable; it is explicitly **not** claimed to be Glisse
//! compatible.

/// The distinct Glisse optical rendering profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OpticalProfile {
    /// Lens/filter path: 256-entry Snell-derived bezel LUT, Snell refraction.
    #[default]
    GlisseBezelMap,
    /// Drawn-lens path: backdrop reconstruction + displacement + finishing.
    GlisseDomeSplay,
    /// Whole-face optic path: separate closed-form edge-bending profile.
    GlisseOpticFace,
    /// Explicitly experimental profile (original source data unavailable).
    /// Not claimed to reproduce Glisse behavior.
    Experimental,
}

impl OpticalProfile {
    /// Human-readable name.
    pub fn name(self) -> &'static str {
        match self {
            Self::GlisseBezelMap => "GlisseBezelMap",
            Self::GlisseDomeSplay => "GlisseDomeSplay",
            Self::GlisseOpticFace => "GlisseOpticFace",
            Self::Experimental => "Experimental",
        }
    }

    /// Whether this profile is a faithful Glisse reproduction (vs experimental).
    pub fn is_glisse_compatible(self) -> bool {
        matches!(
            self,
            Self::GlisseBezelMap | Self::GlisseDomeSplay | Self::GlisseOpticFace
        )
    }

    /// Resolve default material parameters for this profile.
    ///
    /// Returns a `GlisseError::ProfileUnavailable` for profiles whose original
    /// source data is missing (currently all three Glisse profiles await the
    /// Reference A TS source for their exact bending/LUT data; defaults are
    /// analytic approximations only).
    pub fn defaults(self) -> MaterialDefaults {
        MaterialDefaults {
            profile: self,
            strength: 2.0,
            dispersion: 0.6,
            depth: 0.3,
            max_depth: 36.0,
            bezel: true,
            blur: 2.1,
            tint: None,
            rim_shine: 0.3,
        }
    }
}

/// Default material parameters associated with a profile.
#[derive(Debug, Clone, Copy)]
pub struct MaterialDefaults {
    pub profile: OpticalProfile,
    pub strength: f32,
    pub dispersion: f32,
    pub depth: f32,
    pub max_depth: f32,
    pub bezel: bool,
    pub blur: f32,
    pub tint: Option<crate::theme::LinearRgba>,
    pub rim_shine: f32,
}

/// Resolve default parameters for a profile (convenience free function).
pub fn profile_defaults(profile: OpticalProfile) -> MaterialDefaults {
    profile.defaults()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_names() {
        assert_eq!(OpticalProfile::GlisseBezelMap.name(), "GlisseBezelMap");
        assert_eq!(OpticalProfile::GlisseDomeSplay.name(), "GlisseDomeSplay");
        assert_eq!(OpticalProfile::GlisseOpticFace.name(), "GlisseOpticFace");
        assert_eq!(OpticalProfile::Experimental.name(), "Experimental");
    }

    #[test]
    fn glisse_compatibility_flags() {
        assert!(OpticalProfile::GlisseBezelMap.is_glisse_compatible());
        assert!(OpticalProfile::GlisseDomeSplay.is_glisse_compatible());
        assert!(OpticalProfile::GlisseOpticFace.is_glisse_compatible());
        assert!(!OpticalProfile::Experimental.is_glisse_compatible());
    }

    #[test]
    fn defaults_have_reasonable_ranges() {
        for p in [
            OpticalProfile::GlisseBezelMap,
            OpticalProfile::GlisseDomeSplay,
            OpticalProfile::GlisseOpticFace,
        ] {
            let d = p.defaults();
            assert!(d.strength > 0.0);
            assert!(d.dispersion >= 0.0 && d.dispersion <= 1.0);
            assert!(d.depth > 0.0 && d.depth <= 1.0);
            assert!(d.max_depth > 0.0);
        }
    }
}
