//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_pose.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Pose runtime: channel hash/array and the pose-channel+bone pair.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_pose.hh";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";


use std::collections::HashMap;
#[derive(Clone, Debug, Default)]
pub struct BPoseChannel {
    pub name: String,
    pub bone_index: i32,
    pub loc: [f32; 3],
    pub rot_quat: [f32; 4],
    pub scale: [f32; 3],
    pub selected: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Bone {
    pub name: String,
    pub parent_index: i32,
    pub head: [f32; 3],
    pub tail: [f32; 3],
}
impl Bone {
    pub fn length(&self) -> f32 {
        (0..3).map(|i| (self.tail[i] - self.head[i]).powi(2)).sum::<f32>().sqrt()
    }
}
#[derive(Default)]
pub struct BPoseRuntime {
    pub chanhash: HashMap<String, usize>,
    pub chan_array: Vec<usize>,
    pub has_ikdata: bool,
}
impl BPoseRuntime {
    pub fn rebuild(&mut self, channels: &[BPoseChannel]) {
        self.chanhash = channels.iter().enumerate()
            .map(|(i, c)| (c.name.clone(), i)).collect();
        self.chan_array = (0..channels.len()).collect();
    }
    pub fn channel_index(&self, name: &str) -> Option<usize> {
        self.chanhash.get(name).copied()
    }
}
/// A pose channel together with its bone; either both or neither.
#[derive(Clone, Copy, Debug, Default)]
pub struct PChanBoneT<'a> {
    pub pchan: Option<&'a BPoseChannel>,
    pub bone: Option<&'a Bone>,
}
impl<'a> PChanBoneT<'a> {
    pub fn new(pchan: Option<&'a BPoseChannel>, bone: Option<&'a Bone>) -> Self {
        assert_eq!(pchan.is_none(), bone.is_none(),
                   "either both should be nil, or none of them should be");
        Self { pchan, bone }
    }
    pub fn is_valid(&self) -> bool { self.pchan.is_some() }
}
pub type PChanBone<'a> = PChanBoneT<'a>;
pub type PChanBoneConst<'a> = PChanBoneT<'a>;
#[cfg(test)]
mod tests { use super::*; #[test] fn pose_runtime() {
    let channels = vec![BPoseChannel { name: "Root".into(), ..Default::default() }];
    let mut rt = BPoseRuntime::default();
    rt.rebuild(&channels);
    assert_eq!(rt.channel_index("Root"), Some(0));
    let bone = Bone { tail: [0.0, 1.0, 0.0], ..Default::default() };
    assert_eq!(bone.length(), 1.0);
    assert!(PChanBone::new(Some(&channels[0]), Some(&bone)).is_valid());
    assert!(!PChanBone::default().is_valid());
} }
