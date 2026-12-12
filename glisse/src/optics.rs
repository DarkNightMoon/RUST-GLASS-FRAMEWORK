use egui::{
    epaint::{Mesh, PathShape, Vertex},
    Color32, ColorImage, Context, CornerRadius, Id, Painter, Pos2, Rect, Shape, Stroke, StrokeKind,
    TextureHandle, TextureOptions, Vec2,
};

use crate::theme::{lerp_color, with_alpha_mul, CornerShape, GlassVariant, GlisseTheme};

/// Rim lighting parameters matching `optics.ts` `light` uniform (`line_width`, `strength`, `glow_width`).
#[derive(Debug, Clone, Copy)]
pub struct RimLight {
    pub line_width: f32,
    pub strength: f32,
    pub glow_width: f32,
}

impl Default for RimLight {
    fn default() -> Self {
        Self {
            line_width: 1.5,
            strength: 0.3,
            glow_width: 8.0,
        }
    }
}

/// Options for painting a Liquid Glass surface.
#[derive(Debug, Clone, Copy)]
pub struct GlassStyle {
    pub variant: GlassVariant,
    pub corner_shape: CornerShape,
    pub tint: Option<Color32>,
    pub active: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    pub pointer_uv: Vec2,
    pub rim_shine: Option<f32>,
    pub shadow_scale: f32,
}

impl Default for GlassStyle {
    fn default() -> Self {
        Self {
            variant: GlassVariant::Regular,
            corner_shape: CornerShape::Round,
            tint: None,
            active: false,
            hovered: false,
            pressed: false,
            focused: false,
            pointer_uv: Vec2::splat(0.5),
            rim_shine: None,
            shadow_scale: 1.0,
        }
    }
}

/// Outward normal of a superellipse corner `x^e + y^e = 1` at `at` (in the first quadrant).
#[inline]
pub fn facing(at: Vec2, e: f32) -> Vec2 {
    let m = at.x.max(at.y).max(1e-6);
    let nx = (at.x / m).max(0.0).powf(e - 1.0);
    let ny = (at.y / m).max(0.0).powf(e - 1.0);
    let len = (nx * nx + ny * ny).sqrt().max(1e-6);
    Vec2::new(nx / len, ny / len)
}

/// Point on the superellipse `x^e + y^e = 1` in line with `at`.
#[inline]
pub fn onto(at: Vec2, e: f32) -> Vec2 {
    let most = at.x.max(at.y).max(1e-6);
    let ax = (at.x / most).max(0.0);
    let ay = (at.y / most).max(0.0);
    let denom = most * (ax.powf(e) + ay.powf(e)).powf(1.0 / e);
    at / denom.max(1e-6)
}

/// Signed distance outside a rounded box (positive outside, negative inside),
/// supporting both circular (`e == 2.0`) and squircle (`e > 2.0`) corners.
pub fn outside_sdf(corner: Vec2, r: f32, e: f32) -> f32 {
    if (e - 2.0).abs() < 1e-4 || r <= 0.0 || corner.x <= 0.0 || corner.y <= 0.0 {
        let clamped = Vec2::new(corner.x.max(0.0), corner.y.max(0.0));
        return clamped.length() + corner.x.max(corner.y).min(0.0) - r;
    }
    let at = corner / r;
    let mut near = onto(at, e);
    for _ in 0..6 {
        let f = facing(near, e);
        let along = Vec2::new(-f.y, f.x);
        let step = near + along * (at - near).dot(along);
        near = onto(Vec2::new(step.x.max(1e-6), step.y.max(1e-6)), e);
    }
    let f = facing(near, e);
    let sign = if (at - near).dot(f) >= 0.0 { 1.0 } else { -1.0 };
    sign * (at - near).length() * r
}

/// Bevel refraction pull at normalized depth `x` in `[0, 1]` from the edge:
/// `bend * (1 - sqrt((2 - x) * x))`.
#[inline]
pub fn bevel_pull(x: f32, bend: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    bend * (1.0 - ((2.0 - x) * x).max(0.0).sqrt())
}

