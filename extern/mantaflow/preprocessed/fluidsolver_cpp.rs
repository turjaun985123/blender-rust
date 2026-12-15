//! Fluid solver implementation (`fluidsolver.cpp`): pooled grid storage,
//! frame stepping, CFL timestep adaptation, and the free helpers
//! `mantaMsg` / `printBuildInfo` / `setDebugLevel` / `assertNumpy`.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fluidsolver.cpp";
pub const ORIGINAL_LINES: u32 = 397;
pub const STATUS: &str =
    "written-partial: generated Python wrappers unported; PbClass Python \
     object creation in create() reduced to a registry";
use std::sync::atomic::{AtomicI32, Ordering};
pub type Real = f32;
pub const VECTOR_EPSILON: Real = 1e-6;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn volume(&self) -> usize {
        (self.x.max(0) as usize) * (self.y.max(0) as usize) * (self.z.max(0) as usize)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 { pub x: Real, pub y: Real, pub z: Real, pub w: Real }
/// Upstream `FluidSolver::GridStorage<T>` implementation.
#[derive(Clone, Debug, Default)]
pub struct GridStorage<T: Clone + Default> {
    pub grids: Vec<Vec<T>>,
    pub used: usize,
}
impl<T: Clone + Default> GridStorage<T> {
    pub fn new() -> Self { Self { grids: Vec::new(), used: 0 } }
    /// Upstream `get(size)`: reuse a pooled buffer when one fits.
    pub fn get(&mut self, size: Vec3i) -> usize {
        let n = size.volume();
        match self.grids.iter().position(|g| g.len() >= n) {
            Some(i) => { let g = self.grids.remove(i); self.grids.push(g); }
            None => self.grids.push(vec![T::default(); n]),
        }
        self.used += 1;
        self.grids.len() - 1
    }
    /// Upstream `release(ptr)`.
    pub fn release(&mut self, _index: usize) {
        self.used = self.used.saturating_sub(1);
    }
    /// Upstream `free()`.
    pub fn free(&mut self) { self.grids.clear(); self.used = 0; }
}
/// Element kinds with pooled storage (upstream `getGridPointer<T>` /
/// `freeGridPointer<T>` specialisations, plus the 4D twins).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridElem { Int, Real, Vec3, Vec4 }
#[derive(Clone, Debug)]
pub struct FluidSolver {
    pub dt: Real,
    pub time_total: Real,
    pub frame: i32,
    pub cfl_cond: Real,
    pub dt_min: Real,
    pub dt_max: Real,
    pub frame_length: Real,
    pub time_per_frame: Real,
    pub grid_size: Vec3i,
    pub dim: i32,
    pub lock_dt: bool,
    pub fourth_dim: i32,
    pub grids_int: GridStorage<i32>,
    pub grids_real: GridStorage<Real>,
    pub grids_vec: GridStorage<Vec3>,
    pub grids_vec4: GridStorage<Vec4>,
    pub grids4d_int: GridStorage<i32>,
    pub grids4d_real: GridStorage<Real>,
    pub grids4d_vec: GridStorage<Vec3>,
    pub grids4d_vec4: GridStorage<Vec4>,
    pub objects: Vec<(String, String)>,
}
impl FluidSolver {
    pub fn new(grid_size: Vec3i, dim: i32, fourth_dim: i32)
        -> Result<Self, String>
    {
        if dim == 4 && fourth_dim > 0 {
            return Err("Don't create 4D solvers, use 3D with fourth-dim \
                        parameter >0 instead.".into());
        }
        if dim != 2 && dim != 3 {
            return Err("Only 2D and 3D solvers allowed.".into());
        }
        if dim == 2 && grid_size.z != 1 {
            return Err("Trying to create 2D solver with size.z != 1".into());
        }
        Ok(Self {
            dt: 1.0, time_total: 0.0, frame: 0, cfl_cond: 1000.0,
            dt_min: 1.0, dt_max: 1.0, frame_length: 1.0,
            time_per_frame: 0.0, grid_size, dim, lock_dt: false,
            fourth_dim,
            grids_int: GridStorage::new(), grids_real: GridStorage::new(),
            grids_vec: GridStorage::new(), grids_vec4: GridStorage::new(),
            grids4d_int: GridStorage::new(),
            grids4d_real: GridStorage::new(),
            grids4d_vec: GridStorage::new(),
            grids4d_vec4: GridStorage::new(),
            objects: Vec::new(),
        })
    }
    /// Upstream `getGridPointer<T>` dispatch (returns pool index).
    pub fn get_grid_pointer(&mut self, elem: GridElem) -> usize {
        let s = self.grid_size;
        match elem {
            GridElem::Int => self.grids_int.get(s),
            GridElem::Real => self.grids_real.get(s),
            GridElem::Vec3 => self.grids_vec.get(s),
            GridElem::Vec4 => self.grids_vec4.get(s),
        }
    }
    pub fn free_grid_pointer(&mut self, elem: GridElem, index: usize) {
        match elem {
            GridElem::Int => self.grids_int.release(index),
            GridElem::Real => self.grids_real.release(index),
            GridElem::Vec3 => self.grids_vec.release(index),
            GridElem::Vec4 => self.grids_vec4.release(index),
        }
    }
    pub fn get_grid4d_pointer(&mut self, elem: GridElem) -> usize {
        let t = if self.fourth_dim > 0 { self.fourth_dim } else { 1 };
        let s = Vec3i::new(self.grid_size.x * t, self.grid_size.y,
                           self.grid_size.z);
        match elem {
            GridElem::Int => self.grids4d_int.get(s),
            GridElem::Real => self.grids4d_real.get(s),
            GridElem::Vec3 => self.grids4d_vec.get(s),
            GridElem::Vec4 => self.grids4d_vec4.get(s),
        }
    }
    pub fn free_grid4d_pointer(&mut self, elem: GridElem, index: usize) {
        match elem {
            GridElem::Int => self.grids4d_int.release(index),
            GridElem::Real => self.grids4d_real.release(index),
            GridElem::Vec3 => self.grids4d_vec.release(index),
            GridElem::Vec4 => self.grids4d_vec4.release(index),
        }
    }
    /// Upstream `create(type, name)`: registry form (no Python objects).
    pub fn create(&mut self, type_name: &str, name: &str)
        -> Result<usize, String>
    {
        if type_name.is_empty() {
            return Err("Need to specify object type. Use e.g. \
                        Solver.create(FlagGrid, ...) or \
                        Solver.create(type=FlagGrid, ...)".into());
        }
        self.objects.push((type_name.to_string(), name.to_string()));
        Ok(self.objects.len() - 1)
    }
    /// Upstream `step`: advance time, roll over frames.
    pub fn step(&mut self) {
        self.time_per_frame += self.dt;
        self.time_total += self.dt;
        if self.time_per_frame + VECTOR_EPSILON > self.frame_length {
            self.frame += 1;
            self.time_total = self.frame as Real * self.frame_length;
            self.time_per_frame = 0.0;
            self.lock_dt = false;
        }
    }
    /// Upstream `printMemInfo` as a returned string.
    pub fn print_mem_info(&self) -> String {
        format!(
            "Allocated grids: int {}/{}, real {}/{}, vec3 {}/{}, vec4 {}/{}; \
             4d int {}/{}, real {}/{}, vec3 {}/{}, vec4 {}/{}",
            self.grids_int.used, self.grids_int.grids.len(),
            self.grids_real.used, self.grids_real.grids.len(),
            self.grids_vec.used, self.grids_vec.grids.len(),
            self.grids_vec4.used, self.grids_vec4.grids.len(),
            self.grids4d_int.used, self.grids4d_int.grids.len(),
            self.grids4d_real.used, self.grids4d_real.grids.len(),
            self.grids4d_vec.used, self.grids4d_vec.grids.len(),
            self.grids4d_vec4.used, self.grids4d_vec4.grids.len(),
        )
    }
    /// Upstream `adaptTimestep(maxVel)`: CFL clamp plus frame-boundary
    /// snapping (finish the frame, or split into two locked half steps).
    pub fn adapt_timestep(&mut self, max_vel: Real) {
        let mvt = max_vel * self.dt;
        if !self.lock_dt {
            self.dt = (self.dt * (self.cfl_cond / (mvt + 1e-5)))
                .min(self.dt_max).max(self.dt_min);
            if self.time_per_frame + self.dt * 1.05 > self.frame_length {
                self.dt = (self.frame_length - self.time_per_frame) + 1e-4;
            } else if self.time_per_frame + self.dt + self.dt_min
                    > self.frame_length
                || self.time_per_frame + self.dt * 1.25 > self.frame_length
            {
                self.dt = (self.frame_length - self.time_per_frame + 1e-4) * 0.5;
                self.lock_dt = true;
            }
        }
        debug_assert!(self.dt > self.dt_min / 2.0,
                      "Invalid dt encountered! Shouldnt happen...");
    }
}
impl Drop for FluidSolver {
    /// Upstream destructor frees all eight storages.
    fn drop(&mut self) {
        self.grids_int.free(); self.grids_real.free();
        self.grids_vec.free(); self.grids_vec4.free();
        self.grids4d_int.free(); self.grids4d_real.free();
        self.grids4d_vec.free(); self.grids4d_vec4.free();
    }
}
static DEBUG_LEVEL: AtomicI32 = AtomicI32::new(1);
/// Upstream `mantaMsg(out, level)`: message sink gated by debug level.
pub fn manta_msg(out: &str, level: i32) -> Option<String> {
    if DEBUG_LEVEL.load(Ordering::Relaxed) >= level {
        Some(out.to_string())
    } else {
        None
    }
}
/// Upstream `printBuildInfo`.
pub fn print_build_info() -> String {
    "MantaFlow commit d5d9a6c28daa8f21426d7a285f48639c0d8fd13f".to_string()
}
/// Upstream `setDebugLevel(level)`.
pub fn set_debug_level(level: i32) {
    DEBUG_LEVEL.store(level, Ordering::Relaxed);
}
pub fn debug_level() -> i32 { DEBUG_LEVEL.load(Ordering::Relaxed) }
/// Upstream `assertNumpy`: this port has no NumPy bridge; reports false
/// instead of raising, so callers can branch.
pub fn assert_numpy() -> bool { false }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn step_rolls_frame() {
        let mut s = FluidSolver::new(Vec3i::new(4, 4, 1), 2, -1).unwrap();
        s.dt = 0.6;
        s.step();
        assert_eq!(s.frame, 0);
        s.step();
        assert_eq!(s.frame, 1);
        assert_eq!(s.time_total, 1.0);
        assert_eq!(s.time_per_frame, 0.0);
    }
    #[test]
    fn adapt_clamps_and_snaps() {
        let mut s = FluidSolver::new(Vec3i::new(4, 4, 4), 3, -1).unwrap();
        s.dt_min = 0.01; s.dt_max = 0.5; s.cfl_cond = 1.0; s.dt = 0.5;
        s.adapt_timestep(10.0);
        assert!(s.dt < 0.5 && s.dt >= 0.01);
        // Near frame end: snap to finish the frame.
        s.time_per_frame = 0.95; s.dt = 0.5; s.lock_dt = false;
        s.adapt_timestep(0.0);
        assert!((s.dt - 0.0501).abs() < 1e-3, "dt {}", s.dt);
    }
    #[test]
    fn pool_and_helpers() {
        let mut s = FluidSolver::new(Vec3i::new(4, 4, 4), 3, 2).unwrap();
        let i = s.get_grid_pointer(GridElem::Real);
        assert_eq!(s.grids_real.grids[i].len(), 64);
        s.free_grid_pointer(GridElem::Real, i);
        let j = s.get_grid4d_pointer(GridElem::Int);
        assert_eq!(s.grids4d_int.grids[j].len(), 128);
        assert!(s.print_mem_info().contains("Allocated grids"));
        assert!(s.create("", "x").is_err());
        assert!(s.create("FlagGrid", "flags").is_ok());
        set_debug_level(1);
        assert!(manta_msg("hi", 1).is_some());
        assert!(manta_msg("hi", 5).is_none());
        assert!(!assert_numpy());
    }
}
