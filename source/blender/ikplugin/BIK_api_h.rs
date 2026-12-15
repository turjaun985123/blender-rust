//! Rust mirror of `source/blender/ikplugin/BIK_api.h` (upstream 7d892b4e).
//! Public entry points of the IK plugin layer; which solver backs them
//! (legacy IK or iTaSC) is selected per-pose by the plugin table in
//! `intern/ikplugin_api.cc`. DNA types are stand-ins with only the
//! fields this layer reads.

pub const ORIGINAL_PATH: &str = "source/blender/ikplugin/BIK_api.h";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IkSolverKind {
    #[default]
    Legacy,
    Itasc,
}
impl IkSolverKind {
    pub fn from_index(index: i32, available: &[IkSolverKind]) -> Option<Self> {
        if index < 0 { None } else { available.get(index as usize).copied() }
    }
    pub fn name(self) -> &'static str {
        match self { Self::Legacy => "Legacy IK", Self::Itasc => "iTaSC" }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)]
pub struct Scene { pub frame_current: f32, pub subframe: f32 }
impl Scene { pub fn ctime(&self) -> f32 { self.frame_current + self.subframe } }

pub const POSE_IKTREE: u32 = 1 << 0;
pub const POSE_CHAIN: u32 = 1 << 1;
pub const POSE_DONE: u32 = 1 << 2;
pub const PCHAN_HAS_IK: u32 = 1 << 0;
pub const POSE_WAS_REBUILT: u32 = 1 << 0;
pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 23;
pub const CONSTRAINT_DISABLE: u32 = 1 << 0;
pub const CONSTRAINT_OFF: u32 = 1 << 1;

#[derive(Clone, Debug, Default)]
pub struct bPoseChannel {
    pub name: String,
    pub parent: Option<usize>,
    pub flag: u32,
    pub constflag: u32,
}
#[derive(Clone, Debug, Default)]
pub struct bPose {
    /// Index into the plugin table; negative/out-of-range = no solver.
    pub iksolver: i32,
    pub channels: Vec<bPoseChannel>,
    pub flag: u32,
    pub has_ikdata: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub pose: Option<bPose>,
    pub is_armature: bool,
}
#[derive(Clone, Debug, Default)]
pub struct bConstraint {
    pub name: String,
    pub constraint_type: i32,
    pub flag: u32,
    pub enforce: f32,
}

pub type BikInitTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, f32);
pub type BikExecuteTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, Option<usize>, f32);
pub type BikReleaseTreeFn = fn(&mut Scene, &mut Object, f32);
pub type BikPoseFn = fn(&mut bPose);
pub type BikTestConstraintFn = fn(&Object, &mut bConstraint);

/// The seven public functions as a vtable; dispatch lives in ikplugin_api.cc.
#[derive(Clone, Copy, Default)]
pub struct BikApi {
    pub init_tree: Option<BikInitTreeFn>,
    pub execute_tree: Option<BikExecuteTreeFn>,
    pub release_tree: Option<BikReleaseTreeFn>,
    pub clear_data: Option<BikPoseFn>,
    pub clear_cache: Option<BikPoseFn>,
    pub update_param: Option<BikPoseFn>,
    pub test_constraint: Option<BikTestConstraintFn>,
}
impl BikApi {
    pub fn is_complete(&self) -> bool {
        self.init_tree.is_some() && self.execute_tree.is_some() && self.release_tree.is_some()
    }
    /// Optional hooks exist only for iTaSC; legacy leaves them null.
    pub fn optional_hook_count(&self) -> usize {
        [self.clear_cache.is_some(), self.update_param.is_some(), self.test_constraint.is_some()]
            .iter().filter(|b| **b).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn solver_index_bounds() {
        let a = [IkSolverKind::Legacy, IkSolverKind::Itasc];
        assert_eq!(IkSolverKind::from_index(1, &a), Some(IkSolverKind::Itasc));
        assert_eq!(IkSolverKind::from_index(-1, &a), None);
        assert_eq!(IkSolverKind::from_index(2, &a), None);
        assert_eq!(Scene { frame_current: 10.0, subframe: 0.5 }.ctime(), 10.5);
    }
}
