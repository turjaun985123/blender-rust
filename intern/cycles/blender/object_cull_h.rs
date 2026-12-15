//! Camera/distance culling declarations for viewport object sync.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/object_cull.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: Blender Scene/Object RNA are stand-ins";

pub type Float3 = [f32; 3];
/// Row-major transform; rows are Cycles x/y/z/w vectors.
pub type Transform = [[f32; 4]; 4];

pub fn transform_identity() -> Transform {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}

pub fn transform_point(t: &Transform, p: Float3) -> Float3 {
    let mut out = [0.0f32; 3];
    for (i, row) in t.iter().take(3).enumerate() {
        out[i] = row[0]*p[0] + row[1]*p[1] + row[2]*p[2] + row[3];
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraType { Perspective, Orthographic, Panorama, Custom }

#[derive(Clone, Copy, Debug)]
pub struct CullSceneSettings {
    pub simplify: bool,
    pub multiview: bool,
    pub camera_type: CameraType,
    pub use_camera_cull: bool,
    pub use_distance_cull: bool,
    pub camera_cull_margin: f32,
    pub distance_cull_margin: f32,
}

impl Default for CullSceneSettings {
    fn default() -> Self {
        Self { simplify: false, multiview: false, camera_type: CameraType::Perspective,
            use_camera_cull: false, use_distance_cull: false,
            camera_cull_margin: 0.0, distance_cull_margin: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CullObjectSettings {
    pub use_camera_cull: bool,
    pub use_distance_cull: bool,
    pub boundbox_corners: Option<[Float3; 8]>,
}

#[derive(Clone, Debug, Default)]
pub struct BlenderObjectCulling {
    pub use_scene_camera_cull: bool,
    pub use_camera_cull: bool,
    pub camera_cull_margin: f32,
    pub use_scene_distance_cull: bool,
    pub use_distance_cull: bool,
    pub distance_cull_margin: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_point() {
        assert_eq!(transform_point(&transform_identity(), [1.0,2.0,3.0]), [1.0,2.0,3.0]);
    }
}
