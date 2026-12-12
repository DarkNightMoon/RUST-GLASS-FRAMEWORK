//! # optical-playground
//!
//! Standalone visual testing environment for the GLISSE WGSL optical renderer.
//!
//! Provides:
//! - A visible backdrop test image (checkerboard + gradient)
//! - A resizable glass surface covering the window
//! - Live optical parameter controls via keyboard
//! - Strength, dispersion, depth, blur, corner radius adjustments
//! - Preset switching (Liquid / Clear / Frosted)
//! - Profile switching (BezelMap / DomeSplay / OpticFace / Experimental)
//!
//! Keyboard controls:
//!   1/2   Strength   |   3/4   Dispersion   |   5/6   Depth   |   7/8   Blur
//!   9/0   Corner R   |   P   Preset         |   O   Profile   |   R   Reset
//!   F     Fullscreen |   ESC   Quit

use glisse_core::{
    material::Material,
    profile::OpticalProfile,
    surface::{CornerShape, Surface},
    GlassConfig,
};
use glisse_optics::Vec2;
use glisse_renderer::{
    textures::BackdropTexture, GlisseRenderer, RenderInput,
};
use winit::event::*;
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode};
use winit::window::{Window, WindowAttributes};

struct App {
    window: &'static Window,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,

    // glisse optical renderer
    glisse_renderer: GlisseRenderer,
    backdrop: BackdropTexture,

    // glass surface state
    surface_size: Vec2,
    surface_state: SurfaceState,
}

/// User-controllable optical parameters.
#[derive(Clone, Copy)]
struct SurfaceState {
    material: Material,
    profile: OpticalProfile,
    corner_radius: f32,
    corner_shape: CornerShape,
    pressed: bool,
}

impl Default for SurfaceState {
    fn default() -> Self {
        Self {
            material: Material::liquid(),
            profile: OpticalProfile::GlisseBezelMap,
            corner_radius: 24.0,
            corner_shape: CornerShape::Round,
            pressed: false,
        }
    }
}

impl SurfaceState {
    fn param_desc(&self) -> &'static str {
        match self.profile {
            OpticalProfile::GlisseBezelMap => "GlisseBezelMap (compatible)",
            OpticalProfile::GlisseDomeSplay => "GlisseDomeSplay (EXPERIMENTAL)",
            OpticalProfile::GlisseOpticFace => "GlisseOpticFace (EXPERIMENTAL)",
            OpticalProfile::Experimental => "Experimental (EXPERIMENTAL)",
        }
    }
}

