//! # glisse-core
//!
//! GLISSE framework core: reusable, GPU-accelerated Liquid Glass building blocks.
//!
//! This crate defines the public data types, configuration, and traits shared by
//! every layer of the framework:
//!
//! - [`Material`] — optical material parameters (strength, dispersion, depth, ...)
//! - [`Surface`] — surface geometry descriptor (size, corner radius, corner shape)
//! - [`OpticalProfile`] — the three Glisse optical rendering profiles
//! - [`GlassConfig`] — combined material + surface + profile configuration
//! - [`BackdropProvider`] — abstraction for acquiring backdrop textures
//! - [`RenderConfig`] — rendering pipeline configuration
//! - [`GlisseError`] / [`GlisseResult`] — public error and result types
//!
//! The crate is dependency-free aside from [`glisse-optics`], which it uses for
//! the low-level optical mathematics. It knows nothing of egui, wgpu, Win32,
//! DWM, or Windows Graphics Capture, so it can drive both a CPU renderer and a
//! future WGSL/gpu port.

pub mod backdrop;
pub mod error;
pub mod material;
pub mod profile;
pub mod renderer;
pub mod surface;
pub mod theme;

pub use backdrop::BackdropProvider;
pub use error::{GlisseError, GlisseResult};
pub use material::{GlassConfig, Material};
pub use profile::{OpticalProfile, profile_defaults};
pub use renderer::RenderConfig;
pub use surface::{CornerShape, Surface, Transform};
pub use theme::{LinearRgba, Theme};
