//! # glisse-optics
//!
//! Pure-Rust optical core for the GLISSE Liquid Glass framework.
//!
//! This crate contains the CPU-side optical mathematics ported faithfully from
//! the Glisse reference implementation (`glisse/src/internal/optics.ts`,
//! `spring.ts`, `press.ts`):
//!
//! - Rounded-rectangle / superellipse signed-distance fields, surface normals,
//!   edge-distance calculations, corner-aware displacement, antialiasing masks.
//! - Bezel refraction (analytic `bevel_pull` form; a 256-entry Snell-derived
//!   LUT structure is reserved for the reference data, which is not available
//!   in the supplied archives — see `REFERENCE_ANALYSIS.md`).
//! - Chromatic dispersion with path-specific RGB sampling weights.
//! - Gain / saturation / tint finishing and specular rim lighting.
//! - Analytic damped-spring motion (press / lift / surface), kept separate from
//!   optical calculations.
//!
//! The crate is dependency-free (std only) and knows nothing of egui, wgpu,
//! Win32, DWM, or Windows Graphics Capture, so it can be shared by both the
//! CPU renderer and a future WGSL/gpu port.

pub mod bezel;
pub mod geometry;
pub mod lighting;
pub mod refraction;

pub use bezel::*;
pub use geometry::*;
pub use lighting::*;
pub use refraction::*;
