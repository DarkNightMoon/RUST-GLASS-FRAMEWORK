//! Bezel refraction.
//!
//! Ported from `glisse/src/internal/optics.ts` `bevel_pull`:
//! `bend * (1 - sqrt((2 - x) * x))`, `x` normalized depth in `[0, 1]`.
//!
//! The original Glisse implementation derives a **256-entry Snell-bezel LUT**
//! (`glisse/src/internal/lens.ts`). That LUT data is part of Reference A
//! (`glisse-main.zip`), which is **not available** in the supplied archives
//! (see `REFERENCE_ANALYSIS.md`). We therefore ship the analytic `bevel_pull`
//! form used by the ported reference, plus a `BezelLut` container ready to be
//! populated from the reference data when it becomes available. We deliberately
//! do **not** invent the 256 LUT entries.

/// Bevel refraction pull at normalized depth `x` in `[0, 1]` from the edge:
/// `bend * (1 - sqrt((2 - x) * x))`. Maximum `bend` at the edge (`x == 0`),
/// zero at `x == 1` (inner).
#[inline]
pub fn bevel_pull(x: f32, bend: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    bend * (1.0 - ((2.0 - x) * x).max(0.0).sqrt())
}

/// Container for the 256-entry Snell-derived bezel lookup table.
///
/// `entries[i]` is the bezel pull at normalized depth `i / 255`. Left
/// zero-filled until Reference A data is available.
#[derive(Debug, Clone)]
pub struct BezelLut {
    pub entries: [f32; 256],
}

impl Default for BezelLut {
    fn default() -> Self {
        Self { entries: [0.0; 256] }
    }
}

impl BezelLut {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn sample(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        let f = x * 255.0;
        let i0 = f.floor() as usize;
        let i1 = (i0 + 1).min(255);
        let frac = f - i0 as f32;
        self.entries[i0] * (1.0 - frac) + self.entries[i1] * frac
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bevel_pull_max_at_edge_zero_at_inner() {
        assert!((bevel_pull(0.0, 12.0) - 12.0).abs() < 1e-5);
        assert!(bevel_pull(1.0, 12.0).abs() < 1e-5);
    }

    #[test]
    fn bevel_pull_monotonic_decreasing() {
        let mut prev = bevel_pull(0.0, 10.0);
        for i in 1..=100 {
            let x = i as f32 / 100.0;
            let v = bevel_pull(x, 10.0);
            assert!(v <= prev + 1e-6, "bevel_pull not monotonic at {x}: {prev} -> {v}");
            prev = v;
        }
    }

    #[test]
    fn bezellut_sample_empty_is_zero() {
        let lut = BezelLut::empty();
        assert!(lut.sample(0.5).abs() < 1e-6);
        assert!(lut.sample(1.0).abs() < 1e-6);
    }
}
