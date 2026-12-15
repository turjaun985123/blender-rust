//! Rust mirror of `source/blender/ikplugin/intern/iksolver_plugin.h` (7d892b4e).
//! Legacy IK entry points: four hooks only; cache/param/test slots stay null.

pub const ORIGINAL_PATH: &str = "source/blender/ikplugin/intern/iksolver_plugin.h";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)] pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)] pub struct Scene { pub frame_current: f32 }
#[derive(Clone, Debug, Default)] pub struct bPose { pub iksolver: i32, pub flag: u32 }
#[derive(Clone, Debug, Default)] pub struct Object { pub name: String, pub pose: Option<bPose> }
#[derive(Clone, Debug, Default)]
pub struct bPoseChannel { pub name: String, pub flag: u32, pub constflag: u32 }

pub const POSE_IKTREE: u32 = 1 << 0;
pub const POSE_WAS_REBUILT: u32 = 1 << 0;
pub const PCHAN_HAS_IK: u32 = 1 << 0;
pub const MAX_CHAIN_SEGMENTS: usize = 255;
pub const DEFAULT_ITERATIONS: i32 = 500;
pub const IK_STRETCH_STIFF_MIN: f32 = 0.0;
pub const IK_STRETCH_STIFF_MAX: f32 = 1.0;

pub type IksolverInitializeTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, f32);
pub type IksolverExecuteTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, Option<&mut bPoseChannel>, f32);
pub type IksolverReleaseTreeFn = fn(&mut Scene, &mut Object, f32);
pub type IksolverClearDataFn = fn(&mut bPose);

#[derive(Clone, Copy, Default)]
pub struct IksolverPlugin {
    pub initialize_tree: Option<IksolverInitializeTreeFn>,
    pub execute_tree: Option<IksolverExecuteTreeFn>,
    pub release_tree: Option<IksolverReleaseTreeFn>,
    pub clear_data: Option<IksolverClearDataFn>,
}
impl IksolverPlugin {
    pub fn is_complete(&self) -> bool {
        self.initialize_tree.is_some() && self.execute_tree.is_some()
            && self.release_tree.is_some() && self.clear_data.is_some()
    }
}
pub fn channel_needs_tree(pchan: &bPoseChannel) -> bool { pchan.constflag & PCHAN_HAS_IK != 0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        assert_eq!(MAX_CHAIN_SEGMENTS, 255);
        assert!(!IksolverPlugin::default().is_complete());
        assert!(channel_needs_tree(&bPoseChannel { constflag: PCHAN_HAS_IK, ..Default::default() }));
        assert!(!channel_needs_tree(&bPoseChannel::default()));
    }
}
