//! Fast marching implementation (`fastmarch.cpp`): eikonal distance
//! update, heap-driven march, and the simple extrapolation entry points
//! (`extrapolateLsSimple`, `extrapolateVec3Simple`, `extrapolateMACSimple`).
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fastmarch.cpp";
pub const ORIGINAL_LINES: u32 = 1276;
pub const STATUS: &str =
    "written-partial: extrapolateMACFromWeight and getNormal-based MAC \
     boundary weighting unported; generated Python wrappers unported";
use std::cmp::Ordering;
use std::collections::BinaryHeap;
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn volume(&self) -> usize {
        (self.x.max(0) as usize) * (self.y.max(0) as usize) * (self.z.max(0) as usize)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
}
impl std::ops::Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
}
/// Dense scalar grid the marcher reads/writes (level set `phi`).
#[derive(Clone, Debug)]
pub struct GridReal { pub size: Vec3i, pub data: Vec<Real> }
impl GridReal {
    pub fn new(size: Vec3i, fill: Real) -> Self {
        Self { size, data: vec![fill; size.volume()] }
    }
    pub fn lin_idx(&self, p: Vec3i) -> Option<usize> {
        if p.x < 0 || p.y < 0 || p.z < 0 || p.x >= self.size.x
            || p.y >= self.size.y || p.z >= self.size.z { return None; }
        Some((p.z as usize * self.size.y as usize + p.y as usize)
            * self.size.x as usize + p.x as usize)
    }
    pub fn get(&self, p: Vec3i) -> Option<Real> {
        self.lin_idx(p).map(|i| self.data[i])
    }
    pub fn set(&mut self, p: Vec3i, v: Real) {
        if let Some(i) = self.lin_idx(p) { self.data[i] = v; }
    }
}
#[derive(Clone, Debug)]
pub struct GridVec3 { pub size: Vec3i, pub data: Vec<Vec3> }
impl GridVec3 {
    pub fn new(size: Vec3i) -> Self {
        Self { size, data: vec![Vec3::default(); size.volume()] }
    }
    pub fn lin_idx(&self, p: Vec3i) -> Option<usize> {
        if p.x < 0 || p.y < 0 || p.z < 0 || p.x >= self.size.x
            || p.y >= self.size.y || p.z >= self.size.z { return None; }
        Some((p.z as usize * self.size.y as usize + p.y as usize)
            * self.size.x as usize + p.x as usize)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct HeapEntry { dist: Real, pos: Vec3i }
impl Eq for HeapEntry {}
impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) }
}
impl Ord for HeapEntry {
    fn cmp(&self, o: &Self) -> Ordering {
        o.dist.partial_cmp(&self.dist).unwrap_or(Ordering::Equal)
    }
}
const DIRS: [(i32, i32, i32); 6] =
    [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)];
