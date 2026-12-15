//! Rust mirror of upstream `intern/cycles/scene/camera.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/camera.h";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self { Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l=self.len(); if l>0.0 { self.scale(1.0/l) } else { self } }
    pub fn max(self, o: Self) -> Self { Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.scale(1.0-t).add(o.scale(t)) }
    pub fn floor(self) -> Self { Self::new(self.x.floor(), self.y.floor(), self.z.floor()) }
}

pub const RAMP_TABLE_SIZE: usize = 256;
pub const TABLE_OFFSET_INVALID: i64 = -1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum RollingShutterType { #[default] None = 0, Top = 1 }
pub const ROLLING_SHUTTER_NUM_TYPES: i32 = 2;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum StereoEye { #[default] None = 0, Left = 1, Right = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CameraType { #[default] Perspective = 0, Orthographic = 1, Panorama = 2, Custom = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum PanoramaType { #[default] Equirectangular = 0, FisheyeEquidistant = 1,
    FisheyeEquisolid = 2, Mirrorball = 3, FisheyeLensPolynomial = 4,
    EquiangularCubemapFace = 5, CentralCylindrical = 6 }
pub const PANORAMA_NUM_TYPES: i32 = 7;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum MotionPosition { Start = 0, #[default] Center = 1, End = 2 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox2d { pub left: f32, pub right: f32, pub bottom: f32, pub top: f32 }
impl Default for BoundBox2d {
    fn default() -> Self { Self { left: 0.0, right: 1.0, bottom: 0.0, top: 1.0 } }
}
impl BoundBox2d {
    pub fn new(left: f32, right: f32, bottom: f32, top: f32) -> Self {
        Self { left, right, bottom, top }
    }
    pub fn width(&self) -> f32 { self.right - self.left }
    pub fn height(&self) -> f32 { self.top - self.bottom }
    pub fn is_empty(&self) -> bool { self.width() <= 0.0 || self.height() <= 0.0 }
    pub fn offset(&self, dx: f32, dy: f32) -> Self {
        Self::new(self.left + dx, self.right + dx, self.bottom + dy, self.top + dy)
    }
}
pub type Transform = [[f32; 4]; 3];
pub fn transform_identity() -> Transform {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]]
}
pub fn transform_point(m: &Transform, p: Float3) -> Float3 {
    Float3::new(m[0][0]*p.x + m[0][1]*p.y + m[0][2]*p.z + m[0][3],
                m[1][0]*p.x + m[1][1]*p.y + m[1][2]*p.z + m[1][3],
                m[2][0]*p.x + m[2][1]*p.y + m[2][2]*p.z + m[2][3])
}
pub fn transform_direction(m: &Transform, p: Float3) -> Float3 {
    Float3::new(m[0][0]*p.x + m[0][1]*p.y + m[0][2]*p.z,
                m[1][0]*p.x + m[1][1]*p.y + m[1][2]*p.z,
                m[2][0]*p.x + m[2][1]*p.y + m[2][2]*p.z)
}
pub const CAMERA_NODE_TYPE: &str = "camera";
pub const CAMERA_SOCKETS: &[(&str, &str, &str, &str)] = &[
    ("shuttertime", "Shutter Time", "float", "1.0"),
    ("motion_position", "Motion Position", "enum", "center"),
    ("rolling_shutter_type", "Rolling Shutter Type", "enum", "none"),
    ("rolling_shutter_duration", "Rolling Shutter Duration", "float", "0.1"),
    ("shutter_curve", "Shutter Curve", "float_array", "[]"),
    ("aperturesize", "Aperture Size", "float", "0.0"),
    ("focaldistance", "Focal Distance", "float", "10.0"),
    ("blades", "Blades", "uint", "0"),
    ("bladesrotation", "Blades Rotation", "float", "0.0"),
    ("matrix", "Matrix", "transform", "identity"),
    ("motion", "Motion", "transform_array", "[]"),
    ("aperture_ratio", "Aperture Ratio", "float", "1.0"),
    ("camera_type", "Type", "enum", "perspective"),
    ("panorama_type", "Panorama Type", "enum", "equirectangular"),
    ("fisheye_fov", "Fisheye FOV", "float", "pi"),
    ("fisheye_lens", "Fisheye Lens", "float", "10.5"),
    ("latitude_min", "Latitude Min", "float", "-pi/2"),
    ("latitude_max", "Latitude Max", "float", "pi/2"),
    ("longitude_min", "Longitude Min", "float", "-pi"),
    ("longitude_max", "Longitude Max", "float", "pi"),
    ("fov", "FOV", "float", "pi/4"),
    ("fov_pre", "FOV Pre", "float", "pi/4"),
    ("fov_post", "FOV Post", "float", "pi/4"),
    ("fisheye_polynomial_k0", "Fisheye Polynomial K0", "float", "0.0"),
    ("fisheye_polynomial_k1", "Fisheye Polynomial K1", "float", "0.0"),
    ("fisheye_polynomial_k2", "Fisheye Polynomial K2", "float", "0.0"),
    ("fisheye_polynomial_k3", "Fisheye Polynomial K3", "float", "0.0"),
    ("fisheye_polynomial_k4", "Fisheye Polynomial K4", "float", "0.0"),
    ("central_cylindrical_range_u_min", "Central Cylindrical Range U Min", "float", "-pi"),
    ("central_cylindrical_range_u_max", "Central Cylindrical Range U Max", "float", "pi"),
    ("central_cylindrical_range_v_min", "Central Cylindrical Range V Min", "float", "-1.0"),
    ("central_cylindrical_range_v_max", "Central Cylindrical Range V Max", "float", "1.0"),
    ("stereo_eye", "Stereo Eye", "enum", "none"),
    ("use_spherical_stereo", "Use Spherical Stereo", "boolean", "false"),
    ("interocular_distance", "Interocular Distance", "float", "0.065"),
    ("convergence_distance", "Convergence Distance", "float", "1.95"),
    ("use_pole_merge", "Use Pole Merge", "boolean", "false"),
    ("pole_merge_angle_from", "Pole Merge Angle From", "float", "60deg"),
    ("pole_merge_angle_to", "Pole Merge Angle To", "float", "75deg"),
    ("sensorwidth", "Sensor Width", "float", "0.036"),
    ("sensorheight", "Sensor Height", "float", "0.024"),
    ("nearclip", "Near Clip", "float", "1e-5"),
    ("farclip", "Far Clip", "float", "1e5"),
    ("viewplane.left", "Viewplane Left", "float", "0"),
    ("viewplane.right", "Viewplane Right", "float", "1"),
    ("viewplane.bottom", "Viewplane Bottom", "float", "0"),
    ("viewplane.top", "Viewplane Top", "float", "1"),
    ("border.left", "Border Left", "float", "0"),
    ("border.right", "Border Right", "float", "1"),
    ("border.bottom", "Border Bottom", "float", "0"),
    ("border.top", "Border Top", "float", "1"),
    ("border_pre_left", "Border Pre Left", "float", "-1"),
    ("border_pre_bottom", "Border Pre Bottom", "float", "-1"),
    ("viewport_camera_border.left", "Viewport Border Left", "float", "0"),
    ("viewport_camera_border.right", "Viewport Border Right", "float", "1"),
    ("viewport_camera_border.bottom", "Viewport Border Bottom", "float", "0"),
    ("viewport_camera_border.top", "Viewport Border Top", "float", "1"),
    ("offscreen_dicing_scale", "Offscreen Dicing Scale", "float", "1.0"),
    ("full_width", "Full Width", "int", "1024"),
    ("full_height", "Full Height", "int", "512"),
    ("viewplane_pre.left", "Viewplane Pre Left", "float", "0"),
    ("viewplane_pre.right", "Viewplane Pre Right", "float", "0"),
    ("viewplane_pre.bottom", "Viewplane Pre Bottom", "float", "0"),
    ("viewplane_pre.top", "Viewplane Pre Top", "float", "0"),
    ("viewplane_post.left", "Viewplane Post Left", "float", "0"),
    ("viewplane_post.right", "Viewplane Post Right", "float", "0"),
    ("viewplane_post.bottom", "Viewplane Post Bottom", "float", "0"),
    ("viewplane_post.top", "Viewplane Post Top", "float", "0"),
    ("use_perspective_motion", "Use Perspective Motion", "boolean", "false"),
];
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub shuttertime: f32, pub motion_position: MotionPosition, pub shutter_curve: Vec<f32>,
    pub shutter_table_offset: i64, pub rolling_shutter_type: RollingShutterType,
    pub rolling_shutter_duration: f32, pub focaldistance: f32, pub aperturesize: f32,
    pub blades: u32, pub bladesrotation: f32, pub camera_type: CameraType, pub fov: f32,
    pub panorama_type: PanoramaType, pub fisheye_fov: f32, pub fisheye_lens: f32,
    pub latitude_min: f32, pub latitude_max: f32, pub longitude_min: f32, pub longitude_max: f32,
    pub fisheye_polynomial: [f32; 5],
    pub central_cylindrical_range_u: [f32; 2], pub central_cylindrical_range_v: [f32; 2],
    pub stereo_eye: StereoEye, pub use_spherical_stereo: bool, pub interocular_distance: f32,
    pub convergence_distance: f32, pub use_pole_merge: bool,
    pub pole_merge_angle_from: f32, pub pole_merge_angle_to: f32, pub aperture_ratio: f32,
    pub sensorwidth: f32, pub sensorheight: f32, pub nearclip: f32, pub farclip: f32,
    pub viewplane: BoundBox2d, pub full_width: i32, pub full_height: i32,
    pub offscreen_dicing_scale: f32, pub border: BoundBox2d,
    pub border_pre_left: f32, pub border_pre_bottom: f32,
    pub viewport_camera_border: BoundBox2d, pub matrix: Transform, pub motion: Vec<Transform>,
    pub use_perspective_motion: bool, pub fov_pre: f32, pub fov_post: f32,
    pub viewplane_pre: BoundBox2d, pub viewplane_post: BoundBox2d,
    pub dx: Float3, pub dy: Float3, pub full_dx: Float3, pub full_dy: Float3,
    pub frustum_right_normal: Float3, pub frustum_top_normal: Float3,
    pub frustum_left_normal: Float3, pub frustum_bottom_normal: Float3,
    pub need_device_update: bool, pub need_flags_update: bool, pub previous_need_motion: i32,
    pub width: i32, pub height: i32, pub modified: bool,
    pub script_name: String, pub script_params: Vec<(String, Vec<u8>)>,
}
impl Default for Camera {
    fn default() -> Self {
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
        Self { shuttertime: 1.0, motion_position: MotionPosition::Center,
            shutter_curve: vec![1.0; RAMP_TABLE_SIZE], shutter_table_offset: TABLE_OFFSET_INVALID,
            rolling_shutter_type: RollingShutterType::None, rolling_shutter_duration: 0.1,
            focaldistance: 10.0, aperturesize: 0.0, blades: 0, bladesrotation: 0.0,
            camera_type: CameraType::Perspective, fov: FRAC_PI_4,
            panorama_type: PanoramaType::Equirectangular, fisheye_fov: PI, fisheye_lens: 10.5,
            latitude_min: -FRAC_PI_2, latitude_max: FRAC_PI_2,
            longitude_min: -PI, longitude_max: PI, fisheye_polynomial: [0.0; 5],
            central_cylindrical_range_u: [-PI, PI], central_cylindrical_range_v: [-1.0, 1.0],
            stereo_eye: StereoEye::None, use_spherical_stereo: false,
            interocular_distance: 0.065, convergence_distance: 30.0 * 0.065,
            use_pole_merge: false, pole_merge_angle_from: 60.0 * PI / 180.0,
            pole_merge_angle_to: 75.0 * PI / 180.0, aperture_ratio: 1.0,
            sensorwidth: 0.036, sensorheight: 0.024, nearclip: 1e-5, farclip: 1e5,
            viewplane: BoundBox2d::default(), full_width: 1024, full_height: 512,
            offscreen_dicing_scale: 1.0, border: BoundBox2d::default(),
            border_pre_left: -1.0, border_pre_bottom: -1.0,
            viewport_camera_border: BoundBox2d::default(), matrix: transform_identity(),
            motion: Vec::new(), use_perspective_motion: false, fov_pre: FRAC_PI_4,
            fov_post: FRAC_PI_4, viewplane_pre: BoundBox2d::new(0.0,0.0,0.0,0.0),
            viewplane_post: BoundBox2d::new(0.0,0.0,0.0,0.0),
            dx: Float3::default(), dy: Float3::default(),
            full_dx: Float3::default(), full_dy: Float3::default(),
            frustum_right_normal: Float3::default(), frustum_top_normal: Float3::default(),
            frustum_left_normal: Float3::default(), frustum_bottom_normal: Float3::default(),
            need_device_update: true, need_flags_update: true, previous_need_motion: -1,
            width: 1024, height: 512, modified: true,
            script_name: String::new(), script_params: Vec::new() }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OslCameraParams {
    pub floats: Vec<(String, Vec<f32>)>, pub ints: Vec<(String, Vec<i32>)>,
    pub strings: Vec<(String, String)>,
}

impl Camera {
    pub fn new() -> Self { Self::default() }
    pub fn use_motion(&self) -> bool { self.motion.len() > 1 }
    pub fn screen_size(&self) -> (i32, i32) { (self.width, self.height) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let c = Camera::new();
        assert_eq!(c.full_width, 1024);
        assert_eq!(c.shutter_curve.len(), RAMP_TABLE_SIZE);
        assert_eq!(CAMERA_SOCKETS.len(), 69);
        assert!(!c.use_motion());
    }
}
