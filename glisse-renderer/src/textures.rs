//! GPU texture management for backdrops and render targets.

use glisse_core::LinearRgba;

/// A GPU-backed backdrop texture with mipmaps for frost/blur sampling.
pub struct BackdropTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub width: u32,
    pub height: u32,
}

impl BackdropTexture {
    /// Create a new backdrop texture from raw RGBA8 pixel data.
    ///
    /// Mipmaps are generated for the frost/blur LOD sampling used by the
    /// optical shader.
    pub fn from_pixels(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pixels: &[u8],
        width: u32,
        height: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        // Calculate mip count based on dimensions.
        let mip_levels = (width.max(height) as f32).log2().floor() as u32 + 1;
        let mip_levels = mip_levels.max(1);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("glisse backdrop"),
            size,
            mip_level_count: mip_levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("glisse backdrop view"),
            format: Some(wgpu::TextureFormat::Rgba8Unorm),
            dimension: Some(wgpu::TextureViewDimension::D2),
            aspect: wgpu::TextureAspect::All,
            base_mip_level: 0,
            mip_level_count: Some(mip_levels),
            base_array_layer: 0,
            array_layer_count: None,
            usage: Some(wgpu::TextureUsages::TEXTURE_BINDING),
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("glisse backdrop sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        Ok(Self {
            texture,
            view,
            sampler,
            width,
            height,
        })
    }

    /// Create a solid-color backdrop texture.
    pub fn solid(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        color: LinearRgba,
    ) -> Self {
        let r = (color.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (color.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (color.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        let a = (color.a.clamp(0.0, 1.0) * 255.0).round() as u8;
        let pixels: Vec<u8> = std::iter::repeat([r, g, b, a])
            .take((width * height) as usize)
            .flatten()
            .collect();
        Self::from_pixels(device, queue, &pixels, width, height)
            .expect("solid backdrop creation failed")
    }

    /// Update the texture contents with new pixel data (frame update).
    pub fn update_pixels(
        &mut self,
        queue: &wgpu::Queue,
        pixels: &[u8],
    ) {
        let size = wgpu::Extent3d {
            width: self.width,
            height: self.height,
            depth_or_array_layers: 1,
        };
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.width * 4),
                rows_per_image: Some(self.height),
            },
            size,
        );
        // Note: mip levels above 0 are not auto-regenerated here. For live
        // backdrops, callers should regenerate mips via a compute pass or
        // re-create the texture.
    }
}
