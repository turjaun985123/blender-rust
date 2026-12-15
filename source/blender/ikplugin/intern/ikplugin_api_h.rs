//! Rust mirror of `source/blender/ikplugin/intern/ikplugin_api.h` (7d892b4e).
//! The `IKPlugin` vtable: one row per backend. Legacy fills four slots,
//! iTaSC all seven; null slots are skipped by the dispatcher.

pub const ORIGINAL_PATH: &str = "source/blender/ikplugin/intern/ikplugin_api.h";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)] pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)] pub struct Scene { pub frame_current: f32 }
#[derive(Clone, Debug, Default)] pub struct bPose { pub iksolver: i32, pub has_ikdata: bool }
#[derive(Clone, Debug, Default)] pub struct Object { pub name: String, pub pose: Option<bPose> }
#[derive(Clone, Debug, Default)] pub struct bPoseChannel { pub name: String }
#[derive(Clone, Debug, Default)] pub struct bConstraint { pub name: String, pub flag: u32 }

pub type InitializeTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, f32);
pub type ExecuteTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, Option<&mut bPoseChannel>, f32);
pub type ReleaseTreeFn = fn(&mut Scene, &mut Object, f32);
pub type PoseFn = fn(&mut bPose);
pub type TestConstraintFn = fn(&Object, &mut bConstraint);

#[derive(Clone, Copy, Default)]
pub struct IKPlugin {
    pub initialize_tree_func: Option<InitializeTreeFn>,
    pub execute_tree_func: Option<ExecuteTreeFn>,
    pub release_tree_func: Option<ReleaseTreeFn>,
    /// `remove_armature_func` upstream; invoked by BIK_clear_data.
    pub remove_armature_func: Option<PoseFn>,
    pub clear_cache: Option<PoseFn>,
    pub update_param: Option<PoseFn>,
    pub test_constraint: Option<TestConstraintFn>,
}
impl IKPlugin {
    pub const SENTINEL: Self = Self {
        initialize_tree_func: None, execute_tree_func: None, release_tree_func: None,
        remove_armature_func: None, clear_cache: None, update_param: None, test_constraint: None,
    };
    pub fn filled_slots(&self) -> usize {
        [self.initialize_tree_func.is_some(), self.execute_tree_func.is_some(),
         self.release_tree_func.is_some(), self.remove_armature_func.is_some(),
         self.clear_cache.is_some(), self.update_param.is_some(), self.test_constraint.is_some()]
            .iter().filter(|b| **b).count()
    }
    pub fn is_sentinel(&self) -> bool { self.filled_slots() == 0 }
    pub fn has_core_lifecycle(&self) -> bool {
        self.initialize_tree_func.is_some() && self.execute_tree_func.is_some()
            && self.release_tree_func.is_some() && self.remove_armature_func.is_some()
    }
    pub fn has_itasc_extras(&self) -> bool {
        self.clear_cache.is_some() && self.update_param.is_some() && self.test_constraint.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn noop(_: &mut bPose) {}
    #[test]
    fn sentinel_and_partial() {
        assert!(IKPlugin::SENTINEL.is_sentinel());
        let p = IKPlugin { remove_armature_func: Some(noop), ..Default::default() };
        assert_eq!(p.filled_slots(), 1);
        assert!(!p.has_core_lifecycle() && !p.has_itasc_extras());
    }
}
