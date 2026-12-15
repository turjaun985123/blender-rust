//! View-map construction pipeline: initial feature edges, 2D intersection
//! detection, cusp detection, proscenium culling and ray-cast visibility
//! (quantitative invisibility) in its several accuracy flavours.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewMapBuilder.cpp";
pub const ORIGINAL_LINES: u32 = 2578;
pub const STATUS: &str = "written-partial: sweep-line replaced by pairwise segment intersection; occluder grid is a uniform bbox grid; adaptive/cumulative visibility share the ray-cast core with different sampling";
pub type Vec3 = [f64; 3];
pub const SILHOUETTE: u16 = 1 << 0;
pub const BORDER: u16 = 1 << 1;
pub const CREASE: u16 = 1 << 2;
pub const CUSP: u16 = 1 << 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibilityAlgo { RayCasting, RayCastingFast, RayCastingVeryFast,
    CulledAdaptiveTraditional, AdaptiveTraditional,
    CulledAdaptiveCumulative, AdaptiveCumulative }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntersectionAlgo { SweepLine }

#[derive(Clone, Debug, PartialEq)]
pub struct SVertex { pub point3d: Vec3, pub point2d: Vec3, pub id: (i32, i32),
    pub nature: u16, pub shape_id: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct FEdge { pub a: usize, pub b: usize, pub id: (i32, i32), pub nature: u16,
    pub next: Option<usize>, pub prev: Option<usize>, pub view_edge: Option<usize>,
    pub qi: i32, pub invisibility: i32, pub occluder_face: Option<usize> }
#[derive(Clone, Debug, PartialEq)]
pub struct ViewEdge { pub fedge_a: Option<usize>, pub fedge_b: Option<usize>,
    pub nature: u16, pub qi: i32, pub shape_id: i32 }
#[derive(Clone, Debug, Default)]
pub struct ViewMap { pub svertices: Vec<SVertex>, pub fedges: Vec<FEdge>,
    pub vedges: Vec<ViewEdge>, pub t_vertices: Vec<(usize, usize)> }
/// Occluding triangle (stand-in for a winged-edge face in the grid).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Occluder { pub v: [Vec3; 3], pub face_id: usize, pub shape_id: i32 }

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: Vec3) -> f64 { dot(a, a).sqrt() }
pub fn distance2d(a: Vec3, b: Vec3) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}
/// Ordering used to sort embedded vertices (x, then y).
pub fn less_svertex2d(a: &SVertex, b: &SVertex) -> bool {
    a.point2d[0] < b.point2d[0]
        || (a.point2d[0] == b.point2d[0] && a.point2d[1] < b.point2d[1])
}

/// Uniform grid over the scene bbox holding occluder indices per cell.
#[derive(Clone, Debug)]
pub struct Grid { pub min: Vec3, pub max: Vec3, pub cells: [usize; 3],
    pub buckets: Vec<Vec<usize>>, pub occluders: Vec<Occluder> }
impl Grid {
    pub fn build(occluders: Vec<Occluder>, bbox: (Vec3, Vec3), scene_num_faces: u32) -> Self {
        let extent = sub(bbox.1, bbox.0);
        let target = ((scene_num_faces.max(1) as f64).cbrt()).ceil().max(1.0);
        let cells = [0, 1, 2].map(|i| {
            if extent[i] > 0.0 { target as usize } else { 1 }
        });
        let mut grid = Self { min: bbox.0, max: bbox.1, cells,
            buckets: vec![Vec::new(); cells[0] * cells[1] * cells[2]], occluders };
        for idx in 0..grid.occluders.len() {
            let o = grid.occluders[idx];
            let lo = [0, 1, 2].map(|i| o.v.iter().map(|p| p[i]).fold(f64::MAX, f64::min));
            let hi = [0, 1, 2].map(|i| o.v.iter().map(|p| p[i]).fold(f64::MIN, f64::max));
            let (c0, c1) = (grid.cell_of(lo), grid.cell_of(hi));
            for x in c0[0]..=c1[0] { for y in c0[1]..=c1[1] { for z in c0[2]..=c1[2] {
                let b = grid.bucket_index(x, y, z);
                grid.buckets[b].push(idx);
            } } }
        }
        grid
    }
    fn cell_of(&self, p: Vec3) -> [usize; 3] {
        [0, 1, 2].map(|i| {
            let e = self.max[i] - self.min[i];
            if e <= 0.0 { 0 } else {
                (((p[i] - self.min[i]) / e) * self.cells[i] as f64)
                    .floor().clamp(0.0, (self.cells[i] - 1) as f64) as usize
            }
        })
    }
    fn bucket_index(&self, x: usize, y: usize, z: usize) -> usize {
        (x * self.cells[1] + y) * self.cells[2] + z
    }
    /// Candidate occluders near a point (its cell), deduplicated by caller.
    pub fn candidates_at(&self, p: Vec3) -> &[usize] {
        let c = self.cell_of(p);
        &self.buckets[self.bucket_index(c[0], c[1], c[2])]
    }
}

