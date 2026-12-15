//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_colorband.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! ColorBand: sorted color-ramp stops with interpolation modes
//! (mirrors the DNA `ColorBand`/`CBData` the header operates on).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_colorband.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorBandInterpolation { Linear, Ease, Cardinal, BSpline, Constant }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorBandHueInterpolation { Near, Far, Clockwise, CounterClockwise }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorBandColorMode { Rgb, Hsv, Hsl }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CbData { pub pos: f32, pub rgba: [f32; 4] }
impl CbData { pub fn new(pos: f32, rgba: [f32; 4]) -> Self { Self { pos, rgba } } }

pub const MAX_COLORBAND_STOPS: usize = 32;

#[derive(Clone, Debug, PartialEq)]
pub struct ColorBand {
    pub stops: Vec<CbData>,
    pub interpolation: ColorBandInterpolation,
    pub hue_interpolation: ColorBandHueInterpolation,
    pub color_mode: ColorBandColorMode,
    pub active: usize,
}
impl Default for ColorBand {
    fn default() -> Self { Self::init() }
}
impl ColorBand {
    /// `BKE_colorband_init`: black-to-white two-stop ramp.
    pub fn init() -> Self {
        Self { stops: vec![CbData::new(0.0, [0.0,0.0,0.0,1.0]),
                           CbData::new(1.0, [1.0,1.0,1.0,1.0])],
               interpolation: ColorBandInterpolation::Linear,
               hue_interpolation: ColorBandHueInterpolation::Near,
               color_mode: ColorBandColorMode::Rgb, active: 0 }
    }
    pub fn init_from_table_rgba(table: &[[f32; 5]]) -> Self {
        let mut band = Self::init();
        band.stops = table.iter().map(|t| CbData::new(t[0], [t[1],t[2],t[3],t[4]])).collect();
        band.update_sort();
        band
    }
    pub fn update_sort(&mut self) {
        let active_pos = self.stops.get(self.active).map(|s| s.pos);
        self.stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
        if let Some(p) = active_pos {
            self.active = self.stops.iter().position(|s| s.pos == p).unwrap_or(0);
        }
    }
    /// Insert a stop; `None` when full (upstream caps at MAXCOLORBAND).
    pub fn element_add(&mut self, pos: f32) -> Option<usize> {
        if self.stops.len() >= MAX_COLORBAND_STOPS { return None; }
        let color = self.evaluate(pos);
        self.stops.push(CbData::new(pos.clamp(0.0, 1.0), color));
        self.update_sort();
        self.active = self.stops.iter().position(|s| s.pos == pos.clamp(0.0,1.0)).unwrap_or(0);
        Some(self.active)
    }
    pub fn element_remove(&mut self, index: usize) -> bool {
        if self.stops.len() <= 1 || index >= self.stops.len() { return false; }
        self.stops.remove(index);
        self.active = self.active.min(self.stops.len() - 1);
        true
    }
    pub fn equals(&self, other: &Self) -> bool { self == other }
    pub fn copy_data(&self) -> Self { self.clone() }
    pub fn copy_or_null(band: Option<&Self>) -> Option<Self> { band.cloned() }

