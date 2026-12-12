//! The main GLISSE optical renderer.
//!
//! Ties together the wgpu context, shader pipelines, and backdrop textures
//! to render refractive liquid-glass surfaces to a render target.

use crate::pipeline::PipelineId;
use crate::OpticalPipeline;
use glisse_core::theme::LinearRgba;
use glisse_core::{GlassConfig, OpticalProfile};
use glisse_optics::Vec2;
use bytemuck;

use crate::textures::BackdropTexture;

/// Parameters uploaded to the uniform buffer (flat f32 array, matching the
/// WGSL `Params.data` layout in shaders.rs).
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct ParamsUniform {
    data: [f32; 32],
}

/// Uniform data layout indices (must match shaders.rs).
mod param_idx {
    pub const HALF_SIZE_X: usize = 0;
    pub const HALF_SIZE_Y: usize = 1;
    pub const RADIUS: usize = 2;
    pub const EXPONENT: usize = 3;
    pub const ORIGIN_X: usize = 4;
    pub const ORIGIN_Y: usize = 5;
    pub const DEPTH_SHARE: usize = 6;
    pub const BEND: usize = 7;
    pub const SPLIT: usize = 8;
    pub const ZOOM: usize = 9;
    pub const SOFT: usize = 10;
    pub const SATURATION: usize = 11;
    pub const GAIN: usize = 12;
    pub const TINT_R: usize = 13;
    pub const TINT_G: usize = 14;
    pub const TINT_B: usize = 15;
    pub const TINT_A: usize = 16;
    pub const RIM_LINE_WIDTH: usize = 17;
    pub const RIM_STRENGTH: usize = 18;
    pub const RIM_GLOW_WIDTH: usize = 19;
    pub const PRESSED: usize = 20;
    pub const POINTER_UV_X: usize = 21;
    pub const POINTER_UV_Y: usize = 22;
    pub const SIZE_X: usize = 23;
    pub const SIZE_Y: usize = 24;
    pub const PROFILE: usize = 25;
    pub const BACKDROP_WIDTH: usize = 26;
    pub const BACKDROP_HEIGHT: usize = 27;
}

/// Inputs to a single glass-surface render call.
pub struct RenderInput<'a> {
    /// The backdrop texture (captured desktop or solid color).
    pub backdrop: &'a BackdropTexture,
    /// The glass configuration (material + surface + profile).
    pub glass_config: &'a GlassConfig,
    /// Surface-local origin offset into the backdrop (in backdrop pixels).
    pub backdrop_origin: Vec2,
    /// Whether the surface is currently pressed (for press glow).
    pub pressed: bool,
    /// Pointer UV within the surface (for press glow center).
    pub pointer_uv: Vec2,
}

/// Statistics reported after rendering a frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderStats {
    pub profile: OpticalProfile,
    pub profile_compatible: bool,
    pub backdrop_width: u32,
    pub backdrop_height: u32,
}

/// Main renderer. Owns the wgpu device/queue, pipelines, and uniform buffer.
pub struct GlisseRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: OpticalPipeline,
    params_buffer: wgpu::Buffer,
    output_format: wgpu::TextureFormat,
    last_stats: RenderStats,
}