/// Ray/triangle hit distance (Möller–Trumbore), if in front of the origin.
pub fn ray_triangle(origin: Vec3, dir: Vec3, tri: [Vec3; 3]) -> Option<f64> {
    let e1 = sub(tri[1], tri[0]); let e2 = sub(tri[2], tri[0]);
    let p = cross(dir, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 { return None; }
    let inv = 1.0 / det;
    let tvec = sub(origin, tri[0]);
    let u = dot(tvec, p) * inv;
    if !(0.0..=1.0).contains(&u) { return None; }
    let q = cross(tvec, e1);
    let v = dot(dir, q) * inv;
    if v < 0.0 || u + v > 1.0 { return None; }
    let t = dot(e2, q) * inv;
    if t > 1e-9 { Some(t) } else { None }
}

#[derive(Clone, Debug)]
pub struct ViewMapBuilder {
    pub viewpoint: Vec3, pub orthographic: bool, pub enable_qi: bool,
    pub epsilon: f64, pub current_id: i32, pub current_f_id: i32,
    pub current_svertex_id: i32, pub grid: Option<Grid>, pub progress: f64,
}
impl Default for ViewMapBuilder {
    fn default() -> Self { Self { viewpoint: [0.0; 3], orthographic: false,
        enable_qi: true, epsilon: 1e-6, current_id: 1, current_f_id: 0,
        current_svertex_id: 0, grid: None, progress: 0.0 } }
}
impl ViewMapBuilder {
    pub fn build_grid(&mut self, occluders: Vec<Occluder>, bbox: (Vec3, Vec3),
        scene_num_faces: u32) {
        self.grid = Some(Grid::build(occluders, bbox, scene_num_faces));
    }
    /// Group chained feature edges into view edges (one per chain head).
    pub fn compute_initial_view_edges(&mut self, vm: &mut ViewMap) {
        vm.vedges.clear();
        for i in 0..vm.fedges.len() {
            if vm.fedges[i].prev.is_some() { continue; }
            let mut last = i;
            let mut guard = 0;
            while let Some(n) = vm.fedges[last].next {
                last = n; guard += 1;
                if guard > vm.fedges.len() { break; }
            }
            let ve = vm.vedges.len();
            let (nature, qi) = (vm.fedges[i].nature, vm.fedges[i].qi);
            let shape_id = vm.svertices[vm.fedges[i].a].shape_id;
            vm.vedges.push(ViewEdge { fedge_a: Some(i), fedge_b: Some(last),
                nature, qi, shape_id });
            let mut cur = Some(i);
            while let Some(c) = cur {
                vm.fedges[c].view_edge = Some(ve);
                if c == last { break; }
                cur = vm.fedges[c].next;
            }
        }
    }
    /// 2D segment crossing parameters (t on ab, u on cd), if they cross
    /// strictly inside both segments (beyond `epsilon` of the ends).
    pub fn segment_intersection(a: Vec3, b: Vec3, c: Vec3, d: Vec3,
        epsilon: f64) -> Option<(f64, f64)> {
        let (r, s) = (sub(b, a), sub(d, c));
        let denom = r[0] * s[1] - r[1] * s[0];
        if denom.abs() < 1e-12 { return None; }
        let qp = sub(c, a);
        let t = (qp[0] * s[1] - qp[1] * s[0]) / denom;
        let u = (qp[0] * r[1] - qp[1] * r[0]) / denom;
        if t > epsilon && t < 1.0 - epsilon && u > epsilon && u < 1.0 - epsilon {
            Some((t, u))
        } else { None }
    }
    /// Find crossings between feature edges, splitting both at a new
    /// T-vertex pair. Returns the number of intersections created.
    pub fn compute_intersections(&mut self, vm: &mut ViewMap, _algo: IntersectionAlgo,
        epsilon: f64) -> usize {
        let n = vm.fedges.len();
        let mut splits: Vec<(usize, f64, usize, f64)> = Vec::new();
        for i in 0..n {
            for j in (i + 1)..n {
                let (e1, e2) = (&vm.fedges[i], &vm.fedges[j]);
                if [e1.a, e1.b].contains(&e2.a) || [e1.a, e1.b].contains(&e2.b) { continue; }
                let (a, b) = (vm.svertices[e1.a].point2d, vm.svertices[e1.b].point2d);
                let (c, d) = (vm.svertices[e2.a].point2d, vm.svertices[e2.b].point2d);
                if let Some((t, u)) = Self::segment_intersection(a, b, c, d, epsilon) {
                    splits.push((i, t, j, u));
                }
            }
        }
        let count = splits.len();
        for (i, t, j, u) in splits {
            let front = self.split_edge_at(vm, i, t);
            let back = self.split_edge_at(vm, j, u);
            vm.t_vertices.push((front, back));
        }
        count
    }
    /// Split feature edge `e` at parameter `t`; returns the new vertex.
    fn split_edge_at(&mut self, vm: &mut ViewMap, e: usize, t: f64) -> usize {
        let old = vm.fedges[e].clone();
        let (va, vb) = (vm.svertices[old.a].clone(), vm.svertices[old.b].clone());
        let lerp = |a: Vec3, b: Vec3| add(a, scale(sub(b, a), t));
        let vi = vm.svertices.len();
        self.current_svertex_id += 1;
        vm.svertices.push(SVertex { point3d: lerp(va.point3d, vb.point3d),
            point2d: lerp(va.point2d, vb.point2d),
            id: (old.id.0, old.id.1 + 1), nature: va.nature, shape_id: va.shape_id });
        let new_e = vm.fedges.len();
        vm.fedges.push(FEdge { a: vi, prev: Some(e), ..old.clone() });
        vm.fedges[e].b = vi;
        vm.fedges[e].next = Some(new_e);
        vi
    }
    /// Mark cusp vertices: sharp direction reversals along a chain.
    pub fn detect_cusps(&self, vm: &mut ViewMap) {
        for i in 0..vm.fedges.len() {
            if let Some(next) = vm.fedges[i].next {
                let v = vm.fedges[i].b;
                let d1 = sub(vm.svertices[v].point2d, vm.svertices[vm.fedges[i].a].point2d);
                let d2 = sub(vm.svertices[vm.fedges[next].b].point2d, vm.svertices[v].point2d);
                let (n1, n2) = (norm(d1), norm(d2));
                if n1 > 0.0 && n2 > 0.0 && dot(d1, d2) / (n1 * n2) < -0.5 {
                    vm.svertices[v].nature |= CUSP;
                }
            }
        }
    }
    pub fn compute_cusps(&self, vm: &mut ViewMap) { self.detect_cusps(vm); }
    fn inside_proscenium(p: [f64; 4], point: Vec3) -> bool {
        point[0] >= p[0] && point[0] <= p[1] && point[1] >= p[2] && point[1] <= p[3]
    }
    /// Drop view edges entirely outside the view proscenium.
    pub fn cull_view_edges(&self, vm: &mut ViewMap, view_proscenium: [f64; 4],
        _occluder_proscenium: [f64; 4]) {
        let keep: Vec<bool> = vm.vedges.iter().map(|ve| {
            let mut cur = ve.fedge_a;
            let mut inside = false;
            while let Some(fe) = cur {
                let e = &vm.fedges[fe];
                if Self::inside_proscenium(view_proscenium, vm.svertices[e.a].point2d)
                    || Self::inside_proscenium(view_proscenium, vm.svertices[e.b].point2d) {
                    inside = true; break;
                }
                if Some(fe) == ve.fedge_b { break; }
                cur = e.next;
            }
            inside
        }).collect();
        let mut idx = 0;
        vm.vedges.retain(|_| { let k = keep[idx]; idx += 1; k });
    }
    /// Occluders between the viewpoint and `point`: count + nearest face.
    pub fn find_occludee(&self, point: Vec3, epsilon: f64) -> (i32, Option<usize>) {
        let Some(grid) = &self.grid else { return (0, None) };
        let dir = sub(point, self.viewpoint);
        let dist = norm(dir);
        if dist < epsilon { return (0, None); }
        let dir = scale(dir, 1.0 / dist);
        let mut count = 0;
        let mut nearest: Option<(f64, usize)> = None;
        let mut seen = std::collections::HashSet::new();
        for &oi in grid.candidates_at(point) {
            if !seen.insert(oi) { continue; }
            let occ = &grid.occluders[oi];
            if let Some(t) = ray_triangle(self.viewpoint, dir, occ.v) {
                if t < dist - epsilon {
                    count += 1;
                    if nearest.is_none_or(|(nt, _)| t < nt) {
                        nearest = Some((t, occ.face_id));
                    }
                }
            }
        }
        (count, nearest.map(|(_, f)| f))
    }
    /// Visibility of one feature edge at `samples` points along it.
    pub fn compute_visibility(&mut self, vm: &mut ViewMap, fe: usize,
        epsilon: f64, samples: usize) -> i32 {
        let e = vm.fedges[fe].clone();
        let (a, b) = (vm.svertices[e.a].point3d, vm.svertices[e.b].point3d);
        let mut worst = 0;
        let mut occluder = None;
        for s in 0..samples.max(1) {
            let t = if samples <= 1 { 0.5 } else { s as f64 / (samples - 1) as f64 };
            // Nudge off the endpoints so the edge's own faces don't count.
            let t = 0.05 + 0.9 * t;
            let p = add(a, scale(sub(b, a), t));
            let (qi, occ) = self.find_occludee(p, epsilon);
            if qi > worst { worst = qi; occluder = occ; }
        }
        vm.fedges[fe].qi = worst;
        vm.fedges[fe].invisibility = worst;
        vm.fedges[fe].occluder_face = occluder;
        worst
    }
    pub fn compute_edges_visibility(&mut self, vm: &mut ViewMap, algo: VisibilityAlgo,
        epsilon: f64) {
        if !self.enable_qi { return; }
        // Sample counts mirror the accuracy ladder of the upstream flavours.
        let samples = match algo {
            VisibilityAlgo::RayCastingVeryFast => 1,
            VisibilityAlgo::RayCastingFast => 2,
            VisibilityAlgo::RayCasting => 3,
            VisibilityAlgo::AdaptiveTraditional
            | VisibilityAlgo::CulledAdaptiveTraditional => 5,
            VisibilityAlgo::AdaptiveCumulative
            | VisibilityAlgo::CulledAdaptiveCumulative => 5,
        };
        for fe in 0..vm.fedges.len() {
            self.compute_visibility(vm, fe, epsilon, samples);
        }
        // Propagate to view edges (worst qi along the chain).
        for ve in 0..vm.vedges.len() {
            let mut cur = vm.vedges[ve].fedge_a;
            let mut worst = 0;
            while let Some(fe) = cur {
                worst = worst.max(vm.fedges[fe].qi);
                if Some(fe) == vm.vedges[ve].fedge_b { break; }
                cur = vm.fedges[fe].next;
            }
            vm.vedges[ve].qi = worst;
        }
        self.progress = 1.0;
    }
    /// Full pipeline over pre-built feature edges + occluders.
    pub fn build_view_map(&mut self, mut vm: ViewMap, occluders: Vec<Occluder>,
        algo: VisibilityAlgo, epsilon: f64, bbox: (Vec3, Vec3),
        scene_num_faces: u32) -> ViewMap {
        self.epsilon = epsilon;
        self.build_grid(occluders, bbox, scene_num_faces);
        self.compute_intersections(&mut vm, IntersectionAlgo::SweepLine, epsilon);
        self.compute_initial_view_edges(&mut vm);
        self.compute_cusps(&mut vm);
        self.compute_edges_visibility(&mut vm, algo, epsilon);
        vm
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sv(x: f64, y: f64, z: f64) -> SVertex {
        SVertex { point3d: [x, y, z], point2d: [x, y, z], id: (0, 0), nature: 1, shape_id: 0 }
    }
    fn fe(a: usize, b: usize) -> FEdge {
        FEdge { a, b, id: (0, 0), nature: SILHOUETTE, next: None, prev: None,
            view_edge: None, qi: 0, invisibility: 0, occluder_face: None }
    }
    #[test]
    fn crossing_edges_split_at_t_vertex() {
        let mut vm = ViewMap::default();
        vm.svertices = vec![sv(0.0, 0.0, 0.0), sv(2.0, 2.0, 0.0),
            sv(0.0, 2.0, 1.0), sv(2.0, 0.0, 1.0)];
        vm.fedges = vec![fe(0, 1), fe(2, 3)];
        let mut b = ViewMapBuilder::default();
        assert_eq!(b.compute_intersections(&mut vm, IntersectionAlgo::SweepLine, 1e-6), 1);
        assert_eq!(vm.t_vertices.len(), 1);
        assert_eq!(vm.fedges.len(), 4);
        let (front, _) = vm.t_vertices[0];
        assert!((vm.svertices[front].point2d[0] - 1.0).abs() < 1e-9);
    }
    #[test]
    fn occluded_edge_gets_positive_qi() {
        let mut vm = ViewMap::default();
        vm.svertices = vec![sv(-1.0, 0.0, 10.0), sv(1.0, 0.0, 10.0)];
        vm.fedges = vec![fe(0, 1)];
        // Wall between viewpoint (origin) and the edge.
        let wall = Occluder { v: [[-2.0, -2.0, 5.0], [2.0, -2.0, 5.0], [0.0, 2.0, 5.0]],
            face_id: 9, shape_id: 1 };
        let mut b = ViewMapBuilder::default();
        let vm = b.build_view_map(vm, vec![wall], VisibilityAlgo::RayCasting, 1e-6,
            ([-2.0, -2.0, 0.0], [2.0, 2.0, 10.0]), 1);
        assert_eq!(vm.vedges.len(), 1);
        assert!(vm.fedges[0].qi >= 1);
        assert_eq!(vm.fedges[0].occluder_face, Some(9));
    }
    #[test]
    fn cull_and_cusp() {
        let mut vm = ViewMap::default();
        vm.svertices = vec![sv(0.0, 0.0, 0.0), sv(1.0, 0.0, 0.0), sv(0.1, 0.0, 0.0),
            sv(100.0, 100.0, 0.0), sv(101.0, 100.0, 0.0)];
        let mut e0 = fe(0, 1); e0.next = Some(1);
        let mut e1 = fe(1, 2); e1.prev = Some(0);
        vm.fedges = vec![e0, e1, fe(3, 4)];
        let mut b = ViewMapBuilder::default();
        b.compute_initial_view_edges(&mut vm);
        assert_eq!(vm.vedges.len(), 2);
        b.detect_cusps(&mut vm);
        assert!(vm.svertices[1].nature & CUSP != 0);
        b.cull_view_edges(&mut vm, [-1.0, 2.0, -1.0, 1.0], [0.0; 4]);
        assert_eq!(vm.vedges.len(), 1);
    }
}
