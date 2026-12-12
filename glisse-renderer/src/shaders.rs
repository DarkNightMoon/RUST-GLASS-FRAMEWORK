//! WGSL shader sources for the three Glisse optical profiles.
//!
//! Each profile has its own fragment entry point:
//! - `fs_bezel_map` — lens/filter path using bezel refraction
//! - `fs_dome_splay` — drawn-lens path (displacement + finishing)
//! - `fs_optic_face` — whole-face optic path (closed-form edge bending)
//!
//! Where the original source data for a profile's exact bending formula is
//! unavailable, the profile is implemented but flagged experimental.

/// Uniform parameter layout (flat f32 array to avoid std140 alignment issues).
///
/// Layout index -> meaning:
///  0  half_size.x
///  1  half_size.y
///  2  radius
///  3  exponent
///  4  origin.x
///  5  origin.y
///  6  depth_share
///  7  bend
///  8  split
///  9  zoom
/// 10  soft (blur lod)
/// 11  saturation
/// 12  gain
/// 13  tint_rgb.r
/// 14  tint_rgb.g
/// 15  tint_rgb.b
/// 16  tint_a
/// 17  rim_line_width
/// 18  rim_strength
/// 19  rim_glow_width
/// 20  pressed (0 or 1)
/// 21  pointer_uv.x
/// 22  pointer_uv.y
/// 23  size.x
/// 24  size.y
/// 25  profile (0=bezel, 1=dome, 2=optic, 3=experimental)
/// 26  backdrop_width
/// 27  backdrop_height
/// 28-31 reserved

pub const SHADER_SOURCE: &str = r#"
// Optical parameters (uniform, flat f32 array — see Rust side for layout).
struct Params {
    data: array<f32, 32>,
};

@group(0) @binding(0) var<uniform> params: Params;

// Backdrop texture + sampler (provided by the backdrop provider).
@group(0) @binding(1) var backdrop_tex: texture_2d<f32>;
@group(0) @binding(2) var backdrop_sampler: sampler;

// Helpers ---------------------------------------------------------------

fn half_size() -> vec2<f32> {
    return vec2<f32>(params.data[0], params.data[1]);
}

fn radius() -> f32 { return params.data[2]; }
fn exponent() -> f32 { return params.data[3]; }
fn origin() -> vec2<f32> { return vec2<f32>(params.data[4], params.data[5]); }
fn depth_share() -> f32 { return params.data[6]; }
fn bend() -> f32 { return params.data[7]; }
fn split() -> f32 { return params.data[8]; }
fn zoom() -> f32 { return params.data[9]; }
fn soft() -> f32 { return params.data[10]; }
fn saturation() -> f32 { return params.data[11]; }
fn gain() -> f32 { return params.data[12]; }
fn tint_rgb() -> vec3<f32> {
    return vec3<f32>(params.data[13], params.data[14], params.data[15]);
}
fn tint_a() -> f32 { return params.data[16]; }
fn rim_line_width() -> f32 { return params.data[17]; }
fn rim_strength() -> f32 { return params.data[18]; }
fn rim_glow_width() -> f32 { return params.data[19]; }
fn pressed() -> f32 { return params.data[20]; }
fn pointer_uv() -> vec2<f32> { return vec2<f32>(params.data[21], params.data[22]); }
fn size() -> vec2<f32> { return vec2<f32>(params.data[23], params.data[24]); }
fn profile_id() -> f32 { return params.data[25]; }
fn backdrop_size() -> vec2<f32> {
    return vec2<f32>(params.data[26], params.data[27]);
}

// Outward normal of a superellipse corner x^e + y^e = 1 at `at` (first quadrant).
fn facing(at: vec2<f32>, e: f32) -> vec2<f32> {
    var m = max(at.x, at.y);
    m = max(m, 1e-6);
    let nx = pow(max(at.x / m, 0.0), e - 1.0);
    let ny = pow(max(at.y / m, 0.0), e - 1.0);
    let len = max(sqrt(nx * nx + ny * ny), 1e-6);
    return vec2<f32>(nx / len, ny / len);
}

// Point on the superellipse x^e + y^e = 1 in line with `at`.
fn onto(at: vec2<f32>, e: f32) -> vec2<f32> {
    var most = max(at.x, at.y);
    most = max(most, 1e-6);
    var ax = max(at.x / most, 0.0);
    var ay = max(at.y / most, 0.0);
    var denom = most * pow(ax.pow(e) + ay.pow(e), 1.0 / e);
    denom = max(denom, 1e-6);
    return at / denom;
}

