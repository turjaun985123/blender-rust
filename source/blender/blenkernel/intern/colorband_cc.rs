//! Rust port of upstream `colorband.cc` (Blender, GPL-2.0-or-later).
//! A color ramp: sorted RGBA stops evaluated with linear/ease/constant/
//! B-spline/cardinal interpolation, optionally blending in HSV/HSL space
//! with hue-direction control. Also table import (simple + Gaussian
//! resampling down to the stop limit) and a 257-entry evaluation table.
//! Named omissions: IDProperty type registration and blend-file IO;
//! working-space color conversion hook (`foreach_working_space_color`)
//! is provided as a plain callback over stop RGB.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/colorband.cc";
pub const ORIGINAL_LINES: u32 = 760;
pub const STATUS: &str = "written-partial";

/// Upstream `MAXCOLORBAND`.
pub const MAX_COLOR_BAND: usize = 32;
/// Upstream `CM_TABLE`.
pub const CM_TABLE: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interp {
    Ease,
    Cardinal,
    Linear,
    BSpline,
    Constant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HueInterp {
    Near,
    Far,
    Ccw,
    Cw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    Rgb,
    Hsv,
    Hsl,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CbData {
    pub pos: f32,
    pub rgba: [f32; 4],
}

impl CbData {
    pub fn new(pos: f32, rgba: [f32; 4]) -> Self {
        Self { pos, rgba }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColorBand {
    pub data: Vec<CbData>,
    /// Index of the active stop (`cur` upstream).
    pub cur: usize,
    pub interp: Interp,
    pub hue_interp: HueInterp,
    pub color_mode: ColorMode,
}

impl Default for ColorBand {
    fn default() -> Self {
        Self::new(false)
    }
}

impl ColorBand {
    /// `BKE_colorband_init`: black-to-white; `range_type` starts fully
    /// transparent (alpha ramp) instead of opaque black.
    pub fn new(range_type: bool) -> Self {
        let a0 = if range_type { 0.0 } else { 1.0 };
        Self {
            data: vec![
                CbData::new(0.0, [0.0, 0.0, 0.0, a0]),
                CbData::new(1.0, [1.0, 1.0, 1.0, 1.0]),
            ],
            cur: 0,
            interp: Interp::Linear,
            hue_interp: HueInterp::Near,
            color_mode: ColorMode::Rgb,
        }
    }

    /// Three-stop variant used for some defaults (grey middle stop).
    pub fn new_with_middle(range_type: bool) -> Self {
        let mut band = Self::new(range_type);
        band.data.insert(1, CbData::new(0.5, [0.5, 0.5, 0.5, 1.0]));
        band
    }

    /// Build from an RGBA table. Small tables map stop-per-sample with
    /// near-duplicate collapsing; large tables are resampled down to
    /// [`MAX_COLOR_BAND`] stops (upstream simple/resample split).
    pub fn from_table_rgba(table: &[[f32; 4]]) -> Self {
        let mut band = Self {
            data: Vec::new(),
            cur: 0,
            interp: Interp::Linear,
            hue_interp: HueInterp::Near,
            color_mode: ColorMode::Rgb,
        };
        if table.is_empty() {
            band.data.push(CbData::new(0.0, [0.0, 0.0, 0.0, 1.0]));
            return band;
        }
        if table.len() <= MAX_COLOR_BAND {
            band.init_from_table_simple(table);
        } else {
            band.init_from_table_resample(table);
        }
        band
    }

    fn init_from_table_simple(&mut self, table: &[[f32; 4]]) {
        const EPS: f32 = 1e-5;
        let step = if table.len() > 1 {
            1.0 / (table.len() - 1) as f32
        } else {
            0.0
        };
        for (i, rgba) in table.iter().enumerate() {
            if let Some(last) = self.data.last() {
                if last.rgba.iter().zip(rgba).all(|(a, b)| (a - b).abs() <= EPS) {
                    continue;
                }
            }
            self.data.push(CbData::new(i as f32 * step, *rgba));
        }
        if self.data.is_empty() {
            self.data.push(CbData::new(0.0, table[0]));
        }
        self.cur = 0;
    }

    /// Greedy removal: repeatedly drop the sample whose removal changes
    /// the piecewise-linear curve least (triangle-area cost), then
    /// Gaussian-smooth the survivors' colors toward their neighbourhood.
    fn init_from_table_resample(&mut self, table: &[[f32; 4]]) {
        #[derive(Clone, Copy)]
        struct Elem {
            pos: f32,
            rgba: [f32; 4],
            prev: Option<usize>,
            next: Option<usize>,
            alive: bool,
        }
        let n = table.len();
        let mut elems: Vec<Elem> = table
            .iter()
            .enumerate()
            .map(|(i, rgba)| Elem {
                pos: i as f32 / (n - 1) as f32,
                rgba: *rgba,
                prev: i.checked_sub(1),
                next: (i + 1 < n).then_some(i + 1),
                alive: true,
            })
            .collect();

        fn remove_cost(elems: &[Elem], i: usize) -> f32 {
            let (Some(p), Some(q)) = (elems[i].prev, elems[i].next) else {
                return f32::INFINITY; // endpoints are never removed
            };
            let mut area = 0.0;
            for c in 0..4 {
                let (x0, y0) = (elems[p].pos, elems[p].rgba[c]);
                let (x1, y1) = (elems[i].pos, elems[i].rgba[c]);
                let (x2, y2) = (elems[q].pos, elems[q].rgba[c]);
                area += ((x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)).abs();
            }
            area
        }

        let mut alive = n;
        while alive > MAX_COLOR_BAND {
            let mut best: Option<usize> = None;
            let mut best_cost = f32::INFINITY;
            for i in 0..n {
                if elems[i].alive {
                    let cost = remove_cost(&elems, i);
                    if cost < best_cost {
                        best_cost = cost;
                        best = Some(i);
                    }
                }
            }
            let Some(i) = best else { break };
            elems[i].alive = false;
            alive -= 1;
            if let Some(p) = elems[i].prev {
                elems[p].next = elems[i].next;
            }
            if let Some(q) = elems[i].next {
                elems[q].prev = elems[i].prev;
            }
        }

        // Gaussian-weighted local average over the original table so a
        // surviving stop represents its neighbourhood, not one sample.
        let survivors: Vec<usize> = (0..n).filter(|&i| elems[i].alive).collect();
        for (k, &i) in survivors.iter().enumerate() {
            let lo = if k == 0 { 0 } else { (survivors[k - 1] + i) / 2 };
            let hi = if k + 1 == survivors.len() {
                n - 1
            } else {
                (i + survivors[k + 1]) / 2
            };
            let mut accum = [0.0f32; 4];
            let mut weight_sum = 0.0f32;
            for (j, sample) in table.iter().enumerate().take(hi + 1).skip(lo) {
                let d = (j as f32 - i as f32) / ((hi - lo).max(1) as f32);
                let w = filter_gauss(d * 2.0);
                weight_sum += w;
                for c in 0..4 {
                    accum[c] += sample[c] * w;
                }
            }
            let rgba = if weight_sum > 0.0 {
                let mut out = [0.0; 4];
                for c in 0..4 {
                    out[c] = accum[c] / weight_sum;
                }
                out
            } else {
                elems[i].rgba
            };
            self.data.push(CbData::new(elems[i].pos, rgba));
        }
        self.cur = 0;
    }

    pub fn copy_or_null(band: Option<&ColorBand>) -> Option<ColorBand> {
        band.cloned()
    }

    /// Sort stops by position, keeping `cur` pointing at the same stop
    /// (`BKE_colorband_update_sort`).
    pub fn update_sort(&mut self) {
        if self.data.is_empty() {
            self.cur = 0;
            return;
        }
        let active = self.data[self.cur.min(self.data.len() - 1)];
        self.data
            .sort_by(|a, b| a.pos.partial_cmp(&b.pos).unwrap_or(std::cmp::Ordering::Equal));
        self.cur = self
            .data
            .iter()
            .position(|d| *d == active)
            .unwrap_or(0);
    }

    /// Insert a stop at `position`, coloured by evaluating the current
    /// ramp there; returns its index, or `None` when full.
    pub fn element_add(&mut self, position: f32) -> Option<usize> {
        if self.data.len() >= MAX_COLOR_BAND {
            return None;
        }
        let rgba = self.evaluate(position).unwrap_or([0.0, 0.0, 0.0, 1.0]);
        self.data.push(CbData::new(position, rgba));
        self.update_sort();
        let index = self
            .data
            .iter()
            .position(|d| d.pos == position && d.rgba == rgba)
            .unwrap_or(self.data.len() - 1);
        self.cur = index;
        Some(index)
    }

    /// Remove stop `index`; the last remaining stop cannot be removed.
    pub fn element_remove(&mut self, index: usize) -> bool {
        if self.data.len() <= 1 || index >= self.data.len() {
            return false;
        }
        self.data.remove(index);
        if self.cur >= self.data.len() {
            self.cur = self.data.len() - 1;
        }
        true
    }

    pub fn equals(&self, other: &ColorBand) -> bool {
        self.interp == other.interp
            && self.hue_interp == other.hue_interp
            && self.color_mode == other.color_mode
            && self.data.len() == other.data.len()
            && self.data.iter().zip(&other.data).all(|(a, b)| {
                a.pos == b.pos && a.rgba == b.rgba
            })
    }

    /// Apply a working-space conversion to every stop's RGB in place.
    pub fn foreach_working_space_color(&mut self, mut convert: impl FnMut([f32; 3]) -> [f32; 3]) {
        for stop in &mut self.data {
            let rgb = convert([stop.rgba[0], stop.rgba[1], stop.rgba[2]]);
            stop.rgba[0] = rgb[0];
            stop.rgba[1] = rgb[1];
            stop.rgba[2] = rgb[2];
        }
    }

    /// `BKE_colorband_evaluate`; `None` for an empty ramp.
    pub fn evaluate(&self, input: f32) -> Option<[f32; 4]> {
        let data = &self.data;
        if data.is_empty() {
            return None;
        }
        if data.len() == 1 {
            return Some(data[0].rgba);
        }
        // Non-RGB modes always interpolate linearly between stops.
        let interp = if self.color_mode == ColorMode::Rgb {
            self.interp
        } else {
            Interp::Linear
        };
        let simple = matches!(interp, Interp::Linear | Interp::Ease | Interp::Constant);
        if simple && input <= data[0].pos {
            return Some(data[0].rgba);
        }
        // First stop strictly right of the input.
        let a = data.iter().position(|d| d.pos > input).unwrap_or(data.len());
        if simple && a == data.len() {
            return Some(data[data.len() - 1].rgba);
        }
        // Neighbouring stops, with virtual end stops pinned to 0 / 1 so
        // spline modes still evaluate outside the stop range.
        let (left, right) = if a == 0 {
            let mut left = data[0];
            left.pos = 0.0;
            (left, data[0])
        } else if a == data.len() {
            let mut right = data[data.len() - 1];
            right.pos = 1.0;
            (data[data.len() - 1], right)
        } else {
            (data[a - 1], data[a])
        };
        if interp == Interp::Constant {
            return Some(left.rgba);
        }
        // fac is 1 at `left`, 0 at `right` (upstream orientation).
        let mut fac = if right.pos != left.pos {
            (input - right.pos) / (left.pos - right.pos)
        } else if a != data.len() {
            0.0
        } else {
            1.0
        };

        if matches!(interp, Interp::BSpline | Interp::Cardinal) {
            let before = if a >= 2 { data[a - 2] } else { left };
            let after = if a + 1 < data.len() { data[a + 1] } else { right };
            fac = fac.clamp(0.0, 1.0);
            let t = key_curve_weights(fac, interp == Interp::Cardinal);
            let stops = [after, right, left, before];
            let mut out = [0.0f32; 4];
            for c in 0..4 {
                out[c] = (0..4).map(|k| t[k] * stops[k].rgba[c]).sum::<f32>().clamp(0.0, 1.0);
            }
            return Some(out);
        }

        if interp == Interp::Ease {
            fac = 3.0 * fac * fac - 2.0 * fac * fac * fac;
        }
        let mfac = 1.0 - fac;
        let out = match self.color_mode {
            ColorMode::Hsv => {
                let c1 = rgb_to_hsv([right.rgba[0], right.rgba[1], right.rgba[2]]);
                let c2 = rgb_to_hsv([left.rgba[0], left.rgba[1], left.rgba[2]]);
                let hsv = [
                    hue_interp(self.hue_interp, mfac, fac, c1[0], c2[0]),
                    mfac * c1[1] + fac * c2[1],
                    mfac * c1[2] + fac * c2[2],
                ];
                let rgb = hsv_to_rgb(hsv);
                [rgb[0], rgb[1], rgb[2], mfac * right.rgba[3] + fac * left.rgba[3]]
            }
            ColorMode::Hsl => {
                let c1 = rgb_to_hsl([right.rgba[0], right.rgba[1], right.rgba[2]]);
                let c2 = rgb_to_hsl([left.rgba[0], left.rgba[1], left.rgba[2]]);
                let hsl = [
                    hue_interp(self.hue_interp, mfac, fac, c1[0], c2[0]),
                    mfac * c1[1] + fac * c2[1],
                    mfac * c1[2] + fac * c2[2],
                ];
                let rgb = hsl_to_rgb(hsl);
                [rgb[0], rgb[1], rgb[2], mfac * right.rgba[3] + fac * left.rgba[3]]
            }
            ColorMode::Rgb => {
                let mut out = [0.0; 4];
                for c in 0..4 {
                    out[c] = mfac * right.rgba[c] + fac * left.rgba[c];
                }
                out
            }
        };
        Some(out)
    }

    /// 257-entry RGBA table over [0, 1] (`evaluate_table_rgba`).
    pub fn evaluate_table_rgba(&self) -> Vec<[f32; 4]> {
        (0..=CM_TABLE)
            .map(|i| self.evaluate(i as f32 / CM_TABLE as f32).unwrap_or([0.0; 4]))
            .collect()
    }
}

fn filter_gauss(x: f32) -> f32 {
    (-2.0 * x * x).exp()
}

/// Cardinal / B-spline key weights for parameter `t` in [0, 1].
fn key_curve_weights(t: f32, cardinal: bool) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    if cardinal {
        [
            -0.5 * t3 + t2 - 0.5 * t,
            1.5 * t3 - 2.5 * t2 + 1.0,
            -1.5 * t3 + 2.0 * t2 + 0.5 * t,
            0.5 * t3 - 0.5 * t2,
        ]
    } else {
        [
            (1.0 - t).powi(3) / 6.0,
            (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0,
            (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0,
            t3 / 6.0,
        ]
    }
}

/// Hue interpolation honouring direction; hues in [0, 1).
/// `fac` weights `h2`, `mfac = 1 - fac` weights `h1`.
pub fn hue_interp(mode: HueInterp, mfac: f32, fac: f32, h1: f32, h2: f32) -> f32 {
    let mut delta = h2 - h1;
    match mode {
        HueInterp::Near => {
            if delta > 0.5 {
                delta -= 1.0;
            } else if delta < -0.5 {
                delta += 1.0;
            }
        }
        HueInterp::Far => {
            if delta > 0.0 && delta < 0.5 {
                delta -= 1.0;
            } else if delta < 0.0 && delta > -0.5 {
                delta += 1.0;
            } else if delta == 0.0 {
                delta = 1.0;
            }
        }
        HueInterp::Ccw => {
            if delta < 0.0 {
                delta += 1.0;
            }
        }
        HueInterp::Cw => {
            if delta > 0.0 {
                delta -= 1.0;
            }
        }
    }
    let _ = mfac;
    (h1 + fac * delta).rem_euclid(1.0)
}

pub fn rgb_to_hsv(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == rgb[0] {
        ((rgb[1] - rgb[2]) / delta).rem_euclid(6.0) / 6.0
    } else if max == rgb[1] {
        ((rgb[2] - rgb[0]) / delta + 2.0) / 6.0
    } else {
        ((rgb[0] - rgb[1]) / delta + 4.0) / 6.0
    };
    let sat = if max == 0.0 { 0.0 } else { delta / max };
    [hue, sat, max]
}

pub fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let (h, s, v) = (hsv[0].rem_euclid(1.0) * 6.0, hsv[1], hsv[2]);
    let i = h.floor();
    let f = h - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i as i32 % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

pub fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let lightness = (max + min) / 2.0;
    let delta = max - min;
    if delta == 0.0 {
        return [0.0, 0.0, lightness];
    }
    let sat = if lightness < 0.5 {
        delta / (max + min)
    } else {
        delta / (2.0 - max - min)
    };
    let hue = if max == rgb[0] {
        ((rgb[1] - rgb[2]) / delta).rem_euclid(6.0) / 6.0
    } else if max == rgb[1] {
        ((rgb[2] - rgb[0]) / delta + 2.0) / 6.0
    } else {
        ((rgb[0] - rgb[1]) / delta + 4.0) / 6.0
    };
    [hue, sat, lightness]
}

pub fn hsl_to_rgb(hsl: [f32; 3]) -> [f32; 3] {
    let (h, s, l) = (hsl[0].rem_euclid(1.0), hsl[1], hsl[2]);
    if s == 0.0 {
        return [l, l, l];
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let channel = |mut t: f32| {
        t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 6.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    [channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ramp_endpoints_and_midpoint() {
        let band = ColorBand::new(false);
        assert_eq!(band.evaluate(0.0), Some([0.0, 0.0, 0.0, 1.0]));
        assert_eq!(band.evaluate(1.0), Some([1.0, 1.0, 1.0, 1.0]));
        assert_eq!(band.evaluate(0.5), Some([0.5, 0.5, 0.5, 1.0]));
        assert_eq!(band.evaluate(-1.0), Some([0.0, 0.0, 0.0, 1.0]));
        let alpha = ColorBand::new(true);
        assert_eq!(alpha.evaluate(0.0).unwrap()[3], 0.0);
    }

    #[test]
    fn constant_and_ease_modes() {
        let mut band = ColorBand::new(false);
        band.interp = Interp::Constant;
        assert_eq!(band.evaluate(0.9), Some([0.0, 0.0, 0.0, 1.0]));
        band.interp = Interp::Ease;
        let v = band.evaluate(0.25).unwrap()[0];
        assert!(v < 0.25 && v > 0.0);
        assert!((band.evaluate(0.5).unwrap()[0] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn add_remove_and_sort() {
        let mut band = ColorBand::new(false);
        let idx = band.element_add(0.25).unwrap();
        assert_eq!(band.data[idx].pos, 0.25);
        assert!((band.data[idx].rgba[0] - 0.25).abs() < 1e-6);
        assert!(band.element_remove(idx));
        assert!(!band.element_remove(9));
        band.data[0].pos = 0.8;
        band.update_sort();
        assert_eq!(band.data[0].pos, 0.8_f32.min(1.0));
        assert!(band.data.windows(2).all(|w| w[0].pos <= w[1].pos));
    }

    #[test]
    fn table_import_resamples_to_limit() {
        let table: Vec<[f32; 4]> = (0..512)
            .map(|i| {
                let t = i as f32 / 511.0;
                [t, t * t, 1.0 - t, 1.0]
            })
            .collect();
        let band = ColorBand::from_table_rgba(&table);
        assert_eq!(band.data.len(), MAX_COLOR_BAND);
        assert_eq!(band.data.first().unwrap().pos, 0.0);
        assert_eq!(band.data.last().unwrap().pos, 1.0);
        let small = ColorBand::from_table_rgba(&[[1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0]]);
        assert_eq!(small.data.len(), 1);
    }

    #[test]
    fn hsv_hue_direction() {
        // Red -> blue: near goes backwards through magenta, ccw forwards.
        let near = hue_interp(HueInterp::Near, 0.5, 0.5, 0.0, 2.0 / 3.0);
        assert!((near - 5.0 / 6.0).abs() < 1e-6);
        let ccw = hue_interp(HueInterp::Ccw, 0.5, 0.5, 0.0, 2.0 / 3.0);
        assert!((ccw - 1.0 / 3.0).abs() < 1e-6);
        let mut band = ColorBand {
            data: vec![
                CbData::new(0.0, [1.0, 0.0, 0.0, 1.0]),
                CbData::new(1.0, [0.0, 0.0, 1.0, 1.0]),
            ],
            cur: 0,
            interp: Interp::Linear,
            hue_interp: HueInterp::Near,
            color_mode: ColorMode::Hsv,
        };
        let mid = band.evaluate(0.5).unwrap();
        assert!(mid[0] > 0.9 && mid[2] > 0.9 && mid[1] < 0.1);
        band.color_mode = ColorMode::Rgb;
        assert_eq!(band.evaluate_table_rgba().len(), CM_TABLE + 1);
    }
}