impl App {
    async fn new(window: &'static Window) -> Result<Self, Box<dyn std::error::Error>> {
        let size = window.inner_size();

        // Create wgpu instance + adapter + device directly.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: wgpu::InstanceFlags::empty(),
            backend_options: Default::default(),
            display: None,
            memory_budget_thresholds: Default::default(),
        });

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| format!("failed to find a suitable wgpu adapter: {e}"))?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("glisse-playground device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::default(),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("failed to create wgpu device: {e}"))?;

        let surface = instance.create_surface(window)?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Srgb,
        };
        surface.configure(&device, &config);

        // Test backdrop: checkerboard + gradient so refraction is visible.
        let backdrop_pixels = make_backdrop_pixels(size.width, size.height);
        let backdrop = BackdropTexture::from_pixels(
            &device,
            &queue,
            &backdrop_pixels,
            size.width,
            size.height,
        )?;

        // glisse optical renderer
        let glisse_renderer = GlisseRenderer::new(device.clone(), queue.clone(), surface_format)?;

        let surface_size = Vec2::new(size.width as f32, size.height as f32);

        Ok(Self {
            window,
            surface,
            device,
            queue,
            config,
            size,
            glisse_renderer,
            backdrop,
            surface_size,
            surface_state: SurfaceState::default(),
        })
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width == 0 || new_size.height == 0 {
            return;
        }
        self.size = new_size;
        self.config.width = new_size.width;
        self.config.height = new_size.height;
        self.surface.configure(&self.device, &self.config);
        self.surface_size = Vec2::new(new_size.width as f32, new_size.height as f32);

        // Recreate backdrop at new size.
        let pixels = make_backdrop_pixels(new_size.width, new_size.height);
        self.backdrop = BackdropTexture::from_pixels(
            &self.device,
            &self.queue,
            &pixels,
            new_size.width,
            new_size.height,
        )
        .expect("failed to recreate backdrop");

        self.window.request_redraw();
    }

    fn render(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let current = self.surface.get_current_texture();
        let frame = match current {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            _ => return Ok(()),
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // ── 1. Render glass surface to the swap-chain texture ──
        {
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("glisse glass encoder"),
                });

            {
                let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("glisse glass pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    occlusion_query_set: None,
                    timestamp_writes: None,
                    multiview_mask: None,
                });

                let glass = Surface::new(self.surface_size)
                    .with_corner_radius(self.surface_state.corner_radius)
                    .with_corner_shape(self.surface_state.corner_shape);

                let config = GlassConfig::new(
                    self.surface_state.material,
                    glass,
                    self.surface_state.profile,
                );

                let input = RenderInput {
                    backdrop: &self.backdrop,
                    glass_config: &config,
                    backdrop_origin: Vec2::ZERO,
                    pressed: self.surface_state.pressed,
                    pointer_uv: Vec2::splat(0.5),
                };

                self.glisse_renderer.render_surface(&mut render_pass, input);
            }

            self.queue.submit(Some(encoder.finish()));
            // frame is dropped here, which presents
        }

        Ok(())
    }

    fn handle_key(&mut self, event: &KeyEvent) {
        if event.state != ElementState::Pressed {
            return;
        }
        let step = 0.1;
        let step_coarse = 0.5;

        // Character keys (from logical_key).
        if let Key::Character(ch) = &event.logical_key {
            match ch.as_str() {
                "\u{1b}" => {
                    // Escape key
                    std::process::exit(0);
                }
                "1" => {
                    self.surface_state.material.strength = (self.surface_state.material.strength - step_coarse).max(0.0);
                    println!("strength = {:.2}", self.surface_state.material.strength);
                }
                "2" => {
                    self.surface_state.material.strength += step_coarse;
                    println!("strength = {:.2}", self.surface_state.material.strength);
                }
                "3" => {
                    self.surface_state.material.dispersion = (self.surface_state.material.dispersion - step).max(0.0);
                    println!("dispersion = {:.2}", self.surface_state.material.dispersion);
                }
                "4" => {
                    self.surface_state.material.dispersion = (self.surface_state.material.dispersion + step).min(1.0);
                    println!("dispersion = {:.2}", self.surface_state.material.dispersion);
                }
                "5" => {
                    self.surface_state.material.depth = (self.surface_state.material.depth - step).max(0.0);
                    println!("depth = {:.2}", self.surface_state.material.depth);
                }
                "6" => {
                    self.surface_state.material.depth = (self.surface_state.material.depth + step).min(1.0);
                    println!("depth = {:.2}", self.surface_state.material.depth);
                }
                "7" => {
                    self.surface_state.material.blur = (self.surface_state.material.blur - step).max(0.0);
                    println!("blur = {:.2}", self.surface_state.material.blur);
                }
                "8" => {
                    self.surface_state.material.blur += step;
                    println!("blur = {:.2}", self.surface_state.material.blur);
                }
                "9" => {
                    self.surface_state.corner_radius = (self.surface_state.corner_radius - step_coarse).max(0.0);
                    println!("corner_radius = {:.2}", self.surface_state.corner_radius);
                }
                "0" => {
                    self.surface_state.corner_radius += step_coarse;
                    println!("corner_radius = {:.2}", self.surface_state.corner_radius);
                }
                "p" | "P" => {
                    self.surface_state.material = if (self.surface_state.material.strength - 2.0).abs() < 0.01
                        && (self.surface_state.material.blur - 2.1).abs() < 0.01
                    {
                        Material::clear()
                    } else if (self.surface_state.material.blur - 0.25).abs() < 0.01 {
                        Material::frosted()
                    } else {
                        Material::liquid()
                    };
                    println!("preset changed");
                }
                "o" | "O" => {
                    self.surface_state.profile = match self.surface_state.profile {
                        OpticalProfile::GlisseBezelMap => OpticalProfile::GlisseDomeSplay,
                        OpticalProfile::GlisseDomeSplay => OpticalProfile::GlisseOpticFace,
                        OpticalProfile::GlisseOpticFace => OpticalProfile::Experimental,
                        OpticalProfile::Experimental => OpticalProfile::GlisseBezelMap,
                    };
                    println!("profile = {}", self.surface_state.param_desc());
                }
                "r" | "R" => {
                    self.surface_state = SurfaceState::default();
                    println!("reset to defaults");
                }
                "f" | "F" => {
                    let fs = self.window.fullscreen().is_none();
                    if fs {
                        self.window.set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
                    } else {
                        self.window.set_fullscreen(None);
                    }
                    println!("fullscreen = {}", fs);
                }
                _ => {}
            }
        }

        // Arrow keys (from physical_key).
        match event.physical_key {
            winit::keyboard::PhysicalKey::Code(KeyCode::ArrowLeft) => {
                self.surface_state.material.strength = (self.surface_state.material.strength - step).max(0.0);
                println!("strength = {:.2}", self.surface_state.material.strength);
            }
            winit::keyboard::PhysicalKey::Code(KeyCode::ArrowRight) => {
                self.surface_state.material.strength += step;
                println!("strength = {:.2}", self.surface_state.material.strength);
            }
            winit::keyboard::PhysicalKey::Code(KeyCode::ArrowUp) => {
                self.surface_state.corner_radius = (self.surface_state.corner_radius + step_coarse).clamp(0.0, 300.0);
                println!("corner_radius = {:.2}", self.surface_state.corner_radius);
            }
            winit::keyboard::PhysicalKey::Code(KeyCode::ArrowDown) => {
                self.surface_state.corner_radius = (self.surface_state.corner_radius - step_coarse).max(0.0);
                println!("corner_radius = {:.2}", self.surface_state.corner_radius);
            }
            _ => {}
        }
    }

    /// Run the event loop. This blocks until the window is closed.
    fn run(mut self, event_loop: EventLoop<()>) {
        self.window.set_visible(true);

        let _ = event_loop.run(move |event, elwt| {
            elwt.set_control_flow(ControlFlow::Poll);

            match event {
                Event::WindowEvent {
                    ref event,
                    window_id,
                } if window_id == self.window.id() => {
                    match event {
                        WindowEvent::CloseRequested => elwt.exit(),
                        WindowEvent::KeyboardInput { event, .. } => {
                            self.handle_key(event);
                        }
                        WindowEvent::Resized(new_size) => self.resize(*new_size),
                        WindowEvent::ScaleFactorChanged { .. } => {
                            self.resize(self.size);
                        }
                        WindowEvent::RedrawRequested => {
                            self.window.request_redraw();
                            if let Err(e) = self.render() {
                                eprintln!("render error: {e}");
                                elwt.exit();
                            }
                        }
                        _ => {}
                    }
                }
                Event::AboutToWait => {
                    self.window.request_redraw();
                }
                _ => {}
            }
        });
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let attributes = WindowAttributes::new()
        .with_title("GLISSE Optical Playground")
        .with_inner_size(winit::dpi::PhysicalSize::new(1200, 800))
        .with_resizable(true);
    let window = event_loop.create_window(attributes).unwrap();
    // Leak the window so it lives for the duration of the program (acceptable for a playground).
    let window = Box::leak(Box::new(window));

    println!("=== GLISSE Optical Playground ===");
    println!("Keyboard controls:");
    println!("  1/2   Strength   |   3/4   Dispersion   |   5/6   Depth   |   7/8   Blur");
    println!("  9/0   Corner R   |   P   Preset         |   O   Profile   |   R   Reset");
    println!("  F     Fullscreen |   ESC   Quit");
    println!();

    let app = futures::executor::block_on(App::new(window));
    match app {
        Ok(app) => app.run(event_loop),
        Err(e) => eprintln!("failed to create playground: {e}"),
    }
}

/// Make a checkerboard + gradient backdrop so refraction is clearly visible.
fn make_backdrop_pixels(width: u32, height: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let cx = x as f32 / width as f32;
            let cy = y as f32 / height as f32;

            // Checkerboard pattern.
            let checker = ((x / 40) % 2 == 0) ^ ((y / 40) % 2 == 0);
            let base = if checker { 230u8 } else { 40u8 };

            // Diagonal gradient overlay.
            let grad = ((cx + cy) * 0.5 * 255.0) as u8;

            let r = base.saturating_add(grad / 2);
            let g = base.saturating_sub(grad / 4);
            let b = base.saturating_add(grad);

            pixels.push(r);
            pixels.push(g);
            pixels.push(b);
            pixels.push(255);
        }
    }
    pixels
}
