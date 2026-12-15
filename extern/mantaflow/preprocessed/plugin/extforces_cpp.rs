//! External forces & boundary conditions (MantaFlow plugin
//! `extforces.cpp`). Third-party: MantaFlow, Apache License 2.0.
//! Gravity, buoyancy, confinement, inflow/wall/open boundaries and
//! smoke dissolution on a MAC grid. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/extforces.cpp";
pub const ORIGINAL_LINES: u32 = 1701;
pub const STATUS: &str = "written-partial: PbRegister wrappers, fractional wall-BC (setWallBcsFrac) SDF weighting and TBB kernels unported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn length(self) -> Real { (self.x*self.x+self.y*self.y+self.z*self.z).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length(); if l > 0.0 { self.scale(1.0 / l) } else { self }
    }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }
pub mod flag {
    pub const FLUID: i32 = 1; pub const OBSTACLE: i32 = 2;
    pub const EMPTY: i32 = 4; pub const OUTFLOW: i32 = 8; pub const INFLOW: i32 = 16;
}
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
}
#[derive(Clone, Debug)]
pub struct MacGrid { pub size: Vec3i, pub u: Grid, pub v: Grid, pub w: Grid }
impl MacGrid {
    pub fn new(size: Vec3i) -> Self {
        Self { size, u: Grid::new(size), v: Grid::new(size), w: Grid::new(size) }
    }
    fn each_cell<F: FnMut(&mut MacGrid, usize, i32, i32, i32)>(&mut self, mut f: F) {
        for z in 0..self.size.z { for y in 0..self.size.y { for x in 0..self.size.x {
            let i = self.u.idx(x, y, z).unwrap(); f(self, i, x, y, z);
        }}}
    }
}
fn is_fluid(flags: &[i32], i: usize) -> bool {
    flags.get(i).copied().unwrap_or(0) & flag::FLUID != 0
}
/// Gravity scaled by dt (upstream `addGravity`); `gravity` is e.g.
/// (0,-9.81,0) in grid units. Only fluid cells are accelerated.
pub fn add_gravity(vel: &mut MacGrid, flags: &[i32], gravity: Vec3, dt: Real) {
    vel.each_cell(|g, i, _, _, _| {
        if is_fluid(flags, i) {
            g.u.data[i] += gravity.x * dt;
            g.v.data[i] += gravity.y * dt;
            g.w.data[i] += gravity.z * dt;
        }
    });
}
/// Unscaled variant: caller already folded dt in (`addGravityNoScale`).
pub fn add_gravity_no_scale(vel: &mut MacGrid, flags: &[i32], force: Vec3) {
    add_gravity(vel, flags, force, 1.0);
}
/// Uniform force field from a vector grid (upstream `KnApplyForceField`):
/// adds `force * dt` where the mask grid is positive.
pub fn apply_force_field(vel: &mut MacGrid, flags: &[i32],
                         fx: &Grid, fy: &Grid, fz: &Grid, dt: Real) {
    vel.each_cell(|g, i, _, _, _| {
        if is_fluid(flags, i) {
            g.u.data[i] += fx.data.get(i).copied().unwrap_or(0.0) * dt;
            g.v.data[i] += fy.data.get(i).copied().unwrap_or(0.0) * dt;
            g.w.data[i] += fz.data.get(i).copied().unwrap_or(0.0) * dt;
        }
    });
}
/// Add force only below a height (upstream `KnAddForceIfLower`).
pub fn add_force_if_lower(vel: &mut MacGrid, flags: &[i32], force: Vec3,
                          dt: Real, max_y: i32) {
    vel.each_cell(|g, i, _, y, _| {
        if y < max_y && is_fluid(flags, i) {
            g.u.data[i] += force.x * dt; g.v.data[i] += force.y * dt;
            g.w.data[i] += force.z * dt;
        }
    });
}
/// Buoyancy: hot/light smoke rises, dense smoke sinks
/// (upstream `addBuoyancy`/`KnAddBuoyancy`).
/// accel_y += dt * (beta * heat - alpha * density) along `up`.
pub fn add_buoyancy(vel: &mut MacGrid, flags: &[i32], density: &Grid,
                    heat: Option<&Grid>, alpha: Real, beta: Real,
                    up: Vec3, dt: Real) {
    let up = up.normalized();
    vel.each_cell(|g, i, _, _, _| {
        if !is_fluid(flags, i) { return; }
        let d = density.data.get(i).copied().unwrap_or(0.0);
        let h = heat.and_then(|g2| g2.data.get(i).copied()).unwrap_or(0.0);
        let a = (beta * h - alpha * d) * dt;
        g.u.data[i] += up.x * a; g.v.data[i] += up.y * a; g.w.data[i] += up.z * a;
    });
}
/// Vorticity confinement (upstream `KnConfForce`): compute curl,
/// its magnitude gradient N, add eps * (N x omega) * dt.
pub fn add_confinement(vel: &mut MacGrid, flags: &[i32], strength: Real, dt: Real) {
    let size = vel.size;
    let curl = |g: &MacGrid, x: i32, y: i32, z: i32| -> Vec3 {
        let dw_dy = (g.w.get(x, y+1, z) - g.w.get(x, y-1, z)) * 0.5;
        let dv_dz = (g.v.get(x, y, z+1) - g.v.get(x, y, z-1)) * 0.5;
        let du_dz = (g.u.get(x, y, z+1) - g.u.get(x, y, z-1)) * 0.5;
        let dw_dx = (g.w.get(x+1, y, z) - g.w.get(x-1, y, z)) * 0.5;
        let dv_dx = (g.v.get(x+1, y, z) - g.v.get(x-1, y, z)) * 0.5;
        let du_dy = (g.u.get(x, y+1, z) - g.u.get(x, y-1, z)) * 0.5;
        Vec3::new(dw_dy - dv_dz, du_dz - dw_dx, dv_dx - du_dy)
    };
    let old = vel.clone();
    vel.each_cell(|g, i, x, y, z| {
        if !is_fluid(flags, i) { return; }
        let omega = curl(&old, x, y, z);
        let mag = |dx, dy, dz| curl(&old, x+dx, y+dy, z+dz).length();
        let grad = Vec3::new((mag(1,0,0)-mag(-1,0,0))*0.5,
                             (mag(0,1,0)-mag(0,-1,0))*0.5,
                             (mag(0,0,1)-mag(0,0,-1))*0.5);
        let _ = size;
        let f = grad.normalized().cross(omega).scale(strength * dt);
        g.u.data[i] += f.x; g.v.data[i] += f.y; g.w.data[i] += f.z;
    });
}
/// Parse a boundary description like "-x+x-y" into per-face open flags
/// (upstream `convertDescToVec`): order [x-,x+,y-,y+,z-,z+].
pub fn convert_desc_to_vec(desc: &str) -> [bool; 6] {
    let mut out = [false; 6];
    let chars: Vec<char> = desc.chars().collect();
    let mut i = 0;
    while i + 1 < chars.len() {
        let axis = match chars[i+1] { 'x' => 0, 'y' => 1, 'z' => 2, _ => { i += 1; continue; } };
        match chars[i] {
            '-' => out[axis * 2] = true,
            '+' => out[axis * 2 + 1] = true,
            _ => {}
        }
        i += 2;
    }
    out
}
/// Mark domain-boundary cells on open faces as outflow
/// (upstream `setOpenBound`).
pub fn set_open_bound(flags: &mut [i32], size: Vec3i, open: [bool; 6]) {
    let idx = |x: i32, y: i32, z: i32| ((z*size.y + y)*size.x + x) as usize;
    for z in 0..size.z { for y in 0..size.y { for x in 0..size.x {
        let on = [x == 0, x == size.x-1, y == 0, y == size.y-1,
                  z == 0, z == size.z-1];
        if (0..6).any(|f| open[f] && on[f]) {
            let i = idx(x, y, z);
            if i < flags.len() { flags[i] |= flag::OUTFLOW; }
        }
    }}}
}
/// Clear outflow flags and zero velocity there (upstream `resetOutflow`).
pub fn reset_outflow(vel: &mut MacGrid, flags: &mut [i32]) {
    vel.each_cell(|g, i, _, _, _| {
        if flags.get(i).copied().unwrap_or(0) & flag::OUTFLOW != 0 {
            g.u.data[i] = 0.0; g.v.data[i] = 0.0; g.w.data[i] = 0.0;
        }
    });
    for f in flags.iter_mut() { *f &= !flag::OUTFLOW; }
}
/// Inflow: impose velocity (and optionally density) in inflow cells
/// (upstream `setInflowBcs`/`KnSetInflow`).
pub fn set_inflow_bcs(vel: &mut MacGrid, flags: &[i32], inflow_vel: Vec3,
                      density: Option<&mut Grid>, inflow_density: Real) {
    vel.each_cell(|g, i, _, _, _| {
        if flags.get(i).copied().unwrap_or(0) & flag::INFLOW != 0 {
            g.u.data[i] = inflow_vel.x; g.v.data[i] = inflow_vel.y;
            g.w.data[i] = inflow_vel.z;
        }
    });
    if let Some(d) = density {
        for (i, f) in flags.iter().enumerate().take(d.data.len()) {
            if f & flag::INFLOW != 0 { d.data[i] = inflow_density; }
        }
    }
}
/// Wall BCs: zero velocity in obstacle cells and the normal component
/// on faces between fluid and obstacle (upstream `setWallBcs`).
pub fn set_wall_bcs(vel: &mut MacGrid, flags: &[i32]) {
    let size = vel.size;
    let is_obs = |x: i32, y: i32, z: i32| -> bool {
        if x < 0 || y < 0 || z < 0 || x >= size.x || y >= size.y || z >= size.z {
            return true; // outside domain acts as wall
        }
        let i = ((z*size.y + y)*size.x + x) as usize;
        flags.get(i).copied().unwrap_or(0) & flag::OBSTACLE != 0
    };
    vel.each_cell(|g, i, x, y, z| {
        if is_obs(x, y, z) {
            g.u.data[i] = 0.0; g.v.data[i] = 0.0; g.w.data[i] = 0.0; return;
        }
        if is_obs(x-1, y, z) { g.u.data[i] = g.u.data[i].max(0.0); }
        if is_obs(x+1, y, z) { g.u.data[i] = g.u.data[i].min(0.0); }
        if is_obs(x, y-1, z) { g.v.data[i] = g.v.data[i].max(0.0); }
        if is_obs(x, y+1, z) { g.v.data[i] = g.v.data[i].min(0.0); }
        if size.z > 1 {
            if is_obs(x, y, z-1) { g.w.data[i] = g.w.data[i].max(0.0); }
            if is_obs(x, y, z+1) { g.w.data[i] = g.w.data[i].min(0.0); }
        }
    });
}
/// Smoke dissolution (upstream `dissolveSmoke`/`KnDissolveSmoke`):
/// density/heat/colour decay geometrically; `speed` is frames to
/// dissolve unit density, optional logarithmic falloff.
pub fn dissolve_smoke(flags: &[i32], density: &mut Grid,
                      heat: Option<&mut Grid>, speed: i32,
                      log_falloff: bool, dissolve_scale: Real) {
    let speed = speed.max(1) as Real;
    let fac = (1.0 - dissolve_scale / speed).clamp(0.0, 1.0);
    let decay = |v: Real| -> Real {
        if log_falloff {
            // Faster relative decay for faint smoke.
            let f = fac.powf(1.0 + (1.0 - v.clamp(0.0, 1.0)));
            v * f
        } else { v * fac }
    };
    for (i, d) in density.data.iter_mut().enumerate() {
        if is_fluid(flags, i) { *d = decay(*d); }
    }
    if let Some(h) = heat {
        for (i, v) in h.data.iter_mut().enumerate() {
            if is_fluid(flags, i) { *v = decay(*v); }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fluid_flags(n: usize) -> Vec<i32> { vec![flag::FLUID; n] }
    #[test] fn gravity_and_buoyancy() {
        let mut vel = MacGrid::new(Vec3i::new(2,2,1));
        let flags = fluid_flags(4);
        add_gravity(&mut vel, &flags, Vec3::new(0.0,-10.0,0.0), 0.1);
        assert!((vel.v.data[0] + 1.0).abs() < 1e-6);
        let mut density = Grid::new(Vec3i::new(2,2,1));
        density.data.iter_mut().for_each(|v| *v = 1.0);
        add_buoyancy(&mut vel, &flags, &density, None, 0.5, 0.0,
                     Vec3::new(0.0,1.0,0.0), 1.0);
        assert!((vel.v.data[0] + 1.5).abs() < 1e-6);
    }
    #[test] fn desc_parsing_and_open_bound() {
        assert_eq!(convert_desc_to_vec("-x+y"), [true,false,false,true,false,false]);
        let mut flags = fluid_flags(27);
        set_open_bound(&mut flags, Vec3i::new(3,3,3),
                       convert_desc_to_vec("-y"));
        assert!(flags[0] & flag::OUTFLOW != 0);
        assert_eq!(flags[13] & flag::OUTFLOW, 0);
    }
    #[test] fn wall_and_inflow_and_dissolve() {
        let mut vel = MacGrid::new(Vec3i::new(3,1,1));
        vel.u.data = vec![5.0, -5.0, 5.0];
        let flags = vec![flag::OBSTACLE, flag::FLUID, flag::INFLOW];
        set_wall_bcs(&mut vel, &flags);
        assert_eq!(vel.u.data[0], 0.0);
        assert!(vel.u.data[1] >= 0.0);
        set_inflow_bcs(&mut vel, &flags, Vec3::new(1.0,2.0,3.0), None, 0.0);
        assert_eq!(vel.v.data[2], 2.0);
        let mut density = Grid::new(Vec3i::new(3,1,1));
        density.data = vec![1.0, 1.0, 1.0];
        dissolve_smoke(&fluid_flags(3), &mut density, None, 5, false, 1.0);
        assert!((density.data[0] - 0.8).abs() < 1e-6);
    }
    #[test] fn confinement_finite_on_shear() {
        let mut vel = MacGrid::new(Vec3i::new(6,6,6));
        for z in 0..6 { for y in 0..6 { for x in 0..6 {
            let i = vel.u.idx(x,y,z).unwrap();
            vel.u.data[i] = (y as f32 * 0.5).sin();
        }}}
        add_confinement(&mut vel, &fluid_flags(216), 0.1, 0.1);
        assert!(vel.u.data.iter().all(|v| v.is_finite()));
    }
}
