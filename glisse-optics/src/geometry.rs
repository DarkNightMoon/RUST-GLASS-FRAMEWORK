//! Geometry primitives shared by the CPU and (future) GPU optical paths.
//!
//! Ported faithfully from `glisse/src/internal/optics.ts`:
//! `facing`, `onto`, `outside_sdf`, `rounded_rect_points`.

use core::ops::{Add, Div, Mul, Sub};

/// A 2D vector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0 };

    pub fn splat(v: f32) -> Self {
        Self { x: v, y: v }
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn length_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn normalized(self) -> Self {
        let l = self.length().max(1e-6);
        Self { x: self.x / l, y: self.y / l }
    }

    pub fn clamp(self, min: f32, max: f32) -> Self {
        Self {
            x: self.x.clamp(min, max),
            y: self.y.clamp(min, max),
        }
    }

    /// Component-wise absolute value.
    pub fn abs(self) -> Self {
        Self { x: self.x.abs(), y: self.y.abs() }
    }

    /// Component-wise hypotenuse with a scalar (used for stretch math).
    pub fn hypot(self, other: f32) -> f32 {
        (self.x * self.x + other * other).sqrt()
    }

    /// Component-wise minimum with a scalar.
    pub fn min(self, v: f32) -> Self {
        Self { x: self.x.min(v), y: self.y.min(v) }
    }

    /// Component-wise maximum with a scalar.
    pub fn max(self, v: f32) -> Self {
        Self { x: self.x.max(v), y: self.y.max(v) }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
        }
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y }
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self { x: self.x - other.x, y: self.y - other.y }
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self { x: self.x * s, y: self.y * s }
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;
    fn div(self, s: f32) -> Self {
        Self { x: self.x / s, y: self.y / s }
    }
}

/// An axis-aligned rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Rect {
    pub fn from_min_size(min: Vec2, size: Vec2) -> Self {
        Self {
            left: min.x,
            top: min.y,
            right: min.x + size.x,
            bottom: min.y + size.y,
        }
    }

    pub fn from_center_size(center: Vec2, size: Vec2) -> Self {
        let half = size * 0.5;
        Self {
            left: center.x - half.x,
            top: center.y - half.y,
            right: center.x + half.x,
            bottom: center.y + half.y,
        }
    }

    pub fn width(self) -> f32 {
        self.right - self.left
    }

    pub fn height(self) -> f32 {
        self.bottom - self.top
    }

    pub fn center(self) -> Vec2 {
        Vec2::new((self.left + self.right) * 0.5, (self.top + self.bottom) * 0.5)
    }

    pub fn min(self) -> Vec2 {
        Vec2::new(self.left, self.top)
    }

    pub fn max(self) -> Vec2 {
        Vec2::new(self.right, self.bottom)
    }

    pub fn is_positive(self) -> bool {
        self.width() > 0.0 && self.height() > 0.0
    }

    pub fn shrink(self, v: f32) -> Self {
        Self {
            left: self.left + v,
            top: self.top + v,
            right: self.right - v,
            bottom: self.bottom - v,
        }
    }

    pub fn expand(self, v: f32) -> Self {
        Self {
            left: self.left - v,
            top: self.top - v,
            right: self.right + v,
            bottom: self.bottom + v,
        }
    }

    pub fn translate(self, offset: Vec2) -> Self {
        Self {
            left: self.left + offset.x,
            top: self.top + offset.y,
            right: self.right + offset.x,
            bottom: self.bottom + offset.y,
        }
    }
}

/// Outward normal of a superellipse corner `x^e + y^e = 1` at `at`
/// (first quadrant).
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
///
/// Ported from `optics.ts` `outside_sdf`.
#[inline]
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

/// Unit outward surface normal at `point` (surface-local, centered coords)
/// for a rounded rectangle of `radius` and superellipse `exponent`.
#[inline]
pub fn surface_normal(point: Vec2, radius: f32, exponent: f32) -> Vec2 {
    let abs = point.abs();
    let round = abs - Vec2::splat(radius.max(0.0));
    if round.x > 0.0 && round.y > 0.0 {
        let d = if (exponent - 2.0).abs() < 1e-4 {
            round.normalized()
        } else {
            facing(round, exponent)
        };
        Vec2::new(d.x * point.x.signum(), d.y * point.y.signum())
    } else if round.x > round.y {
        Vec2::new(point.x.signum(), 0.0)
    } else {
        Vec2::new(0.0, point.y.signum())
    }
}

