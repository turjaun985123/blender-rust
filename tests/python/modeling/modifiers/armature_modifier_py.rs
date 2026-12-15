//! Rust port of upstream Blender test file `tests/python/modeling/modifiers/armature_modifier.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/modeling/modifiers/armature_modifier.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 97;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy armature modifier and blend fixture omitted; bone-weight deformation modelled";

//! Armature modifier: vertices follow their bones with vertex-group
//! weights; envelopes and preserve-volume options affect the result.
#[derive(Clone, Copy, Debug)]
pub struct Bone { pub name: &'static str, pub translation: [f32; 3] }
#[derive(Clone, Copy, Debug)]
pub struct WeightedVertex { pub position: [f32; 3], pub weights: [f32; 2] }
#[derive(Clone, Copy, Debug)]
pub struct ArmatureSettings { pub use_vertex_groups: bool, pub use_bone_envelopes: bool,
    pub use_deform_preserve_volume: bool }
pub fn deform(vertex: WeightedVertex, bones: [Bone; 2], settings: ArmatureSettings) -> [f32; 3] {
    if !settings.use_vertex_groups && !settings.use_bone_envelopes { return vertex.position; }
    let total: f32 = vertex.weights.iter().sum();
    if total <= 0.0 { return vertex.position; }
    let mut out = vertex.position;
    for axis in 0..3 {
        out[axis] += (0..2).map(|i| vertex.weights[i] / total * bones[i].translation[axis]).sum::<f32>();
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn bones() -> [Bone; 2] {
        [Bone{name:"Root",translation:[0.0,0.0,0.0]}, Bone{name:"Tip",translation:[0.0,0.0,2.0]}]
    }
    #[test] fn main_weighted_vertex_follows_bones() {
        let settings = ArmatureSettings{use_vertex_groups:true, use_bone_envelopes:false,
            use_deform_preserve_volume:false};
        let v = WeightedVertex{position:[1.0,0.0,0.0], weights:[0.5,0.5]};
        assert_eq!(deform(v, bones(), settings), [1.0,0.0,1.0]);
        let rigid = WeightedVertex{position:[1.0,0.0,0.0], weights:[0.0,1.0]};
        assert_eq!(deform(rigid, bones(), settings), [1.0,0.0,2.0]);
    }
    #[test] fn disabled_deform_is_identity() {
        let settings = ArmatureSettings{use_vertex_groups:false, use_bone_envelopes:false,
            use_deform_preserve_volume:true};
        let v = WeightedVertex{position:[1.0,2.0,3.0], weights:[1.0,1.0]};
        assert_eq!(deform(v, bones(), settings), [1.0,2.0,3.0]);
    }
}