/// Rim key + fill highlight intensity at outward normal `out_dir` and SDF distance `edge`.
#[inline]
pub fn rim_light_intensity(out_dir: Vec2, edge: f32, light: RimLight) -> f32 {
    if light.strength <= 0.0 {
        return 0.0;
    }
    let line = (1.0 + edge / light.line_width.max(1e-3)).clamp(0.0, 1.0);
    let glow = (1.0 + edge / light.glow_width.max(1e-3)).clamp(0.0, 1.0);
    let key = out_dir.dot(Vec2::new(-0.7071, -0.7071)).clamp(0.0, 1.0);
    let fill = out_dir.dot(Vec2::new(0.7071, 0.7071)).clamp(0.0, 1.0);
    light.strength * (0.3 + 0.7 * key.max(0.6 * fill)) * (line * line).max(0.45 * glow * glow)
}

/// Sample points along the perimeter of a rounded rectangle (with superellipse corner support).
pub fn rounded_rect_points(rect: Rect, radius: f32, e: f32, corner_steps: usize) -> Vec<Pos2> {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    if r <= 0.5 {
        return vec![
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
    }
    let steps = corner_steps.max(3);
    let mut pts = Vec::with_capacity(steps * 4);
    let corners = [
        // (corner_center, x_sign, y_sign, angle_start, angle_end)
        (Pos2::new(rect.right() - r, rect.top() + r), 1.0_f32, -1.0_f32),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 1.0, 1.0),
        (Pos2::new(rect.left() + r, rect.bottom() - r), -1.0, 1.0),
        (Pos2::new(rect.left() + r, rect.top() + r), -1.0, -1.0),
    ];

    for (ci, &(center, sx, sy)) in corners.iter().enumerate() {
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            // Sweep monotonically clockwise around each corner
            let theta = match ci {
                0 => -std::f32::consts::FRAC_PI_2 + t * std::f32::consts::FRAC_PI_2,
                1 => t * std::f32::consts::FRAC_PI_2,
                2 => std::f32::consts::FRAC_PI_2 + t * std::f32::consts::FRAC_PI_2,
                _ => std::f32::consts::PI + t * std::f32::consts::FRAC_PI_2,
            };
            let (sin_t, cos_t) = theta.sin_cos();
            let ax = cos_t.abs().max(1e-6);
            let ay = sin_t.abs().max(1e-6);
            let scale = if (e - 2.0).abs() < 1e-4 {
                1.0
            } else {
                (ax.powf(e) + ay.powf(e)).powf(-1.0 / e)
            };
            let x = center.x + sx * ax * scale * r;
            let y = center.y + sy * ay * scale * r;
            pts.push(Pos2::new(x, y));
        }
    }
    pts
}

