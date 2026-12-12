//! Refraction core.
//!
//! Ported from the per-pixel fragment shader in
//! `glisse/src/internal/optics.ts` `render_refracted_glass`:
//! backdrop reconstruction sample -> bevel displacement -> chromatic dispersion
//! (path-specific RGB sampling weights) -> gain/saturation/tint -> press glow
//! -> rim lighting -> coverage mask.
//!
//! The backdrop is abstracted behind `BackdropSampler` so this core is usable
//! on CPU (test samplers, CPU textures) and, with a WGSL texture sampler, on
//! the GPU. The optical math itself is identical in both paths.

use crate::{bevel_pull, outside_sdf, facing, rim_light_intensity, aa_coverage, RimLight, Vec2};

/// Parameters for optical refraction, matching `optics.ts` `RefractionParams`.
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
    /// Color saturation multiplier (`1.5` = vibrant glass).
    pub saturation: f32,
    /// Brightness gain before tinting.
    pub gain: f32,
    /// Rim highlight configuration.
    pub light: RimLight,
}

/// Result of refracting a single pixel.
#[derive(Debug, Clone, Copy)]
pub struct RefractionResult {
    pub rgb: [f32; 3],
    pub coverage: f32,
}

/// Abstracts backdrop sampling so the refraction core is independent of the
/// backing texture (CPU mipmap pyramid, GPU texture, test sampler).
pub trait BackdropSampler {
    /// Trilinear LOD sample at backdrop pixel coordinates `(px, py)` and blur
    /// level `lod`. Returns linear RGB in `[0, 1]`.
    fn sample_lod(&self, px: f32, py: f32, lod: f32) -> [f32; 3];
}

/// Derived per-surface geometry used by `refract_pixel`.
#[derive(Debug, Clone, Copy)]
pub struct Geometry {
    /// Pixel coordinate in surface-local space (`px + 0.5`, `py + 0.5`).
    pub point: Vec2,
    /// Half the surface size.
    pub half_size: Vec2,
    /// Corner radius.
    pub radius: f32,
    /// Superellipse exponent (`2.0` = circular, `> 2.0` = squircle).
    pub exponent: f32,
    /// Backdrop-space origin offset (`rect.min - backdrop_origin`).
    pub origin: Vec2,
    /// Surface size in pixels.
    pub size: Vec2,
}