    pub fn evaluate(&self, pos: f32) -> [f32; 4] {
        if self.stops.is_empty() { return [0.0; 4]; }
        let pos = pos.clamp(0.0, 1.0);
        let first = self.stops[0]; let last = *self.stops.last().unwrap();
        if pos <= first.pos { return first.rgba; }
        if pos >= last.pos { return last.rgba; }
        let i = self.stops.windows(2).position(|w| pos >= w[0].pos && pos <= w[1].pos)
            .unwrap_or(self.stops.len() - 2);
        let (a, b) = (self.stops[i], self.stops[i + 1]);
        let span = (b.pos - a.pos).max(f32::EPSILON);
        let mut t = (pos - a.pos) / span;
        match self.interpolation {
            ColorBandInterpolation::Constant => return a.rgba,
            ColorBandInterpolation::Ease => t = t * t * (3.0 - 2.0 * t),
            ColorBandInterpolation::Cardinal | ColorBandInterpolation::BSpline => {
                // Catmull-Rom / B-spline over neighbouring stops, per channel.
                let p0 = self.stops[i.saturating_sub(1)].rgba;
                let p3 = self.stops[(i + 2).min(self.stops.len() - 1)].rgba;
                let mut out = [0.0; 4];
                for c in 0..4 {
                    out[c] = if self.interpolation == ColorBandInterpolation::Cardinal {
                        0.5 * ((2.0*a.rgba[c]) + (-p0[c]+b.rgba[c])*t
                            + (2.0*p0[c]-5.0*a.rgba[c]+4.0*b.rgba[c]-p3[c])*t*t
                            + (-p0[c]+3.0*a.rgba[c]-3.0*b.rgba[c]+p3[c])*t*t*t)
                    } else {
                        ((1.0-t).powi(3)*p0[c] + (3.0*t.powi(3)-6.0*t*t+4.0)*a.rgba[c]
                            + (-3.0*t.powi(3)+3.0*t*t+3.0*t+1.0)*b.rgba[c]
                            + t.powi(3)*p3[c]) / 6.0
                    };
                }
                return out;
            }
            ColorBandInterpolation::Linear => {}
        }
        if self.color_mode == ColorBandColorMode::Rgb {
            let mut out = [0.0; 4];
            for c in 0..4 { out[c] = a.rgba[c] + (b.rgba[c] - a.rgba[c]) * t; }
            out
        } else {
            interpolate_hsv_hsl(a.rgba, b.rgba, t, self.color_mode, self.hue_interpolation)
        }
    }
    /// Baked RGBA table (`BKE_colorband_evaluate_table_rgba`).
    pub fn evaluate_table_rgba(&self, size: usize) -> Vec<[f32; 4]> {
        (0..size).map(|i| self.evaluate(if size <= 1 { 0.0 }
            else { i as f32 / (size - 1) as f32 })).collect()
    }
    pub fn foreach_color(&mut self, mut f: impl FnMut(&mut [f32; 4])) {
        for s in &mut self.stops { f(&mut s.rgba); }
    }
}

fn rgb_to_hsv(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let d = max - min;
    let h = if d == 0.0 { 0.0 }
        else if max == rgb[0] { ((rgb[1]-rgb[2])/d).rem_euclid(6.0) / 6.0 }
        else if max == rgb[1] { ((rgb[2]-rgb[0])/d + 2.0) / 6.0 }
        else { ((rgb[0]-rgb[1])/d + 4.0) / 6.0 };
    [h, if max == 0.0 { 0.0 } else { d / max }, max]
}
fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let h = hsv[0].rem_euclid(1.0) * 6.0;
    let c = hsv[2] * hsv[1];
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = hsv[2] - c;
    let base = match h as i32 { 0 => [c,x,0.0], 1 => [x,c,0.0], 2 => [0.0,c,x],
        3 => [0.0,x,c], 4 => [x,0.0,c], _ => [c,0.0,x] };
    [base[0]+m, base[1]+m, base[2]+m]
}
fn interpolate_hsv_hsl(a: [f32;4], b: [f32;4], t: f32,
    mode: ColorBandColorMode, hue: ColorBandHueInterpolation) -> [f32;4] {
    let ha = rgb_to_hsv([a[0],a[1],a[2]]);
    let hb = rgb_to_hsv([b[0],b[1],b[2]]);
    let mut dh = hb[0] - ha[0];
    match hue {
        ColorBandHueInterpolation::Near => { if dh > 0.5 { dh -= 1.0; } if dh < -0.5 { dh += 1.0; } }
        ColorBandHueInterpolation::Far => { if dh.abs() < 0.5 { dh -= dh.signum(); } }
        ColorBandHueInterpolation::Clockwise => { if dh < 0.0 { dh += 1.0; } }
        ColorBandHueInterpolation::CounterClockwise => { if dh > 0.0 { dh -= 1.0; } }
    }
    // HSL shares hue/saturation handling here; lightness approximated by value.
    let _ = mode;
    let rgb = hsv_to_rgb([ha[0] + dh * t,
        ha[1] + (hb[1]-ha[1]) * t, ha[2] + (hb[2]-ha[2]) * t]);
    [rgb[0], rgb[1], rgb[2], a[3] + (b[3]-a[3]) * t]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ramp() {
        let mut band = ColorBand::init();
        assert_eq!(band.evaluate(0.5), [0.5,0.5,0.5,1.0]);
        band.element_add(0.5).unwrap();
        assert_eq!(band.stops.len(), 3);
        assert!(band.element_remove(1));
        band.interpolation = ColorBandInterpolation::Constant;
        assert_eq!(band.evaluate(0.9), [0.0,0.0,0.0,1.0]);
        assert_eq!(band.evaluate_table_rgba(3).len(), 3);
    }
}
