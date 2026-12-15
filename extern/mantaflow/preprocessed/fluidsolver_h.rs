//! Fluid solver interface (`fluidsolver.h`): `FluidSolver` state — grid
//! size, timestep/CFL controls, frame bookkeeping, and the pooled grid
//! storage (`GridStorage<T>`) every MantaFlow object allocates from.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fluidsolver.h";
pub const ORIGINAL_LINES: u32 = 396;
pub const STATUS: &str =
    "written-partial: generated Python property/method wrappers unported";
pub type Real = f32;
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
/// Pooled grid buffers (upstream `FluidSolver::GridStorage<T>`): `get`
/// hands out a buffer of the requested size, reusing released ones;
/// `release` returns it to the pool; `free` drops everything.
#[derive(Clone, Debug, Default)]
pub struct GridStorage<T: Clone + Default> {
    pub grids: Vec<Vec<T>>,
    pub used: usize,
}
impl<T: Clone + Default> GridStorage<T> {
    pub fn new() -> Self { Self { grids: Vec::new(), used: 0 } }
    /// Index of a buffer with at least `size` elements (zero-filled tail).
    pub fn get(&mut self, size: Vec3i) -> usize {
        let n = size.volume();
        if let Some(i) = self.grids.iter().position(|g| g.len() >= n) {
            let g = self.grids.remove(i);
            self.grids.push(g);
        } else {
            self.grids.push(vec![T::default(); n]);
        }
        self.used += 1;
        self.grids.len() - 1
    }
    pub fn release(&mut self, _index: usize) {
        self.used = self.used.saturating_sub(1);
    }
    pub fn free(&mut self) { self.grids.clear(); self.used = 0; }
    pub fn allocated(&self) -> usize { self.grids.len() }
    pub fn bytes(&self) -> usize {
        self.grids.iter().map(|g| g.len() * std::mem::size_of::<T>()).sum()
    }
}
/// Object kinds `FluidSolver::create` can instantiate by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbType {
    FlagGrid, RealGrid, IntGrid, VecGrid, MacGrid, LevelsetGrid,
    BasicParticleSystem, Mesh, NoiseField, Grid4Real, Grid4Int,
    Grid4Vec3, Grid4Vec4, Unknown,
}
impl PbType {
    pub fn from_name(name: &str) -> Self {
        match name {
            "FlagGrid" => Self::FlagGrid,
            "RealGrid" => Self::RealGrid,
            "IntGrid" => Self::IntGrid,
            "VecGrid" => Self::VecGrid,
            "MACGrid" => Self::MacGrid,
            "LevelsetGrid" => Self::LevelsetGrid,
            "BasicParticleSystem" => Self::BasicParticleSystem,
            "Mesh" => Self::Mesh,
            "NoiseField" => Self::NoiseField,
            "Grid4Real" => Self::Grid4Real,
            "Grid4Int" => Self::Grid4Int,
            "Grid4Vec3" => Self::Grid4Vec3,
            "Grid4Vec4" => Self::Grid4Vec4,
            _ => Self::Unknown,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Self::FlagGrid => "FlagGrid", Self::RealGrid => "RealGrid",
            Self::IntGrid => "IntGrid", Self::VecGrid => "VecGrid",
            Self::MacGrid => "MACGrid", Self::LevelsetGrid => "LevelsetGrid",
            Self::BasicParticleSystem => "BasicParticleSystem",
            Self::Mesh => "Mesh", Self::NoiseField => "NoiseField",
            Self::Grid4Real => "Grid4Real", Self::Grid4Int => "Grid4Int",
            Self::Grid4Vec3 => "Grid4Vec3", Self::Grid4Vec4 => "Grid4Vec4",
            Self::Unknown => "",
        }
    }
    pub fn is_grid4d(&self) -> bool {
        matches!(self, Self::Grid4Real | Self::Grid4Int
            | Self::Grid4Vec3 | Self::Grid4Vec4)
    }
}
/// Upstream `FluidSolver`. Field names keep the upstream `m` prefix
/// mapping in comments; Rust fields are snake_case.
#[derive(Clone, Debug)]
pub struct FluidSolver {
    pub dt: Real,            // mDt
    pub time_total: Real,    // mTimeTotal
    pub frame: i32,          // mFrame
    pub cfl_cond: Real,      // mCflCond
    pub dt_min: Real,        // mDtMin
    pub dt_max: Real,        // mDtMax
    pub frame_length: Real,  // mFrameLength
    pub time_per_frame: Real,// mTimePerFrame
    pub grid_size: Vec3i,    // mGridSize
    pub dim: i32,            // mDim
    pub lock_dt: bool,       // mLockDt
    pub fourth_dim: i32,     // mFourthDim
    pub grids_int: GridStorage<i32>,
    pub grids_real: GridStorage<Real>,
    pub grids_vec: GridStorage<Vec3>,
    pub grids_vec4: GridStorage<Vec4>,
    pub grids4d_int: GridStorage<i32>,
    pub grids4d_real: GridStorage<Real>,
    pub grids4d_vec: GridStorage<Vec3>,
    pub grids4d_vec4: GridStorage<Vec4>,
    pub objects: Vec<(PbType, String)>,
}
impl FluidSolver {
    /// Upstream constructor defaults: dt 1, CFL 1000, dt range [1, 1],
    /// frame length 1. Errors mirror upstream assertions.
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
    pub fn get_grid_size(&self) -> Vec3i { self.grid_size }
    pub fn is_3d(&self) -> bool { self.dim == 3 }
    /// Cell count including the optional fourth dimension.
    pub fn cell_count(&self) -> usize {
        let t = if self.fourth_dim > 0 { self.fourth_dim as usize } else { 1 };
        self.grid_size.volume() * t
    }
    /// Upstream `create`: register a named object of the given type.
    pub fn create(&mut self, ty: PbType, name: &str) -> Result<usize, String> {
        if ty == PbType::Unknown {
            return Err("Need to specify object type. Use e.g. \
                        Solver.create(FlagGrid, ...)".into());
        }
        self.objects.push((ty, name.to_string()));
        Ok(self.objects.len() - 1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_validation() {
        let s = FluidSolver::new(Vec3i::new(8, 8, 8), 3, -1).unwrap();
        assert_eq!(s.dt, 1.0);
        assert_eq!(s.cfl_cond, 1000.0);
        assert!(FluidSolver::new(Vec3i::new(8, 8, 8), 2, -1).is_err());
        assert!(FluidSolver::new(Vec3i::new(8, 8, 1), 4, 4).is_err());
    }
    #[test]
    fn storage_pool() {
        let mut st: GridStorage<Real> = GridStorage::new();
        let a = st.get(Vec3i::new(4, 4, 4));
        assert_eq!(st.grids[a].len(), 64);
        st.release(a);
        let _b = st.get(Vec3i::new(2, 2, 2));
        assert_eq!(st.allocated(), 1);
        st.free();
        assert_eq!(st.allocated(), 0);
    }
    #[test]
    fn create_types() {
        let mut s = FluidSolver::new(Vec3i::new(4, 4, 1), 2, -1).unwrap();
        assert!(s.create(PbType::from_name("FlagGrid"), "flags").is_ok());
        assert!(s.create(PbType::Unknown, "x").is_err());
        assert!(PbType::Grid4Real.is_grid4d());
    }
}