/// Paint a Liquid Glass surface with drop shadow, frosted fill, optional tint,
/// directional specular rim highlights, and optional keyboard focus ring.
pub fn paint_glass(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    theme: &GlisseTheme,
    style: GlassStyle,
) {
    if !rect.is_positive() {
        return;
    }
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    let cr = CornerRadius::same(r.round().clamp(0.0, 255.0) as u8);

    // 1. Soft drop shadow
    if style.shadow_scale > 0.0 && theme.drop != Color32::TRANSPARENT {
        let shadow_color = with_alpha_mul(theme.drop, style.shadow_scale);
        let shadow_rect = rect.translate(Vec2::new(0.0, 2.0 * style.shadow_scale)).expand(2.0 * style.shadow_scale);
        painter.rect_filled(
            shadow_rect,
            CornerRadius::same((r + 2.0).round().clamp(0.0, 255.0) as u8),
            shadow_color,
        );
    }

    // 2. Base glass fill
    let mut base = match style.variant {
        GlassVariant::Regular => {
            if style.active || style.pressed {
                theme.glass_active
            } else if style.hovered {
                lerp_color(theme.glass, theme.glass_active, 0.35)
            } else {
                theme.glass
            }
        }
        GlassVariant::Clear => {
            if style.active || style.pressed {
                theme.glass_clear_active
            } else if style.hovered {
                lerp_color(theme.glass_clear, theme.glass_clear_active, 0.4)
            } else {
                theme.glass_clear
            }
        }
    };

    if let Some(tint) = style.tint {
        let tint_alpha = if style.pressed { 0.36 } else { 0.24 };
        base = lerp_color(base, tint, tint_alpha);
    }

    let e = style.corner_shape.exponent();
    if (e - 2.0).abs() < 1e-4 {
        painter.rect_filled(rect, cr, base);
    } else {
        let pts = rounded_rect_points(rect, r, e, 8);
        painter.add(Shape::Path(PathShape::convex_polygon(pts, base, Stroke::NONE)));
    }

    // 3. Pointer press illumination glow
    if style.pressed {
        let glow_center = Pos2::new(
            rect.left() + rect.width() * style.pointer_uv.x.clamp(0.0, 1.0),
            rect.top() + rect.height() * style.pointer_uv.y.clamp(0.0, 1.0),
        );
        let glow_r = rect.width().max(rect.height()) * 0.55;
        let glow_color = Color32::from_rgba_unmultiplied(255, 255, 255, if theme.dark { 28 } else { 42 });
        painter.circle_filled(glow_center, glow_r * 0.45, glow_color);
    }

    // 4. Outer hairline edge
    painter.rect_stroke(rect, cr, Stroke::new(1.0, theme.edge), StrokeKind::Inside);

    // 5. Specular rim highlight (upper-left key + lower-right fill)
    let shine = style.rim_shine.unwrap_or(theme.rim_shine);
    if shine > 0.0 {
        paint_specular_rim(painter, rect, r, e, shine, theme.dark);
    }

    // 6. Keyboard focus ring
    if style.focused {
        let ring_rect = rect.expand(2.5);
        let ring_r = CornerRadius::same((r + 2.5).round().clamp(0.0, 255.0) as u8);
        painter.rect_stroke(ring_rect, ring_r, Stroke::new(2.0, theme.ring), StrokeKind::Outside);
    }
}

/// Paints a directional specular rim highlight along the rounded/squircle perimeter
/// matching Glisse's upper-left key (`-0.7071, -0.7071`) and lower-right fill (`0.7071, 0.7071`).
pub fn paint_specular_rim(painter: &Painter, rect: Rect, radius: f32, e: f32, shine: f32, dark: bool) {
    let pts = rounded_rect_points(rect.shrink(0.75), (radius - 0.75).max(0.0), e, 6);
    if pts.len() < 4 {
        return;
    }
    let center = rect.center();
    let light = RimLight {
        line_width: 1.5,
        strength: shine,
        glow_width: 6.0,
    };

    let mut mesh = Mesh::default();
    let n = pts.len();
    for i in 0..n {
        let p = pts[i];
        let out_dir = (p - center).normalized();
        let intensity = rim_light_intensity(out_dir, -0.25, light);
        let alpha = (intensity * if dark { 210.0 } else { 255.0 }).round().clamp(0.0, 255.0) as u8;
        let col = Color32::from_rgba_unmultiplied(255, 255, 255, alpha);

        let inner_p = p - out_dir * 1.4;
        let outer_p = p + out_dir * 0.4;
        let base_idx = mesh.vertices.len() as u32;
        mesh.vertices.push(Vertex {
            pos: outer_p,
            uv: Pos2::ZERO,
            color: col,
        });
        mesh.vertices.push(Vertex {
            pos: inner_p,
            uv: Pos2::ZERO,
            color: Color32::TRANSPARENT,
        });

        let next_idx = ((i + 1) % n) as u32 * 2;
        mesh.indices.extend_from_slice(&[
            base_idx,
            base_idx + 1,
            next_idx,
            base_idx + 1,
            next_idx + 1,
            next_idx,
        ]);
    }
    painter.add(Shape::mesh(mesh));
}

