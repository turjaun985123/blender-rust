//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_curves.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! `CurvesGeometry`: offset-based multi-curve geometry (positions, radii,
//! cyclic flags, per-curve type/resolution, Bezier handles, NURBS data)
//! with evaluated-point generation for poly/Bezier/Catmull-Rom/NURBS,
//! tangents, normals, lengths and topology edits.
//! Omissions: generic attribute storage (named attributes beyond the
//! built-ins), surface UV / deform-vert attachment, blend IO, and the
//! basis-cache acceleration structure (evaluation is direct).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_curves.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1204;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vlen(a: Vec3) -> f32 { (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l == 0.0 { a } else { vscale(a, 1.0/l) } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum HandleType { Free = 0, Auto = 1, Vector = 2, Align = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum KnotsMode { Normal = 0, Endpoint = 1, Bezier = 2, EndpointBezier = 3, Custom = 4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum NormalMode { ZUp = 0, Minimum = 1, Free = 2 }

#[derive(Clone, Debug, PartialEq)]
pub struct CurvesGeometry {
    /// Curve start offsets, length curves+1, last = points count.
    pub offsets: Vec<i32>,
    pub positions: Vec<Vec3>,
    pub radius: Vec<f32>,
    pub tilt: Vec<f32>,
    pub handle_left: Vec<Vec3>,
    pub handle_right: Vec<Vec3>,
    pub handle_type_left: Vec<HandleType>,
    pub handle_type_right: Vec<HandleType>,
    pub nurbs_weight: Vec<f32>,
    pub curve_types: Vec<CurveType>,
    pub cyclic: Vec<bool>,
    pub resolution: Vec<i32>,
    pub normal_mode: Vec<NormalMode>,
    pub nurbs_order: Vec<i8>,
    pub nurbs_knots_mode: Vec<KnotsMode>,
    pub material_index: Vec<i32>,
    pub dirty_positions: bool,
    pub dirty_topology: bool,
    pub dirty_normals: bool,
}
impl Default for CurvesGeometry { fn default() -> Self { Self::new() } }
impl CurvesGeometry {
    pub fn new() -> Self {
        Self { offsets: vec![0], positions: Vec::new(), radius: Vec::new(),
               tilt: Vec::new(), handle_left: Vec::new(), handle_right: Vec::new(),
               handle_type_left: Vec::new(), handle_type_right: Vec::new(),
               nurbs_weight: Vec::new(), curve_types: Vec::new(), cyclic: Vec::new(),
               resolution: Vec::new(), normal_mode: Vec::new(), nurbs_order: Vec::new(),
               nurbs_knots_mode: Vec::new(), material_index: Vec::new(),
               dirty_positions: false, dirty_topology: false, dirty_normals: false }
    }
    /// Single poly curve from points (`curves_new_nomain_single` shape).
    pub fn single(points: Vec<Vec3>, kind: CurveType, cyclic: bool) -> Self {
        let mut g = Self::new();
        g.add_curve(points, kind, cyclic);
        g
    }
    pub fn add_curve(&mut self, points: Vec<Vec3>, kind: CurveType, cyclic: bool) {
        let n = points.len();
        self.positions.extend(&points);
        self.radius.extend(std::iter::repeat(0.01).take(n));
        self.tilt.extend(std::iter::repeat(0.0).take(n));
        self.handle_left.extend(&points);
        self.handle_right.extend(&points);
        self.handle_type_left.extend(std::iter::repeat(HandleType::Auto).take(n));
        self.handle_type_right.extend(std::iter::repeat(HandleType::Auto).take(n));
        self.nurbs_weight.extend(std::iter::repeat(1.0).take(n));
        self.offsets.push(self.positions.len() as i32);
        self.curve_types.push(kind);
        self.cyclic.push(cyclic);
        self.resolution.push(12);
        self.normal_mode.push(NormalMode::Minimum);
        self.nurbs_order.push(4);
        self.nurbs_knots_mode.push(KnotsMode::Endpoint);
        self.material_index.push(0);
        self.tag_topology_changed();
    }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn curves_num(&self) -> usize { self.curve_types.len() }
    pub fn is_empty(&self) -> bool { self.positions.is_empty() }
    pub fn points_range(&self, curve: usize) -> std::ops::Range<usize> {
        self.offsets[curve] as usize..self.offsets[curve+1] as usize
    }
    pub fn segments_num(&self, curve: usize) -> usize {
        let n = self.points_range(curve).len();
        if n < 2 { 0 } else if self.cyclic[curve] { n } else { n - 1 }
    }
    pub fn has_curve_with_type(&self, kind: CurveType) -> bool {
        self.curve_types.contains(&kind)
    }
    pub fn is_single_type(&self, kind: CurveType) -> bool {
        !self.curve_types.is_empty() && self.curve_types.iter().all(|t| *t == kind)
    }
    pub fn curve_type_counts(&self) -> [usize; 4] {
        let mut counts = [0; 4];
        for t in &self.curve_types { counts[*t as usize] += 1; }
        counts
    }
    pub fn point_to_curve_map(&self) -> Vec<i32> {
        let mut map = vec![0; self.points_num()];
        for curve in 0..self.curves_num() {
            for i in self.points_range(curve) { map[i] = curve as i32; }
        }
        map
    }
    pub fn indices_for_curve_type(&self, kind: CurveType) -> Vec<usize> {
        self.curve_types.iter().enumerate()
            .filter(|(_, t)| **t == kind).map(|(i, _)| i).collect()
    }
    pub fn tag_positions_changed(&mut self) { self.dirty_positions = true; self.dirty_normals = true; }
    pub fn tag_topology_changed(&mut self) { self.dirty_topology = true; self.dirty_normals = true; }
    pub fn tag_normals_changed(&mut self) { self.dirty_normals = true; }
    pub fn translate(&mut self, offset: Vec3) {
        for p in self.positions.iter_mut()
            .chain(self.handle_left.iter_mut()).chain(self.handle_right.iter_mut()) {
            *p = vadd(*p, offset);
        }
        self.tag_positions_changed();
    }
    pub fn bounds_min_max(&self) -> Option<(Vec3, Vec3)> {
        let first = *self.positions.first()?;
        let (mut lo, mut hi) = (first, first);
        for p in &self.positions { for i in 0..3 {
            lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]);
        } }
        Some((lo, hi))
    }
    pub fn material_index_max(&self) -> i32 {
        self.material_index.iter().max().copied().unwrap_or(0)
    }
    pub fn has_cyclic_curve(&self) -> bool { self.cyclic.iter().any(|c| *c) }

    fn point_at(&self, curve: usize, index: i32) -> Vec3 {
        let range = self.points_range(curve);
        let n = range.len() as i32;
        let i = if self.cyclic[curve] { index.rem_euclid(n) }
            else { index.clamp(0, n - 1) };
        self.positions[range.start + i as usize]
    }

    /// Auto handles: direction from neighbours, length 1/3 of the
    /// shorter adjacent segment (Blender's auto-handle rule shape).
    pub fn calculate_bezier_auto_handles(&mut self) {
        for curve in 0..self.curves_num() {
            if self.curve_types[curve] != CurveType::Bezier { continue; }
            let range = self.points_range(curve);
            for i in range.clone() {
                let local = (i - range.start) as i32;
                let prev = self.point_at(curve, local - 1);
                let next = self.point_at(curve, local + 1);
                let pos = self.positions[i];
                let dir = vnorm(vsub(next, prev));
                let len_prev = vlen(vsub(pos, prev)) / 3.0;
                let len_next = vlen(vsub(next, pos)) / 3.0;
                if self.handle_type_left[i] == HandleType::Auto {
                    self.handle_left[i] = vsub(pos, vscale(dir, len_prev));
                }
                if self.handle_type_right[i] == HandleType::Auto {
                    self.handle_right[i] = vadd(pos, vscale(dir, len_next));
                }
                if self.handle_type_left[i] == HandleType::Vector {
                    self.handle_left[i] = vadd(pos, vscale(vsub(prev, pos), 1.0/3.0));
                }
                if self.handle_type_right[i] == HandleType::Vector {
                    self.handle_right[i] = vadd(pos, vscale(vsub(next, pos), 1.0/3.0));
                }
            }
        }
    }
    pub fn segment_is_vector(&self, curve: usize, segment: usize) -> bool {
        let range = self.points_range(curve);
        let a = range.start + segment;
        let b = range.start + (segment + 1) % range.len().max(1);
        self.handle_type_right[a] == HandleType::Vector
            && self.handle_type_left[b] == HandleType::Vector
    }
    pub fn point_is_sharp(&self, index: usize) -> bool {
        matches!(self.handle_type_left[index], HandleType::Free | HandleType::Vector)
            || matches!(self.handle_type_right[index], HandleType::Free | HandleType::Vector)
    }

    /// Evaluated points of one curve at its resolution.
    pub fn evaluated_positions_curve(&self, curve: usize) -> Vec<Vec3> {
        let range = self.points_range(curve);
        let n = range.len();
        if n == 0 { return Vec::new(); }
        if n == 1 { return vec![self.positions[range.start]]; }
        let res = self.resolution[curve].max(1) as usize;
        let segments = self.segments_num(curve);
        let mut out = Vec::new();
        for seg in 0..segments {
            let a = range.start + seg;
            let b = range.start + (seg + 1) % n;
            let steps = match self.curve_types[curve] {
                CurveType::Poly => 1,
                _ => res,
            };
            for s in 0..steps {
                let t = s as f32 / steps as f32;
                out.push(self.evaluate_segment(curve, seg, a, b, t));
            }
        }
        if !self.cyclic[curve] { out.push(self.positions[range.end - 1]); }
        out
    }
    fn evaluate_segment(&self, curve: usize, seg: usize, a: usize, b: usize, t: f32) -> Vec3 {
        match self.curve_types[curve] {
            CurveType::Poly => self.positions[a],
            CurveType::Bezier => {
                let (p0, p1, p2, p3) = (self.positions[a], self.handle_right[a],
                                        self.handle_left[b], self.positions[b]);
                let u = 1.0 - t;
                vadd(vadd(vscale(p0, u*u*u), vscale(p1, 3.0*u*u*t)),
                     vadd(vscale(p2, 3.0*u*t*t), vscale(p3, t*t*t)))
            }
            CurveType::CatmullRom => {
                let p0 = self.point_at(curve, seg as i32 - 1);
                let p1 = self.positions[a];
                let p2 = self.positions[b];
                let p3 = self.point_at(curve, seg as i32 + 2);
                let (t2, t3) = (t*t, t*t*t);
                vscale(vadd(vadd(vscale(p1, 2.0),
                                 vscale(vsub(p2, p0), t)),
                            vadd(vscale(vadd(vsub(vscale(p0, 2.0), vscale(p1, 5.0)),
                                             vadd(vscale(p2, 4.0), vscale(p3, -1.0))), t2),
                                 vscale(vadd(vsub(vscale(p1, 3.0), p0),
                                             vsub(p3, vscale(p2, 3.0))), t3))), 0.5)
            }
            CurveType::Nurbs => self.evaluate_nurbs(curve, seg, t),
        }
    }
    fn knots(&self, curve: usize) -> Vec<f32> {
        let n = self.points_range(curve).len();
        let order = (self.nurbs_order[curve] as usize).clamp(2, n.max(2));
        let degree = order - 1;
        let total = n + order;
        match self.nurbs_knots_mode[curve] {
            KnotsMode::Endpoint | KnotsMode::EndpointBezier => {
                (0..total).map(|i| {
                    if i < order { 0.0 }
                    else if i >= n { (n - degree) as f32 }
                    else { (i - degree) as f32 }
                }).collect()
            }
            _ => (0..total).map(|i| i as f32).collect(),
        }
    }
    fn evaluate_nurbs(&self, curve: usize, seg: usize, t: f32) -> Vec3 {
        // De Boor over the whole curve, parameterized by segment.
        let range = self.points_range(curve);
        let n = range.len();
        let order = (self.nurbs_order[curve] as usize).clamp(2, n);
        let degree = order - 1;
        let knots = self.knots(curve);
        let u_min = knots[degree];
        let u_max = knots[n];
        let segments = self.segments_num(curve).max(1) as f32;
        let u = u_min + (u_max - u_min) * ((seg as f32 + t) / segments);
        let u = u.min(u_max - f32::EPSILON).max(u_min);
        let mut k = degree;
        while k + 1 < n && knots[k + 1] <= u { k += 1; }
        let mut d: Vec<Vec3> = (0..=degree).map(|j| {
            let i = range.start + (k - degree + j).min(n - 1);
            vscale(self.positions[i], self.nurbs_weight[i])
        }).collect();
        let mut w: Vec<f32> = (0..=degree).map(|j| {
            self.nurbs_weight[range.start + (k - degree + j).min(n - 1)]
        }).collect();
        for r in 1..=degree {
            for j in (r..=degree).rev() {
                let i = k - degree + j;
                let denom = knots[i + degree - r + 1] - knots[i];
                let alpha = if denom == 0.0 { 0.0 } else { (u - knots[i]) / denom };
                d[j] = vadd(vscale(d[j-1], 1.0 - alpha), vscale(d[j], alpha));
                w[j] = w[j-1] * (1.0 - alpha) + w[j] * alpha;
            }
        }
        if w[degree] == 0.0 { d[degree] } else { vscale(d[degree], 1.0 / w[degree]) }
    }
    pub fn evaluated_positions(&self) -> Vec<Vec3> {
        (0..self.curves_num()).flat_map(|c| self.evaluated_positions_curve(c)).collect()
    }
    pub fn evaluated_offsets(&self) -> Vec<i32> {
        let mut out = vec![0];
        for c in 0..self.curves_num() {
            out.push(out.last().unwrap() + self.evaluated_positions_curve(c).len() as i32);
        }
        out
    }
    pub fn evaluated_lengths_curve(&self, curve: usize) -> Vec<f32> {
        let pts = self.evaluated_positions_curve(curve);
        let mut lengths = Vec::with_capacity(pts.len());
        let mut total = 0.0;
        for i in 0..pts.len() {
            if i > 0 { total += vlen(vsub(pts[i], pts[i-1])); }
            lengths.push(total);
        }
        lengths
    }
    pub fn evaluated_tangents_curve(&self, curve: usize) -> Vec<Vec3> {
        let pts = self.evaluated_positions_curve(curve);
        (0..pts.len()).map(|i| {
            let prev = pts[i.saturating_sub(1)];
            let next = pts[(i + 1).min(pts.len() - 1)];
            vnorm(vsub(next, prev))
        }).collect()
    }
    /// Parallel-transport (minimum twist) or Z-up normals.
    pub fn evaluated_normals_curve(&self, curve: usize) -> Vec<Vec3> {
        let tangents = self.evaluated_tangents_curve(curve);
        if tangents.is_empty() { return Vec::new(); }
        let mut normals = Vec::with_capacity(tangents.len());
        let mut normal = {
            let t = tangents[0];
            let seed = if t[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
            vnorm(vcross(seed, t))
        };
        for (i, t) in tangents.iter().enumerate() {
            if self.normal_mode[curve] == NormalMode::ZUp {
                let n = vcross([0.0, 0.0, 1.0], *t);
                normal = if vlen(n) < 1e-6 { normal } else { vnorm(n) };
            } else if i > 0 {
                // Project previous normal onto plane perpendicular to tangent.
                let d = normal[0]*t[0] + normal[1]*t[1] + normal[2]*t[2];
                let projected = vsub(normal, vscale(*t, d));
                if vlen(projected) > 1e-6 { normal = vnorm(projected); }
            }
            normals.push(normal);
        }
        normals
    }
    /// Interpolate a point-domain value to evaluated points (linear
    /// between segment endpoints), `interpolate_to_evaluated` shape.
    pub fn interpolate_to_evaluated(&self, values: &[f32]) -> Vec<f32> {
        let mut out = Vec::new();
        for curve in 0..self.curves_num() {
            let range = self.points_range(curve);
            let n = range.len();
            if n == 0 { continue; }
            let res = self.resolution[curve].max(1) as usize;
            for seg in 0..self.segments_num(curve) {
                let a = values[range.start + seg];
                let b = values[range.start + (seg + 1) % n];
                let steps = if self.curve_types[curve] == CurveType::Poly { 1 } else { res };
                for s in 0..steps {
                    out.push(a + (b - a) * (s as f32 / steps as f32));
                }
            }
            if !self.cyclic[curve] { out.push(values[range.end - 1]); }
        }
        out
    }

    pub fn remove_curves(&mut self, keep: &[bool]) {
        let mut new = Self::new();
        for curve in 0..self.curves_num() {
            if !keep.get(curve).copied().unwrap_or(false) { continue; }
            let range = self.points_range(curve);
            let start = new.positions.len();
            new.positions.extend_from_slice(&self.positions[range.clone()]);
            new.radius.extend_from_slice(&self.radius[range.clone()]);
            new.tilt.extend_from_slice(&self.tilt[range.clone()]);
            new.handle_left.extend_from_slice(&self.handle_left[range.clone()]);
            new.handle_right.extend_from_slice(&self.handle_right[range.clone()]);
            new.handle_type_left.extend_from_slice(&self.handle_type_left[range.clone()]);
            new.handle_type_right.extend_from_slice(&self.handle_type_right[range.clone()]);
            new.nurbs_weight.extend_from_slice(&self.nurbs_weight[range]);
            let _ = start;
            new.offsets.push(new.positions.len() as i32);
            new.curve_types.push(self.curve_types[curve]);
            new.cyclic.push(self.cyclic[curve]);
            new.resolution.push(self.resolution[curve]);
            new.normal_mode.push(self.normal_mode[curve]);
            new.nurbs_order.push(self.nurbs_order[curve]);
            new.nurbs_knots_mode.push(self.nurbs_knots_mode[curve]);
            new.material_index.push(self.material_index[curve]);
        }
        *self = new;
        self.tag_topology_changed();
    }
    pub fn reverse_curves(&mut self, selection: &[bool]) {
        for curve in 0..self.curves_num() {
            if !selection.get(curve).copied().unwrap_or(false) { continue; }
            let range = self.points_range(curve);
            self.positions[range.clone()].reverse();
            self.radius[range.clone()].reverse();
            self.tilt[range.clone()].reverse();
            self.handle_left[range.clone()].reverse();
            self.handle_right[range.clone()].reverse();
            for i in range.clone() {
                std::mem::swap(&mut self.handle_left[i], &mut self.handle_right[i]);
            }
            self.handle_type_left[range.clone()].reverse();
            self.handle_type_right[range].reverse();
        }
        self.tag_topology_changed();
    }
    pub fn is_valid(&self) -> bool {
        self.offsets.len() == self.curves_num() + 1
            && self.offsets.last().copied().unwrap_or(0) as usize == self.points_num()
            && self.radius.len() == self.points_num()
            && self.offsets.windows(2).all(|w| w[1] >= w[0])
    }
    pub fn count_memory(&self) -> usize {
        self.positions.len() * std::mem::size_of::<Vec3>() * 3
            + self.radius.len() * 4 * 3
            + self.offsets.len() * 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evaluated_curves() {
        let mut g = CurvesGeometry::single(
            vec![[0.0,0.0,0.0],[1.0,1.0,0.0],[2.0,0.0,0.0]], CurveType::Bezier, false);
        g.resolution[0] = 4;
        g.calculate_bezier_auto_handles();
        let pts = g.evaluated_positions_curve(0);
        assert_eq!(pts.len(), 2 * 4 + 1);
        assert_eq!(pts[0], [0.0,0.0,0.0]);
        assert_eq!(*pts.last().unwrap(), [2.0,0.0,0.0]);
        let lengths = g.evaluated_lengths_curve(0);
        assert!(*lengths.last().unwrap() > 2.0);
        assert_eq!(g.evaluated_normals_curve(0).len(), pts.len());
        assert!(g.is_valid());
        g.add_curve(vec![[0.0;3],[1.0,0.0,0.0]], CurveType::Poly, false);
        assert_eq!(g.curve_type_counts(), [0, 1, 1, 0]);
        g.remove_curves(&[true, false]);
        assert_eq!(g.curves_num(), 1);
    }
    #[test]
    fn nurbs_line() {
        let mut g = CurvesGeometry::single(
            vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[2.0,0.0,0.0],[3.0,0.0,0.0]],
            CurveType::Nurbs, false);
        g.resolution[0] = 2;
        let pts = g.evaluated_positions_curve(0);
        assert!(pts.iter().all(|p| p[1].abs() < 1e-5 && p[0] >= -1e-5 && p[0] <= 3.0 + 1e-5));
    }
}
