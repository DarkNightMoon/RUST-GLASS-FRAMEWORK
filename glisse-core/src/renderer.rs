//! Rendering pipeline configuration.
//!
//! `RenderConfig` describes how the GPU renderer should execute the optical
//! pipeline. It is independent of any specific graphics API; concrete
//! implementations (wgpu/WGSL) translate it into pipeline state.

use crate::profile::OpticalProfile;

/// How the backdrop is obtained for a transparent surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackdropMode {
    /// Use the captured desktop backdrop (true Liquid Glass refraction).
    #[default]
    CapturedDesktop,
    /// Use a solid color (no refraction visible; useful for testing).
    SolidColor,
    /// No backdrop — surface renders on top of whatever is already in the
    /// framebuffer (egui host, etc.).
    None,
}

/// Mipmap/frost level selection.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum FrostLevel {
    #[default]
    Clear,    // lod 0.0
    Light,    // lod ~1.0
    Medium,   // lod ~2.0
    Heavy,    // lod ~3.0
    Custom(f32),
}

/// Configuration for a single optical rendering pass.
#[derive(Debug, Clone, Copy)]
pub struct RenderConfig {
    /// Optical profile to use.
    pub profile: OpticalProfile,
    /// Backdrop acquisition mode.
    pub backdrop_mode: BackdropMode,
    /// Frost/blur level.
    pub frost: FrostLevel,
    /// Whether to enable chromatic dispersion.
    pub dispersion: bool,
    /// Whether to enable rim/specular lighting.
    pub rim_lighting: bool,
    /// Whether to enable alpha compositing (transparency).
    pub alpha_compositing: bool,
    /// Target framebuffer width in pixels.
    pub width: u32,
    /// Target framebuffer height in pixels.
    pub height: u32,
    /// Device pixel ratio (DPI scaling).
    pub dpi_scale: f32,
}

impl RenderConfig {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            profile: OpticalProfile::default(),
            backdrop_mode: BackdropMode::default(),
            frost: FrostLevel::default(),
            dispersion: true,
            rim_lighting: true,
            alpha_compositing: true,
            width,
            height,
            dpi_scale: 1.0,
        }
    }

    pub fn with_profile(mut self, profile: OpticalProfile) -> Self {
        self.profile = profile;
        self
    }

    pub fn with_backdrop_mode(mut self, mode: BackdropMode) -> Self {
        self.backdrop_mode = mode;
        self
    }

    pub fn with_frost(mut self, level: FrostLevel) -> Self {
        self.frost = level;
        self
    }

    pub fn with_dpi(mut self, dpi_scale: f32) -> Self {
        self.dpi_scale = dpi_scale.max(0.1);
        self
    }

    /// Effective frost LOD value.
    pub fn frost_lod(self) -> f32 {
        match self.frost {
            FrostLevel::Clear => 0.0,
            FrostLevel::Light => 1.0,
            FrostLevel::Medium => 2.0,
            FrostLevel::Heavy => 3.0,
            FrostLevel::Custom(v) => v,
        }
    }
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self::new(1200, 800)
    }
}

/// Statistics reported after a render frame (for benchmarks/validation).
#[derive(Debug, Clone, Copy, Default)]
pub struct FrameStats {
    pub cpu_frame_time_ms: f32,
    pub gpu_frame_time_ms: f32,
    pub capture_latency_ms: f32,
    pub gpu_memory_bytes: u64,
    pub texture_copies: u64,
    pub frame_index: u64,
}
