//! MovingObstacle implementation (MantaFlow `movingobs.cpp`, generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/movingobs.cpp";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: Shape::applyToGrid Python-arg \
    path replaced by direct SDF rasterisation; projectOutside uses a \
    flag-distance gradient instead of LevelsetGrid::reinitMarching + \
    GradientOp from commonkernels";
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
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn norm(self) -> Real { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<Real> for Vec3 { type Output = Self;
    fn mul(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
pub mod cell_type {
    pub const FLUID: i32 = 1; pub const OBSTACLE: i32 = 2;
    pub const EMPTY: i32 = 4; pub const RESERVED: i32 = 256;
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Sphere { center: Vec3, radius: Real },
    Box { center: Vec3, half_extents: Vec3 },
}
impl Shape {
    pub fn set_center(&mut self, c: Vec3) {
        match self { Shape::Sphere { center, .. } => *center = c,
                     Shape::Box { center, .. } => *center = c }
    }
    pub fn signed_distance(&self, p: Vec3) -> Real {
        match *self {
            Shape::Sphere { center, radius } => (p - center).norm() - radius,
            Shape::Box { center, half_extents } => {
                let q = Vec3::new((p.x-center.x).abs() - half_extents.x,
                                  (p.y-center.y).abs() - half_extents.y,
                                  (p.z-center.z).abs() - half_extents.z);
                Vec3::new(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).norm()
                    + q.x.max(q.y).max(q.z).min(0.0)
            }
        }
    }
}
#[derive(Clone, Debug)]
pub struct FlagGrid { pub size: Vec3i, pub data: Vec<i32> }
impl FlagGrid {
    pub fn new(size: Vec3i) -> Self { Self { size, data: vec![0; size.volume()] } }
    pub fn idx(&self, i: i32, j: i32, k: i32) -> usize {
        let k = if self.size.z > 1 { k } else { 0 };
        (k * self.size.y + j) as usize * self.size.x as usize + i as usize
    }
    pub fn get(&self, i: i32, j: i32, k: i32) -> i32 { self.data[self.idx(i, j, k)] }
    pub fn set(&mut self, i: i32, j: i32, k: i32, v: i32) {
        let n = self.idx(i, j, k); self.data[n] = v;
    }
    pub fn is_obstacle_idx(&self, n: usize) -> bool {
        self.data[n] & cell_type::OBSTACLE != 0
    }
}
#[derive(Clone, Debug)]
pub struct MacGrid { pub size: Vec3i, pub data: Vec<Vec3> }
impl MacGrid {
    pub fn new(size: Vec3i) -> Self {
        Self { size, data: vec![Vec3::default(); size.volume()] }
    }
    pub fn idx(&self, i: i32, j: i32, k: i32) -> usize {
        let k = if self.size.z > 1 { k } else { 0 };
        (k * self.size.y + j) as usize * self.size.x as usize + i as usize
    }
}
/// Upstream id allocation: static counter starting at bit 10, error past
/// bit 15 (five separate moving obstacles).
pub fn allocate_id(index: u32) -> Option<i32> {
    if index >= 5 { None } else { Some(1 << (10 + index)) }
}
#[derive(Clone, Debug)]
pub struct MovingObstacle {
    pub shapes: Vec<Shape>, pub empty_type: i32, pub id: i32,
}
impl MovingObstacle {
    pub fn new(empty_type: i32, index: u32) -> Option<Self> {
        allocate_id(index).map(|id| Self { shapes: Vec::new(), empty_type, id })
    }
    pub fn add(&mut self, shape: Shape) { self.shapes.push(shape); }
    /// If t in [t0,t1], move shapes along p0->p1 (smoothstep easing when
    /// `smooth`), restamp flags, and set MAC face velocities of marked
    /// cells (and their low neighbours) to the obstacle velocity.
    /// Returns the applied velocity, or None outside the time window.
    pub fn move_linear(&mut self, t: Real, t0: Real, t1: Real,
                       p0: Vec3, p1: Vec3, flags: &mut FlagGrid,
                       vel: &mut MacGrid, smooth: bool, dt: Real)
                       -> Option<Vec3> {
        if t1 <= t0 { return None; }
        let mut alpha = (t - t0) / (t1 - t0);
        if !(0.0..=1.0).contains(&alpha) { return None; }
        let mut v = (p1 - p0) * (1.0 / ((t1 - t0) * dt));
        if smooth {
            v = v * (6.0 * (alpha - alpha * alpha));
            alpha = alpha * alpha * (3.0 - 2.0 * alpha);
        }
        let pos = p1 * alpha + p0 * (1.0 - alpha);
        for s in &mut self.shapes { s.set_center(pos); }
        // Reset cells this obstacle marked last step.
        for f in flags.data.iter_mut() {
            if *f & self.id != 0 { *f = self.empty_type; }
        }
        // Stamp new obstacle cells.
        let fs = flags.size;
        for k in 0..fs.z { for j in 0..fs.y { for i in 0..fs.x {
            let p = Vec3::new(i as Real + 0.5, j as Real + 0.5, k as Real + 0.5);
            if self.shapes.iter().any(|s| s.signed_distance(p) < 0.0) {
                flags.set(i, j, k, cell_type::OBSTACLE | self.id);
            }
        } } }
        // Face velocities on marked cells and their low neighbours.
        for k in 1..fs.z.max(2) - 1 { for j in 1..fs.y - 1 { for i in 1..fs.x - 1 {
            let kk = if fs.z > 1 { k } else { 0 };
            let cur = flags.get(i, j, kk) & self.id != 0;
            let n = vel.idx(i, j, kk);
            if cur || flags.get(i - 1, j, kk) & self.id != 0 { vel.data[n].x = v.x; }
            if cur || flags.get(i, j - 1, kk) & self.id != 0 { vel.data[n].y = v.y; }
            if fs.z > 1 && (cur || flags.get(i, j, kk - 1) & self.id != 0) {
                vel.data[n].z = v.z;
            }
        } } }
        Some(v)
    }
    /// Push particles out of obstacle cells along the levelset gradient
    /// (upstream: rebuild levelset from flags, reinit, GradientOp, then
    /// BasicParticleSystem::projectOutside). Gradient here is central
    /// differences of a chamfer distance field seeded from the flags.
    pub fn project_outside(&self, flags: &FlagGrid, particles: &mut [Vec3]) {
        let phi = flag_distance(flags);
        let grad = |p: Vec3| -> Vec3 {
            let e = 0.5;
            let sample = |q: Vec3| -> Real {
                let i = (q.x.floor() as i32).clamp(0, flags.size.x - 1);
                let j = (q.y.floor() as i32).clamp(0, flags.size.y - 1);
                let k = (q.z.floor() as i32).clamp(0, flags.size.z - 1);
                phi[flags.idx(i, j, k)]
            };
            Vec3::new(sample(p + Vec3::new(e, 0.0, 0.0))
                          - sample(p - Vec3::new(e, 0.0, 0.0)),
                      sample(p + Vec3::new(0.0, e, 0.0))
                          - sample(p - Vec3::new(0.0, e, 0.0)),
                      sample(p + Vec3::new(0.0, 0.0, e))
                          - sample(p - Vec3::new(0.0, 0.0, e)))
        };
        for p in particles.iter_mut() {
            let i = (p.x.floor() as i32).clamp(0, flags.size.x - 1);
            let j = (p.y.floor() as i32).clamp(0, flags.size.y - 1);
            let k = (p.z.floor() as i32).clamp(0, flags.size.z - 1);
            let d = phi[flags.idx(i, j, k)];
            if d < 0.0 {
                let g = grad(*p);
                let n = g.norm();
                if n > 1e-9 { *p = *p + g * (-d / n); }
            }
        }
    }
}
/// Signed chamfer distance to obstacle cells (negative inside).
fn flag_distance(flags: &FlagGrid) -> Vec<Real> {
    let s = flags.size;
    let mut dist = vec![Real::MAX; flags.data.len()];
    let mut queue: std::collections::VecDeque<usize> = Default::default();
    for n in 0..flags.data.len() {
        // Interface cells seed at +/-0.5 like upstream's heaviside init.
        dist[n] = if flags.is_obstacle_idx(n) { -0.5 } else { 0.5 };
    }
    for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
        let n = flags.idx(i, j, k);
        let interface = [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]
            .iter().any(|(dx, dy, dz)| {
                let (x, y, z) = (i + dx, j + dy, k + dz);
                x >= 0 && y >= 0 && z >= 0 && x < s.x && y < s.y && z < s.z
                    && flags.is_obstacle_idx(flags.idx(x, y, z))
                        != flags.is_obstacle_idx(n)
            });
        if interface { queue.push_back(n); }
        else { dist[n] = if flags.is_obstacle_idx(n) { -1.0e6 } else { 1.0e6 }; }
    } } }
    let mut seen = vec![false; flags.data.len()];
    for &n in &queue { seen[n] = true; }
    while let Some(n) = queue.pop_front() {
        let sx = s.x.max(1) as usize; let sy = s.y.max(1) as usize;
        let p = Vec3i::new((n % sx) as i32, ((n / sx) % sy) as i32,
                           (n / (sx * sy)) as i32);
        for (dx, dy, dz) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)] {
            let q = Vec3i::new(p.x + dx, p.y + dy, p.z + dz);
            if q.x < 0 || q.y < 0 || q.z < 0 || q.x >= s.x || q.y >= s.y
                || q.z >= s.z { continue; }
            let m = flags.idx(q.x, q.y, q.z);
            if !seen[m] {
                seen[m] = true;
                dist[m] = dist[n] + if dist[n] < 0.0 { -1.0 } else { 1.0 };
                queue.push_back(m);
            }
        }
    }
    dist
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn move_linear_stamps_and_eases() {
        let size = Vec3i::new(10, 6, 1);
        let mut flags = FlagGrid::new(size);
        flags.data.iter_mut().for_each(|f| *f = cell_type::EMPTY);
        let mut vel = MacGrid::new(size);
        let mut o = MovingObstacle::new(cell_type::EMPTY, 0).unwrap();
        o.add(Shape::Sphere { center: Vec3::default(), radius: 1.2 });
        let v = o.move_linear(0.5, 0.0, 1.0, Vec3::new(2.0, 3.0, 0.0),
                              Vec3::new(6.0, 3.0, 0.0), &mut flags, &mut vel,
                              true, 0.1).unwrap();
        // Smoothstep midpoint: alpha=0.5, velocity factor 6*(.5-.25)=1.5.
        assert!((v.x - 60.0).abs() < 1e-3);
        assert!(flags.get(4, 3, 0) & o.id != 0);
        assert!(o.move_linear(2.0, 0.0, 1.0, Vec3::default(), Vec3::default(),
                              &mut flags, &mut vel, true, 0.1).is_none());
        let mut parts = vec![Vec3::new(4.5, 3.5, 0.5)];
        o.project_outside(&flags, &mut parts);
        assert!(parts[0].x != 4.5 || parts[0].y != 3.5);
    } }
