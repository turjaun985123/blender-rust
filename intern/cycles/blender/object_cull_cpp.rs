//! Simplify-mode culling: objects entirely outside the camera frustum
//! (with margin) or farther than the distance margin are skipped. When
//! both tests are enabled an object must fail both to be culled.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/object_cull.cpp";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written-partial: Blender Scene/Object RNA and boundbox cache are stand-ins";

pub type Float3 = [f32; 3];
pub type Transform = [[f32; 4]; 4];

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

#[derive(Clone, Copy, Debug, Default)]
pub struct CullObjectSettings {
    pub use_camera_cull: bool,
    pub use_distance_cull: bool,
    pub boundbox_corners: Option<[Float3; 8]>,
}

/// Camera data the tests need: world-to-NDC projection and position.
#[derive(Clone, Copy, Debug)]
pub struct CullCamera {
    pub world_to_ndc: Transform,
    pub position: Float3,
    pub updated: bool,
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

impl BlenderObjectCulling {
    pub fn new(scene: &CullSceneSettings) -> Self {
        let mut c = Self::default();
        if scene.simplify {
            let supported = matches!(scene.camera_type,
                CameraType::Perspective | CameraType::Orthographic);
            c.use_scene_camera_cull =
                supported && !scene.multiview && scene.use_camera_cull;
            c.use_scene_distance_cull =
                supported && !scene.multiview && scene.use_distance_cull;
            c.camera_cull_margin = scene.camera_cull_margin;
            c.distance_cull_margin = scene.distance_cull_margin;
            if c.distance_cull_margin == 0.0 {
                c.use_scene_distance_cull = false;
            }
        }
        c
    }

    /// Per-object opt-ins; enabling either forces a camera update so the
    /// projection matrix is valid.
    pub fn init_object(&mut self, object: &CullObjectSettings, camera: &mut CullCamera) {
        if !self.use_scene_camera_cull && !self.use_scene_distance_cull {
            return;
        }
        self.use_camera_cull = self.use_scene_camera_cull && object.use_camera_cull;
        self.use_distance_cull = self.use_scene_distance_cull && object.use_distance_cull;
        if self.use_camera_cull || self.use_distance_cull {
            camera.updated = true;
        }
    }

    pub fn test(&self, camera: &CullCamera, object: &CullObjectSettings,
                tfm: &Transform) -> bool {
        if !self.use_camera_cull && !self.use_distance_cull {
            return false;
        }
        let corners = object.boundbox_corners.unwrap_or([[0.0; 3]; 8]);
        let mut bb = [[0.0f32; 3]; 8];
        for i in 0..8 {
            bb[i] = transform_point(tfm, corners[i]);
        }
        let camera_culled = self.use_camera_cull && self.test_camera(camera, &bb);
        let distance_culled = self.use_distance_cull && self.test_distance(camera, &bb);
        (camera_culled && distance_culled)
            || (camera_culled && !self.use_distance_cull)
            || (distance_culled && !self.use_camera_cull)
    }

    fn test_camera(&self, camera: &CullCamera, bb: &[Float3; 8]) -> bool {
        let m = &camera.world_to_ndc;
        let mut bb_min = [f32::MAX; 3];
        let mut bb_max = [f32::MIN; 3];
        let mut all_behind = true;
        for p in bb {
            let b = [p[0], p[1], p[2], 1.0];
            let mut clip = [0.0f32; 4];
            for (i, row) in m.iter().enumerate() {
                clip[i] = row[0]*b[0] + row[1]*b[1] + row[2]*b[2] + row[3]*b[3];
            }
            let mut ndc = [clip[0]/clip[3], clip[1]/clip[3], clip[2]/clip[3]];
            if clip[2] < 0.0 {
                ndc[0] = 1.0 - ndc[0];
                ndc[1] = 1.0 - ndc[1];
            }
            if clip[2] >= -self.camera_cull_margin {
                all_behind = false;
            }
            for i in 0..3 {
                bb_min[i] = bb_min[i].min(ndc[i]);
                bb_max[i] = bb_max[i].max(ndc[i]);
            }
        }
        if all_behind {
            return true;
        }
        let margin = self.camera_cull_margin;
        bb_min[0] >= 1.0 + margin || bb_min[1] >= 1.0 + margin
            || bb_max[0] <= -margin || bb_max[1] <= -margin
    }

    fn test_distance(&self, camera: &CullCamera, bb: &[Float3; 8]) -> bool {
        let mut bb_min = [f32::MAX; 3];
        let mut bb_max = [f32::MIN; 3];
        for p in bb {
            for i in 0..3 {
                bb_min[i] = bb_min[i].min(p[i]);
                bb_max[i] = bb_max[i].max(p[i]);
            }
        }
        let mut dist_sq = 0.0f32;
        for i in 0..3 {
            let closest = camera.position[i].clamp(bb_min[i], bb_max[i]);
            let d = camera.position[i] - closest;
            dist_sq += d * d;
        }
        dist_sq > self.distance_cull_margin * self.distance_cull_margin
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> CullSceneSettings {
        CullSceneSettings { simplify: true, multiview: false,
            camera_type: CameraType::Perspective, use_camera_cull: true,
            use_distance_cull: true, camera_cull_margin: 0.0,
            distance_cull_margin: 10.0 }
    }
    fn camera() -> CullCamera {
        CullCamera { world_to_ndc: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
            [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]], position: [0.0; 3], updated: false }
    }
    fn object_at(x: f32) -> CullObjectSettings {
        CullObjectSettings { use_camera_cull: true, use_distance_cull: true,
            boundbox_corners: Some([[x, 0.0, 0.5]; 8]) }
    }
    #[test]
    fn both_must_fail() {
        let mut cull = BlenderObjectCulling::new(&settings());
        let mut cam = camera();
        let identity = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        // Off-screen but near: kept because distance test passes.
        let near_off = object_at(5.0);
        cull.init_object(&near_off, &mut cam);
        assert!(cam.updated);
        assert!(!cull.test(&cam, &near_off, &identity));
        // Off-screen and far: culled.
        assert!(cull.test(&cam, &object_at(50.0), &identity));
        // On-screen: kept.
        assert!(!cull.test(&cam, &object_at(0.0), &identity));
    }
    #[test]
    fn zero_distance_margin_disables() {
        let mut s = settings();
        s.distance_cull_margin = 0.0;
        assert!(!BlenderObjectCulling::new(&s).use_scene_distance_cull);
        s.simplify = false;
        s.distance_cull_margin = 5.0;
        assert!(!BlenderObjectCulling::new(&s).use_scene_camera_cull);
    }
}
