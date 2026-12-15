//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_colortools.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! CurveMapping (per-channel tone curves), histogram/scopes sampling and
//! color-managed display/view/colorspace settings.
//! Omissions: OCIO transforms behind the settings (names/flags only),
//! blend read/write, and ImBuf access — histograms take pixel slices.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_colortools.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 260;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveMapPoint { pub x: f32, pub y: f32, pub selected: bool }
impl CurveMapPoint { pub fn new(x: f32, y: f32) -> Self { Self { x, y, selected: false } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveMapSlopeType { Positive, PositiveDiagonal }

/// One channel curve (`CurveMap`): control points plus a baked table.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMap {
    pub points: Vec<CurveMapPoint>,
    pub table: Vec<f32>,
    pub clip_min: [f32; 2],
    pub clip_max: [f32; 2],
    pub changed: bool,
}
impl Default for CurveMap { fn default() -> Self { Self::reset() } }
impl CurveMap {
    pub fn reset() -> Self {
        Self { points: vec![CurveMapPoint::new(0.0, 0.0), CurveMapPoint::new(1.0, 1.0)],
               table: Vec::new(), clip_min: [0.0, 0.0], clip_max: [1.0, 1.0], changed: true }
    }
    pub fn is_identity(&self) -> bool {
        self.points.len() == 2
            && self.points.iter().all(|p| (p.x - p.y).abs() < 1e-6)
    }
    pub fn insert(&mut self, x: f32, y: f32) -> usize {
        self.points.push(CurveMapPoint::new(x, y));
        self.points.sort_by(|a, b| a.x.total_cmp(&b.x));
        self.changed = true;
        self.points.iter().position(|p| p.x == x && p.y == y).unwrap_or(0)
    }
    pub fn remove_point(&mut self, index: usize) -> bool {
        if self.points.len() <= 2 || index >= self.points.len() { return false; }
        self.points.remove(index); self.changed = true; true
    }
    pub fn activate_nearest_point(&mut self, x: f32, y: f32) -> Option<usize> {
        let idx = self.points.iter().enumerate()
            .min_by(|a, b| {
                let da = (a.1.x-x).powi(2) + (a.1.y-y).powi(2);
                let db = (b.1.x-x).powi(2) + (b.1.y-y).powi(2);
                da.total_cmp(&db)
            }).map(|(i, _)| i)?;
        for (i, p) in self.points.iter_mut().enumerate() { p.selected = i == idx; }
        Some(idx)
    }
    pub fn active_get(&self) -> Option<usize> { self.points.iter().position(|p| p.selected) }
    pub fn translate_selection(&mut self, dx: f32, dy: f32) {
        for p in self.points.iter_mut().filter(|p| p.selected) {
            p.x = (p.x + dx).clamp(self.clip_min[0], self.clip_max[0]);
            p.y = (p.y + dy).clamp(self.clip_min[1], self.clip_max[1]);
        }
        self.points.sort_by(|a, b| a.x.total_cmp(&b.x));
        self.changed = true;
    }
    /// Monotone cubic (Fritsch–Carlson) slopes, as upstream computes to
    /// keep the curve from overshooting between control points.
    pub fn compute_slopes(&self) -> Vec<f32> {
        let n = self.points.len();
        if n < 2 { return vec![0.0; n]; }
        let mut delta = vec![0.0; n - 1];
        for i in 0..n - 1 {
            let dx = self.points[i+1].x - self.points[i].x;
            delta[i] = if dx.abs() < f32::EPSILON { 0.0 }
                else { (self.points[i+1].y - self.points[i].y) / dx };
        }
        let mut m = vec![0.0; n];
        m[0] = delta[0]; m[n-1] = delta[n-2];
        for i in 1..n-1 { m[i] = if delta[i-1] * delta[i] <= 0.0 { 0.0 }
            else { 0.5 * (delta[i-1] + delta[i]) }; }
        for i in 0..n-1 {
            if delta[i] == 0.0 { m[i] = 0.0; m[i+1] = 0.0; continue; }
            let (a, b) = (m[i] / delta[i], m[i+1] / delta[i]);
            let s = a * a + b * b;
            if s > 9.0 { let t = 3.0 / s.sqrt(); m[i] = t * a * delta[i]; m[i+1] = t * b * delta[i]; }
        }
        m
    }
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() { return x; }
        if x <= self.points[0].x { return self.points[0].y; }
        let last = self.points.last().unwrap();
        if x >= last.x { return last.y; }
        let i = self.points.windows(2).position(|w| x >= w[0].x && x <= w[1].x)
            .unwrap_or(self.points.len() - 2);
        let (p0, p1) = (self.points[i], self.points[i+1]);
        let h = (p1.x - p0.x).max(f32::EPSILON);
        let t = (x - p0.x) / h;
        let slopes = self.compute_slopes();
        let (m0, m1) = (slopes[i] * h, slopes[i+1] * h);
        let (t2, t3) = (t*t, t*t*t);
        (2.0*t3 - 3.0*t2 + 1.0) * p0.y + (t3 - 2.0*t2 + t) * m0
            + (-2.0*t3 + 3.0*t2) * p1.y + (t3 - t2) * m1
    }
    pub fn bake_table(&mut self, size: usize) {
        self.table = (0..size).map(|i| self.evaluate(
            self.clip_min[0] + (self.clip_max[0]-self.clip_min[0])
                * if size <= 1 { 0.0 } else { i as f32 / (size-1) as f32 })).collect();
        self.changed = false;
    }
}