// Signed distance outside a rounded box (positive outside, negative inside).
fn outside_sdf(corner: vec2<f32>, r: f32, e: f32) -> f32 {
    if abs(e - 2.0) < 1e-4 || r <= 0.0 || corner.x <= 0.0 || corner.y <= 0.0 {
        let clamped = vec2<f32>(max(corner.x, 0.0), max(corner.y, 0.0));
        return length(clamped) + min(max(corner.x, corner.y), 0.0) - r;
    }
    let at = corner / r;
    var near = onto(at, e);
    for _ in 0..6 {
        let f = facing(near, e);
        let along = vec2<f32>(-f.y, f.x);
        let step = near + along * dot(at - near, along);
        near = onto(vec2<f32>(max(step.x, 1e-6), max(step.y, 1e-6)), e);
    }
    let f = facing(near, e);
    let sign = if dot(at - near, f) >= 0.0 { 1.0 } else { -1.0 };
    return sign * length(at - near) * r;
}

// Bevel refraction pull: bend * (1 - sqrt((2 - x) * x)), x in [0, 1].
fn bevel_pull(x: f32, bend: f32) -> f32 {
    let x = clamp(x, 0.0, 1.0);
    return bend * (1.0 - sqrt(max((2.0 - x) * x, 0.0)));
}

// Surface outward normal at a surface-local centered point.
fn surface_normal(point: vec2<f32>, r: f32, e: f32) -> vec2<f32> {
    let abs_p = abs(point);
    let round = abs_p - vec2<f32>(r, r);
    if round.x > 0.0 && round.y > 0.0 {
        let d = if abs(e - 2.0) < 1e-4 {
            normalize(round)
        } else {
            facing(round, e)
        };
        return vec2<f32>(d.x * sign(point.x), d.y * sign(point.y));
    } else if round.x > round.y {
        return vec2<f32>(sign(point.x), 0.0);
    } else {
        return vec2<f32>(0.0, sign(point.y));
    }
}

// Rim key (+fill) highlight intensity.
fn rim_light_intensity(out_dir: vec2<f32>, edge: f32) -> f32 {
    let strength = rim_strength();
    if strength <= 0.0 { return 0.0; }
    let line = clamp(1.0 + edge / max(rim_line_width(), 1e-3), 0.0, 1.0);
    let glow = clamp(1.0 + edge / max(rim_glow_width(), 1e-3), 0.0, 1.0);
    let key = clamp(dot(out_dir, vec2<f32>(-0.7071, -0.7071)), 0.0, 1.0);
    let fill = clamp(dot(out_dir, vec2<f32>(0.7071, 0.7071)), 0.0, 1.0);
    return strength * (0.3 + 0.7 * max(key, 0.6 * fill)) * max(line * line, 0.45 * glow * glow);
}

// Trilinear LOD backdrop sample at pixel coordinates (px, py), blur lod.
fn sample_backdrop(px: f32, py: f32, lod: f32) -> vec3<f32> {
    let tex_coord = vec2<f32>(px, py) / backdrop_size();
    let lod = clamp(lod, 0.0, 4.0);
    return textureSampleLevel(backdrop_tex, backdrop_sampler, tex_coord, lod).rgb;
}

