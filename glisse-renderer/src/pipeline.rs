//! Render pipeline management for the three Glisse optical profiles.
//!
//! Each profile has its own WGSL fragment entry point and its own
//! `wgpu::RenderPipeline`. Pipelines are created once and reused across frames.

use crate::shaders::SHADER_SOURCE;
use std::collections::HashMap;

/// Identifier for an optical render pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PipelineId {
    BezelMap,
    DomeSplay,
    OpticFace,
}

impl PipelineId {
    /// WGSL fragment entry point for this pipeline.
    pub fn entry_point(self) -> &'static str {
        match self {
            Self::BezelMap => "fs_bezel_map",
            Self::DomeSplay => "fs_dome_splay",
            Self::OpticFace => "fs_optic_face",
        }
    }

    /// Whether this profile is a faithful Glisse reproduction.
    ///
    /// Only `BezelMap` uses the available analytic math; the other two await
    /// the original source data (Reference A not supplied).
    pub fn is_glisse_compatible(self) -> bool {
        matches!(self, Self::BezelMap)
    }
}

/// Manages the shader module and one render pipeline per optical profile.
pub struct OpticalPipeline {
    pub shader: wgpu::ShaderModule,
    pub pipelines: HashMap<PipelineId, wgpu::RenderPipeline>,
    pub bind_group_layout: wgpu::BindGroupLayout,
}

impl OpticalPipeline {
    /// Create the shader module and all three pipelines.
    pub fn new(
        device: &wgpu::Device,
        output_format: wgpu::TextureFormat,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glisse optical shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_SOURCE.into()),
        });

        // Uniform buffer bind group layout (params + backdrop texture + sampler).
        let bind_group_layout = device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("glisse optical bind group layout"),
                entries: &[
                    // 0: params uniform
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    // 1: backdrop texture
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // 2: backdrop sampler
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let pipeline_layout = device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("glisse optical pipeline layout"),
                bind_group_layouts: &[Some(&bind_group_layout)],
                immediate_size: 0,
            });

        let mut pipelines = HashMap::new();

        for (id, entry_point) in [
            (PipelineId::BezelMap, "fs_bezel_map"),
            (PipelineId::DomeSplay, "fs_dome_splay"),
            (PipelineId::OpticFace, "fs_optic_face"),
        ] {
            let pipeline = device.create_render_pipeline(
                &wgpu::RenderPipelineDescriptor {
                    label: Some(&format!("glisse {entry_point} pipeline")),
                    layout: Some(&pipeline_layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        buffers: &[],
                        compilation_options: wgpu::PipelineCompilationOptions::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some(entry_point),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: output_format,
                            blend: Some(wgpu::BlendState {
                                color: wgpu::BlendComponent::REPLACE,
                                alpha: wgpu::BlendComponent::REPLACE,
                            }),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: wgpu::PipelineCompilationOptions::default(),
                    }),
                    primitive: wgpu::PrimitiveState {
                        topology: wgpu::PrimitiveTopology::TriangleStrip,
                        ..Default::default()
                    },
                    depth_stencil: None,
                    multisample: wgpu::MultisampleState::default(),
                    multiview_mask: None,
                    cache: None,
                },
            );

            pipelines.insert(id, pipeline);
        }

        Ok(Self {
            shader,
            pipelines,
            bind_group_layout,
        })
    }

    /// Get the pipeline for a profile.
    pub fn pipeline(&self, id: PipelineId) -> &wgpu::RenderPipeline {
        &self.pipelines[&id]
    }

    /// Create a bind group for the given params buffer and backdrop texture.
    pub fn create_bind_group(
        &self,
        device: &wgpu::Device,
        params_buffer: &wgpu::Buffer,
        backdrop: &crate::textures::BackdropTexture,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glisse optical bind group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&backdrop.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&backdrop.sampler),
                },
            ],
        })
    }
}