impl GlisseRenderer {
    /// Create a new renderer rendering to the given output texture format.
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        output_format: wgpu::TextureFormat,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let pipeline = OpticalPipeline::new(&device, output_format)?;

        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("glisse params uniform"),
            size: std::mem::size_of::<ParamsUniform>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Ok(Self {
            device,
            queue,
            pipeline,
            params_buffer,
            output_format,
            last_stats: RenderStats::default(),
        })
    }

    /// Render a glass surface using the given backdrop onto a render target.
    ///
    /// `render_pass` must already have begun targeting `target_view`.
    pub fn render_surface(
        &mut self,
        render_pass: &mut wgpu::RenderPass,
        input: RenderInput,
    ) -> RenderStats {
        let config = input.glass_config;
        let _surface = &config.surface;

        // Map profile to pipeline id.
        let pipeline_id = match config.profile {
            OpticalProfile::GlisseBezelMap => PipelineId::BezelMap,
            OpticalProfile::GlisseDomeSplay => PipelineId::DomeSplay,
            OpticalProfile::GlisseOpticFace => PipelineId::OpticFace,
            OpticalProfile::Experimental => PipelineId::BezelMap,
        };

        let profile_compatible = pipeline_id.is_glisse_compatible();

        // Build the flat parameter array.
        let params = self.build_params(config, &input);

        // Upload params.
        self.queue.write_buffer(
            &self.params_buffer,
            0,
            bytemuck::bytes_of(&params),
        );

        // Bind group.
        let bind_group = self
            .pipeline
            .create_bind_group(&self.device, &self.params_buffer, input.backdrop);

        let pipeline = self.pipeline.pipeline(pipeline_id);

        render_pass.set_pipeline(pipeline);
        render_pass.set_bind_group(0, &bind_group, &[]);
        // Fullscreen quad: 4 vertices, triangle strip.
        render_pass.draw(0..4, 0..1);

        let stats = RenderStats {
            profile: config.profile,
            profile_compatible,
            backdrop_width: input.backdrop.width,
            backdrop_height: input.backdrop.height,
        };
        self.last_stats = stats;
        stats
    }

    /// Build the flat uniform parameter array from a glass config.
    fn build_params(&self, config: &GlassConfig, input: &RenderInput) -> ParamsUniform {
        let material = &config.material;
        let surface = &config.surface;
        let refraction_params = material.to_refraction_params();

        let radius = surface.effective_radius();
        let half_size = surface.size * 0.5;
        let exponent = surface.corner_shape.exponent();

        // Tint: surface override > material tint.
        let tint = config.effective_tint().unwrap_or(LinearRgba::TRANSPARENT);
        let tint_a = if tint.a > 0.0 {
            surface.opacity.unwrap_or(material.tint_alpha)
        } else {
            0.0
        };

        // Profile index: 0=bezel, 1=dome, 2=optic, 3=experimental.
        let profile_index = match config.profile {
            OpticalProfile::GlisseBezelMap => 0.0,
            OpticalProfile::GlisseDomeSplay => 1.0,
            OpticalProfile::GlisseOpticFace => 2.0,
            OpticalProfile::Experimental => 3.0,
        };

        let pressed = if input.pressed { 1.0 } else { 0.0 };

        let mut data = [0.0_f32; 32];
        data[param_idx::HALF_SIZE_X] = half_size.x;
        data[param_idx::HALF_SIZE_Y] = half_size.y;
        data[param_idx::RADIUS] = radius;
        data[param_idx::EXPONENT] = exponent;
        data[param_idx::ORIGIN_X] = input.backdrop_origin.x;
        data[param_idx::ORIGIN_Y] = input.backdrop_origin.y;
        data[param_idx::DEPTH_SHARE] = refraction_params.depth_share;
        data[param_idx::BEND] = refraction_params.bend;
        data[param_idx::SPLIT] = refraction_params.split;
        data[param_idx::ZOOM] = refraction_params.zoom;
        data[param_idx::SOFT] = refraction_params.soft;
        data[param_idx::SATURATION] = refraction_params.saturation;
        data[param_idx::GAIN] = refraction_params.gain;
        data[param_idx::TINT_R] = tint.r;
        data[param_idx::TINT_G] = tint.g;
        data[param_idx::TINT_B] = tint.b;
        data[param_idx::TINT_A] = tint_a;
        data[param_idx::RIM_LINE_WIDTH] = material.rim.line_width;
        data[param_idx::RIM_STRENGTH] = material.rim.strength;
        data[param_idx::RIM_GLOW_WIDTH] = material.rim.glow_width;
        data[param_idx::PRESSED] = pressed;
        data[param_idx::POINTER_UV_X] = input.pointer_uv.x;
        data[param_idx::POINTER_UV_Y] = input.pointer_uv.y;
        data[param_idx::SIZE_X] = surface.size.x;
        data[param_idx::SIZE_Y] = surface.size.y;
        data[param_idx::PROFILE] = profile_index;
        data[param_idx::BACKDROP_WIDTH] = input.backdrop.width as f32;
        data[param_idx::BACKDROP_HEIGHT] = input.backdrop.height as f32;

        ParamsUniform { data }
    }

    /// Create an offscreen render texture of the given size.
    pub fn create_render_texture(
        &self,
        width: u32,
        height: u32,
    ) -> Result<wgpu::Texture, Box<dyn std::error::Error>> {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("glisse render target"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.output_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        Ok(texture)
    }

    /// The last reported render stats.
    pub fn last_stats(&self) -> RenderStats {
        self.last_stats
    }

    /// The wgpu queue (for present / submit).
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// The wgpu device.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }
}