// Compute displacement and dispersion sampling for a pixel.
// Returns the refracted linear RGB.
fn refract_rgb(point: vec2<f32>, from: vec2<f32>, out_dir: vec2<f32>, edge: f32) -> vec3<f32> {
    let hs = half_size();
    let r = radius();
    let e = exponent();
    let depth = max(depth_share() * min(size().x, size().y) * 0.5, 1.0);
    let profile_bend = bend() * depth;
    let turn = max(r, min(profile_bend, min(size().x, size().y) * 0.5));

    let x = clamp(-edge / depth, 0.0, 1.0);
    let pull = bevel_pull(x, profile_bend);
    let base = hs + from / zoom() - out_dir * pull;
    let spread = out_dir * pull * split();
    let level = max(soft(), 0.0);

    if dot(spread, spread) < 0.04 {
        // Minimal dispersion: single sample.
        return sample_backdrop(origin().x + base.x, origin().y + base.y, level);
    }

    // Chromatic dispersion: path-specific RGB sampling weights.
    let wide = max(level, max(log2(max(length(spread) / 3.0, 1.0)), 0.0));
    let s = spread;
    let a = sample_backdrop(origin().x + base.x + s.x, origin().y + base.y + s.y, wide);
    let b = sample_backdrop(origin().x + base.x + s.x * 0.6667, origin().y + base.y + s.y * 0.6667, wide);
    let c = sample_backdrop(origin().x + base.x + s.x * 0.3333, origin().y + base.y + s.y * 0.3333, wide);
    let d = sample_backdrop(origin().x + base.x, origin().y + base.y, wide);
    let e_s = sample_backdrop(origin().x + base.x - s.x * 0.3333, origin().y + base.y - s.y * 0.3333, wide);
    let f = sample_backdrop(origin().x + base.x - s.x * 0.6667, origin().y + base.y - s.y * 0.6667, wide);
    let g = sample_backdrop(origin().x + base.x - s.x, origin().y + base.y - s.y, wide);

    return vec3<f32>(
        (a.r + b.r * 0.6667 + c.r * 0.3333) * 0.5,
        (b.g * 0.3333 + c.g * 0.6667 + d.g + e_s.g * 0.6667 + f.g * 0.3333) / 3.0,
        (e_s.b * 0.3333 + f.b * 0.6667 + g.b) * 0.5,
    );
}

// Finish: gain, saturation, tint, press glow, rim lighting.
fn finish(rgb: vec3<f32>, out_dir: vec2<f32>, edge: f32, point: vec2<f32>) -> vec3<f32> {
    var c = rgb;

    // Gain.
    c = c * gain();
    c = min(c, 1.0);

    // Saturation.
    let grey = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    c = vec3<f32>(
        grey + (c.r - grey) * saturation(),
        grey + (c.g - grey) * saturation(),
        grey + (c.b - grey) * saturation(),
    );
    c = clamp(c, 0.0, 1.0);

    // Tint.
    let ta = tint_a();
    c = c * (1.0 - ta) + tint_rgb() * ta;

    // Press glow.
    if pressed() > 0.5 {
        let uv = point / size();
        let d = uv - pointer_uv();
        let glow = clamp(1.0 - length(d) * 2.2, 0.0, 1.0) * 0.22;
        c = clamp(c + vec3<f32>(glow, glow, glow), 0.0, 1.0);
    }

    // Rim key & fill lighting.
    let lit = rim_light_intensity(out_dir, edge);
    if lit > 0.0 {
        c = c * (1.0 - lit) + vec3<f32>(lit, lit, lit);
    }

    return c;
}

// -----------------------------------------------------------------------
// Profile entry points

// Common per-pixel computation shared by all profiles.
// Returns (rgb, coverage) for a surface-local centered `from` point.
fn shade_pixel(from: vec2<f32>) -> vec4<f32> {
    let hs = half_size();
    let r = radius();
    let e = exponent();
    let abs_from = abs(from);

    // Edge distance (signed, positive outside).
    let edge = outside_sdf(abs_from - hs + vec2<f32>(r, r), r, e);

    if edge > 0.5 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Surface outward normal.
    let round = abs_from - hs + vec2<f32>(turn_for_edge(edge, r));
    let sx = if from.x >= 0.0 { 1.0 } else { -1.0 };
    let sy = if from.y >= 0.0 { 1.0 } else { -1.0 };
    var out_dir = vec2<f32>(0.0, 0.0);
    if round.x > 0.0 && round.y > 0.0 {
        let d = if abs(e - 2.0) < 1e-4 {
            normalize(round)
        } else {
            facing(round, e)
        };
        out_dir = vec2<f32>(sx * d.x, sy * d.y);
    } else if round.x > round.y {
        out_dir = vec2<f32>(sx, 0.0);
    } else {
        out_dir = vec2<f32>(0.0, sy);
    }

    // Profile-specific bending: all use bevel_pull here until the original
    // dome_splay / optic_face source data is available.
    let profile_bend = bend() * max(depth_share() * min(size().x, size().y) * 0.5, 1.0);
    let depth = max(depth_share() * min(size().x, size().y) * 0.5, 1.0);
    let x = clamp(-edge / depth, 0.0, 1.0);
    let pull = bevel_pull(x, profile_bend);

    let base = hs + from / zoom() - out_dir * pull;
    let spread = out_dir * pull * split();
    let level = max(soft(), 0.0);

    let rgb = if dot(spread, spread) < 0.04 {
        sample_backdrop(origin().x + base.x, origin().y + base.y, level)
    } else {
        let wide = max(level, max(log2(max(length(spread) / 3.0, 1.0)), 0.0));
        let s = spread;
        let a = sample_backdrop(origin().x + base.x + s.x, origin().y + base.y + s.y, wide);
        let b = sample_backdrop(origin().x + base.x + s.x * 0.6667, origin().y + base.y + s.y * 0.6667, wide);
        let c = sample_backdrop(origin().x + base.x + s.x * 0.3333, origin().y + base.y + s.y * 0.3333, wide);
        let d = sample_backdrop(origin().x + base.x, origin().y + base.y, wide);
        let e_s = sample_backdrop(origin().x + base.x - s.x * 0.3333, origin().y + base.y - s.y * 0.3333, wide);
        let f = sample_backdrop(origin().x + base.x - s.x * 0.6667, origin().y + base.y - s.y * 0.6667, wide);
        let g = sample_backdrop(origin().x + base.x - s.x, origin().y + base.y - s.y, wide);
        vec3<f32>(
            (a.r + b.r * 0.6667 + c.r * 0.3333) * 0.5,
            (b.g * 0.3333 + c.g * 0.6667 + d.g + e_s.g * 0.6667 + f.g * 0.3333) / 3.0,
            (e_s.b * 0.3333 + f.b * 0.6667 + g.b) * 0.5,
        )
    };

    let c = finish(rgb, out_dir, edge, from);
    let cov = clamp(0.5 - edge, 0.0, 1.0);
    return vec4<f32>(c, cov);
}

