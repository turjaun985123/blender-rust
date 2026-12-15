//! Rust port of upstream Blender file `source/blender/simulation/SIM_mass_spring.h`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Public interface of the mass-spring (cloth/hair) implicit solver: the
//! solver status flags and the entry points the cloth modifier drives.
//! Upstream forward-declares DNA/depsgraph types and free functions over
//! raw pointers; here those become small stand-in types plus traits, so
//! the two solver backends (block-matrix and sparse) can implement one
//! contract. Original behaviour reimplemented; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/simulation/SIM_mass_spring.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Solver outcome flags (`eMassSpringSolverStatus` upstream). Flags are
/// accumulated over the substeps of a frame, so several can be set at
/// once; success alone means every substep converged cleanly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MassSpringSolverStatus(pub u32);

impl MassSpringSolverStatus {
    pub const SUCCESS: Self = Self(1 << 0);
    pub const NUMERICAL_ISSUE: Self = Self(1 << 1);
    pub const NO_CONVERGENCE: Self = Self(1 << 2);
    pub const INVALID_INPUT: Self = Self(1 << 3);

    pub const fn bits(self) -> u32 {
        self.0
    }
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
    /// True only when success is set and no problem flag accompanies it.
    pub const fn is_clean_success(self) -> bool {
        self.0 == Self::SUCCESS.0
    }
    pub const fn has_problem(self) -> bool {
        self.0 & !Self::SUCCESS.0 != 0
    }
}

impl std::ops::BitOr for MassSpringSolverStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
impl std::ops::BitOrAssign for MassSpringSolverStatus {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Stand-in for the upstream `Object` the cloth modifier hangs off.
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
}

/// Stand-in for the evaluated `Depsgraph` handed to a cloth solve.
#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub frame: f32,
}

/// Stand-in for one cached force-field effector. The real evaluation of
/// effector fields lives in blenkernel; the solver only consumes the
/// per-vertex force vectors produced from these.
#[derive(Clone, Debug, Default)]
pub struct EffectorCache {
    pub strength: f32,
    pub falloff: f32,
}

/// The implicit solver state itself (`Implicit_Data` upstream, opaque).
/// Created for a fixed vertex/spring budget, freed by dropping it.
pub trait MassSpringSolver {
    /// `SIM_mass_spring_solver_create(numverts, numsprings)`.
    fn create(numverts: usize, numsprings: usize) -> Self
    where
        Self: Sized;
    /// `SIM_mass_spring_solver_numvert`.
    fn numvert(&self) -> usize;
    /// `SIM_mass_spring_set_implicit_vertex_mass`.
    fn set_implicit_vertex_mass(&mut self, index: usize, mass: f32);
}

/// Stand-in for `ClothModifierData`: owns the solver instance and the
/// cloth state the free functions below operate on. The full modifier
/// data (springs, parameters, collisions) is modelled in the
/// `SIM_mass_spring.cc` port; this header-level view only needs the
/// solver handle plus bookkeeping the interface touches.
#[derive(Debug, Default)]
pub struct ClothModifierData<S> {
    pub solver: Option<S>,
    /// Rest volume captured by `set_volume`, used by pressure forces.
    pub initial_mesh_volume: f32,
}

/// Cloth-level entry points (`SIM_cloth_solver_*`, `SIM_cloth_solve`).
/// Upstream these are free functions over `ClothModifierData`; the trait
/// keeps the same call sequence the modifier evaluation uses:
/// init once, set positions/volume, solve per frame, free at the end.
pub trait ClothSolver {
    /// `SIM_cloth_solver_init`; returns 1 on success upstream.
    fn cloth_solver_init(&mut self, ob: &Object) -> i32;
    /// `SIM_cloth_solver_free`.
    fn cloth_solver_free(&mut self);
    /// `SIM_cloth_solve` for one frame; returns the accumulated status.
    fn cloth_solve(
        &mut self,
        depsgraph: &Depsgraph,
        ob: &Object,
        frame: f32,
        effectors: &[EffectorCache],
    ) -> MassSpringSolverStatus;
    /// `SIM_cloth_solver_set_positions`: push cloth x/v into the solver.
    fn cloth_solver_set_positions(&mut self);
    /// `SIM_cloth_solver_set_volume`: capture the rest volume.
    fn cloth_solver_set_volume(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_flags_accumulate() {
        let mut s = MassSpringSolverStatus::SUCCESS;
        assert!(s.is_clean_success());
        s |= MassSpringSolverStatus::NO_CONVERGENCE;
        assert!(s.contains(MassSpringSolverStatus::SUCCESS));
        assert!(s.has_problem());
        assert!(!s.is_clean_success());
        assert_eq!(MassSpringSolverStatus::INVALID_INPUT.bits(), 8);
    }

    struct DummySolver {
        masses: Vec<f32>,
    }
    impl MassSpringSolver for DummySolver {
        fn create(numverts: usize, _numsprings: usize) -> Self {
            Self { masses: vec![0.0; numverts] }
        }
        fn numvert(&self) -> usize {
            self.masses.len()
        }
        fn set_implicit_vertex_mass(&mut self, index: usize, mass: f32) {
            self.masses[index] = mass;
        }
    }

    #[test]
    fn solver_contract() {
        let mut s = DummySolver::create(3, 2);
        s.set_implicit_vertex_mass(1, 0.5);
        assert_eq!(s.numvert(), 3);
        assert_eq!(s.masses[1], 0.5);
    }
}
