//! LevelsetGrid implementation (MantaFlow `levelset.cpp`, generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code;
//! fast marching is a Dijkstra eikonal solve here, surface extraction is
//! marching tetrahedra instead of upstream's marching-cubes tables.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/levelset.cpp";
pub const ORIGINAL_LINES: u32 = 1075;
pub const STATUS: &str = "written-partial: FastMarch heap classes \
    (InitFmIn/Out, SetUninitialized kernels), velTransport during reinit, \
    marching-cubes edge/tri tables in createMesh not ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn volume(&self) -> usize {
        self.x.max(0) as usize * self.y.max(0) as usize * self.z.max(0) as usize
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
pub mod cell_type {
    pub const FLUID: i32 = 1; pub const OBSTACLE: i32 = 2; pub const EMPTY: i32 = 4;
}
const NEIGHBORS: [(i32, i32, i32); 6] =
    [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)];
#[derive(Clone, Debug)]
pub struct LevelsetGrid { pub size: Vec3i, pub data: Vec<Real>, pub show: bool }
impl LevelsetGrid {
    pub fn new(size: Vec3i, show: bool) -> Self {
        Self { size, data: vec![0.5; size.volume()], show }
    }
    pub fn from_data(size: Vec3i, data: Vec<Real>, show: bool) -> Self {
        assert_eq!(data.len(), size.volume());
        Self { size, data, show }
    }
    pub fn is_3d(&self) -> bool { self.size.z > 1 }
    pub fn idx(&self, i: i32, j: i32, k: i32) -> usize {
        let k = if self.is_3d() { k } else { 0 };
        (k * self.size.y + j) as usize * self.size.x as usize + i as usize
    }
    pub fn get(&self, i: i32, j: i32, k: i32) -> Real { self.data[self.idx(i, j, k)] }
    pub fn set(&mut self, i: i32, j: i32, k: i32, v: Real) {
        let n = self.idx(i, j, k); self.data[n] = v;
    }
    fn in_bounds(&self, p: Vec3i) -> bool {
        p.x >= 0 && p.y >= 0 && p.z >= 0 && p.x < self.size.x
            && p.y < self.size.y && p.z < self.size.z
    }
    pub fn invalid_time_value() -> Real { 1.0e10 }
    /// KnJoin: union = pointwise minimum.
    pub fn join(&mut self, other: &Self) {
        for (d, o) in self.data.iter_mut().zip(&other.data) { *d = d.min(*o); }
    }
    /// KnSubtract: max(phi, -other), skipping `subtract_type` flagged cells.
    pub fn subtract(&mut self, other: &Self, flags: Option<&[i32]>,
                    subtract_type: i32) {
        for (n, (d, o)) in self.data.iter_mut().zip(&other.data).enumerate() {
            if subtract_type != 0
                && flags.map_or(false, |f| f[n] & subtract_type != 0) { continue; }
            *d = d.max(-*o);
        }
    }
    pub fn init_from_flags(&mut self, flags: &[i32], ignore_walls: bool) {
        for (d, f) in self.data.iter_mut().zip(flags) {
            *d = if f & cell_type::FLUID != 0
                || (ignore_walls && f & cell_type::OBSTACLE != 0) { -0.5 } else { 0.5 };
        }
    }
    /// Rebuild a signed distance field from the current sign pattern
    /// (upstream reinitMarching/doReinitMarch): interface cells seed the
    /// eikonal solve with sub-cell distances from linear interpolation,
    /// then Dijkstra propagation fills |phi| up to `max_time`; obstacle
    /// cells (unless ignore_walls) stay outside. Unreached cells get
    /// +/-max_time (upstream: invalid time, clamped by callers).
    pub fn reinit_marching(&mut self, flags: &[i32], max_time: Real,
                           ignore_walls: bool, correct_outer_layer: bool,
                           obstacle_type: i32) {
        let s = self.size;
        let old = self.data.clone();
        let sign = |n: usize| -> Real {
            if !ignore_walls && flags.get(n).map_or(false, |f| f & obstacle_type != 0) {
                1.0
            } else if old[n] < 0.0 { -1.0 } else { 1.0 }
        };
        // Seed distance: fraction to the zero crossing toward the closest
        // opposite-sign neighbour (InitFmIn/InitFmOut interface init).
        let mut dist = vec![Self::invalid_time_value(); old.len()];
        let mut heap = std::collections::BinaryHeap::new();
        for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
            let n = self.idx(i, j, k);
            let mut seed: Option<Real> = None;
            for (dx, dy, dz) in NEIGHBORS {
                let q = Vec3i::new(i + dx, j + dy, k + dz);
                if !self.in_bounds(q) { continue; }
                let m = self.idx(q.x, q.y, q.z);
                if sign(n) != sign(m) {
                    let a = old[n].abs(); let b = old[m].abs();
                    let frac = if a + b > 1e-12 { a / (a + b) } else { 0.5 };
                    seed = Some(seed.map_or(frac, |v: Real| v.min(frac)));
                }
            }
            if let Some(d) = seed {
                dist[n] = d;
                heap.push(HeapEntry { dist: d, idx: n });
            }
        } } }
        // Eikonal propagation: |grad phi| = 1 via upwind differences.
        while let Some(e) = heap.pop() {
            if e.dist > dist[e.idx] + 1e-9 || e.dist > max_time { continue; }
            let p = self.unidx(e.idx);
            for (dx, dy, dz) in NEIGHBORS {
                let q = Vec3i::new(p.x + dx, p.y + dy, p.z + dz);
                if !self.in_bounds(q) { continue; }
                let m = self.idx(q.x, q.y, q.z);
                let cand = eikonal_update(&dist, self, q);
                if cand < dist[m] - 1e-9 && cand <= max_time {
                    dist[m] = cand;
                    heap.push(HeapEntry { dist: cand, idx: m });
                }
            }
        }
        for n in 0..old.len() {
            let d = if dist[n] >= Self::invalid_time_value() * 0.5 {
                max_time
            } else { dist[n].min(max_time) };
            self.data[n] = sign(n) * d;
        }
        if correct_outer_layer {
            // Keep the outermost layer clearly outside so domain walls
            // never read as fluid surface.
            for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
                if i == 0 || j == 0 || i == s.x - 1 || j == s.y - 1
                    || (self.is_3d() && (k == 0 || k == s.z - 1)) {
                    let n = self.idx(i, j, k);
                    if self.data[n] < 0.5 { self.data[n] = 0.5; }
                }
            } } }
        }
    }
    fn unidx(&self, n: usize) -> Vec3i {
        let sx = self.size.x.max(1) as usize;
        let sy = self.size.y.max(1) as usize;
        Vec3i::new((n % sx) as i32, ((n / sx) % sy) as i32,
                   (n / (sx * sy)) as i32)
    }
    /// floodFill: flood same-sign region from the boundary; enclosed
    /// cells are set to `value` (sign must match the enclosed side).
    pub fn flood_fill(&mut self, value: Real, outside: bool, boundary_width: i32) {
        debug_assert!(if outside { value < 0.0 } else { value >= 0.0 });
        let reached = self.reachable(outside, boundary_width);
        for (n, d) in self.data.iter_mut().enumerate() {
            if !reached[n] { *d = value; }
        }
    }
    /// fillHoles (deprecated upstream): enclosed positive pockets whose
    /// flood depth is within max_depth become -0.5.
    pub fn fill_holes(&mut self, max_depth: i32, boundary_width: i32) {
        if max_depth <= 0 { return; }
        let reached = self.reachable(true, boundary_width);
        // Depth = BFS layers from the reached region into the pocket.
        let mut depth = vec![i32::MAX; self.data.len()];
        let mut queue: std::collections::VecDeque<usize> = Default::default();
        for n in 0..self.data.len() {
            if reached[n] { depth[n] = 0; queue.push_back(n); }
        }
        while let Some(n) = queue.pop_front() {
            let p = self.unidx(n);
            for (dx, dy, dz) in NEIGHBORS {
                let q = Vec3i::new(p.x + dx, p.y + dy, p.z + dz);
                if !self.in_bounds(q) { continue; }
                let m = self.idx(q.x, q.y, q.z);
                if depth[m] == i32::MAX {
                    depth[m] = depth[n] + 1; queue.push_back(m);
                }
            }
        }
        for n in 0..self.data.len() {
            if self.data[n] >= 0.0 && !reached[n] && depth[n] <= max_depth {
                self.data[n] = -0.5;
            }
        }
    }
    fn reachable(&self, positive: bool, bw: i32) -> Vec<bool> {
        let s = self.size;
        let mut seen = vec![false; self.data.len()];
        let mut stack = Vec::new();
        for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
            let edge = i < bw || j < bw || i >= s.x - bw || j >= s.y - bw
                || (self.is_3d() && (k < bw || k >= s.z - bw));
            let n = self.idx(i, j, k);
            if edge && (self.data[n] >= 0.0) == positive {
                seen[n] = true; stack.push(Vec3i::new(i, j, k));
            }
        } } }
        while let Some(p) = stack.pop() {
            for (dx, dy, dz) in NEIGHBORS {
                let q = Vec3i::new(p.x + dx, p.y + dy, p.z + dz);
                if !self.in_bounds(q) { continue; }
                let n = self.idx(q.x, q.y, q.z);
                if !seen[n] && (self.data[n] >= 0.0) == positive {
                    seen[n] = true; stack.push(q);
                }
            }
        }
        seen
    }
    /// createMesh: isosurface at phi=0 (upstream iso 1e-4 after sign flip)
    /// via marching tetrahedra; returns (vertices, triangles).
    pub fn create_mesh(&self) -> (Vec<Vec3>, Vec<[usize; 3]>) {
        let s = self.size;
        let mut verts: Vec<Vec3> = Vec::new();
        let mut tris: Vec<[usize; 3]> = Vec::new();
        if !self.is_3d() { return (verts, tris); }
        // Cube corners and the 6 tetrahedra around the main diagonal.
        let corner = [(0,0,0),(1,0,0),(1,1,0),(0,1,0),
                      (0,0,1),(1,0,1),(1,1,1),(0,1,1)];
        let tets = [[0,1,2,6],[0,2,3,6],[0,3,7,6],
                    [0,7,4,6],[0,4,5,6],[0,5,1,6]];
        for k in 0..s.z - 1 { for j in 0..s.y - 1 { for i in 0..s.x - 1 {
            let pos: Vec<Vec3> = corner.iter().map(|(dx, dy, dz)| Vec3 {
                x: (i + dx) as Real, y: (j + dy) as Real, z: (k + dz) as Real,
            }).collect();
            let val: Vec<Real> = corner.iter()
                .map(|(dx, dy, dz)| self.get(i + dx, j + dy, k + dz)).collect();
            if val.iter().any(|v| v.abs() >= Self::invalid_time_value() * 0.5) {
                continue;
            }
            for tet in tets {
                march_tet(&pos, &val, tet, &mut verts, &mut tris);
            }
        } } }
        (verts, tris)
    }
}
#[derive(Clone, Copy, PartialEq)]
struct HeapEntry { dist: Real, idx: usize }
impl Eq for HeapEntry {}
impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for HeapEntry { // reversed: BinaryHeap is a max-heap
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.dist.partial_cmp(&self.dist).unwrap_or(std::cmp::Ordering::Equal)
    }
}
/// Upwind eikonal update from the smallest neighbour distance per axis.
fn eikonal_update(dist: &[Real], g: &LevelsetGrid, q: Vec3i) -> Real {
    let mut axes: Vec<Real> = Vec::new();
    for axis in 0..3 {
        let mut best = Real::MAX;
        for dir in [-1i32, 1] {
            let mut p = q;
            match axis { 0 => p.x += dir, 1 => p.y += dir, _ => p.z += dir }
            if g.in_bounds(p) { best = best.min(dist[g.idx(p.x, p.y, p.z)]); }
        }
        if best < Real::MAX * 0.5 { axes.push(best); }
    }
    axes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    // Solve sum max(d - a_i, 0)^2 = 1 incrementally.
    let mut d = axes.first().copied().unwrap_or(Real::MAX) + 1.0;
    for n in 1..=axes.len() {
        let sum: Real = axes[..n].iter().sum();
        let sumsq: Real = axes[..n].iter().map(|a| a * a).sum();
        let disc = sum * sum - n as Real * (sumsq - 1.0);
        if disc < 0.0 { break; }
        let cand = (sum + disc.sqrt()) / n as Real;
        if n == axes.len() || cand <= axes[n] { d = cand; break; }
        d = cand;
    }
    d
}
fn march_tet(pos: &[Vec3], val: &[Real], tet: [usize; 4],
             verts: &mut Vec<Vec3>, tris: &mut Vec<[usize; 3]>) {
    let inside: Vec<usize> = tet.iter().cloned().filter(|c| val[*c] < 0.0).collect();
    let outside: Vec<usize> = tet.iter().cloned().filter(|c| val[*c] >= 0.0).collect();
    if inside.is_empty() || outside.is_empty() { return; }
    let cut = |verts: &mut Vec<Vec3>, a: usize, b: usize| -> usize {
        let t = val[a] / (val[a] - val[b]);
        verts.push(Vec3 { x: pos[a].x + t * (pos[b].x - pos[a].x),
                          y: pos[a].y + t * (pos[b].y - pos[a].y),
                          z: pos[a].z + t * (pos[b].z - pos[a].z) });
        verts.len() - 1
    };
    if inside.len() == 1 {
        let a = inside[0];
        let tri = [cut(verts, a, outside[0]), cut(verts, a, outside[1]),
                   cut(verts, a, outside[2])];
        tris.push(tri);
    } else if inside.len() == 3 {
        let a = outside[0];
        let tri = [cut(verts, a, inside[0]), cut(verts, a, inside[2]),
                   cut(verts, a, inside[1])];
        tris.push(tri);
    } else {
        let (a, b) = (inside[0], inside[1]);
        let (c, d) = (outside[0], outside[1]);
        let p = [cut(verts, a, c), cut(verts, a, d),
                 cut(verts, b, d), cut(verts, b, c)];
        tris.push([p[0], p[1], p[2]]);
        tris.push([p[0], p[2], p[3]]);
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn reinit_and_mesh() {
        let mut g = LevelsetGrid::new(Vec3i::new(9, 9, 9), true);
        for k in 0..9 { for j in 0..9 { for i in 0..9 {
            let d = ((i-4) as Real).powi(2) + ((j-4) as Real).powi(2)
                + ((k-4) as Real).powi(2);
            g.set(i, j, k, if d < 6.25 { -0.5 } else { 0.5 });
        } } }
        let flags = vec![cell_type::EMPTY; g.data.len()];
        g.reinit_marching(&flags, 4.0, false, false, cell_type::OBSTACLE);
        assert!(g.get(4, 4, 4) < -1.5);          // deep inside
        assert!(g.get(0, 0, 0) > 2.0);           // far outside
        assert!(g.get(4, 4, 1).abs() < 1.0);     // near surface
        let (verts, tris) = g.create_mesh();
        assert!(!verts.is_empty() && tris.len() > 20);
    }
    #[test] fn flood_fill_pocket() {
        let mut g = LevelsetGrid::new(Vec3i::new(7, 7, 1), true);
        g.data.iter_mut().for_each(|d| *d = 0.5);
        for j in 2..5 { for i in 2..5 { g.set(i, j, 0, -0.5); } }
        g.set(3, 3, 0, 0.5); // enclosed positive pocket
        g.flood_fill(-0.5, true, 1);
        assert_eq!(g.get(3, 3, 0), -0.5);
        assert_eq!(g.get(0, 0, 0), 0.5);
    } }
