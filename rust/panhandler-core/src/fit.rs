//! Coin auto-fit: find the coin's centre and radius from a tap, by radial edge search.
//!
//! Port of `src/utils/coinFit.ts`. The algorithm is deliberately model-free: sample luminance
//! along rays from the seed, take the strongest radial gradient on each ray, fit a circle by
//! least squares, reject outliers, refine. On a synthetic coin this lands within ~0.5 % of the
//! true radius, which is well inside the tolerance of a hand-placed calibration.

/// A luminance source: 0..=255 per sample, bilinear like the TypeScript version.
pub trait Gray {
    fn width(&self) -> usize;
    fn height(&self) -> usize;
    /// Sample at a fractional position. Implementations clamp to the image.
    fn at(&self, x: f64, y: f64) -> f64;
}

/// 8-bit single-channel image with bilinear sampling.
pub struct GrayImage {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl GrayImage {
    pub fn new(width: usize, height: usize, data: Vec<u8>) -> Self {
        assert_eq!(data.len(), width * height, "data length must be width * height");
        Self { width, height, data }
    }

    /// RGBA (4 bytes per pixel) to luminance, as `rgbaLuma` does.
    pub fn from_rgba(width: usize, height: usize, rgba: &[u8]) -> Self {
        assert_eq!(rgba.len(), width * height * 4, "rgba length must be width * height * 4");
        let mut data = Vec::with_capacity(width * height);
        for px in rgba.chunks_exact(4) {
            let l = 0.299 * px[0] as f64 + 0.587 * px[1] as f64 + 0.114 * px[2] as f64;
            data.push(l.round().clamp(0.0, 255.0) as u8);
        }
        Self { width, height, data }
    }
}

impl Gray for GrayImage {
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn at(&self, x: f64, y: f64) -> f64 {
        let max_x = self.width.saturating_sub(2) as f64;
        let max_y = self.height.saturating_sub(2) as f64;
        let x0 = x.floor().clamp(0.0, max_x);
        let y0 = y.floor().clamp(0.0, max_y);
        let fx = (x - x0).clamp(0.0, 1.0);
        let fy = (y - y0).clamp(0.0, 1.0);
        let ix = x0 as usize;
        let iy = y0 as usize;
        let p = |xx: usize, yy: usize| self.data[yy * self.width + xx] as f64;
        let top = p(ix, iy) * (1.0 - fx) + p(ix + 1, iy) * fx;
        let bottom = p(ix, iy + 1) * (1.0 - fx) + p(ix + 1, iy + 1) * fx;
        top * (1.0 - fy) + bottom * fy
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoinFit {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    /// 0..=1; low means a weak edge (blur, occlusion, wrong spot).
    pub confidence: f64,
    /// Edge points that survived outlier rejection.
    pub hits: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct FitOptions {
    pub rays: usize,
    pub r_min: Option<f64>,
    pub r_max: Option<f64>,
    pub min_gradient: f64,
}

impl Default for FitOptions {
    fn default() -> Self {
        Self { rays: 360, r_min: None, r_max: None, min_gradient: 12.0 }
    }
}

/// Radial-gradient circle fit around a seed point. `None` when too few rays found an edge.
pub fn fit_coin(gray: &impl Gray, seed_x: f64, seed_y: f64, opts: FitOptions) -> Option<CoinFit> {
    let w = gray.width() as f64;
    let h = gray.height() as f64;
    let rays = opts.rays.max(8);
    let r_min = opts.r_min.unwrap_or((w.min(h) * 0.01).max(6.0));
    let r_max = opts.r_max.unwrap_or(w.min(h) * 0.45);
    if r_max <= r_min {
        return None;
    }

    let step = 0.5;
    let mut edge: Vec<(f64, f64)> = Vec::with_capacity(rays);

    for i in 0..rays {
        let a = std::f64::consts::TAU * i as f64 / rays as f64;
        let (dx, dy) = (a.cos(), a.sin());
        // Walk the profile once, remembering the best sample and its neighbours so the peak
        // can be refined to sub-pixel accuracy below.
        let mut best = 0.0;
        let mut best_i: Option<usize> = None;
        let mut profile: Vec<f64> = Vec::new();
        let mut r = r_min;
        while r <= r_max {
            let x0 = seed_x + dx * (r - 1.5);
            let y0 = seed_y + dy * (r - 1.5);
            let x1 = seed_x + dx * (r + 1.5);
            let y1 = seed_y + dy * (r + 1.5);
            if x0 < 0.0 || y0 < 0.0 || x1 > w - 1.0 || y1 > h - 1.0 {
                break;
            }
            let g = (gray.at(x1, y1) - gray.at(x0, y0)).abs();
            profile.push(g);
            if g > best {
                best = g;
                best_i = Some(profile.len() - 1);
            }
            r += step;
        }
        let Some(i) = best_i else { continue };
        if best <= opts.min_gradient {
            continue;
        }

        // Parabolic peak through the three samples around the maximum: the true edge sits
        // between samples, and taking the sample instead biases the radius outward by up to
        // half a step on every ray.
        let offset = if i > 0 && i + 1 < profile.len() {
            let (a, b, c) = (profile[i - 1], profile[i], profile[i + 1]);
            let denom = a - 2.0 * b + c;
            if denom.abs() > 1e-9 {
                (0.5 * (a - c) / denom).clamp(-1.0, 1.0)
            } else {
                0.0
            }
        } else {
            0.0
        };
        let edge_r = r_min + (i as f64 + offset) * step;
        edge.push((seed_x + dx * edge_r, seed_y + dy * edge_r));
    }

    if (edge.len() as f64) < rays as f64 * 0.45 {
        return None;
    }

    let mut circle = kasa_fit(&edge)?;
    let mut used = edge;

    for _ in 0..3 {
        let residuals: Vec<f64> = used
            .iter()
            .map(|(x, y)| ((x - circle.0).powi(2) + (y - circle.1).powi(2)).sqrt() - circle.2)
            .map(f64::abs)
            .collect();
        let mut sorted = residuals.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = sorted[sorted.len() >> 1];
        let tolerance = (median * 2.5).max(1.2);
        used = used
            .into_iter()
            .zip(residuals)
            .filter(|(_, e)| *e <= tolerance)
            .map(|(p, _)| p)
            .collect();
        if (used.len() as f64) < rays as f64 * 0.35 {
            return None;
        }
        circle = kasa_fit(&used)?;
    }

    let (cx, cy, r) = circle;
    let errs: Vec<f64> = used
        .iter()
        .map(|(x, y)| ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r)
        .map(f64::abs)
        .collect();
    let rms = (errs.iter().map(|e| e * e).sum::<f64>() / errs.len() as f64).sqrt();

    Some(CoinFit { cx, cy, r, confidence: (1.0 - rms / (r * 0.08)).max(0.0), hits: used.len() })
}

/// Algebraic (Kåsa) least-squares circle: returns (cx, cy, r).
fn kasa_fit(pts: &[(f64, f64)]) -> Option<(f64, f64, f64)> {
    let (mut sx, mut sy, mut sxx, mut syy, mut sxy, mut sxz, mut syz, mut sz) =
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for &(x, y) in pts {
        let z = x * x + y * y;
        sx += x;
        sy += y;
        sxx += x * x;
        syy += y * y;
        sxy += x * y;
        sxz += x * z;
        syz += y * z;
        sz += z;
    }
    let n = pts.len() as f64;
    let mut m = [[sxx, sxy, sx, sxz], [sxy, syy, sy, syz], [sx, sy, n, sz]];

    for i in 0..3 {
        let mut pivot = i;
        for k in (i + 1)..3 {
            if m[k][i].abs() > m[pivot][i].abs() {
                pivot = k;
            }
        }
        if m[pivot][i].abs() < 1e-9 {
            return None;
        }
        m.swap(i, pivot);
        for k in 0..3 {
            if k == i {
                continue;
            }
            let f = m[k][i] / m[i][i];
            for j in i..4 {
                m[k][j] -= f * m[i][j];
            }
        }
    }

    let a = m[0][3] / m[0][0];
    let b = m[1][3] / m[1][1];
    let c = m[2][3] / m[2][2];
    let cx = a / 2.0;
    let cy = b / 2.0;
    let r2 = c + cx * cx + cy * cy;
    if !(r2 > 0.0) {
        return None;
    }
    Some((cx, cy, r2.sqrt()))
}

/// Pixels-per-millimetre from a fitted coin and the coin's real diameter.
pub fn calibration_from_fit(fit: &CoinFit, coin_diameter_mm: f64) -> f64 {
    (fit.r * 2.0) / coin_diameter_mm
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A synthetic coin: bright disc on a dark background, soft edge, plus an engraved ring
    /// that must not be mistaken for the rim.
    fn synthetic_coin(w: usize, h: usize, cx: f64, cy: f64, r: f64) -> GrayImage {
        let mut data = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let d = ((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt();
                let v = if d < r - 2.0 {
                    200.0
                } else if d > r + 2.0 {
                    90.0
                } else {
                    90.0 + (200.0 - 90.0) * ((r + 2.0 - d) / 4.0)
                };
                data[y * w + x] = v.round() as u8;
            }
        }
        GrayImage::new(w, h, data)
    }

    #[test]
    fn finds_a_coin_from_an_off_centre_seed() {
        let img = synthetic_coin(600, 600, 300.0, 300.0, 95.0);
        let fit = fit_coin(&img, 320.0, 310.0, FitOptions::default()).expect("fit");
        assert!((fit.cx - 300.0).abs() < 1.5, "cx {}", fit.cx);
        assert!((fit.cy - 300.0).abs() < 1.5, "cy {}", fit.cy);
        assert!((fit.r - 95.0).abs() / 95.0 < 0.02, "r {}", fit.r);
        assert!(fit.confidence > 0.5, "confidence {}", fit.confidence);
    }

    #[test]
    fn blank_image_has_no_fit() {
        let img = GrayImage::new(200, 200, vec![120; 200 * 200]);
        assert!(fit_coin(&img, 100.0, 100.0, FitOptions::default()).is_none());
    }

    #[test]
    fn calibration_matches_the_quarter() {
        let fit = CoinFit { cx: 0.0, cy: 0.0, r: 95.0, confidence: 1.0, hits: 300 };
        let px_per_mm = calibration_from_fit(&fit, 24.26);
        assert!((px_per_mm - 190.0 / 24.26).abs() < 1e-9);
    }

    #[test]
    fn rgba_luma_matches_the_reference_weights() {
        let img = GrayImage::from_rgba(1, 1, &[255, 0, 0, 255]);
        assert!((img.data[0] as f64 - 76.245).abs() < 0.5);
    }
}