/// Refract a single pixel, returning linear RGB and coverage.
///
/// This is the faithful per-pixel port of `optics.ts`
/// `render_refracted_glass`. Pass a `BackdropSampler` that reads the captured
/// / reconstructed backdrop.
pub fn refract_pixel(
    geom: &Geometry,
    params: &RefractionParams,
    backdrop: &dyn BackdropSampler,
    tint_rgb: [f32; 3],
    tint_a: f32,
    pressed: bool,
    pointer_uv: Vec2,
) -> RefractionResult {
    let w = geom.size.x.max(1.0);
    let h = geom.size.y.max(1.0);
    let size = Vec2::new(w, h);
    let half_size = geom.half_size;
    let r = geom.radius.min(half_size.x).min(half_size.y).max(0.0);
    let e = geom.exponent;

    let depth = (params.depth_share * size.x.min(size.y) * 0.5).max(1.0);
    let bend = params.bend * depth;
    let turn = r.max(depth.min(size.x.min(size.y) * 0.5));

    let from = geom.point - half_size;
    let abs_from = from.abs();
    let edge = outside_sdf(abs_from - half_size + Vec2::splat(r), r, e);

    // Outside the shape: transparent, no refraction.
    if edge > 0.5 {
        return RefractionResult {
            rgb: [0.0, 0.0, 0.0],
            coverage: 0.0,
        };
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

    let sample = |backdrop: &dyn BackdropSampler, bx: f32, by: f32, lod: f32| {
        backdrop.sample_lod(geom.origin.x + bx, geom.origin.y + by, lod)
    };

    let rgb = if spread.length_sq() < 0.04 {
        sample(backdrop, base.x, base.y, level)
    } else {
        let wide = level.max((spread.length() / 3.0).max(1.0).log2());
        let a = sample(backdrop, base.x + spread.x, base.y + spread.y, wide);
        let b = sample(backdrop, base.x + spread.x * 0.6667, base.y + spread.y * 0.6667, wide);
        let c = sample(backdrop, base.x + spread.x * 0.3333, base.y + spread.y * 0.3333, wide);
        let d = sample(backdrop, base.x, base.y, wide);
        let e_s = sample(backdrop, base.x - spread.x * 0.3333, base.y - spread.y * 0.3333, wide);
        let f = sample(backdrop, base.x - spread.x * 0.6667, base.y - spread.y * 0.6667, wide);
        let g = sample(backdrop, base.x - spread.x, base.y - spread.y, wide);
        [
            (a[0] + b[0] * 0.6667 + c[0] * 0.3333) * 0.5,
            (b[1] * 0.3333 + c[1] * 0.6667 + d[1] + e_s[1] * 0.6667 + f[1] * 0.3333) / 3.0,
            (e_s[2] * 0.3333 + f[2] * 0.6667 + g[2]) * 0.5,
        ]
    };

    // Gain & saturation.
    let mut rgb = rgb;
    for ch in &mut rgb {
        *ch = (*ch * params.gain).min(1.0);
    }
    let grey = rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722;
    for ch in &mut rgb {
        *ch = (grey + (*ch - grey) * params.saturation).clamp(0.0, 1.0);
    }
    // Apply tint per channel.
    rgb[0] = rgb[0] * (1.0 - tint_a) + tint_rgb[0] * tint_a;
    rgb[1] = rgb[1] * (1.0 - tint_a) + tint_rgb[1] * tint_a;
    rgb[2] = rgb[2] * (1.0 - tint_a) + tint_rgb[2] * tint_a;

    // Pointer press illumination glow.
    if pressed {
        let dx = geom.point.x / size.x - pointer_uv.x;
        let dy = geom.point.y / size.y - pointer_uv.y;
        let glow = (1.0 - (dx * dx + dy * dy).sqrt() * 2.2).clamp(0.0, 1.0) * 0.22;
        for ch in &mut rgb {
            *ch = (*ch + glow).min(1.0);
        }
    }

    // Rim key & fill lighting.
    let lit = rim_light_intensity(out_dir, edge, params.light);
    if lit > 0.0 {
        for ch in &mut rgb {
            *ch = *ch * (1.0 - lit) + lit;
        }
    }

    let coverage = aa_coverage(edge);
    RefractionResult { rgb, coverage }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ConstantSampler([f32; 3]);
    impl BackdropSampler for ConstantSampler {
        fn sample_lod(&self, _px: f32, _py: f32, _lod: f32) -> [f32; 3] {
            self.0
        }
    }

    fn default_geom() -> Geometry {
        Geometry {
            point: Vec2::new(50.0, 50.0),
            half_size: Vec2::new(50.0, 50.0),
            radius: 12.0,
            exponent: 2.0,
            origin: Vec2::ZERO,
            size: Vec2::new(100.0, 100.0),
        }
    }

    fn default_params() -> RefractionParams {
        RefractionParams {
            depth_share: 0.65,
            bend: 0.95,
            split: 0.28,
            zoom: 1.05,
            soft: 2.1,
            saturation: 1.5,
            gain: 1.04,
            light: RimLight::default(),
        }
    }

    #[test]
    fn refract_output_in_range() {
        let geom = default_geom();
        let params = default_params();
        let backdrop = ConstantSampler([0.4, 0.6, 0.8]);
        let result = refract_pixel(
            &geom, &params, &backdrop, [0.0, 0.0, 0.0], 0.0, false, Vec2::splat(0.5),
        );
        for ch in result.rgb {
            assert!(ch >= 0.0 && ch <= 1.0, "channel out of range: {ch}");
        }
        assert!(result.coverage >= 0.0 && result.coverage <= 1.0);
    }

    #[test]
    fn refract_outside_shape_is_transparent() {
        let mut geom = default_geom();
        geom.point = Vec2::new(200.0, 200.0); // far outside
        let params = default_params();
        let backdrop = ConstantSampler([1.0, 1.0, 1.0]);
        let result = refract_pixel(
            &geom, &params, &backdrop, [0.0, 0.0, 0.0], 0.0, false, Vec2::splat(0.5),
        );
        assert!(result.coverage < 1e-6, "expected transparent outside, got {}", result.coverage);
    }

    #[test]
    fn refract_zero_bend_is_stable() {
        let geom = default_geom();
        let mut params = default_params();
        params.bend = 0.0;
        let backdrop = ConstantSampler([0.25, 0.5, 0.75]);
        let result = refract_pixel(
            &geom, &params, &backdrop, [0.0, 0.0, 0.0], 0.0, false, Vec2::splat(0.5),
        );
        for ch in result.rgb {
            assert!(ch >= 0.0 && ch <= 1.0);
        }
    }

    #[test]
    fn tint_is_applied() {
        let geom = default_geom();
        let params = default_params();
        // Mid-gray so tint can move channels in either direction (not clamped at 1.0).
        let backdrop = ConstantSampler([0.5, 0.5, 0.5]);
        let base = refract_pixel(
            &geom, &params, &backdrop, [0.0, 0.0, 0.0], 0.0, false, Vec2::splat(0.5),
        );
        let tinted = refract_pixel(
            &geom, &params, &backdrop, [1.0, 0.0, 0.0], 1.0, false, Vec2::splat(0.5),
        );
        // Full red tint should dominate: red up, green/blue down.
        assert!(tinted.rgb[0] > base.rgb[0], "red={} base_red={}", tinted.rgb[0], base.rgb[0]);
        assert!(tinted.rgb[1] < base.rgb[1], "green={} base_green={}", tinted.rgb[1], base.rgb[1]);
        assert!(tinted.rgb[2] < base.rgb[2], "blue={} base_blue={}", tinted.rgb[2], base.rgb[2]);
    }
}
