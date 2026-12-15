//! Rust port of Mantaflow `plugin/ptsplugins.cpp` (preprocessed upstream).
//!
//! Third-party code: Mantaflow fluid solver framework. The upstream file
//! header states GNU GPL terms, while the vendored Mantaflow tree is
//! distributed under Apache License 2.0 (`extern/mantaflow/README.blender`);
//! both are noted here. Independent Rust reimplementation of the public
//! behaviour. Generated Python registration (`_W_*`/`PbRegister_*`), TBB
//! `KernelBase` scaffolding and solver-parent `getDt()` lookup are not
//! ported; `dt` is explicit. Particle activity/compression bookkeeping of
//! `BasicParticleSystem` is represented by a plain position slice.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/ptsplugins.cpp";
pub const ORIGINAL_LINES: u32 = 502;
pub const STATUS: &str =
    "written-partial: PbRegister/Python wrappers, TBB KernelBase scaffolding, BasicParticleSystem activity/compression and FluidSolver dt lookup unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: Real) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// Exclusion test shared by the kernels: skip when a type array is given
/// and the particle's type bits intersect `exclude`.
fn excluded(ptype: Option<&[i32]>, idx: usize, exclude: i32) -> bool {
    match ptype {
        Some(types) => types.get(idx).map_or(false, |t| t & exclude != 0),
        None => false,
    }
}

/// `addForcePvel` (`KnAddForcePvel`): vel += a * dt, honouring exclusion.
pub fn add_force_pvel(
    vel: &mut [Vec3],
    accel: Vec3,
    dt: Real,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    let da = scale(accel, dt);
    for (idx, v) in vel.iter_mut().enumerate() {
        if !excluded(ptype, idx, exclude) {
            *v = add(*v, da);
        }
    }
}

/// `updateVelocityFromDeltaPos`: vel = (pos - x_prev) / dt.
pub fn update_velocity_from_delta_pos(
    pos: &[Vec3],
    vel: &mut [Vec3],
    x_prev: &[Vec3],
    dt: Real,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    let over_dt = 1.0 / dt;
    for idx in 0..vel.len().min(pos.len()).min(x_prev.len()) {
        if !excluded(ptype, idx, exclude) {
            vel[idx] = scale(sub(pos[idx], x_prev[idx]), over_dt);
        }
    }
}

/// `eulerStep` (`KnStepEuler`): pos += vel * dt.
pub fn euler_step(
    pos: &mut [Vec3],
    vel: &[Vec3],
    dt: Real,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    for idx in 0..pos.len().min(vel.len()) {
        if !excluded(ptype, idx, exclude) {
            pos[idx] = add(pos[idx], scale(vel[idx], dt));
        }
    }
}

/// Flag grid view needed by `setPartType`: cell flags, x-fastest.
#[derive(Clone, Debug, PartialEq)]
pub struct FlagGrid {
    pub size: [usize; 3],
    pub data: Vec<i32>,
}

impl FlagGrid {
    pub fn new(size: [usize; 3], fill: i32) -> Self {
        Self { size, data: vec![fill; size[0] * size[1] * size[2]] }
    }
    /// `isInBounds(pos, 0)`: position inside the domain.
    pub fn pos_in_bounds(&self, pos: Vec3) -> bool {
        (0..3).all(|c| pos[c] >= 0.0 && pos[c] < self.size[c] as Real)
    }
    /// `getAt(pos)`: flags of the cell containing `pos` (floor).
    pub fn flags_at(&self, pos: Vec3) -> i32 {
        let i = pos[0].floor() as usize;
        let j = pos[1].floor() as usize;
        let k = (pos[2].floor() as usize).min(self.size[2] - 1);
        self.data[(k * self.size[1] + j) * self.size[0] + i]
    }
}

/// `setPartType` (`KnSetPartType`): particles whose current type intersects
/// `stype` and which sit in a cell flagged `cflag` are re-marked `mark`
/// (assignment, not OR — matching upstream).
pub fn set_part_type(
    ptype: &mut [i32],
    pos: &[Vec3],
    mark: i32,
    stype: i32,
    flags: &FlagGrid,
    cflag: i32,
) {
    for idx in 0..ptype.len().min(pos.len()) {
        let p = pos[idx];
        if flags.pos_in_bounds(p) && flags.flags_at(p) & cflag != 0 && ptype[idx] & stype != 0 {
            ptype[idx] = mark;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn force_respects_exclusion() {
        let mut vel = vec![[0.0; 3], [1.0, 0.0, 0.0]];
        add_force_pvel(&mut vel, [0.0, -9.8, 0.0], 0.5, Some(&[0, 4]), 4);
        assert_eq!(vel[0], [0.0, -4.9, 0.0]);
        assert_eq!(vel[1], [1.0, 0.0, 0.0]);
    }

    #[test]
    fn delta_pos_and_euler_round_trip() {
        let prev = vec![[1.0, 2.0, 3.0]];
        let mut pos = vec![[1.5, 2.0, 2.0]];
        let mut vel = vec![[0.0; 3]];
        update_velocity_from_delta_pos(&pos, &mut vel, &prev, 0.25, None, 0);
        assert_eq!(vel[0], [2.0, 0.0, -4.0]);
        euler_step(&mut pos, &vel, 0.25, None, 0);
        assert_eq!(pos[0], [2.0, 2.0, 1.0]);
    }

    #[test]
    fn set_part_type_marks_only_matching() {
        let mut flags = FlagGrid::new([2, 1, 1], 0);
        flags.data[1] = 8;
        let pos = vec![[0.5, 0.5, 0.5], [1.5, 0.5, 0.5], [9.0, 0.5, 0.5]];
        let mut ptype = vec![1, 1, 1];
        set_part_type(&mut ptype, &pos, 7, 1, &flags, 8);
        assert_eq!(ptype, vec![1, 7, 1]);
    }
}
