//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_displist.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Display lists: evaluated curve/surface geometry as polylines and
//! filled faces (`DispList`), with taper/bevel radius computation and
//! bounds. Omission: modifier-stack evaluation producing the lists.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_displist.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 110;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
fn vlen(a: Vec3) -> f32 { (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt() }
fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispListType { Verts, Edges, Faces, Surf }
#[derive(Clone, Debug, PartialEq)]
pub struct DispList {
    pub kind: DispListType,
    pub verts: Vec<Vec3>,
    /// Per-vertex radius (bevel) values.
    pub radius: Vec<f32>,
    pub faces: Vec<[u32; 4]>,
    pub parts: usize,
    pub nr: usize,
    pub cyclic: bool,
    pub material_index: i32,
}
impl DispList {
    pub fn new_polyline(points: Vec<Vec3>, cyclic: bool) -> Self {
        let nr = points.len();
        Self { kind: DispListType::Edges, radius: vec![1.0; nr], verts: points,
               faces: Vec::new(), parts: 1, nr, cyclic, material_index: 0 }
    }
    pub fn minmax(&self) -> Option<(Vec3, Vec3)> {
        let first = *self.verts.first()?;
        let (mut lo, mut hi) = (first, first);
        for p in &self.verts { for i in 0..3 {
            lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]);
        } }
        Some((lo, hi))
    }
    pub fn length(&self) -> f32 {
        let mut total: f32 = self.verts.windows(2)
            .map(|w| vlen(vsub(w[1], w[0]))).sum();
        if self.cyclic && self.verts.len() > 2 {
            total += vlen(vsub(self.verts[0], *self.verts.last().unwrap()));
        }
        total
    }
    /// Fill a closed polyline with a triangle fan (`BKE_displist_fill`
    /// for the simple convex case).
    pub fn fill(&mut self) {
        if self.verts.len() < 3 { return; }
        self.kind = DispListType::Faces;
        self.faces = (1..self.verts.len() as u32 - 1)
            .map(|i| [0, i, i + 1, i + 1]).collect();
    }
    /// Surface index of grid point (u, v).
    pub fn surfindex_get(&self, u: usize, v: usize, width: usize) -> usize {
        v * width + u
    }
    /// Build quad faces for a surface grid.
    pub fn make_surface_faces(&mut self, width: usize, height: usize,
                              cyclic_u: bool, cyclic_v: bool) {
        self.kind = DispListType::Surf;
        let u_segments = if cyclic_u { width } else { width.saturating_sub(1) };
        let v_segments = if cyclic_v { height } else { height.saturating_sub(1) };
        for v in 0..v_segments {
            for u in 0..u_segments {
                let a = (v * width + u) as u32;
                let b = (v * width + (u + 1) % width) as u32;
                let c = (((v + 1) % height) * width + (u + 1) % width) as u32;
                let d = (((v + 1) % height) * width + u) as u32;
                self.faces.push([a, b, c, d]);
            }
        }
    }
}

/// Taper factors along a curve from a taper object profile sampled at
/// normalized positions (`BKE_displist_calc_taper` shape).
pub fn calc_taper(profile: &[(f32, f32)], count: usize) -> Vec<f32> {
    if profile.is_empty() || count == 0 { return vec![1.0; count]; }
    (0..count).map(|i| {
        let t = if count == 1 { 0.0 } else { i as f32 / (count - 1) as f32 };
        let mut sorted = profile.to_vec();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        if t <= sorted[0].0 { return sorted[0].1; }
        if t >= sorted.last().unwrap().0 { return sorted.last().unwrap().1; }
        let seg = sorted.windows(2).position(|w| t >= w[0].0 && t <= w[1].0).unwrap_or(0);
        let (a, b) = (sorted[seg], sorted[seg + 1]);
        let local = (t - a.0) / (b.0 - a.0).max(f32::EPSILON);
        a.1 + (b.1 - a.1) * local
    }).collect()
}

pub fn displist_find<'a>(lists: &'a [DispList], kind: DispListType) -> Option<&'a DispList> {
    lists.iter().find(|l| l.kind == kind)
}
pub fn displist_minmax(lists: &[DispList]) -> Option<(Vec3, Vec3)> {
    let mut result: Option<(Vec3, Vec3)> = None;
    for list in lists {
        if let Some((lo, hi)) = list.minmax() {
            result = Some(match result {
                None => (lo, hi),
                Some((mut rlo, mut rhi)) => {
                    for i in 0..3 { rlo[i] = rlo[i].min(lo[i]); rhi[i] = rhi[i].max(hi[i]); }
                    (rlo, rhi)
                }
            });
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn displist() {
        let mut dl = DispList::new_polyline(
            vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]], true);
        assert_eq!(dl.length(), 4.0);
        dl.fill();
        assert_eq!(dl.faces.len(), 2);
        assert_eq!(calc_taper(&[(0.0, 0.0), (1.0, 2.0)], 3), vec![0.0, 1.0, 2.0]);
        let mut surf = DispList::new_polyline(vec![[0.0;3]; 9], false);
        surf.make_surface_faces(3, 3, false, false);
        assert_eq!(surf.faces.len(), 4);
    }
}
