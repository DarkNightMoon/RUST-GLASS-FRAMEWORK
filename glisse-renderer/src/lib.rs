//! # glisse-renderer
//!
//! GLISSE GPU optical renderer.
//!
//! This crate implements the WGSL-based optical rendering pipeline for the
//! three Glisse optical profiles:
//!
//! - [`OpticalProfile::GlisseBezelMap`] — lens/filter path (bezel refraction)
//! - [`OpticalProfile::GlisseDomeSplay`] — drawn-lens path (displacement + finishing)
//! - [`OpticalProfile::GlisseOpticFace`] — whole-face optic path (closed-form edge bending)
//!
//! Where original source data for a profile's exact bending formula is
//! unavailable (Reference A not supplied), the profile is implemented but
//! explicitly flagged as experimental — it is **not** claimed to reproduce
//! Glisse behavior.
//!
//! The renderer consumes backdrop textures supplied by a
//! [`glisse-core::BackdropProvider`] and renders refractive glass surfaces.
//! It knows nothing of windowing, capture, or native composition.

pub mod pipeline;
pub mod renderer;
pub mod shaders;
pub mod textures;

pub use pipeline::{OpticalPipeline, PipelineId};
pub use renderer::{GlisseRenderer, RenderInput, RenderStats};
pub use textures::BackdropTexture;