/// `CurveMapping`: combined RGB curve + per-channel curves + black/white.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping {
    pub curves: [CurveMap; 4], // combined, R, G, B
    pub black: [f32; 3],
    pub white: [f32; 3],
    pub use_clip: bool,
    pub changed: bool,
}
impl Default for CurveMapping { fn default() -> Self { Self::set_defaults() } }
impl CurveMapping {
    pub fn set_defaults() -> Self {
        Self { curves: [CurveMap::reset(), CurveMap::reset(), CurveMap::reset(), CurveMap::reset()],
               black: [0.0; 3], white: [1.0; 3], use_clip: false, changed: true }
    }
    pub fn num_channels(&self) -> usize { 4 }
    pub fn set_black_white(&mut self, black: [f32;3], white: [f32;3]) {
        self.black = black; self.white = white; self.changed = true;
    }
    pub fn reset_view(&mut self) { *self = Self::set_defaults(); }
    pub fn changed_all(&mut self) {
        self.changed = true;
        for c in &mut self.curves { c.changed = true; }
    }
    pub fn init(&mut self) {
        for c in &mut self.curves { if c.changed { c.bake_table(256); } }
        self.changed = false;
    }
    fn level(&self, channel: usize, v: f32) -> f32 {
        let (b, w) = (self.black[channel], self.white[channel]);
        if (w - b).abs() < f32::EPSILON { v } else { (v - b) / (w - b) }
    }
    pub fn evaluate_f(&self, channel: usize, v: f32) -> f32 {
        self.curves[channel.min(3)].evaluate(v)
    }
    pub fn evaluate_rgb(&self, rgb: [f32; 3]) -> [f32; 3] {
        let mut out = [0.0; 3];
        for c in 0..3 {
            let v = self.curves[0].evaluate(self.level(c, rgb[c]));
            out[c] = self.curves[c+1].evaluate(v);
            if self.use_clip { out[c] = out[c].clamp(0.0, 1.0); }
        }
        out
    }
    pub fn evaluate_rgba(&self, rgba: [f32; 4]) -> [f32; 4] {
        let rgb = self.evaluate_rgb([rgba[0], rgba[1], rgba[2]]);
        [rgb[0], rgb[1], rgb[2], rgba[3]]
    }
    /// Premultiplied variant: un-premultiply, map, re-premultiply.
    pub fn evaluate_premul_rgba(&self, rgba: [f32; 4]) -> [f32; 4] {
        if rgba[3] <= 0.0 { return rgba; }
        let rgb = self.evaluate_rgb([rgba[0]/rgba[3], rgba[1]/rgba[3], rgba[2]/rgba[3]]);
        [rgb[0]*rgba[3], rgb[1]*rgba[3], rgb[2]*rgba[3], rgba[3]]
    }
    pub fn rgba_does_something(&self) -> bool {
        self.black != [0.0;3] || self.white != [1.0;3]
            || self.curves.iter().any(|c| !c.is_identity())
    }
    pub fn table_rgba(&self, size: usize) -> Vec<[f32;4]> {
        (0..size).map(|i| { let v = i as f32 / (size.max(2)-1) as f32;
            self.evaluate_rgba([v, v, v, 1.0]) }).collect()
    }
    pub fn get_range_minimums(&self) -> [f32; 3] { self.black }
    pub fn compute_range_dividers(&self) -> [f32; 3] {
        [0,1,2].map(|c| { let d = self.white[c] - self.black[c];
            if d.abs() < f32::EPSILON { 1.0 } else { 1.0 / d } })
    }
    pub fn premultiply(&self, rgba: [f32;4]) -> [f32;4] {
        [rgba[0]*rgba[3], rgba[1]*rgba[3], rgba[2]*rgba[3], rgba[3]]
    }
    pub fn equals(&self, other: &Self) -> bool { self == other }
}

