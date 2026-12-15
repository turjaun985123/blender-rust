//! Semi-Lagrangian / MacCormack advection (MantaFlow plugin
//! `advection.cpp`). Third-party: MantaFlow, Apache License 2.0.
//! MAC staggered velocity, RK backtrace, MacCormack error correction
//! with min/max clamping. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/advection.cpp";
pub const ORIGINAL_LINES: u32 = 1521;
pub const STATUS: &str = "written-partial: PbRegister wrappers, FlagGrid-coupled obstacle extrapolation variants and TBB kernels unported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }
pub mod flag {
    pub const FLUID: i32 = 1; pub const OBSTACLE: i32 = 2;
    pub const EMPTY: i32 = 4; pub const OUTFLOW: i32 = 8; pub const INFLOW: i32 = 16;
}
/// Cell-centred scalar grid.
#[derive(Clone, Debug)]
pub struct Grid { pub size: Vec3i, pub data: Vec<Real> }
impl Grid {
    pub fn new(size: Vec3i) -> Self {
        Self { size, data: vec![0.0; (size.x*size.y*size.z).max(0) as usize] }
    }
    pub fn idx(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        if x < 0 || y < 0 || z < 0 || x >= self.size.x || y >= self.size.y
            || z >= self.size.z { return None; }
        Some(((z*self.size.y + y)*self.size.x + x) as usize)
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> Real {
        self.idx(x.clamp(0, self.size.x-1), y.clamp(0, self.size.y-1),
                 z.clamp(0, self.size.z-1)).map(|i| self.data[i]).unwrap_or(0.0)
    }
    /// Trilinear sample at cell-centre coordinates (cell i centre = i+0.5
    /// in the caller's convention; here sample point is in index space).
    pub fn sample(&self, p: Vec3) -> Real {
        let (x0, tx) = split(p.x - 0.5); let (y0, ty) = split(p.y - 0.5);
        let (z0, tz) = split(p.z - 0.5);
        let mut s = 0.0;
        for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
            let w = (if dx == 0 { 1.0-tx } else { tx })
                  * (if dy == 0 { 1.0-ty } else { ty })
                  * (if dz == 0 { 1.0-tz } else { tz });
            s += w * self.get(x0+dx, y0+dy, z0+dz);
        }}}
        s
    }
}
fn split(v: Real) -> (i32, Real) { let f = v.floor(); (f as i32, v - f) }
/// MAC staggered velocity: u on x-faces etc. Stored cell-sized with the
/// face offset applied at sampling time (upstream layout equivalent).
#[derive(Clone, Debug)]
pub struct MacGrid { pub size: Vec3i, pub u: Grid, pub v: Grid, pub w: Grid }
impl MacGrid {
    pub fn new(size: Vec3i) -> Self {
        Self { size, u: Grid::new(size), v: Grid::new(size), w: Grid::new(size) }
    }
    /// Velocity at a point, honouring each component's half-cell offset.
    pub fn sample_vel(&self, p: Vec3) -> Vec3 {
        Vec3::new(self.u.sample(Vec3::new(p.x + 0.5, p.y, p.z)),
                  self.v.sample(Vec3::new(p.x, p.y + 0.5, p.z)),
                  self.w.sample(Vec3::new(p.x, p.y, p.z + 0.5)))
    }
    pub fn set_uniform(&mut self, vel: Vec3) {
        self.u.data.iter_mut().for_each(|v| *v = vel.x);
        self.v.data.iter_mut().for_each(|v| *v = vel.y);
        self.w.data.iter_mut().for_each(|v| *v = vel.z);
    }
    pub fn bulk_vel(&self) -> Vec3 {
        let mean = |g: &Grid| if g.data.is_empty() { 0.0 }
            else { g.data.iter().sum::<Real>() / g.data.len() as Real };
        Vec3::new(mean(&self.u), mean(&self.v), mean(&self.w))
    }
}
/// RK2 backtrace of a point through the velocity field.
pub fn backtrace(vel: &MacGrid, p: Vec3, dt: Real) -> Vec3 {
    let v1 = vel.sample_vel(p);
    let mid = p.sub(v1.scale(0.5 * dt));
    p.sub(vel.sample_vel(mid).scale(dt))
}
fn clamp_point(p: Vec3, size: Vec3i) -> Vec3 {
    Vec3::new(p.x.clamp(0.5, size.x as Real - 0.5),
              p.y.clamp(0.5, size.y as Real - 0.5),
              p.z.clamp(0.5, (size.z.max(1)) as Real - 0.5))
}
/// Semi-Lagrangian advection of a scalar grid (upstream
/// `advectSemiLagrange` scalar path / `fnAdvectSemiLagrange`).
pub fn advect_semi_lagrange_scalar(dst: &mut Grid, src: &Grid, vel: &MacGrid, dt: Real) {
    let old = src.clone();
    for z in 0..dst.size.z { for y in 0..dst.size.y { for x in 0..dst.size.x {
        let centre = Vec3::new(x as Real + 0.5, y as Real + 0.5, z as Real + 0.5);
        let back = clamp_point(backtrace(vel, centre, dt), dst.size);
        let i = dst.idx(x, y, z).unwrap();
        dst.data[i] = old.sample(back);
    }}}
}
/// Semi-Lagrangian self-advection of MAC velocity.
pub fn advect_semi_lagrange_mac(dst: &mut MacGrid, vel: &MacGrid, dt: Real) {
    let offsets = [Vec3::new(0.0, 0.5, 0.5), Vec3::new(0.5, 0.0, 0.5),
                   Vec3::new(0.5, 0.5, 0.0)];
    let comps = [&vel.u, &vel.v, &vel.w];
    let mut out = [Grid::new(vel.size), Grid::new(vel.size), Grid::new(vel.size)];
    for c in 0..3 {
        for z in 0..vel.size.z { for y in 0..vel.size.y { for x in 0..vel.size.x {
            let p = Vec3::new(x as Real, y as Real, z as Real).add(offsets[c]);
            let back = clamp_point(backtrace(vel, p, dt), vel.size);
            let shift = match c { 0 => Vec3::new(0.5,0.0,0.0),
                                  1 => Vec3::new(0.0,0.5,0.0),
                                  _ => Vec3::new(0.0,0.0,0.5) };
            let i = out[c].idx(x, y, z).unwrap();
            out[c].data[i] = comps[c].sample(back.add(shift));
        }}}
    }
    dst.u = out[0].clone(); dst.v = out[1].clone(); dst.w = out[2].clone();
}
/// Min/max of the 8 source cells around a backtraced point
/// (upstream `getMinMax`/`cmpMinMax`), for MacCormack clamping.
pub fn get_min_max(src: &Grid, p: Vec3) -> (Real, Real) {
    let (x0, _) = split(p.x - 0.5); let (y0, _) = split(p.y - 0.5);
    let (z0, _) = split(p.z - 0.5);
    let (mut lo, mut hi) = (Real::INFINITY, Real::NEG_INFINITY);
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        let v = src.get(x0+dx, y0+dy, z0+dz);
        lo = lo.min(v); hi = hi.max(v);
    }}}
    (lo, hi)
}
pub fn do_clamp_component(value: Real, lo: Real, hi: Real) -> Real {
    value.clamp(lo.min(hi), lo.max(hi))
}
/// MacCormack advection: forward + reverse semi-Lagrange, error
/// correction, clamped to the local source range so no new extrema.
pub fn advect_maccormack_scalar(dst: &mut Grid, src: &Grid, vel: &MacGrid, dt: Real) {
    let mut fwd = Grid::new(src.size);
    advect_semi_lagrange_scalar(&mut fwd, src, vel, dt);
    let mut rev = Grid::new(src.size);
    advect_semi_lagrange_scalar(&mut rev, &fwd, vel, -dt);
    for z in 0..dst.size.z { for y in 0..dst.size.y { for x in 0..dst.size.x {
        let centre = Vec3::new(x as Real+0.5, y as Real+0.5, z as Real+0.5);
        let back = clamp_point(backtrace(vel, centre, dt), dst.size);
        let (lo, hi) = get_min_max(src, back);
        let i = dst.idx(x, y, z).unwrap();
        let corrected = fwd.data[i] + 0.5 * (src.data[i] - rev.data[i]);
        dst.data[i] = do_clamp_component(corrected, lo, hi);
    }}}
}
/// Zero the level-set inside obstacles (upstream `resetPhiInObs`).
pub fn reset_phi_in_obs(phi: &mut Grid, flags: &[i32], obstacle_phi: Real) {
    for (i, f) in flags.iter().enumerate().take(phi.data.len()) {
        if f & flag::OBSTACLE != 0 { phi.data[i] = obstacle_phi; }
    }
}
/// Copy velocities only where the flag changed (upstream `copyChangedVels`).
pub fn copy_changed_vels(dst: &mut MacGrid, src: &MacGrid,
                         old_flags: &[i32], new_flags: &[i32]) {
    for i in 0..dst.u.data.len().min(old_flags.len()).min(new_flags.len()) {
        if old_flags[i] != new_flags[i] {
            dst.u.data[i] = src.u.data[i];
            dst.v.data[i] = src.v.data[i];
            dst.w.data[i] = src.w.data[i];
        }
    }
}
/// Outflow: copy interior velocity to outflow cells, killing inflow
/// through them (upstream `applyOutflowBC`).
pub fn apply_outflow_bc(vel: &mut MacGrid, flags: &[i32]) {
    let size = vel.size;
    for z in 0..size.z { for y in 0..size.y { for x in 0..size.x {
        let i = vel.u.idx(x, y, z).unwrap();
        if flags.get(i).copied().unwrap_or(0) & flag::OUTFLOW == 0 { continue; }
        // Nearest interior neighbour toward domain centre.
        let cx = if x < size.x / 2 { x + 1 } else { x - 1 };
        let cy = if y < size.y / 2 { y + 1 } else { y - 1 };
        if let Some(j) = vel.u.idx(cx, cy, z) {
            vel.u.data[i] = vel.u.data[j];
            vel.v.data[i] = vel.v.data[j];
            vel.w.data[i] = vel.w.data[j];
        }
    }}}
}
/// Convective extrapolation of velocity into empty cells next to fluid
/// (upstream `extrapolateVelConvectiveBC`): average fluid neighbours.
pub fn extrapolate_vel(vel: &mut MacGrid, flags: &[i32], iterations: usize) {
    for _ in 0..iterations {
        let old = vel.clone();
        for z in 0..vel.size.z { for y in 0..vel.size.y { for x in 0..vel.size.x {
            let i = vel.u.idx(x, y, z).unwrap();
            if flags.get(i).copied().unwrap_or(0) & flag::FLUID != 0 { continue; }
            let (mut s, mut n) = (Vec3::default(), 0.0);
            for (dx, dy, dz) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)] {
                if let Some(j) = vel.u.idx(x+dx, y+dy, z+dz) {
                    if flags.get(j).copied().unwrap_or(0) & flag::FLUID != 0 {
                        s = s.add(Vec3::new(old.u.data[j], old.v.data[j], old.w.data[j]));
                        n += 1.0;
                    }
                }
            }
            if n > 0.0 {
                let avg = s.scale(1.0 / n);
                vel.u.data[i] = avg.x; vel.v.data[i] = avg.y; vel.w.data[i] = avg.z;
            }
        }}}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn uniform_flow_shifts_blob() {
        let size = Vec3i::new(16, 8, 1);
        let mut src = Grid::new(size);
        let i = src.idx(4, 4, 0).unwrap(); src.data[i] = 1.0;
        let mut vel = MacGrid::new(size);
        vel.set_uniform(Vec3::new(1.0, 0.0, 0.0));
        let mut dst = Grid::new(size);
        advect_semi_lagrange_scalar(&mut dst, &src, &vel, 1.0);
        let peak = dst.data.iter().enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).unwrap().0;
        assert_eq!(peak % 16, 5);
    }
    #[test] fn maccormack_no_new_extrema() {
        let size = Vec3i::new(12, 12, 1);
        let mut src = Grid::new(size);
        for (i, v) in src.data.iter_mut().enumerate() {
            *v = ((i % 12) as f32 * 0.5).sin();
        }
        let mut vel = MacGrid::new(size);
        vel.set_uniform(Vec3::new(0.7, 0.3, 0.0));
        let mut dst = Grid::new(size);
        advect_maccormack_scalar(&mut dst, &src, &vel, 1.0);
        let (lo, hi) = (src.data.iter().copied().fold(f32::INFINITY, f32::min),
                        src.data.iter().copied().fold(f32::NEG_INFINITY, f32::max));
        assert!(dst.data.iter().all(|v| *v >= lo - 1e-6 && *v <= hi + 1e-6));
    }
    #[test] fn reset_phi_and_bulk() {
        let mut phi = Grid::new(Vec3i::new(2,1,1));
        phi.data = vec![-1.0, -2.0];
        reset_phi_in_obs(&mut phi, &[flag::OBSTACLE, flag::FLUID], 0.5);
        assert_eq!(phi.data, vec![0.5, -2.0]);
        let mut vel = MacGrid::new(Vec3i::new(2,2,1));
        vel.set_uniform(Vec3::new(1.0,2.0,3.0));
        assert_eq!(vel.bulk_vel(), Vec3::new(1.0,2.0,3.0));
    }
}
