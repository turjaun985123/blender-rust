//! Rust mirror of `source/blender/ikplugin/intern/itasc_plugin.h` (7d892b4e).
//! iTaSC entry points: four core hooks plus cache/param/test extras.

pub const ORIGINAL_PATH: &str = "source/blender/ikplugin/intern/itasc_plugin.h";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)] pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)] pub struct Scene { pub frame_current: f32 }
#[derive(Clone, Debug, Default)]
pub struct bPose { pub iksolver: i32, pub has_ikdata: bool, pub itasc_param_dirty: bool }
#[derive(Clone, Debug, Default)] pub struct Object { pub name: String, pub pose: Option<bPose> }
#[derive(Clone, Debug, Default)] pub struct bPoseChannel { pub name: String }
#[derive(Clone, Debug, Default)]
pub struct bConstraint { pub name: String, pub flag: u32, pub ik_flag: u32 }

pub const CONSTRAINT_DISABLE: u32 = 1 << 0;
pub const CONSTRAINT_OFF: u32 = 1 << 1;
pub const CONSTRAINT_IK_AUTO: u32 = 1 << 0;
pub const CONSTRAINT_IK_TIP: u32 = 1 << 1;
pub const CONSTRAINT_IK_STRETCH: u32 = 1 << 2;
pub const CONSTRAINT_IK_POS: u32 = 1 << 3;
pub const CONSTRAINT_IK_ROT: u32 = 1 << 4;
pub const ANIM_FEEDBACK: f32 = 0.8;
pub const MAX_CHAIN_SEGMENTS: usize = 255;

pub type ItascInitializeTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, f32);
pub type ItascExecuteTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, Option<&mut bPoseChannel>, f32);
pub type ItascReleaseTreeFn = fn(&mut Scene, &mut Object, f32);
pub type ItascPoseFn = fn(&mut bPose);
pub type ItascTestConstraintFn = fn(&Object, &mut bConstraint);

#[derive(Clone, Copy, Default)]
pub struct ItascPlugin {
    pub initialize_tree: Option<ItascInitializeTreeFn>,
    pub execute_tree: Option<ItascExecuteTreeFn>,
    pub release_tree: Option<ItascReleaseTreeFn>,
    pub clear_data: Option<ItascPoseFn>,
    pub clear_cache: Option<ItascPoseFn>,
    pub update_param: Option<ItascPoseFn>,
    pub test_constraint: Option<ItascTestConstraintFn>,
}
impl ItascPlugin {
    pub fn filled_slots(&self) -> usize {
        [self.initialize_tree.is_some(), self.execute_tree.is_some(), self.release_tree.is_some(),
         self.clear_data.is_some(), self.clear_cache.is_some(), self.update_param.is_some(),
         self.test_constraint.is_some()].iter().filter(|b| **b).count()
    }
    pub fn is_complete(&self) -> bool { self.filled_slots() == 7 }
}
/// itasc_test_constraint only acts on auto-IK constraints upstream.
pub fn test_constraint_applies(cons: &bConstraint) -> bool { cons.ik_flag & CONSTRAINT_IK_AUTO != 0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slots_and_auto() {
        assert!(!ItascPlugin::default().is_complete());
        assert!(test_constraint_applies(&bConstraint { ik_flag: CONSTRAINT_IK_AUTO, ..Default::default() }));
        assert!(!test_constraint_applies(&bConstraint::default()));
    }
}