/// Signed edge distance for a surface-local centered point.
///
/// Positive outside the rounded rect, negative inside. Magnitude is the
/// distance to the nearest edge/corner.
#[inline]
pub fn edge_distance(point: Vec2, half_size: Vec2, radius: f32, exponent: f32) -> f32 {
    let abs_from = point.abs();
    let r = radius.min(half_size.x).min(half_size.y).max(0.0);
    outside_sdf(abs_from - half_size + Vec2::splat(r), r, exponent)
}

/// Antialiasing coverage from signed edge distance.
///
/// `edge` in `[-0.5, 0.5]` maps to coverage in `[0, 1]`.
#[inline]
pub fn aa_coverage(edge: f32) -> f32 {
    (0.5 - edge).clamp(0.0, 1.0)
}

/// Sample points along the perimeter of a rounded rectangle (with superellipse
/// corner support), clockwise.
///
/// Ported from `optics.ts` `rounded_rect_points`.
pub fn rounded_rect_points(rect: Rect, radius: f32, exponent: f32, corner_steps: usize) -> Vec<Vec2> {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    if r <= 0.5 {
        return vec![
            Vec2::new(rect.left, rect.top),
            Vec2::new(rect.right, rect.top),
            Vec2::new(rect.right, rect.bottom),
            Vec2::new(rect.left, rect.bottom),
        ];
    }
    let steps = corner_steps.max(3);
    let mut pts = Vec::with_capacity(steps * 4);
    let corners = [
        (Vec2::new(rect.right - r, rect.top + r), 1.0_f32, -1.0_f32),
        (Vec2::new(rect.right - r, rect.bottom - r), 1.0, 1.0),
        (Vec2::new(rect.left + r, rect.bottom - r), -1.0, 1.0),
        (Vec2::new(rect.left + r, rect.top + r), -1.0, -1.0),
    ];
    for (ci, &(center, sx, sy)) in corners.iter().enumerate() {
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let theta = match ci {
                0 => -core::f32::consts::FRAC_PI_2 + t * core::f32::consts::FRAC_PI_2,
                1 => t * core::f32::consts::FRAC_PI_2,
                2 => core::f32::consts::FRAC_PI_2 + t * core::f32::consts::FRAC_PI_2,
                _ => core::f32::consts::PI + t * core::f32::consts::FRAC_PI_2,
            };
            let (sin_t, cos_t) = theta.sin_cos();
            let ax = cos_t.abs().max(1e-6);
            let ay = sin_t.abs().max(1e-6);
            let scale = if (exponent - 2.0).abs() < 1e-4 {
                1.0
            } else {
                (ax.powf(exponent) + ay.powf(exponent)).powf(-1.0 / exponent)
            };
            let x = center.x + sx * ax * scale * r;
            let y = center.y + sy * ay * scale * r;
            pts.push(Vec2::new(x, y));
        }
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdf_on_edge_is_zero() {
        let on_edge = outside_sdf(Vec2::new(10.0, 0.0), 10.0, 2.0);
        assert!((on_edge).abs() < 1e-4, "expected 0 on edge, got {on_edge}");
    }

    #[test]
    fn sdf_diagonal_outside() {
        let outside = outside_sdf(Vec2::new(10.0, 10.0), 10.0, 2.0);
        assert!((outside - (10.0 * 2.0f32.sqrt() - 10.0)).abs() < 1e-3);
    }

    #[test]
    fn squircle_sdf_closer_than_circle() {
        let sq = outside_sdf(Vec2::new(10.0, 10.0), 10.0, 4.0);
        let circ = outside_sdf(Vec2::new(10.0, 10.0), 10.0, 2.0);
        assert!(sq > 0.0 && sq < circ);
    }

    #[test]
    fn surface_normal_cardinal() {
        // Right side: normal points +x.
        let n = surface_normal(Vec2::new(50.0, 0.0), 12.0, 2.0);
        assert!((n.x - 1.0).abs() < 1e-4 && n.y.abs() < 1e-4);
        // Top side: normal points -y.
        let n = surface_normal(Vec2::new(0.0, -50.0), 12.0, 2.0);
        assert!(n.x.abs() < 1e-4 && (n.y + 1.0).abs() < 1e-4);
    }

    #[test]
    fn aa_coverage_range() {
        assert!((aa_coverage(0.5) - 0.0).abs() < 1e-6);
        assert!((aa_coverage(-0.5) - 1.0).abs() < 1e-6);
        assert!((aa_coverage(0.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn rounded_rect_points_count() {
        let rect = Rect::from_min_size(Vec2::ZERO, Vec2::new(100.0, 40.0));
        let pts = rounded_rect_points(rect, 12.0, 3.5, 4);
        assert!(pts.len() >= 16);
    }
}
