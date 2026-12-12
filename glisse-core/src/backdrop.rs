//! Backdrop provider abstraction.
//!
//! The backdrop provider is responsible for acquiring a GPU texture (or CPU
//! image) representing the content behind a glass surface. It is intentionally
//! independent of the optical renderer: the renderer only consumes whatever
//! texture the provider supplies.
//!
//! Providers:
//! - Application-supplied GPU texture
//! - Windows Graphics Capture (desktop/window capture)
//! - DXGI Desktop Duplication (future)
//! - Native composition underlays (future)

use crate::theme::LinearRgba;
use crate::GlisseResult;
use glisse_optics::Vec2;

/// A single acquired backdrop frame, identified by a monotonically increasing
/// generation counter so consumers can detect stale frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackdropFrame {
    /// Opaque handle to the acquired texture/image (interpreted by the renderer
    /// or UI integration that owns the GPU context).
    pub texture_handle: u64,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Generation / frame counter; increases each time a new frame is acquired.
    pub generation: u64,
}

/// Result of acquiring a backdrop frame.
#[derive(Debug, Clone)]
pub struct BackdropAcquireResult {
    pub frame: BackdropFrame,
    /// Whether the frame changed since the last acquire (false = stale / no-op).
    pub changed: bool,
}

/// Abstraction for acquiring backdrop frames.
///
/// Implementations handle capture lifecycle, self-capture prevention,
/// multi-monitor coordinates, DPI scaling, GPU synchronization, and device
/// loss/recovery. The optical renderer never calls capture APIs directly.
pub trait BackdropProvider: Send + Sync {
    /// Acquire the latest backdrop frame for the given logical size.
    ///
    /// Returns `Ok(None)` if no new frame is available (caller should reuse the
    /// previous frame).
    fn acquire_frame(&mut self, logical_size: Vec2) -> GlisseResult<Option<BackdropAcquireResult>>;

    /// The current logical size the provider is configured for.
    fn logical_size(&self) -> Vec2;

    /// Notify the provider that the target window/logical size changed.
    fn resize(&mut self, logical_size: Vec2) -> GlisseResult<()>;

    /// Release any GPU resources held by this provider.
    fn release(&mut self) {}
}

/// Null provider that returns a solid-color backdrop. Useful for testing and
/// for surfaces that don't capture desktop content.
pub struct SolidBackdropProvider {
    size: Vec2,
    color: LinearRgba,
    generation: u64,
}

impl SolidBackdropProvider {
    pub fn new(size: Vec2, color: LinearRgba) -> Self {
        Self { size, color, generation: 0 }
    }

    pub fn set_color(&mut self, color: LinearRgba) {
        self.color = color;
        self.generation = self.generation.wrapping_add(1);
    }
}

impl Default for SolidBackdropProvider {
    fn default() -> Self {
        Self::new(Vec2::new(600.0, 400.0), LinearRgba::TRANSPARENT)
    }
}

impl BackdropProvider for SolidBackdropProvider {
    fn acquire_frame(&mut self, _logical_size: Vec2) -> GlisseResult<Option<BackdropAcquireResult>> {
        // Solid color never changes; report changed once on first call.
        let changed = self.generation == 0;
        self.generation = self.generation.wrapping_add(1);
        Ok(Some(BackdropAcquireResult {
            frame: BackdropFrame {
                texture_handle: 0, // sentinel: solid color, no GPU texture
                width: self.size.x.max(1.0) as u32,
                height: self.size.y.max(1.0) as u32,
                generation: self.generation,
            },
            changed,
        }))
    }

    fn logical_size(&self) -> Vec2 {
        self.size
    }

    fn resize(&mut self, logical_size: Vec2) -> GlisseResult<()> {
        self.size = logical_size;
        self.generation = self.generation.wrapping_add(1);
        Ok(())
    }
}