/// Eikonal update (upstream `calculateDistance`/`calcWeights` core):
/// solve sum over axes of max(d - a_axis, 0)^2 = 1 for the smallest
/// accepted neighbour value `a_axis` per axis. Returns `None` when no
/// axis contributes.
pub fn eikonal_update(axis_min: [Option<Real>; 3]) -> Option<Real> {
    let mut a: Vec<Real> = axis_min.iter().filter_map(|&v| v).collect();
    if a.is_empty() { return None; }
    a.sort_by(|x, y| x.partial_cmp(y).unwrap_or(Ordering::Equal));
    let (mut sum, mut sumsq) = (0.0f32, 0.0f32);
    for (i, &v) in a.iter().enumerate() {
        sum += v;
        sumsq += v * v;
        let n = (i + 1) as Real;
        let disc = sum * sum - n * (sumsq - 1.0);
        if disc < 0.0 { continue; }
        let d = (sum + disc.sqrt()) / n;
        if i + 1 == a.len() || d <= a[i + 1] { return Some(d); }
    }
    Some(a[0] + 1.0)
}
/// One marching pass. `known` cells seed the front with their `phi`
/// values; cells with `phi` sign matching `inside` are (re)computed up
/// to `max_dist` from the interface. Returns accepted-cell count.
/// Upstream: `FastMarch::performMarching` + `addToList`.
pub fn perform_marching(phi: &mut GridReal, known: &[bool], inside: bool,
                        max_dist: Real) -> usize {
    let size = phi.size;
    let n = size.volume();
    let sign: Real = if inside { -1.0 } else { 1.0 };
    let mut accepted = vec![false; n];
    let mut heap = BinaryHeap::new();
    let idx = |p: Vec3i| phi.lin_idx(p);
    for z in 0..size.z { for y in 0..size.y { for x in 0..size.x {
        let p = Vec3i::new(x, y, z);
        let i = idx(p).unwrap();
        if known.get(i).copied().unwrap_or(false) {
            accepted[i] = true;
        }
    }}}
    // Seed neighbours of known cells.
    for z in 0..size.z { for y in 0..size.y { for x in 0..size.x {
        let p = Vec3i::new(x, y, z);
        let i = idx(p).unwrap();
        if accepted[i] { continue; }
        if DIRS.iter().any(|&(dx, dy, dz)| {
            idx(Vec3i::new(x + dx, y + dy, z + dz))
                .map(|j| accepted[j]).unwrap_or(false)
        }) {
            if let Some(d) = tentative(phi, &accepted, p, sign) {
                phi.data[i] = d;
                heap.push(HeapEntry { dist: d.abs(), pos: p });
            }
        }
    }}}
    let mut count = 0usize;
    while let Some(e) = heap.pop() {
        let i = match idx(e.pos) { Some(i) => i, None => continue };
        if accepted[i] || e.dist > max_dist { continue; }
        if (phi.data[i].abs() - e.dist).abs() > 1e-6 { continue; }
        accepted[i] = true;
        count += 1;
        for &(dx, dy, dz) in &DIRS {
            let q = Vec3i::new(e.pos.x + dx, e.pos.y + dy, e.pos.z + dz);
            let j = match idx(q) { Some(j) => j, None => continue };
            if accepted[j] { continue; }
            if let Some(d) = tentative(phi, &accepted, q, sign) {
                if d.abs() < phi.data[j].abs() || phi.data[j] * sign <= 0.0 {
                    phi.data[j] = d;
                    heap.push(HeapEntry { dist: d.abs(), pos: q });
                }
            }
        }
    }
    count
}
fn tentative(phi: &GridReal, accepted: &[bool], p: Vec3i, sign: Real)
    -> Option<Real>
{
    let mut axis: [Option<Real>; 3] = [None; 3];
    for (ax, &(dx, dy, dz)) in DIRS.iter().enumerate() {
        let q = Vec3i::new(p.x + dx, p.y + dy, p.z + dz);
        if let Some(j) = phi.lin_idx(q) {
            if accepted[j] {
                let v = phi.data[j].abs();
                let slot = &mut axis[ax / 2];
                *slot = Some(slot.map(|s: Real| s.min(v)).unwrap_or(v));
            }
        }
    }
    eikonal_update(axis).map(|d| d * sign)
}
/// Upstream `SetLevelsetBoundaries`: clamp phi at domain borders so the
/// interface cannot leak out of the grid.
pub fn set_levelset_boundaries(phi: &mut GridReal, bnd: i32) {
    let s = phi.size;
    for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        let near = x < bnd || y < bnd || z < bnd
            || x >= s.x - bnd || y >= s.y - bnd || (s.z > 1 && z >= s.z - bnd);
        if near {
            let p = Vec3i::new(x, y, z);
            if let Some(v) = phi.get(p) {
                if v < 0.0 { phi.set(p, v.abs().max(0.5)); }
            }
        }
    }}}
}
/// Upstream `extrapolateLsSimple`: redistance phi up to `distance` cells
/// on the chosen side of the interface.
pub fn extrapolate_ls_simple(phi: &mut GridReal, distance: i32, inside: bool) {
    let known: Vec<bool> = phi.data.iter()
        .map(|&v| if inside { v > 0.0 } else { v <= 0.0 }).collect();
    // Interface-adjacent known cells keep their values; march the rest.
    perform_marching(phi, &known, inside, distance as Real);
}
/// Upstream `extrapolateVec3Simple`: carry vector values outward from
/// the fluid (phi <= 0) by repeated neighbour averaging layers.
pub fn extrapolate_vec3_simple(vel: &mut GridVec3, phi: &GridReal,
                               distance: i32, inside: bool) {
    let s = phi.size;
    let mut filled: Vec<bool> = phi.data.iter()
        .map(|&v| if inside { v > 0.0 } else { v <= 0.0 }).collect();
    for _ in 0..distance.max(0) {
        let mut next = filled.clone();
        let mut updates: Vec<(usize, Vec3)> = Vec::new();
        for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
            let p = Vec3i::new(x, y, z);
            let i = phi.lin_idx(p).unwrap();
            if filled[i] { continue; }
            let (mut sum, mut cnt) = (Vec3::default(), 0.0f32);
            for &(dx, dy, dz) in &DIRS {
                let q = Vec3i::new(x + dx, y + dy, z + dz);
                if let Some(j) = phi.lin_idx(q) {
                    if filled[j] { sum = sum + vel.data[j]; cnt += 1.0; }
                }
            }
            if cnt > 0.0 {
                updates.push((i, sum.scale(1.0 / cnt)));
                next[i] = true;
            }
        }}}
        for (i, v) in updates { vel.data[i] = v; }
        filled = next;
    }
}
/// MAC face velocities (upstream `MACGrid` shape): one component array
/// per axis, staggered by half a cell.
#[derive(Clone, Debug)]
pub struct MacGrid { pub size: Vec3i, pub u: Vec<Real>, pub v: Vec<Real>,
                     pub w: Vec<Real> }
