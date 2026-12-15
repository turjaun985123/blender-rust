// Rust port of upstream `colortools.cc` (Blender, GPL-2.0-or-later).
// Curve mappings (up to 4 channels: R, G, B, combined) built from Bezier
// control points, baked into lookup tables and evaluated with clipping,
// extrapolation or wrapping; plus histogram/scopes accumulation and
// color-managed display/view setting defaults.
// Named omissions: blend-file IO, IDProperty registration, OCIO-backed
// display transforms (settings are plain data), filmic tone evaluation
// is approximated by a rational curve, threaded scopes update is serial.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/colortools.cc";
pub const ORIGINAL_LINES: u32 = 2314;
pub const STATUS: &str = "written-partial";

pub const CM_TABLE: usize = 256;
pub const CM_TOT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType {
    Auto,
    Vector,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveMapPoint {
    pub x: f32,
    pub y: f32,
    pub handle: HandleType,
    pub selected: bool,
    pub active: bool,
}

impl CurveMapPoint {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y, handle: HandleType::Auto, selected: false, active: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Line,
    Sharp,
    Smooth,
    Max,
    Mid8,
    Round,
    Root,
    Gauss,
    Bell,
    ConstantMedian,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slope {
    Negative,
    Positive,
    PositiveNegative,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipRect {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}

impl Default for ClipRect {
    fn default() -> Self {
        Self { xmin: 0.0, ymin: 0.0, xmax: 1.0, ymax: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurveMap {
    pub points: Vec<CurveMapPoint>,
    pub default_handle: HandleType,
    table: Option<Vec<[f32; 2]>>, // (x, y) samples, CM_TABLE+1 entries
    extend: Option<([f32; 2], [f32; 2])>, // end tangents for extrapolation
}

impl Default for CurveMap {
    fn default() -> Self {
        let mut map = Self {
            points: Vec::new(),
            default_handle: HandleType::Auto,
            table: None,
            extend: None,
        };
        map.reset(ClipRect::default(), Preset::Line, Slope::Positive);
        map
    }
}

impl CurveMap {
    /// `BKE_curvemap_reset`. Presets are authored with negative slope and
    /// mirrored for positive slope, as upstream.
    pub fn reset(&mut self, clip: ClipRect, preset: Preset, slope: Slope) {
        let pts: &[(f32, f32)] = match preset {
            Preset::Line => &[(clip.xmin, clip.ymax), (clip.xmax, clip.ymin)],
            Preset::ConstantMedian => {
                let mid = (clip.ymin + clip.ymax) / 2.0;
                &[(clip.xmin, mid), (clip.xmax, mid)]
            }
            Preset::Sharp => &[
                (0.0, 1.0),
                (0.25, 0.5625),
                (0.5, 0.25),
                (0.75, 0.0625),
                (1.0, 0.0),
            ],
            Preset::Smooth => &[
                (0.0, 1.0),
                (0.12, 0.96),
                (0.25, 0.84),
                (0.42, 0.62),
                (0.58, 0.38),
                (0.75, 0.16),
                (0.88, 0.04),
                (1.0, 0.0),
            ],
            Preset::Max => &[(0.0, 1.0), (1.0, 1.0)],
            Preset::Mid8 => &[
                (0.0, 0.5),
                (0.125, 0.5),
                (0.25, 0.5),
                (0.375, 0.5),
                (0.5, 0.5),
                (0.625, 0.5),
                (0.75, 0.5),
                (0.875, 0.5),
            ],
            Preset::Round => &[
                (0.0, 1.0),
                (0.5, 0.866),
                (0.6765, 0.7364),
                (0.8582, 0.5133),
                (0.967, 0.2547),
                (1.0, 0.0),
            ],
            Preset::Root => &[
                (0.0, 1.0),
                (0.25, 0.866),
                (0.5, 0.707),
                (0.75, 0.5),
                (0.9375, 0.25),
                (1.0, 0.0),
            ],
            Preset::Gauss => &[
                (0.0, 0.025),
                (0.16, 0.135),
                (0.298, 0.36),
                (0.5, 1.0),
                (0.70, 0.36),
                (0.84, 0.135),
                (1.0, 0.025),
            ],
            Preset::Bell => &[(0.0, 0.025), (0.5, 1.0), (1.0, 0.025)],
        };
        let mut points: Vec<CurveMapPoint> = pts
            .iter()
            .map(|&(x, y)| CurveMapPoint {
                x,
                y,
                handle: self.default_handle,
                selected: false,
                active: false,
            })
            .collect();
        match slope {
            Slope::Negative => {}
            Slope::Positive => match preset {
                Preset::Line | Preset::ConstantMedian => {
                    points.swap(0, 1);
                    points[0].x = clip.xmin;
                    points[1].x = clip.xmax;
                }
                Preset::Mid8 => {}
                _ => {
                    let n = points.len();
                    points = (0..n)
                        .map(|i| {
                            let src = points[n - 1 - i];
                            CurveMapPoint { x: 1.0 - src.x, y: src.y, ..src }
                        })
                        .collect();
                }
            },
            Slope::PositiveNegative => {
                let n = points.len();
                let mut symmetric = vec![points[0]; 2 * n - 1];
                for i in 0..n {
                    let src = points[n - 1 - i];
                    let mut left = src;
                    left.x = (1.0 - src.x) * 0.5;
                    let mut right = left;
                    right.x = 0.5 + src.x * 0.5;
                    symmetric[i] = left;
                    symmetric[2 * n - 2 - i] = right;
                }
                points = symmetric;
            }
        }
        self.points = points;
        self.table = None;
        self.extend = None;
    }

    pub fn insert(&mut self, x: f32, y: f32) -> usize {
        self.points.push(CurveMapPoint::new(x, y));
        self.sort_points();
        self.table = None;
        self.points
            .iter()
            .position(|p| p.x == x && p.y == y)
            .unwrap_or(self.points.len() - 1)
    }

    /// Remove a point; at least two points always remain.
    pub fn remove_point(&mut self, index: usize) -> bool {
        if self.points.len() <= 2 || index >= self.points.len() {
            return false;
        }
        self.points.remove(index);
        self.table = None;
        true
    }

    /// Remove all points flagged selected (keeping at least two).
    pub fn remove_selected(&mut self) {
        let mut i = 0;
        while i < self.points.len() {
            if self.points[i].selected && self.points.len() > 2 {
                self.points.remove(i);
            } else {
                i += 1;
            }
        }
        self.table = None;
    }

    pub fn sort_points(&mut self) {
        self.points
            .sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
    }

    pub fn activate_nearest_point(&mut self, last_index: usize) {
        if self.points.is_empty() {
            return;
        }
        let target = self.points[last_index.min(self.points.len() - 1)];
        let nearest = self
            .points
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let da = (a.x - target.x).powi(2) + (a.y - target.y).powi(2);
                let db = (b.x - target.x).powi(2) + (b.y - target.y).powi(2);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
            .unwrap_or(0);
        for (i, p) in self.points.iter_mut().enumerate() {
            p.active = i == nearest;
        }
    }

    pub fn active_get(&self) -> Option<&CurveMapPoint> {
        self.points.iter().find(|p| p.active)
    }

    pub fn handle_set(&mut self, handle: HandleType) {
        for p in &mut self.points {
            if p.selected {
                p.handle = handle;
            }
        }
        self.table = None;
    }

    pub fn translate_selection(&mut self, offset: [f32; 2]) {
        for p in &mut self.points {
            if p.selected {
                p.x += offset[0];
                p.y += offset[1];
            }
        }
        self.sort_points();
        self.table = None;
    }

    /// Bezier handles for point `i`: auto handles follow the neighbour
    /// direction, vector handles point straight at the neighbours.
    fn handles(&self, i: usize) -> ([f32; 2], [f32; 2]) {
        let p = self.points[i];
        let prev = if i == 0 { p } else { self.points[i - 1] };
        let next = if i + 1 == self.points.len() { p } else { self.points[i + 1] };
        match p.handle {
            HandleType::Vector => (
                [(p.x + prev.x) / 2.0, (p.y + prev.y) / 2.0],
                [(p.x + next.x) / 2.0, (p.y + next.y) / 2.0],
            ),
            HandleType::Auto => {
                let dx = (next.x - prev.x) / 6.0;
                let dy = (next.y - prev.y) / 6.0;
                ([p.x - dx, p.y - dy], [p.x + dx, p.y + dy])
            }
        }
    }

    /// Bake the lookup table (`curvemap_make_table`) by sampling each
    /// Bezier segment and resampling uniformly in x.
    pub fn make_table(&mut self) {
        self.sort_points();
        if self.points.len() < 2 {
            self.table = Some(vec![[0.0, 0.0]; CM_TABLE + 1]);
            return;
        }
        // Dense polyline along the curve.
        let mut dense: Vec<[f32; 2]> = Vec::new();
        for i in 0..self.points.len() - 1 {
            let a = self.points[i];
            let b = self.points[i + 1];
            let (_, a_right) = self.handles(i);
            let (b_left, _) = self.handles(i + 1);
            let steps = 64;
            for s in 0..steps {
                let t = s as f32 / steps as f32;
                dense.push(cubic_bezier(
                    [a.x, a.y],
                    a_right,
                    b_left,
                    [b.x, b.y],
                    t,
                ));
            }
        }
        let last = *self.points.last().unwrap();
        dense.push([last.x, last.y]);
        // End tangents for extrapolation.
        let first = self.points[0];
        let second = self.points[1];
        let before_last = self.points[self.points.len() - 2];
        self.extend = Some((
            tangent([first.x, first.y], [second.x, second.y]),
            tangent([before_last.x, before_last.y], [last.x, last.y]),
        ));
        // Uniform resample between first and last x.
        let (x0, x1) = (first.x, last.x);
        let mut table = Vec::with_capacity(CM_TABLE + 1);
        let mut j = 0usize;
        for i in 0..=CM_TABLE {
            let x = x0 + (x1 - x0) * i as f32 / CM_TABLE as f32;
            while j + 1 < dense.len() && dense[j + 1][0] < x {
                j += 1;
            }
            let y = if j + 1 < dense.len() && dense[j + 1][0] > dense[j][0] {
                let f = (x - dense[j][0]) / (dense[j + 1][0] - dense[j][0]);
                dense[j][1] + f.clamp(0.0, 1.0) * (dense[j + 1][1] - dense[j][1])
            } else {
                dense[j][1]
            };
            table.push([x, y]);
        }
        self.table = Some(table);
    }

    fn ensure_table(&mut self) {
        if self.table.is_none() {
            self.make_table();
        }
    }

    pub fn table(&mut self) -> &[[f32; 2]] {
        self.ensure_table();
        self.table.as_deref().unwrap()
    }

    /// Evaluate within the point range via the baked table.
    pub fn evaluate_in_range(&mut self, value: f32) -> f32 {
        self.ensure_table();
        let table = self.table.as_ref().unwrap();
        let (x0, x1) = (table[0][0], table[CM_TABLE][0]);
        if x1 <= x0 {
            return table[0][1];
        }
        let f = ((value - x0) / (x1 - x0)).clamp(0.0, 1.0) * CM_TABLE as f32;
        let i = (f.floor() as usize).min(CM_TABLE - 1);
        let frac = f - i as f32;
        table[i][1] * (1.0 - frac) + table[i + 1][1] * frac
    }

    pub fn is_identity(&mut self) -> bool {
        self.ensure_table();
        self.table
            .as_ref()
            .unwrap()
            .iter()
            .all(|&[x, y]| (x - y).abs() < 1e-4)
    }
}

fn tangent(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if len == 0.0 {
        [1.0, 0.0]
    } else {
        [d[0] / len, d[1] / len]
    }
}

fn cubic_bezier(p0: [f32; 2], p1: [f32; 2], p2: [f32; 2], p3: [f32; 2], t: f32) -> [f32; 2] {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    [
        w[0] * p0[0] + w[1] * p1[0] + w[2] * p2[0] + w[3] * p3[0],
        w[0] * p0[1] + w[1] * p1[1] + w[2] * p2[1] + w[3] * p3[1],
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Standard,
    FilmicLike,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping {
    pub curves: Vec<CurveMap>,
    pub clip: ClipRect,
    pub do_clip: bool,
    pub extend_extrapolate: bool,
    pub use_wrapping: bool,
    pub premultiplied: bool,
    pub black: [f32; 3],
    pub white: [f32; 3],
    pub tone: Tone,
    pub preset: Preset,
    /// Current channel shown in the editor.
    pub cur: usize,
}

impl CurveMapping {
    /// `BKE_curvemapping_add` + defaults: `tot` identity curves over the
    /// given clip rectangle.
    pub fn new(tot: usize, clip: ClipRect) -> Self {
        let mut mapping = Self {
            curves: (0..tot)
                .map(|_| {
                    let mut map = CurveMap {
                        points: Vec::new(),
                        default_handle: HandleType::Auto,
                        table: None,
                        extend: None,
                    };
                    map.reset(clip, Preset::Line, Slope::Positive);
                    map
                })
                .collect(),
            clip,
            do_clip: true,
            extend_extrapolate: false,
            use_wrapping: false,
            premultiplied: false,
            black: [0.0; 3],
            white: [1.0; 3],
            tone: Tone::Standard,
            preset: Preset::Line,
            cur: 0,
        };
        mapping.changed_all();
        mapping
    }

    pub fn set_defaults(&mut self) {
        *self = Self::new(self.curves.len().max(1), ClipRect::default());
    }

    /// Invalidate tables and drop near-duplicate points when asked
    /// (`BKE_curvemapping_changed`).
    pub fn changed(&mut self, remove_doubles: bool) {
        for map in &mut self.curves {
            map.sort_points();
            if remove_doubles {
                map.points.dedup_by(|a, b| (a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6);
            }
            map.table = None;
            map.extend = None;
        }
    }

    pub fn changed_all(&mut self) {
        self.changed(false);
        for map in &mut self.curves {
            map.make_table();
        }
    }

    pub fn reset_view(&mut self) {
        self.clip = ClipRect::default();
    }

    pub fn set_black_white(&mut self, black: [f32; 3], white: [f32; 3]) {
        self.black = black;
        self.white = white;
    }

    /// Premultiply curve y values by the clip height (and restore).
    pub fn premultiply(&mut self, restore: bool) {
        if restore == self.premultiplied {
            return;
        }
        let factor = if restore {
            1.0 / (self.clip.ymax - self.clip.ymin).max(f32::EPSILON)
        } else {
            self.clip.ymax - self.clip.ymin
        };
        for map in &mut self.curves {
            for p in &mut map.points {
                p.y *= factor;
            }
            map.table = None;
        }
        self.premultiplied = !restore;
    }

    /// `BKE_curvemap_evaluateF` for one channel.
    pub fn evaluate_channel(&mut self, channel: usize, value: f32) -> f32 {
        let clip = self.clip;
        let (do_clip, extrapolate, wrapping) =
            (self.do_clip, self.extend_extrapolate, self.use_wrapping);
        let channel = channel.min(self.curves.len() - 1);
        let map = &mut self.curves[channel];
        map.ensure_table();
        let (x0, x1) = {
            let table = map.table.as_ref().unwrap();
            (table[0][0], table[CM_TABLE][0])
        };
        let mut v = value;
        if wrapping && x1 > x0 {
            v = x0 + (v - x0).rem_euclid(x1 - x0);
        }
        let result = if v < x0 || v > x1 {
            if extrapolate {
                let (start_tan, end_tan) = map.extend.unwrap_or(([1.0, 0.0], [1.0, 0.0]));
                let table = map.table.as_ref().unwrap();
                if v < x0 {
                    let slope = if start_tan[0].abs() > f32::EPSILON {
                        start_tan[1] / start_tan[0]
                    } else {
                        0.0
                    };
                    table[0][1] + (v - x0) * slope
                } else {
                    let slope = if end_tan[0].abs() > f32::EPSILON {
                        end_tan[1] / end_tan[0]
                    } else {
                        0.0
                    };
                    table[CM_TABLE][1] + (v - x1) * slope
                }
            } else {
                map.evaluate_in_range(v.clamp(x0, x1))
            }
        } else {
            map.evaluate_in_range(v)
        };
        if do_clip {
            result.clamp(clip.ymin, clip.ymax)
        } else {
            result
        }
    }

    /// `BKE_curvemapping_evaluate3F`: per-channel curves (when present)
    /// followed by the combined curve, with black/white remapping.
    pub fn evaluate_rgb(&mut self, input: [f32; 3]) -> [f32; 3] {
        let mut out = input;
        for c in 0..3 {
            let range = self.white[c] - self.black[c];
            let normalized = if range != 0.0 {
                (out[c] - self.black[c]) / range
            } else {
                out[c]
            };
            let mut v = normalized;
            if self.curves.len() > c {
                v = self.evaluate_channel(c, v);
            }
            if self.curves.len() >= CM_TOT {
                v = self.evaluate_channel(3, v);
            }
            out[c] = self.black[c] + v * range;
        }
        if self.tone == Tone::FilmicLike {
            for c in &mut out {
                *c = filmic_like(*c);
            }
        }
        out
    }

    /// Whether the RGBA mapping changes anything (`RGBA_does_something`).
    pub fn rgba_does_something(&mut self) -> bool {
        if self.black != [0.0; 3] || self.white != [1.0; 3] {
            return true;
        }
        self.curves.iter_mut().any(|map| !map.is_identity())
    }

    pub fn is_map_identity(&mut self, index: usize) -> bool {
        self.curves
            .get_mut(index)
            .is_some_and(|map| map.is_identity())
    }

    /// Minimum output per channel over the table.
    pub fn range_minimums(&mut self) -> [f32; CM_TOT] {
        let mut minimums = [0.0; CM_TOT];
        for (i, map) in self.curves.iter_mut().take(CM_TOT).enumerate() {
            map.ensure_table();
            minimums[i] = map
                .table
                .as_ref()
                .unwrap()
                .iter()
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
        }
        minimums
    }

    pub fn num_channels(&self) -> usize {
        self.curves.len()
    }

    /// 257-entry table for one channel (`table_F`).
    pub fn table_f(&mut self, channel: usize) -> Vec<f32> {
        (0..=CM_TABLE)
            .map(|i| {
                let x = self.clip.xmin
                    + (self.clip.xmax - self.clip.xmin) * i as f32 / CM_TABLE as f32;
                self.evaluate_channel(channel, x)
            })
            .collect()
    }

    /// 257-entry RGBA table (`table_RGBA`); alpha passes through.
    pub fn table_rgba(&mut self) -> Vec<[f32; 4]> {
        (0..=CM_TABLE)
            .map(|i| {
                let x = i as f32 / CM_TABLE as f32;
                let rgb = self.evaluate_rgb([x, x, x]);
                [rgb[0], rgb[1], rgb[2], x]
            })
            .collect()
    }

    pub fn equals(&self, other: &CurveMapping) -> bool {
        self.clip == other.clip
            && self.black == other.black
            && self.white == other.white
            && self.curves.len() == other.curves.len()
            && self
                .curves
                .iter()
                .zip(&other.curves)
                .all(|(a, b)| a.points == b.points)
    }
}

/// Rational filmic-like shoulder approximation.
fn filmic_like(x: f32) -> f32 {
    let x = x.max(0.0);
    x / (x + 0.6) * 1.6 / (1.0 + 0.0 * x)
}

/* ------------------------------------------------------------------ */
/* Histogram and scopes                                                */
/* ------------------------------------------------------------------ */

pub fn get_bin_float(f: f32) -> usize {
    // Upstream: truncate, then clamp the integer bin to [0, 255].
    (((f * 255.0) + 0.5) as i32).clamp(0, 255) as usize
}

#[derive(Clone, Debug)]
pub struct Histogram {
    pub channels: usize,
    pub x_resolution: usize,
    pub xmax: f32,
    pub ymax: f32,
    pub data_luma: Vec<f32>,
    pub data_r: Vec<f32>,
    pub data_g: Vec<f32>,
    pub data_b: Vec<f32>,
    pub data_a: Vec<f32>,
    /// Sample-line endpoints in normalized image coordinates.
    pub co: [[f32; 2]; 2],
}

impl Default for Histogram {
    fn default() -> Self {
        Self {
            channels: 3,
            x_resolution: 256,
            xmax: 1.0,
            ymax: 1.0,
            data_luma: vec![0.0; 256],
            data_r: vec![0.0; 256],
            data_g: vec![0.0; 256],
            data_b: vec![0.0; 256],
            data_a: vec![0.0; 256],
            co: [[0.0, 0.0], [1.0, 1.0]],
        }
    }
}

impl Histogram {
    /// Accumulate one scanline of RGBA float pixels into the bins.
    pub fn update_line(&mut self, pixels: &[[f32; 4]]) {
        for rgba in pixels {
            let luma = 0.2126 * rgba[0] + 0.7152 * rgba[1] + 0.0722 * rgba[2];
            self.data_luma[get_bin_float(luma)] += 1.0;
            self.data_r[get_bin_float(rgba[0])] += 1.0;
            self.data_g[get_bin_float(rgba[1])] += 1.0;
            self.data_b[get_bin_float(rgba[2])] += 1.0;
            self.data_a[get_bin_float(rgba[3])] += 1.0;
        }
    }

    pub fn clear(&mut self) {
        for data in [
            &mut self.data_luma,
            &mut self.data_r,
            &mut self.data_g,
            &mut self.data_b,
            &mut self.data_a,
        ] {
            data.iter_mut().for_each(|v| *v = 0.0);
        }
    }

    /// Normalize each channel by its own tallest bin, as upstream
    /// `BKE_scopes_update` does (divl/divr/divg/divb/diva separately):
    /// counts become proportional to that channel's max count.
    pub fn normalize(&mut self) {
        for data in [
            &mut self.data_luma,
            &mut self.data_r,
            &mut self.data_g,
            &mut self.data_b,
            &mut self.data_a,
        ] {
            let max = data.iter().fold(0.0f32, |a, &b| a.max(b));
            if max > 0.0 {
                data.iter_mut().for_each(|v| *v /= max);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveformMode {
    Rgb,
    RgbParade,
    Luma,
    YccJpeg,
    Ycc709,
    Ycc601,
}

#[derive(Clone, Debug, Default)]
pub struct Scopes {
    pub waveform_mode: Option<WaveformMode>,
    /// (x, value) sample points per waveform channel.
    pub waveform: [Vec<[f32; 2]>; 3],
    pub vectorscope: Vec<[f32; 2]>,
    pub histogram: Histogram,
    pub ok: bool,
}

impl Scopes {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.waveform = Default::default();
        self.vectorscope.clear();
        self.histogram.clear();
        self.ok = false;
    }

    /// Accumulate an image (row-major RGBA) into histogram, waveform and
    /// vectorscope samples.
    pub fn update(&mut self, pixels: &[[f32; 4]], width: usize, mode: WaveformMode) {
        self.clear();
        self.waveform_mode = Some(mode);
        if width == 0 {
            return;
        }
        for (i, rgba) in pixels.iter().enumerate() {
            let fx = (i % width) as f32 / width as f32;
            let luma = 0.2126 * rgba[0] + 0.7152 * rgba[1] + 0.0722 * rgba[2];
            match mode {
                WaveformMode::Rgb | WaveformMode::RgbParade => {
                    for c in 0..3 {
                        self.waveform[c].push([fx, rgba[c].min(1.0)]);
                    }
                }
                WaveformMode::Luma => {
                    self.waveform[0].push([fx, luma.min(1.0)]);
                }
                WaveformMode::YccJpeg | WaveformMode::Ycc709 | WaveformMode::Ycc601 => {
                    let ycc = rgb_to_ycc(*rgba, mode);
                    for c in 0..3 {
                        self.waveform[c].push([fx, ycc[c].min(1.0)]);
                    }
                }
            }
            // Vectorscope: Cb/Cr around the centre.
            let cb = (rgba[2] - luma) * 0.5389;
            let cr = (rgba[0] - luma) * 0.6350;
            self.vectorscope.push([cb, cr]);
        }
        for row in pixels.chunks(width) {
            self.histogram.update_line(row);
        }
        // Upstream BKE_scopes_update stores per-channel proportions.
        self.histogram.normalize();
        self.ok = true;
    }
}

fn rgb_to_ycc(rgba: [f32; 4], mode: WaveformMode) -> [f32; 3] {
    let (kr, kb) = match mode {
        WaveformMode::Ycc709 => (0.2126, 0.0722),
        _ => (0.299, 0.114),
    };
    let y = kr * rgba[0] + (1.0 - kr - kb) * rgba[1] + kb * rgba[2];
    let cb = 0.5 + (rgba[2] - y) / (2.0 * (1.0 - kb));
    let cr = 0.5 + (rgba[0] - y) / (2.0 * (1.0 - kr));
    [y, cb, cr]
}

/* ------------------------------------------------------------------ */
/* Color-managed settings                                              */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, PartialEq)]
pub struct ColorManagedDisplaySettings {
    pub display_device: String,
}

impl Default for ColorManagedDisplaySettings {
    fn default() -> Self {
        Self { display_device: "sRGB".into() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColorManagedViewSettings {
    pub view_transform: String,
    pub look: String,
    pub exposure: f32,
    pub gamma: f32,
    pub curve_mapping: Option<Box<CurveMapping>>,
}

impl Default for ColorManagedViewSettings {
    fn default() -> Self {
        Self {
            view_transform: "Standard".into(),
            look: "None".into(),
            exposure: 0.0,
            gamma: 1.0,
            curve_mapping: None,
        }
    }
}

impl ColorManagedViewSettings {
    pub fn free(&mut self) {
        self.curve_mapping = None;
    }

    /// Apply exposure/gamma and the optional curve mapping to a color.
    pub fn apply(&mut self, rgb: [f32; 3]) -> [f32; 3] {
        let gain = 2.0f32.powf(self.exposure);
        let mut out = [
            (rgb[0] * gain).max(0.0).powf(1.0 / self.gamma.max(f32::EPSILON)),
            (rgb[1] * gain).max(0.0).powf(1.0 / self.gamma.max(f32::EPSILON)),
            (rgb[2] * gain).max(0.0).powf(1.0 / self.gamma.max(f32::EPSILON)),
        ];
        if let Some(mapping) = &mut self.curve_mapping {
            out = mapping.evaluate_rgb(out);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_mapping() {
        let mut mapping = CurveMapping::new(CM_TOT, ClipRect::default());
        assert!(!mapping.rgba_does_something());
        assert!(mapping.is_map_identity(0));
        assert_eq!(mapping.evaluate_rgb([0.25, 0.5, 0.75]), [0.25, 0.5, 0.75]);
        assert_eq!(mapping.table_f(0).len(), CM_TABLE + 1);
    }

    #[test]
    fn presets_and_slope() {
        let mut map = CurveMap::default();
        map.reset(ClipRect::default(), Preset::Sharp, Slope::Positive);
        // Mirrored: starts at 0, ends at 1, monotonic increasing.
        assert_eq!(map.points.first().unwrap().y, 0.0);
        assert_eq!(map.points.last().unwrap().y, 1.0);
        let mut mapping = CurveMapping::new(1, ClipRect::default());
        mapping.curves[0].reset(ClipRect::default(), Preset::Gauss, Slope::Negative);
        mapping.changed_all();
        let mid = mapping.evaluate_channel(0, 0.5);
        assert!(mid > 0.9);
        assert!(mapping.evaluate_channel(0, 0.0) < 0.1);
    }

    #[test]
    fn insert_remove_points() {
        let mut map = CurveMap::default();
        let idx = map.insert(0.5, 0.25);
        assert_eq!(map.points.len(), 3);
        assert!(map.remove_point(idx));
        assert!(!map.remove_point(0)); // only two left
        map.points[0].selected = true;
        map.translate_selection([0.1, 0.0]);
        assert!((map.points[0].x - 0.1).abs() < 1e-6);
    }

    #[test]
    fn clip_extrapolate_wrap() {
        let mut mapping = CurveMapping::new(1, ClipRect::default());
        assert_eq!(mapping.evaluate_channel(0, 2.0), 1.0);
        mapping.extend_extrapolate = true;
        mapping.do_clip = false;
        mapping.changed_all();
        assert!(mapping.evaluate_channel(0, 2.0) > 1.5);
        mapping.extend_extrapolate = false;
        mapping.use_wrapping = true;
        mapping.do_clip = true;
        assert!((mapping.evaluate_channel(0, 1.25) - 0.25).abs() < 0.01);
    }

    #[test]
    fn black_white_remap() {
        let mut mapping = CurveMapping::new(CM_TOT, ClipRect::default());
        mapping.set_black_white([0.1, 0.1, 0.1], [0.9, 0.9, 0.9]);
        assert!(mapping.rgba_does_something());
        let out = mapping.evaluate_rgb([0.5, 0.5, 0.5]);
        assert!((out[0] - 0.5).abs() < 1e-4);
    }

    #[test]
    fn histogram_and_scopes() {
        let pixels = vec![[1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0, 1.0]];
        let mut scopes = Scopes::new();
        scopes.update(&pixels, 2, WaveformMode::Rgb);
        assert!(scopes.ok);
        assert_eq!(scopes.waveform[0].len(), 2);
        assert_eq!(scopes.histogram.data_r[255], 1.0);
        assert_eq!(scopes.histogram.data_r[0], 1.0);
        assert_eq!(get_bin_float(0.5), 128);
        scopes.histogram.normalize();
        assert_eq!(scopes.histogram.data_r[255], 1.0);
    }
}