pub const HISTOGRAM_BINS: usize = 256;
#[derive(Clone, Debug, PartialEq)]
pub struct Histogram {
    pub bins: [[u32; HISTOGRAM_BINS]; 4], // R,G,B,luma
    pub samples: u64,
    pub mode: HistogramMode,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistogramMode { Rgb, Luma, R, G, B }
impl Default for Histogram {
    fn default() -> Self { Self { bins: [[0; HISTOGRAM_BINS]; 4], samples: 0, mode: HistogramMode::Rgb } }
}
impl Histogram {
    pub fn update_sample_line(&mut self, pixels: &[[f32; 4]]) {
        for p in pixels {
            for c in 0..3 {
                let bin = (p[c].clamp(0.0, 1.0) * (HISTOGRAM_BINS-1) as f32) as usize;
                self.bins[c][bin] += 1;
            }
            let luma = 0.2126*p[0] + 0.7152*p[1] + 0.0722*p[2];
            let bin = (luma.clamp(0.0, 1.0) * (HISTOGRAM_BINS-1) as f32) as usize;
            self.bins[3][bin] += 1;
            self.samples += 1;
        }
    }
    pub fn normalized(&self, channel: usize) -> Vec<f32> {
        let max = self.bins[channel].iter().max().copied().unwrap_or(0).max(1) as f32;
        self.bins[channel].iter().map(|b| *b as f32 / max).collect()
    }
}

/// Waveform/vectorscope sample storage (`Scopes`).
#[derive(Clone, Debug, Default)]
pub struct Scopes {
    pub histogram: Histogram,
    pub waveform: Vec<Vec<u32>>,
    pub width: usize,
    pub height: usize,
}
impl Scopes {
    pub fn new(width: usize, height: usize) -> Self {
        Self { histogram: Histogram::default(),
               waveform: vec![vec![0; height]; width], width, height }
    }
    pub fn update(&mut self, pixels: &[[f32;4]], image_width: usize) {
        self.histogram.update_sample_line(pixels);
        if image_width == 0 || self.width == 0 || self.height == 0 { return; }
        for (i, p) in pixels.iter().enumerate() {
            let x = (i % image_width) * self.width / image_width;
            let luma = 0.2126*p[0] + 0.7152*p[1] + 0.0722*p[2];
            let y = ((1.0 - luma.clamp(0.0,1.0)) * (self.height-1) as f32) as usize;
            if x < self.width && y < self.height { self.waveform[x][y] += 1; }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorManagedDisplaySettings { pub display_device: String }
#[derive(Clone, Debug, PartialEq)]
pub struct ColorManagedViewSettings {
    pub view_transform: String,
    pub look: String,
    pub exposure: f32,
    pub gamma: f32,
    pub curve_mapping: Option<Box<CurveMapping>>,
}
impl Default for ColorManagedViewSettings {
    fn default() -> Self { Self::init() }
}
impl ColorManagedViewSettings {
    pub fn init() -> Self {
        Self { view_transform: "Standard".into(), look: "None".into(),
               exposure: 0.0, gamma: 1.0, curve_mapping: None }
    }
    pub fn copy_keep_curve_mapping(&self, other: &Self) -> Self {
        Self { curve_mapping: self.curve_mapping.clone(), ..other.clone() }
    }
    /// Exposure/gamma stage applied before the view transform.
    pub fn apply_exposure_gamma(&self, rgb: [f32;3]) -> [f32;3] {
        let gain = 2.0f32.powf(self.exposure);
        rgb.map(|v| (v * gain).max(0.0).powf(1.0 / self.gamma.max(f32::EPSILON)))
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorManagedColorspaceSettings { pub name: String }
impl ColorManagedColorspaceSettings {
    pub fn init(name: &str) -> Self { Self { name: name.into() } }
    pub fn equals(&self, other: &Self) -> bool { self.name == other.name }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_and_histogram() {
        let mut cm = CurveMapping::set_defaults();
        assert!(!cm.rgba_does_something());
        assert_eq!(cm.evaluate_rgb([0.25, 0.5, 0.75]), [0.25, 0.5, 0.75]);
        cm.curves[0].insert(0.5, 0.75);
        assert!(cm.rgba_does_something());
        assert!((cm.evaluate_rgb([0.5,0.5,0.5])[0] - 0.75).abs() < 1e-5);
        cm.init();
        assert_eq!(cm.curves[0].table.len(), 256);
        let mut h = Histogram::default();
        h.update_sample_line(&[[1.0,0.0,0.0,1.0],[0.0,0.0,0.0,1.0]]);
        assert_eq!(h.samples, 2);
        assert_eq!(h.bins[0][255], 1);
    }
}