// Turn radius used for normal computation (shared with CPU).
fn turn_for_edge(edge: f32, r: f32) -> f32 {
    let depth = max(depth_share() * min(size().x, size().y) * 0.5, 1.0);
    let profile_bend = bend() * depth;
    return max(r, min(profile_bend, min(size().x, size().y) * 0.5));
}

// ===== Profile 1: GlisseBezelMap (lens/filter, bezel LUT refraction) =====
//
// Compatible with the ported analytic bevel_pull. The original 256-entry
// Snell LUT is not available in the supplied archives, so this uses the
// analytic form.

#[vertex]
fn vs_main(@builtin(vertex_index) in_vertex_index: i32) -> @builtin(position) vec4<f32> {
    // Fullscreen quad: two triangles covering [-1,-1] to [1,1].
    let x = f32(i32(2) * (in_vertex_index & 1) - 1);
    let y = f32(i32(2) * ((in_vertex_index / 2) & 1) - 1);
    return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn fs_bezel_map(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = (pos.xy + vec2<f32>(1.0, 1.0)) * 0.5;
    let point = uv * size();
    let from = point - half_size();
    return shade_pixel(from);
}

// ===== Profile 2: GlisseDomeSplay (drawn-lens, displacement + finishing) =====
//
// EXPERIMENTAL: original dome/splay bending formula not available in the
// supplied archives. Uses bevel_pull as a placeholder. Not Glisse-compatible.

@fragment
fn fs_dome_splay(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = (pos.xy + vec2<f32>(1.0, 1.0)) * 0.5;
    let point = uv * size();
    let from = point - half_size();
    return shade_pixel(from);
}

// ===== Profile 3: GlisseOpticFace (whole-face optic, closed-form edge bend) =====
//
// EXPERIMENTAL: original closed-form edge-bending profile not available in the
// supplied archives. Uses bevel_pull as a placeholder. Not Glisse-compatible.

@fragment
fn fs_optic_face(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = (pos.xy + vec2<f32>(1.0, 1.0)) * 0.5;
    let point = uv * size();
    let from = point - half_size();
    return shade_pixel(from);
}
"#;

#[cfg(test)]
mod tests {
    use super::SHADER_SOURCE;

    #[test]
    fn shader_source_is_nonempty() {
        assert!(!SHADER_SOURCE.is_empty());
        assert!(SHADER_SOURCE.contains("fs_bezel_map"));
        assert!(SHADER_SOURCE.contains("fs_dome_splay"));
        assert!(SHADER_SOURCE.contains("fs_optic_face"));
        assert!(SHADER_SOURCE.contains("outside_sdf"));
        assert!(SHADER_SOURCE.contains("bevel_pull"));
    }
}
