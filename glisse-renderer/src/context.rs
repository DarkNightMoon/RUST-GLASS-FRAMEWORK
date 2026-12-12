//! wgpu render context: device, queue, and adapter selection.
//!
//! Independent of any windowing system; surfaces are created by the caller
//! (e.g. the optical-playground) using `raw-window-handle` if needed.
//! The renderer itself works entirely with offscreen textures, so no surface
//! is required.

use wgpu::Features;
use wgpu::Limits;
use wgpu::PowerPreference;

/// Handles to the wgpu device and queue.
pub struct RenderContext {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl RenderContext {
    /// Create a new wgpu context using the best available backend.
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: wgpu::InstanceFlags::empty(),
            backend_options: Default::default(),
            display: None,
            memory_budget_thresholds: Default::default(),
        });

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| format!("failed to find a suitable wgpu adapter: {e}"))?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("glisse-renderer device"),
                required_features: Features::empty(),
                required_limits: Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::default(),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("failed to create wgpu device: {e}"))?;

        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }

    /// Backend name in use (for diagnostics / benchmarks).
    pub fn backend_name(&self) -> &'static str {
        match self.adapter.get_info().backend {
            wgpu::Backend::Vulkan => "vulkan",
            wgpu::Backend::Dx12 => "dx12",
            wgpu::Backend::Gl => "opengl",
            wgpu::Backend::Metal => "metal",
            _ => "unknown",
        }
    }

    /// The wgpu device (for callers that need direct access, e.g. surface creation).
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// The wgpu queue (for callers that need to submit work directly).
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
}