/// Paint a lifted Liquid Glass lens (e.g. Switch thumb, Slider thumb, SegmentedControl/TabBar pill).
pub fn paint_lens(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    theme: &GlisseTheme,
    lift: f32,
    tint: Option<Color32>,
) {
    let lift = lift.clamp(0.0, 1.0);
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    let cr = CornerRadius::same(r.round().clamp(0.0, 255.0) as u8);

    // Shadow deepens as the lens lifts
    if theme.lens_drop != Color32::TRANSPARENT {
        let drop = with_alpha_mul(theme.lens_drop, 0.5 + 0.5 * lift);
        let shadow_rect = rect.translate(Vec2::new(0.0, 1.5 + 2.5 * lift)).expand(1.0 + 2.0 * lift);
        painter.rect_filled(
            shadow_rect,
            CornerRadius::same((r + 2.0).round().clamp(0.0, 255.0) as u8),
            drop,
        );
    }

    // Resting thumb is solid/opaque (`segment_thumb`); lifted thumb transitions into clear lens glass
    let resting = tint.unwrap_or(theme.segment_thumb);
    let lifted = theme.lens;
    let fill = lerp_color(resting, lifted, lift * 0.88);
    painter.rect_filled(rect, cr, fill);

    // Subtle chromatic dispersion fringe when lifted
    if lift > 0.05 {
        let fringe = (lift * 28.0).round() as u8;
        painter.rect_stroke(
            rect.translate(Vec2::new(-0.5 * lift, 0.0)),
            cr,
            Stroke::new(0.8, Color32::from_rgba_unmultiplied(255, 90, 90, fringe)),
            StrokeKind::Inside,
        );
        painter.rect_stroke(
            rect.translate(Vec2::new(0.5 * lift, 0.0)),
            cr,
            Stroke::new(0.8, Color32::from_rgba_unmultiplied(90, 160, 255, fringe)),
            StrokeKind::Inside,
        );
    }

    painter.rect_stroke(rect, cr, Stroke::new(1.0, theme.edge), StrokeKind::Inside);
    let shine = theme.rim_shine + 0.45 * lift;
    paint_specular_rim(painter, rect, r, 2.0, shine, theme.dark);
}

/// Optical refraction parameters matching `glisse/src/internal/optics.ts`.
#[derive(Debug, Clone, Copy)]
pub struct RefractionParams {
    /// Bevel width as a share of half the shorter side (`0.0..=1.0`).
    pub depth_share: f32,
    /// Refraction strength multiplier relative to bevel depth.
    pub bend: f32,
    /// Chromatic dispersion split factor between red, green, and blue.
    pub split: f32,
    /// Optical magnification inside the glass (`> 1.0` magnifies).
    pub zoom: f32,
    /// Mipmap frost blur level (`0.0` = crystal clear, `2.0..=3.0` = frosted).
    pub soft: f32,
    /// Color saturation multiplier (`1.5` = vibrant Apple glass).
    pub saturation: f32,
    /// Brightness gain before tinting.
    pub gain: f32,
    /// Rim highlight configuration.
    pub light: RimLight,
}

impl RefractionParams {
    pub fn for_variant(variant: GlassVariant, theme: &GlisseTheme) -> Self {
        match variant {
            GlassVariant::Regular => Self {
                depth_share: 0.65,
                bend: 0.95,
                split: 0.28,
                zoom: 1.05,
                soft: 2.1,
                saturation: 1.5,
                gain: if theme.dark { 1.08 } else { 1.04 },
                light: RimLight {
                    line_width: 1.5,
                    strength: theme.rim_shine.max(0.35),
                    glow_width: 8.0,
                },
            },
            GlassVariant::Clear => Self {
                depth_share: 0.65,
                bend: 1.05,
                split: 0.34,
                zoom: 1.06,
                soft: 0.25,
                saturation: 1.45,
                gain: 1.02,
                light: RimLight {
                    line_width: 1.5,
                    strength: theme.rim_shine.max(0.42),
                    glow_width: 7.0,
                },
            },
        }
    }
}

/// A CPU-backed mipmapped backdrop scene that Liquid Glass widgets can refract,
/// frost, and chromatically disperse in real time (identical to `optics.ts` WebGL2 shader).
#[derive(Clone)]
pub struct GlassBackdrop {
    pub width: usize,
    pub height: usize,
    /// Mipmap pyramid: level 0 is full resolution `[r, g, b, a]` in `0.0..=1.0`.
    levels: Vec<(usize, usize, Vec<[f32; 4]>)>,
    pub version: u64,
}