impl MacGrid {
    pub fn new(size: Vec3i) -> Self {
        let n = size.volume();
        Self { size, u: vec![0.0; n], v: vec![0.0; n], w: vec![0.0; n] }
    }
}
/// Upstream `extrapolateMACSimple` (kernel `knExtrapolateMACSimple`):
/// extrapolate each MAC component from fluid cells into empty cells
/// within `distance` layers, honouring obstacle flags.
pub fn extrapolate_mac_simple(mac: &mut MacGrid, phi: &GridReal,
                              obstacle: &[bool], distance: i32) {
    let s = phi.size;
    let fluid: Vec<bool> = phi.data.iter().enumerate()
        .map(|(i, &v)| v <= 0.0 && !obstacle.get(i).copied().unwrap_or(false))
        .collect();
    for comp in [&mut mac.u, &mut mac.v, &mut mac.w] {
        let mut filled = fluid.clone();
        for _ in 0..distance.max(0) {
            let mut next = filled.clone();
            let mut updates: Vec<(usize, Real)> = Vec::new();
            for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
                let p = Vec3i::new(x, y, z);
                let i = phi.lin_idx(p).unwrap();
                if filled[i] || obstacle.get(i).copied().unwrap_or(false) {
                    continue;
                }
                let (mut sum, mut cnt) = (0.0f32, 0.0f32);
                for &(dx, dy, dz) in &DIRS {
                    let q = Vec3i::new(x + dx, y + dy, z + dz);
                    if let Some(j) = phi.lin_idx(q) {
                        if filled[j] { sum += comp[j]; cnt += 1.0; }
                    }
                }
                if cnt > 0.0 {
                    updates.push((i, sum / cnt));
                    next[i] = true;
                }
            }}}
            for (i, v) in updates { comp[i] = v; }
            filled = next;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eikonal_axis_cases() {
        assert_eq!(eikonal_update([None, None, None]), None);
        assert!((eikonal_update([Some(0.0), None, None]).unwrap() - 1.0).abs() < 1e-6);
        let d = eikonal_update([Some(0.0), Some(0.0), None]).unwrap();
        assert!((d - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    }
    #[test]
    fn march_redistances() {
        let mut phi = GridReal::new(Vec3i::new(9, 9, 1), 10.0);
        for y in 0..9 { for x in 0..9 {
            let d = ((x as f32 - 4.0).powi(2) + (y as f32 - 4.0).powi(2)).sqrt() - 2.0;
            phi.set(Vec3i::new(x, y, 0), d);
        }}
        extrapolate_ls_simple(&mut phi, 4, false);
        let corner = phi.get(Vec3i::new(8, 8, 0)).unwrap();
        assert!(corner > 2.0 && corner < 5.0, "corner {corner}");
        assert!(phi.get(Vec3i::new(4, 4, 0)).unwrap() < 0.0);
    }
    #[test]
    fn vec_and_mac_extrapolation() {
        let mut phi = GridReal::new(Vec3i::new(5, 1, 1), 1.0);
        phi.set(Vec3i::new(0, 0, 0), -1.0);
        let mut vel = GridVec3::new(Vec3i::new(5, 1, 1));
        vel.data[0] = Vec3::new(2.0, 0.0, 0.0);
        extrapolate_vec3_simple(&mut vel, &phi, 2, false);
        assert_eq!(vel.data[2].x, 2.0);
        let mut mac = MacGrid::new(Vec3i::new(5, 1, 1));
        mac.u[0] = 3.0;
        extrapolate_mac_simple(&mut mac, &phi, &[false; 5], 2);
        assert_eq!(mac.u[2], 3.0);
    }
}
