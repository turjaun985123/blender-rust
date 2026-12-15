//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_curveprofile.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! `CurveProfile`: the 2D profile curve used by bevels (mesh bevel,
/// curve bevel) — control points with handles, a baked length table,
/// and evaluation by arc-length portion.
/// Omission: blend IO and ID-property registration.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_curveprofile.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 186;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveProfilePoint {
    pub x: f32,
    pub y: f32,
    pub handle_type: i16,
    pub selected: bool,
}
impl CurveProfilePoint {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y, handle_type: 0, selected: false }
    }
}
pub const PROFILE_TABLE_SIZE: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub struct CurveProfile {
    pub points: Vec<CurveProfilePoint>,
    pub active: usize,
    pub table: Vec<[f32; 2]>,
    pub table_lengths: Vec<f32>,
    pub total_length: f32,
    pub changed: bool,
}
impl Default for CurveProfile { fn default() -> Self { Self::set_defaults() } }
impl CurveProfile {
    /// Default quarter-arc-ish profile from (1,0) to (0,1).
    pub fn set_defaults() -> Self {
        let mut p = Self { points: vec![CurveProfilePoint::new(1.0, 0.0),
                                        CurveProfilePoint::new(0.0, 1.0)],
                           active: 0, table: Vec::new(), table_lengths: Vec::new(),
                           total_length: 0.0, changed: true };
        p.update();
        p
    }
    pub fn reset(&mut self) { *self = Self::set_defaults(); }
    pub fn equals(&self, other: &Self) -> bool { self.points == other.points }
    pub fn copy_data(&self) -> Self { self.clone() }
    pub fn insert(&mut self, x: f32, y: f32) -> usize {
        // Insert after the nearest segment start to keep ordering sane.
        let mut best = self.points.len().saturating_sub(1);
        let mut best_dist = f32::INFINITY;
        for i in 0..self.points.len().saturating_sub(1) {
            let (a, b) = (self.points[i], self.points[i+1]);
            let d = point_segment_distance([x, y], [a.x, a.y], [b.x, b.y]);
            if d < best_dist { best_dist = d; best = i; }
        }
        self.points.insert(best + 1, CurveProfilePoint::new(x, y));
        self.active = best + 1;
        self.changed = true;
        self.active
    }
    pub fn remove_point(&mut self, index: usize) -> bool {
        if self.points.len() <= 2 || index >= self.points.len() { return false; }
        self.points.remove(index);
        self.active = self.active.min(self.points.len() - 1);
        self.changed = true;
        true
    }
    pub fn remove_by_flag(&mut self, selected_only: bool) -> usize {
        let before = self.points.len();
        if selected_only && self.points.iter().filter(|p| !p.selected).count() >= 2 {
            self.points.retain(|p| !p.selected);
        }
        self.changed = true;
        before - self.points.len()
    }
    pub fn move_point(&mut self, index: usize, x: f32, y: f32) -> bool {
        match self.points.get_mut(index) {
            Some(p) => { p.x = x; p.y = y; self.changed = true; true }
            None => false,
        }
    }
    pub fn translate_selection(&mut self, dx: f32, dy: f32) {
        for p in self.points.iter_mut().filter(|p| p.selected) {
            p.x += dx; p.y += dy;
        }
        self.changed = true;
    }
    pub fn reverse(&mut self) {
        self.points.reverse();
        self.changed = true;
    }
    pub fn activate_nearest_point(&mut self, x: f32, y: f32) -> Option<usize> {
        let idx = self.points.iter().enumerate()
            .min_by(|a, b| {
                let da = (a.1.x-x).powi(2) + (a.1.y-y).powi(2);
                let db = (b.1.x-x).powi(2) + (b.1.y-y).powi(2);
                da.total_cmp(&db)
            }).map(|(i, _)| i)?;
        self.active = idx;
        Some(idx)
    }
    pub fn active_get(&self) -> Option<&CurveProfilePoint> { self.points.get(self.active) }
    pub fn active_location_get(&self) -> Option<[f32; 2]> {
        self.active_get().map(|p| [p.x, p.y])
    }
    /// Bake the sampled table (Catmull-Rom through control points) and
    /// cumulative lengths (`BKE_curveprofile_init`/`update`).
    pub fn update(&mut self) {
        self.table.clear();
        self.table_lengths.clear();
        if self.points.len() < 2 { self.total_length = 0.0; return; }
        let segments = self.points.len() - 1;
        for i in 0..PROFILE_TABLE_SIZE {
            let t = i as f32 / (PROFILE_TABLE_SIZE - 1) as f32 * segments as f32;
            let seg = (t.floor() as usize).min(segments - 1);
            let local = t - seg as f32;
            let p = |idx: i32| -> [f32; 2] {
                let clamped = idx.clamp(0, self.points.len() as i32 - 1) as usize;
                [self.points[clamped].x, self.points[clamped].y]
            };
            self.table.push(catmull_rom_2d(p(seg as i32 - 1), p(seg as i32),
                                           p(seg as i32 + 1), p(seg as i32 + 2), local));
        }
        let mut total = 0.0;
        for i in 0..self.table.len() {
            if i > 0 {
                let (a, b) = (self.table[i-1], self.table[i]);
                total += ((b[0]-a[0]).powi(2) + (b[1]-a[1]).powi(2)).sqrt();
            }
            self.table_lengths.push(total);
        }
        self.total_length = total;
        self.changed = false;
    }
    pub fn table_size(&self) -> usize { self.table.len() }
    /// Point at arc-length portion 0..1 along the profile.
    pub fn evaluate_length_portion(&self, portion: f32) -> [f32; 2] {
        if self.table.is_empty() { return [0.0, 0.0]; }
        let target = portion.clamp(0.0, 1.0) * self.total_length;
        let idx = self.table_lengths.iter()
            .position(|l| *l >= target).unwrap_or(self.table.len() - 1);
        if idx == 0 { return self.table[0]; }
        let (l0, l1) = (self.table_lengths[idx-1], self.table_lengths[idx]);
        let t = if l1 > l0 { (target - l0) / (l1 - l0) } else { 0.0 };
        let (a, b) = (self.table[idx-1], self.table[idx]);
        [a[0] + (b[0]-a[0]) * t, a[1] + (b[1]-a[1]) * t]
    }
}
fn catmull_rom_2d(p0: [f32;2], p1: [f32;2], p2: [f32;2], p3: [f32;2], t: f32) -> [f32;2] {
    let (t2, t3) = (t*t, t*t*t);
    [0, 1].map(|i| 0.5 * (2.0*p1[i] + (p2[i]-p0[i])*t
        + (2.0*p0[i]-5.0*p1[i]+4.0*p2[i]-p3[i])*t2
        + (3.0*p1[i]-p0[i]-3.0*p2[i]+p3[i])*t3))
}
fn point_segment_distance(p: [f32;2], a: [f32;2], b: [f32;2]) -> f32 {
    let ab = [b[0]-a[0], b[1]-a[1]];
    let denom = ab[0]*ab[0] + ab[1]*ab[1];
    let t = if denom == 0.0 { 0.0 }
        else { (((p[0]-a[0])*ab[0] + (p[1]-a[1])*ab[1]) / denom).clamp(0.0, 1.0) };
    let closest = [a[0] + ab[0]*t, a[1] + ab[1]*t];
    ((p[0]-closest[0]).powi(2) + (p[1]-closest[1]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile() {
        let mut p = CurveProfile::set_defaults();
        assert_eq!(p.table_size(), PROFILE_TABLE_SIZE);
        assert!(p.total_length > 1.0);
        let start = p.evaluate_length_portion(0.0);
        let end = p.evaluate_length_portion(1.0);
        assert!((start[0]-1.0).abs() < 0.01 && (end[1]-1.0).abs() < 0.01);
        p.insert(0.7, 0.7);
        assert_eq!(p.points.len(), 3);
        p.update();
        assert!(p.remove_point(1));
        p.reverse();
        assert_eq!(p.points[0].y, 1.0);
    }
}