impl GlassBackdrop {
    pub fn new(width: usize, height: usize, clear: Color32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let c = [
            clear.r() as f32 / 255.0,
            clear.g() as f32 / 255.0,
            clear.b() as f32 / 255.0,
            1.0,
        ];
        Self {
            width: w,
            height: h,
            levels: vec![(w, h, vec![c; w * h])],
            version: 1,
        }
    }

    /// Clear level 0 with a solid color.
    pub fn clear(&mut self, color: Color32) {
        let c = [
            color.r() as f32 / 255.0,
            color.g() as f32 / 255.0,
            color.b() as f32 / 255.0,
            1.0,
        ];
        if let Some((_, _, buf)) = self.levels.first_mut() {
            buf.fill(c);
        }
        self.version = self.version.wrapping_add(1);
    }

    /// Alpha-blend a filled circle onto level 0.
    pub fn fill_circle(&mut self, center: Pos2, radius: f32, color: Color32) {
        let (w, h) = (self.width, self.height);
        let Some((_, _, buf)) = self.levels.first_mut() else {
            return;
        };
        let a = color.a() as f32 / 255.0;
        if a <= 0.0 || radius <= 0.0 {
            return;
        }
        let sr = color.r() as f32 / 255.0;
        let sg = color.g() as f32 / 255.0;
        let sb = color.b() as f32 / 255.0;

        let min_x = ((center.x - radius - 1.0).floor() as isize).max(0) as usize;
        let max_x = ((center.x + radius + 1.0).ceil() as isize).min(w as isize - 1) as usize;
        let min_y = ((center.y - radius - 1.0).floor() as isize).max(0) as usize;
        let max_y = ((center.y + radius + 1.0).ceil() as isize).min(h as isize - 1) as usize;

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dist = ((x as f32 + 0.5 - center.x).powi(2) + (y as f32 + 0.5 - center.y).powi(2)).sqrt();
                let cov = (radius + 0.5 - dist).clamp(0.0, 1.0) * a;
                if cov > 0.0 {
                    let dst = &mut buf[y * w + x];
                    let inv = 1.0 - cov;
                    dst[0] = dst[0] * inv + sr * cov;
                    dst[1] = dst[1] * inv + sg * cov;
                    dst[2] = dst[2] * inv + sb * cov;
                }
            }
        }
        self.version = self.version.wrapping_add(1);
    }

    /// Alpha-blend a filled rectangle onto level 0.
    pub fn fill_rect(&mut self, rect: Rect, color: Color32) {
        let (w, h) = (self.width, self.height);
        let Some((_, _, buf)) = self.levels.first_mut() else {
            return;
        };
        let a = color.a() as f32 / 255.0;
        if a <= 0.0 {
            return;
        }
        let sr = color.r() as f32 / 255.0;
        let sg = color.g() as f32 / 255.0;
        let sb = color.b() as f32 / 255.0;

        let min_x = (rect.left().floor() as isize).max(0) as usize;
        let max_x = (rect.right().ceil() as isize).min(w as isize) as usize;
        let min_y = (rect.top().floor() as isize).max(0) as usize;
        let max_y = (rect.bottom().ceil() as isize).min(h as isize) as usize;

        for y in min_y..max_y {
            for x in min_x..max_x {
                let dst = &mut buf[y * w + x];
                let inv = 1.0 - a;
                dst[0] = dst[0] * inv + sr * a;
                dst[1] = dst[1] * inv + sg * a;
                dst[2] = dst[2] * inv + sb * a;
            }
        }
        self.version = self.version.wrapping_add(1);
    }

    /// Draw a subtle background grid so refraction & magnification are immediately visible.
    pub fn draw_grid(&mut self, spacing: f32, color: Color32) {
        let step = spacing.max(8.0) as usize;
        for x in (0..self.width).step_by(step) {
            self.fill_rect(
                Rect::from_min_size(Pos2::new(x as f32, 0.0), Vec2::new(1.0, self.height as f32)),
                color,
            );
        }
        for y in (0..self.height).step_by(step) {
            self.fill_rect(
                Rect::from_min_size(Pos2::new(0.0, y as f32), Vec2::new(self.width as f32, 1.0)),
                color,
            );
        }
    }

    /// Build the box-filtered mipmap pyramid from level 0 for fast frost blur sampling.
    pub fn rebuild_mips(&mut self) {
        self.levels.truncate(1);
        loop {
            let (pw, ph, ref prev) = *self.levels.last().unwrap();
            if pw <= 2 && ph <= 2 {
                break;
            }
            let nw = (pw / 2).max(1);
            let nh = (ph / 2).max(1);
            let mut next = vec![[0.0; 4]; nw * nh];
            for y in 0..nh {
                let sy0 = (y * 2).min(ph - 1);
                let sy1 = (y * 2 + 1).min(ph - 1);
                for x in 0..nw {
                    let sx0 = (x * 2).min(pw - 1);
                    let sx1 = (x * 2 + 1).min(pw - 1);
                    let c00 = prev[sy0 * pw + sx0];
                    let c10 = prev[sy0 * pw + sx1];
                    let c01 = prev[sy1 * pw + sx0];
                    let c11 = prev[sy1 * pw + sx1];
                    next[y * nw + x] = [
                        (c00[0] + c10[0] + c01[0] + c11[0]) * 0.25,
                        (c00[1] + c10[1] + c01[1] + c11[1]) * 0.25,
                        (c00[2] + c10[2] + c01[2] + c11[2]) * 0.25,
                        1.0,
                    ];
                }
            }
            self.levels.push((nw, nh, next));
        }
    }

    /// Bilinear sample at a specific integer mip level using backdrop pixel coordinates.
    #[inline]
    fn sample_level(&self, px: f32, py: f32, level: usize) -> [f32; 3] {
        let lvl = level.min(self.levels.len() - 1);
        let (lw, lh, ref buf) = self.levels[lvl];
        let scale = (1usize << lvl) as f32;
        let fx = (px / scale - 0.5).clamp(0.0, (lw - 1) as f32);
        let fy = (py / scale - 0.5).clamp(0.0, (lh - 1) as f32);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(lw - 1);
        let y1 = (y0 + 1).min(lh - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;

        let c00 = buf[y0 * lw + x0];
        let c10 = buf[y0 * lw + x1];
        let c01 = buf[y1 * lw + x0];
        let c11 = buf[y1 * lw + x1];

        let mut out = [0.0; 3];
        for i in 0..3 {
            let top = c00[i] + (c10[i] - c00[i]) * tx;
            let bot = c01[i] + (c11[i] - c01[i]) * tx;
            out[i] = top + (bot - top) * ty;
        }
        out
    }

    /// Trilinear LOD sample at backdrop pixel coordinates `(px, py)` and blur level `lod`.
    #[inline]
    pub fn sample_lod(&self, px: f32, py: f32, lod: f32) -> [f32; 3] {
        let max_lvl = (self.levels.len() - 1) as f32;
        let lod = lod.clamp(0.0, max_lvl);
        let l0 = lod.floor() as usize;
        let l1 = (l0 + 1).min(self.levels.len() - 1);
        let frac = lod - l0 as f32;
        let a = self.sample_level(px, py, l0);
        if frac < 1e-3 || l0 == l1 {
            return a;
        }
        let b = self.sample_level(px, py, l1);
        [
            a[0] + (b[0] - a[0]) * frac,
            a[1] + (b[1] - a[1]) * frac,
            a[2] + (b[2] - a[2]) * frac,
        ]
    }

    /// Convert level 0 to an `egui::ColorImage`.
    pub fn to_color_image(&self) -> ColorImage {
        let (_, _, ref buf) = self.levels[0];
        let pixels = buf
            .iter()
            .map(|c| {
                Color32::from_rgb(
                    (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                    (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                    (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                )
            })
            .collect();
        ColorImage::new([self.width, self.height], pixels)
    }
}

/// Render refracted, frosted, chromatically-dispersed Liquid Glass into a `ColorImage`
/// using the exact `glisse/src/internal/optics.ts` fragment shader algorithm.
pub fn render_refracted_glass(
    backdrop: &GlassBackdrop,
    rect: Rect,
    backdrop_origin: Pos2,
    radius: f32,
    theme: &GlisseTheme,
    style: GlassStyle,
    params: RefractionParams,
) -> ColorImage {
    let w = (rect.width().round() as usize).max(1);
    let h = (rect.height().round() as usize).max(1);
    let size = Vec2::new(w as f32, h as f32);
    let half_size = size * 0.5;
    let r = radius.min(half_size.x).min(half_size.y).max(0.0);
    let e = style.corner_shape.exponent();
    let depth = (params.depth_share * size.x.min(size.y) * 0.5).max(1.0);
    let bend = params.bend * depth;
    let turn = r.max(depth.min(size.x.min(size.y) * 0.5));
    let origin = rect.min - backdrop_origin;

    let glass_tint = style.tint.unwrap_or(match style.variant {
        GlassVariant::Regular => {
            if style.active || style.pressed {
                theme.glass_active
            } else {
                theme.glass
            }
        }
        GlassVariant::Clear => {
            if style.active || style.pressed {
                theme.glass_clear_active
            } else {
                theme.glass_clear
            }
        }
    });
    let tint_a = glass_tint.a() as f32 / 255.0 * if style.variant == GlassVariant::Clear { 0.35 } else { 0.55 };
    let tint_rgb = [
        glass_tint.r() as f32 / 255.0,
        glass_tint.g() as f32 / 255.0,
        glass_tint.b() as f32 / 255.0,
    ];

    let mut pixels = vec![Color32::TRANSPARENT; w * h];
    for py in 0..h {
        for px in 0..w {
            let point = Vec2::new(px as f32 + 0.5, py as f32 + 0.5);
            let from = point - half_size;
            let abs_from = Vec2::new(from.x.abs(), from.y.abs());
            let edge = outside_sdf(abs_from - half_size + Vec2::splat(r), r, e);

            if edge > 0.5 {
                continue;
            }

            let round = abs_from - half_size + Vec2::splat(turn);
            let sx = if from.x >= 0.0 { 1.0 } else { -1.0 };
            let sy = if from.y >= 0.0 { 1.0 } else { -1.0 };
            let out_dir = if round.x > 0.0 && round.y > 0.0 {
                let d = if (e - 2.0).abs() < 1e-4 {
                    round.normalized()
                } else {
                    facing(round, e)
                };
                Vec2::new(sx * d.x, sy * d.y)
            } else if round.x > round.y {
                Vec2::new(sx, 0.0)
            } else {
                Vec2::new(0.0, sy)
            };

            let x = (-edge / depth).clamp(0.0, 1.0);
            let pull = bevel_pull(x, bend);
            let base = half_size + from / params.zoom - out_dir * pull;
            let spread = out_dir * pull * params.split;
            let level = params.soft.max(0.0);

            let mut rgb = if spread.length_sq() < 0.04 {
                backdrop.sample_lod(origin.x + base.x, origin.y + base.y, level)
            } else {
                let wide = level.max((spread.length() / 3.0).max(1.0).log2());
                let a = backdrop.sample_lod(origin.x + base.x + spread.x, origin.y + base.y + spread.y, wide);
                let b = backdrop.sample_lod(origin.x + base.x + spread.x * 0.6667, origin.y + base.y + spread.y * 0.6667, wide);
                let c = backdrop.sample_lod(origin.x + base.x + spread.x * 0.3333, origin.y + base.y + spread.y * 0.3333, wide);
                let d = backdrop.sample_lod(origin.x + base.x, origin.y + base.y, wide);
                let e_s = backdrop.sample_lod(origin.x + base.x - spread.x * 0.3333, origin.y + base.y - spread.y * 0.3333, wide);
                let f = backdrop.sample_lod(origin.x + base.x - spread.x * 0.6667, origin.y + base.y - spread.y * 0.6667, wide);
                let g = backdrop.sample_lod(origin.x + base.x - spread.x, origin.y + base.y - spread.y, wide);
                [
                    (a[0] + b[0] * 0.6667 + c[0] * 0.3333) * 0.5,
                    (b[1] * 0.3333 + c[1] * 0.6667 + d[1] + e_s[1] * 0.6667 + f[1] * 0.3333) / 3.0,
                    (e_s[2] * 0.3333 + f[2] * 0.6667 + g[2]) * 0.5,
                ]
            };

            // Gain & saturation
            for ch in &mut rgb {
                *ch = (*ch * params.gain).min(1.0);
            }
            let grey = rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722;
            for ch in &mut rgb {
                *ch = (grey + (*ch - grey) * params.saturation).clamp(0.0, 1.0);
                *ch = *ch * (1.0 - tint_a) + tint_rgb[0..3][0] * 0.0 + 0.0;
            }
            // Apply tint per channel
            rgb[0] = rgb[0] * (1.0 - tint_a) + tint_rgb[0] * tint_a;
            rgb[1] = rgb[1] * (1.0 - tint_a) + tint_rgb[1] * tint_a;
            rgb[2] = rgb[2] * (1.0 - tint_a) + tint_rgb[2] * tint_a;

            // Pointer press illumination
            if style.pressed {
                let dx = (px as f32 + 0.5) / size.x - style.pointer_uv.x;
                let dy = (py as f32 + 0.5) / size.y - style.pointer_uv.y;
                let glow = (1.0 - (dx * dx + dy * dy).sqrt() * 2.2).clamp(0.0, 1.0) * 0.22;
                for ch in &mut rgb {
                    *ch = (*ch + glow).min(1.0);
                }
            }

            // Rim key & fill lighting
            let lit = rim_light_intensity(out_dir, edge, params.light);
            if lit > 0.0 {
                for ch in &mut rgb {
                    *ch = *ch * (1.0 - lit) + lit;
                }
            }

            let cov = (0.5 - edge).clamp(0.0, 1.0);
            pixels[py * w + px] = Color32::from_rgba_unmultiplied(
                (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                (cov * 255.0).round() as u8,
            );
        }
    }

    ColorImage::new([w, h], pixels)
}

/// Paint real-time refracted & frosted Liquid Glass over `backdrop` at `rect`.
pub fn paint_refracted_glass(
    ctx: &Context,
    painter: &Painter,
    id: Id,
    backdrop: &GlassBackdrop,
    backdrop_origin: Pos2,
    rect: Rect,
    radius: f32,
    theme: &GlisseTheme,
    style: GlassStyle,
) {
    if !rect.is_positive() {
        return;
    }
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    let cr = CornerRadius::same(r.round().clamp(0.0, 255.0) as u8);

    // Drop shadow
    if style.shadow_scale > 0.0 && theme.drop != Color32::TRANSPARENT {
        let shadow_color = with_alpha_mul(theme.drop, style.shadow_scale);
        let shadow_rect = rect.translate(Vec2::new(0.0, 3.0 * style.shadow_scale)).expand(2.5 * style.shadow_scale);
        painter.rect_filled(
            shadow_rect,
            CornerRadius::same((r + 2.5).round().clamp(0.0, 255.0) as u8),
            shadow_color,
        );
    }

    let params = RefractionParams::for_variant(style.variant, theme);
    let img = render_refracted_glass(backdrop, rect, backdrop_origin, radius, theme, style, params);

    let tex_id = id.with("refracted_tex");
    let handle = ctx.data(|d| d.get_temp::<TextureHandle>(tex_id));
    let tex = match handle {
        Some(mut h) => {
            h.set(img, TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(tex_id, h.clone()));
            h
        }
        None => {
            let h = ctx.load_texture(format!("glisse_glass_{id:?}"), img, TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(tex_id, h.clone()));
            h
        }
    };

    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );

    if style.focused {
        painter.rect_stroke(rect.expand(2.5), cr, Stroke::new(2.0, theme.ring), StrokeKind::Outside);
    }
}
