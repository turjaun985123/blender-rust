//! Camera sync: Blender camera / 3D-view state converted through an
//! intermediate representation to the Cycles camera (perspective, ortho,
//! panorama, custom OSL), including stereo, DOF, sensor fit, viewplane,
//! border, shutter/rolling shutter and motion.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/camera.cpp";
pub const ORIGINAL_LINES: u32 = 1210;
pub const STATUS: &str = "written-partial: DNA Camera/View3D, RNA custom props, OSL param query and RE_engine matrices are stand-ins";

use std::f32::consts::PI;

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Transform = [[f32; 4]; 4];
pub const TRANSFORM_IDENTITY: Transform =
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox2D {
    pub left: f32,
    pub right: f32,
    pub bottom: f32,
    pub top: f32,
}
impl BoundBox2D {
    pub const FULL: Self = Self { left: 0.0, right: 1.0, bottom: 0.0, top: 1.0 };
    pub fn offset(self, d: Float2) -> Self {
        Self { left: self.left + d[0], right: self.right + d[0],
            bottom: self.bottom + d[1], top: self.top + d[1] }
    }
    pub fn clamp(self) -> Self {
        Self { left: self.left.clamp(0.0, 1.0), right: self.right.clamp(0.0, 1.0),
            bottom: self.bottom.clamp(0.0, 1.0), top: self.top.clamp(0.0, 1.0) }
    }
    pub fn make_relative_to(self, other: BoundBox2D) -> Self {
        let w = (other.right - other.left).max(f32::EPSILON);
        let h = (other.top - other.bottom).max(f32::EPSILON);
        Self { left: (self.left - other.left) / w,
            right: (self.right - other.left) / w,
            bottom: (self.bottom - other.bottom) / h,
            top: (self.top - other.bottom) / h }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraType { Perspective, Orthographic, Panorama, Custom }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanoramaType {
    Equirectangular, EquiangularCubemapFace, MirrorBall,
    FisheyeEquidistant, FisheyeEquisolid, FisheyeLensPolynomial,
    CentralCylindrical,
}

pub fn blender_panorama_type_to_cycles(type_id: i32) -> PanoramaType {
    match type_id {
        0 => PanoramaType::Equirectangular,
        1 => PanoramaType::EquiangularCubemapFace,
        2 => PanoramaType::MirrorBall,
        3 => PanoramaType::FisheyeEquidistant,
        4 => PanoramaType::FisheyeEquisolid,
        5 => PanoramaType::FisheyeLensPolynomial,
        6 => PanoramaType::CentralCylindrical,
        // Newer file with unsupported type.
        _ => PanoramaType::FisheyeEquisolid,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorFit { Auto, Horizontal, Vertical }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionPosition { Start, Center, End }
pub fn motion_position_from_enum(v: i32) -> MotionPosition {
    match v { 0 => MotionPosition::Start, 2 => MotionPosition::End,
        _ => MotionPosition::Center }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollingShutterType { None, Top, Bottom }

#[derive(Clone, Debug)]
pub struct BlenderCamera {
    pub custom_props: Vec<(String, CustomProp)>,
    pub custom_bytecode: String,
    pub custom_bytecode_hash: String,
    pub custom_filepath: String,
    pub nearclip: f32,
    pub farclip: f32,
    pub camera_type: CameraType,
    pub ortho_scale: f32,
    pub lens: f32,
    pub shuttertime: f32,
    pub motion_position: MotionPosition,
    pub shutter_curve: Vec<f32>,
    pub rolling_shutter_type: RollingShutterType,
    pub rolling_shutter_duration: f32,
    pub aperturesize: f32,
    pub apertureblades: u32,
    pub aperturerotation: f32,
    pub focaldistance: f32,
    pub shift: Float2,
    pub offset: Float2,
    pub zoom: f32,
    pub roll: f32,
    pub is_flipped_x: bool,
    pub pixelaspect: Float2,
    pub use_aspect_override: bool,
    pub aspect_override: f32,
    pub aperture_ratio: f32,
    pub panorama_type: PanoramaType,
    pub fisheye_fov: f32,
    pub fisheye_lens: f32,
    pub latitude_min: f32,
    pub latitude_max: f32,
    pub longitude_min: f32,
    pub longitude_max: f32,
    pub use_spherical_stereo: bool,
    pub interocular_distance: f32,
    pub convergence_distance: f32,
    pub use_pole_merge: bool,
    pub pole_merge_angle_from: f32,
    pub pole_merge_angle_to: f32,
    pub fisheye_polynomial: [f32; 5],
    pub central_cylindrical_u: [f32; 2],
    pub central_cylindrical_v: [f32; 2],
    pub central_cylindrical_radius: f32,
    pub sensor_fit: SensorFit,
    pub sensor_width: f32,
    pub sensor_height: f32,
    pub full_width: i32,
    pub full_height: i32,
    pub render_width: i32,
    pub render_height: i32,
    pub border: BoundBox2D,
    pub viewport_camera_border: BoundBox2D,
    pub pano_viewplane: BoundBox2D,
    pub pano_aspectratio: f32,
    pub matrix: Transform,
    pub offscreen_dicing_scale: f32,
    pub motion_steps: usize,
}

impl BlenderCamera {
    pub fn new(render_width: i32, render_height: i32) -> Self {
        Self { custom_props: Vec::new(), custom_bytecode: String::new(),
            custom_bytecode_hash: String::new(), custom_filepath: String::new(),
            nearclip: 1e-5, farclip: 1e5, camera_type: CameraType::Perspective,
            ortho_scale: 1.0, lens: 50.0, shuttertime: 1.0,
            motion_position: MotionPosition::Center, shutter_curve: Vec::new(),
            rolling_shutter_type: RollingShutterType::None,
            rolling_shutter_duration: 0.1, aperturesize: 0.0, apertureblades: 0,
            aperturerotation: 0.0, focaldistance: 10.0, shift: [0.0; 2],
            offset: [0.0; 2], zoom: 1.0, roll: 0.0, is_flipped_x: false,
            pixelaspect: [1.0; 2], use_aspect_override: false,
            aspect_override: 0.0, aperture_ratio: 1.0,
            panorama_type: PanoramaType::Equirectangular, fisheye_fov: PI,
            fisheye_lens: 10.5, latitude_min: -PI / 2.0, latitude_max: PI / 2.0,
            longitude_min: -PI, longitude_max: PI, use_spherical_stereo: false,
            interocular_distance: 0.065, convergence_distance: 30.0 * 0.065,
            use_pole_merge: false,
            pole_merge_angle_from: 60.0 * PI / 180.0,
            pole_merge_angle_to: 75.0 * PI / 180.0,
            fisheye_polynomial: [0.0; 5],
            central_cylindrical_u: [-PI, PI], central_cylindrical_v: [-1.0, 1.0],
            central_cylindrical_radius: 1.0, sensor_fit: SensorFit::Auto,
            sensor_width: 36.0, sensor_height: 24.0,
            full_width: render_width, full_height: render_height,
            render_width, render_height, border: BoundBox2D::FULL,
            viewport_camera_border: BoundBox2D::FULL,
            pano_viewplane: BoundBox2D::FULL, pano_aspectratio: 0.0,
            matrix: TRANSFORM_IDENTITY, offscreen_dicing_scale: 1.0,
            motion_steps: 0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CustomProp {
    Float(Vec<f32>),
    Int(Vec<i32>),
    Bool(Vec<bool>),
    Enum(i32, String),
    String(String),
}

/// OSL camera parameter query over custom properties.
pub struct BlenderCameraParamQuery<'a> {
    pub props: &'a [(String, CustomProp)],
}
impl BlenderCameraParamQuery<'_> {
    fn find(&self, name: &str) -> Option<&CustomProp> {
        self.props.iter().find(|(n, _)| n == name).map(|(_, p)| p)
    }
    pub fn get_float(&self, name: &str) -> Option<Vec<f32>> {
        match self.find(name)? {
            CustomProp::Float(v) => Some(v.clone()),
            CustomProp::Int(v) => Some(v.iter().map(|&x| x as f32).collect()),
            _ => None,
        }
    }
    pub fn get_int(&self, name: &str) -> Option<Vec<i32>> {
        match self.find(name)? {
            CustomProp::Int(v) => Some(v.clone()),
            CustomProp::Bool(v) => {
                Some(v.iter().map(|&b| if b { 1 } else { 0 }).collect())
            }
            CustomProp::Enum(value, _) => Some(vec![*value]),
            _ => None,
        }
    }
    pub fn get_string(&self, name: &str) -> Option<String> {
        match self.find(name)? {
            CustomProp::String(s) => Some(s.clone()),
            CustomProp::Enum(_, identifier) => Some(identifier.clone()),
            _ => None,
        }
    }
    pub fn has_param(&self, name: &str) -> bool { self.find(name).is_some() }
}

fn normalize3(v: Float3) -> Float3 {
    let len = (v[0]*v[0] + v[1]*v[1] + v[2]*v[2]).sqrt();
    if len == 0.0 { v } else { [v[0]/len, v[1]/len, v[2]/len] }
}
fn column(t: &Transform, i: usize) -> Float3 {
    [t[0][i], t[1][i], t[2][i]]
}

/// Distance along camera Z to the DOF focus object (or the stored
/// focus distance when there is no focus object).
pub fn blender_camera_focal_distance(
    focus_distance: f32,
    focus_object_matrix: Option<Transform>,
    camera_matrix: Transform,
) -> f32 {
    let Some(dofmat) = focus_object_matrix else {
        return focus_distance;
    };
    let view_dir = normalize3(column(&camera_matrix, 2));
    let cam_pos = column(&camera_matrix, 3);
    let dof_pos = column(&dofmat, 3);
    let d = [cam_pos[0]-dof_pos[0], cam_pos[1]-dof_pos[1], cam_pos[2]-dof_pos[2]];
    (view_dir[0]*d[0] + view_dir[1]*d[1] + view_dir[2]*d[2]).abs()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StereoCamera { Mono, Stereo3d, Left, Right }

pub fn is_viewport_stereo3d_active(
    multiview: bool,
    has_view: bool,
    view_camera_is_camera: bool,
    persp_is_camob: bool,
    stereo_camera: StereoCamera,
    views_format_multiview: bool,
    scene_is_stereo3d: bool,
) -> bool {
    if !multiview || !has_view || !view_camera_is_camera || !persp_is_camob {
        return false;
    }
    match stereo_camera {
        StereoCamera::Mono => false,
        StereoCamera::Stereo3d => {
            !(views_format_multiview && !scene_is_stereo3d)
        }
        StereoCamera::Left | StereoCamera::Right => true,
    }
}

/// Blender camera DNA stand-in.
#[derive(Clone, Debug)]
pub struct BlenderCameraData {
    pub clip_start: f32,
    pub clip_end: f32,
    pub camera_kind: CameraType,
    pub panorama_type_id: i32,
    pub fisheye_fov: f32,
    pub fisheye_lens: f32,
    pub latitude: [f32; 2],
    pub longitude: [f32; 2],
    pub fisheye_polynomial: [f32; 5],
    pub central_cylindrical_u: [f32; 2],
    pub central_cylindrical_v: [f32; 2],
    pub central_cylindrical_radius: f32,
    pub interocular_distance: f32,
    pub convergence_parallel: bool,
    pub convergence_distance: f32,
    pub use_spherical_stereo: bool,
    pub pole_merge: bool,
    pub pole_merge_angles: [f32; 2],
    pub ortho_scale: f32,
    pub lens: f32,
    pub dof_enabled: bool,
    pub dof_fstop: f32,
    pub aperture_blades: u32,
    pub aperture_rotation: f32,
    pub aperture_ratio: f32,
    pub focus_distance: f32,
    pub focus_object_matrix: Option<Transform>,
    pub shift_x: f32,
    pub shift_y: f32,
    pub sensor: [f32; 2],
    pub sensor_fit: SensorFit,
    pub custom_filepath: String,
    pub custom_bytecode: String,
    pub custom_bytecode_hash: String,
}

impl Default for BlenderCameraData {
    fn default() -> Self {
        Self { clip_start: 0.1, clip_end: 100.0,
            camera_kind: CameraType::Perspective, panorama_type_id: 0,
            fisheye_fov: PI, fisheye_lens: 10.5,
            latitude: [-PI/2.0, PI/2.0], longitude: [-PI, PI],
            fisheye_polynomial: [0.0; 5], central_cylindrical_u: [-PI, PI],
            central_cylindrical_v: [-1.0, 1.0], central_cylindrical_radius: 1.0,
            interocular_distance: 0.065, convergence_parallel: false,
            convergence_distance: 1.95, use_spherical_stereo: false,
            pole_merge: false, pole_merge_angles: [1.047, 1.309],
            ortho_scale: 1.0, lens: 50.0, dof_enabled: false, dof_fstop: 2.8,
            aperture_blades: 0, aperture_rotation: 0.0, aperture_ratio: 1.0,
            focus_distance: 10.0, focus_object_matrix: None,
            shift_x: 0.0, shift_y: 0.0, sensor: [36.0, 24.0],
            sensor_fit: SensorFit::Auto, custom_filepath: String::new(),
            custom_bytecode: String::new(), custom_bytecode_hash: String::new() }
    }
}

pub fn blender_camera_from_object(
    bcam: &mut BlenderCamera,
    data: Option<&BlenderCameraData>,
    light_lens: Option<f32>,
    skip_panorama: bool,
    motion_steps: usize,
) {
    bcam.motion_steps = motion_steps;
    let Some(cam) = data else {
        // Light object used as camera (bake/light view) or plain object.
        bcam.lens = light_lens.filter(|l| *l > 0.0).unwrap_or(35.0);
        return;
    };
    bcam.nearclip = cam.clip_start;
    bcam.farclip = cam.clip_end;
    bcam.camera_type = match cam.camera_kind {
        CameraType::Orthographic => CameraType::Orthographic,
        CameraType::Custom => {
            if skip_panorama { CameraType::Perspective } else { CameraType::Custom }
        }
        CameraType::Panorama => {
            if skip_panorama { CameraType::Perspective } else { CameraType::Panorama }
        }
        CameraType::Perspective => CameraType::Perspective,
    };
    bcam.panorama_type = blender_panorama_type_to_cycles(cam.panorama_type_id);
    bcam.fisheye_fov = cam.fisheye_fov;
    bcam.fisheye_lens = cam.fisheye_lens;
    bcam.latitude_min = cam.latitude[0];
    bcam.latitude_max = cam.latitude[1];
    bcam.longitude_min = cam.longitude[0];
    bcam.longitude_max = cam.longitude[1];
    bcam.fisheye_polynomial = cam.fisheye_polynomial;
    bcam.central_cylindrical_u = cam.central_cylindrical_u;
    bcam.central_cylindrical_v = cam.central_cylindrical_v;
    bcam.central_cylindrical_radius = cam.central_cylindrical_radius;
    bcam.interocular_distance = cam.interocular_distance;
    bcam.convergence_distance = if cam.convergence_parallel {
        f32::MAX
    } else {
        cam.convergence_distance
    };
    bcam.use_spherical_stereo = cam.use_spherical_stereo;
    bcam.use_pole_merge = cam.pole_merge;
    bcam.pole_merge_angle_from = cam.pole_merge_angles[0];
    bcam.pole_merge_angle_to = cam.pole_merge_angles[1];
    bcam.ortho_scale = cam.ortho_scale;
    bcam.lens = cam.lens;
    if cam.dof_enabled {
        let fstop = cam.dof_fstop.max(f32::EPSILON);
        bcam.aperturesize = match bcam.camera_type {
            CameraType::Orthographic | CameraType::Custom => 1.0 / (2.0 * fstop),
            _ => (bcam.lens * 1e-3) / (2.0 * fstop),
        };
        bcam.apertureblades = cam.aperture_blades;
        bcam.aperturerotation = cam.aperture_rotation;
        bcam.focaldistance = blender_camera_focal_distance(
            cam.focus_distance, cam.focus_object_matrix, bcam.matrix);
        bcam.aperture_ratio = cam.aperture_ratio;
    } else {
        bcam.aperturesize = 0.0;
        bcam.apertureblades = 0;
        bcam.aperturerotation = 0.0;
        bcam.focaldistance = 0.0;
        bcam.aperture_ratio = 1.0;
    }
    bcam.shift = [cam.shift_x, cam.shift_y];
    bcam.sensor_width = cam.sensor[0];
    bcam.sensor_height = cam.sensor[1];
    bcam.sensor_fit = cam.sensor_fit;
    if bcam.camera_type == CameraType::Custom {
        bcam.custom_bytecode_hash = cam.custom_bytecode_hash.clone();
        if !bcam.custom_bytecode_hash.is_empty() {
            bcam.custom_bytecode = cam.custom_bytecode.clone();
        } else {
            bcam.custom_filepath = cam.custom_filepath.clone();
        }
    }
}

/// Convert Blender camera orientation to Cycles: panorama cameras look
/// along +Y (mirrorball flipped), others along -Z with Y up.
pub fn blender_camera_matrix(tfm: Transform, camera_type: CameraType,
                             panorama_type: PanoramaType) -> Transform {
    let mut result = tfm;
    // Clear scale: normalize basis columns.
    for i in 0..3 {
        let c = normalize3(column(&result, i));
        result[0][i] = c[0];
        result[1][i] = c[1];
        result[2][i] = c[2];
    }
    if camera_type == CameraType::Panorama {
        // Rotate so view direction matches panorama convention; mirrorball
        // additionally mirrors X.
        let x = column(&result, 0);
        let y = column(&result, 1);
        let z = column(&result, 2);
        let (nx, ny, nz) = if panorama_type == PanoramaType::MirrorBall {
            ([-x[0], -x[1], -x[2]], z, y)
        } else {
            (x, z, [-y[0], -y[1], -y[2]])
        };
        for (i, c) in [nx, ny, nz].iter().enumerate() {
            result[0][i] = c[0];
            result[1][i] = c[1];
            result[2][i] = c[2];
        }
    }
    result
}

pub fn blender_camera_horizontal_fit(bcam: &BlenderCamera, width: i32, height: i32) -> bool {
    match bcam.sensor_fit {
        SensorFit::Auto => {
            if bcam.use_aspect_override {
                bcam.aspect_override <= 1.0
            } else {
                width as f32 * bcam.pixelaspect[0]
                    > height as f32 * bcam.pixelaspect[1]
            }
        }
        SensorFit::Horizontal => true,
        SensorFit::Vertical => false,
    }
}

pub fn blender_camera_frame_fit(bcam: &BlenderCamera, width: i32, height: i32,
                                frame_size: Float2) -> f32 {
    if blender_camera_horizontal_fit(bcam, width, height) {
        width as f32 / frame_size[0].max(f32::EPSILON)
    } else {
        height as f32 / frame_size[1].max(f32::EPSILON)
    }
}

/// Viewplane in sensor space plus aspect ratio and sensor size.
pub fn blender_camera_viewplane(bcam: &BlenderCamera, width: i32, height: i32)
    -> (BoundBox2D, f32, f32)
{
    let xratio = width as f32 * bcam.pixelaspect[0];
    let yratio = height as f32 * bcam.pixelaspect[1];
    let horizontal_fit = blender_camera_horizontal_fit(bcam, width, height);
    let sensor_size = match bcam.sensor_fit {
        SensorFit::Auto | SensorFit::Horizontal => bcam.sensor_width,
        SensorFit::Vertical => bcam.sensor_height,
    };
    let mut aspectratio = if horizontal_fit {
        yratio / xratio.max(f32::EPSILON)
    } else {
        xratio / yratio.max(f32::EPSILON)
    };
    let mut aspect = [1.0f32, aspectratio];
    if bcam.camera_type == CameraType::Orthographic {
        aspect[0] *= bcam.ortho_scale / (aspectratio * 2.0);
        aspect[1] *= bcam.ortho_scale / (aspectratio * 2.0);
        aspectratio = bcam.ortho_scale / 2.0;
    }
    let viewplane = if matches!(bcam.camera_type,
        CameraType::Panorama | CameraType::Custom)
    {
        let mut dv = bcam.shift;
        if bcam.pano_aspectratio != 0.0 {
            dv[0] *= aspectratio / bcam.pano_aspectratio;
            dv[1] *= aspectratio / bcam.pano_aspectratio;
        }
        bcam.pano_viewplane.offset(dv)
    } else {
        let shift = [
            2.0 * (aspectratio * bcam.shift[0] + bcam.offset[0] * aspect[0] * 2.0),
            2.0 * (aspectratio * bcam.shift[1] + bcam.offset[1] * aspect[1] * 2.0),
        ];
        let flip = if bcam.is_flipped_x { -1.0 } else { 1.0 };
        BoundBox2D {
            left: -aspect[0] * bcam.zoom * flip + shift[0],
            right: aspect[0] * bcam.zoom * flip + shift[0],
            bottom: -aspect[1] * bcam.zoom + shift[1],
            top: aspect[1] * bcam.zoom + shift[1],
        }
    };
    (viewplane, aspectratio, sensor_size)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StereoEye { None, Left, Right }

#[derive(Clone, Debug, Default)]
pub struct CyclesCamera {
    pub viewplane: BoundBox2D,
    pub full_width: i32,
    pub full_height: i32,
    pub sensorwidth: f32,
    pub sensorheight: f32,
    pub nearclip: f32,
    pub farclip: f32,
    pub camera_type: Option<CameraType>,
    pub panorama_type: Option<PanoramaType>,
    pub fov: f32,
    pub fov_pre: f32,
    pub fov_post: f32,
    pub focaldistance: f32,
    pub aperturesize: f32,
    pub blades: u32,
    pub bladesrotation: f32,
    pub aperture_ratio: f32,
    pub matrix: Transform,
    pub motion: Vec<Transform>,
    pub use_perspective_motion: bool,
    pub shuttertime: f32,
    pub motion_position: Option<MotionPosition>,
    pub rolling_shutter_type: Option<RollingShutterType>,
    pub rolling_shutter_duration: f32,
    pub shutter_curve: Vec<f32>,
    pub border: BoundBox2D,
    pub stereo_eye: StereoEye,
    pub osl_camera: Option<(String, String)>, // filepath, bytecode hash
    pub tagged_update: bool,
}
impl Default for StereoEye {
    fn default() -> Self { Self::None }
}

pub fn blender_camera_sync(cam: &mut CyclesCamera, bcam: &BlenderCamera,
                           width: i32, height: i32, viewname: &str,
                           update_prev: bool) {
    let (viewplane, aspectratio, sensor_size) =
        blender_camera_viewplane(bcam, width, height);
    cam.viewplane = viewplane;
    cam.full_width = width;
    cam.full_height = height;

    let fisheye_sensor = (bcam.camera_type == CameraType::Panorama
        && matches!(bcam.panorama_type,
            PanoramaType::FisheyeEquisolid | PanoramaType::FisheyeLensPolynomial))
        || bcam.camera_type == CameraType::Custom;
    if fisheye_sensor {
        let fit_x = bcam.render_width as f32 * bcam.pixelaspect[0];
        let fit_y = bcam.render_height as f32 * bcam.pixelaspect[1];
        if blender_camera_horizontal_fit(bcam, bcam.render_width, bcam.render_height) {
            cam.sensorwidth = sensor_size;
            cam.sensorheight = sensor_size * fit_y / fit_x.max(f32::EPSILON);
        } else {
            cam.sensorwidth = sensor_size * fit_x / fit_y.max(f32::EPSILON);
            cam.sensorheight = sensor_size;
        }
    }

    cam.osl_camera = if bcam.camera_type == CameraType::Custom {
        Some((bcam.custom_filepath.clone(), bcam.custom_bytecode_hash.clone()))
    } else {
        None
    };
    cam.nearclip = bcam.nearclip;
    cam.farclip = bcam.farclip;
    cam.camera_type = Some(bcam.camera_type);
    cam.panorama_type = Some(bcam.panorama_type);
    cam.stereo_eye = if bcam.use_spherical_stereo {
        match viewname {
            "left" => StereoEye::Left,
            "right" => StereoEye::Right,
            _ => StereoEye::None,
        }
    } else {
        StereoEye::None
    };
    cam.aperture_ratio = bcam.aperture_ratio;
    cam.fov = 2.0 * ((0.5 * sensor_size) / bcam.lens.max(f32::EPSILON)
        / aspectratio.max(f32::EPSILON)).atan();
    cam.focaldistance = bcam.focaldistance;
    cam.aperturesize = bcam.aperturesize;
    cam.blades = bcam.apertureblades;
    cam.bladesrotation = bcam.aperturerotation;
    cam.matrix = blender_camera_matrix(bcam.matrix, bcam.camera_type, bcam.panorama_type);
    cam.motion = vec![cam.matrix; bcam.motion_steps];
    if bcam.motion_steps > 0 {
        let center = bcam.motion_steps / 2;
        cam.motion[center] = cam.matrix;
    }
    cam.use_perspective_motion = false;
    cam.shuttertime = bcam.shuttertime;
    cam.rolling_shutter_type = Some(bcam.rolling_shutter_type);
    cam.rolling_shutter_duration = bcam.rolling_shutter_duration;
    cam.shutter_curve = bcam.shutter_curve.clone();
    if update_prev {
        cam.fov_pre = cam.fov;
    }
    cam.fov_post = cam.fov;
    cam.motion_position = Some(bcam.motion_position);
    cam.border = bcam.border;
    cam.tagged_update = true;
}

#[derive(Clone, Debug)]
pub struct RenderSettings {
    pub width: i32,
    pub height: i32,
    pub pixel_aspect: Float2,
    pub motion_blur_shutter: f32,
    pub motion_position: MotionPosition,
    pub shutter_curve: Vec<f32>,
    pub rolling_shutter_type: RollingShutterType,
    pub rolling_shutter_duration: f32,
    pub use_border: bool,
    pub border: BoundBox2D,
}

pub fn sync_camera(cam: &mut CyclesCamera, render: &RenderSettings,
                   data: Option<&BlenderCameraData>, matrix: Transform,
                   viewname: &str, skip_panorama: bool) {
    let mut bcam = BlenderCamera::new(render.width, render.height);
    bcam.pixelaspect = render.pixel_aspect;
    bcam.shuttertime = render.motion_blur_shutter;
    bcam.motion_position = render.motion_position;
    bcam.shutter_curve = render.shutter_curve.clone();
    bcam.rolling_shutter_type = render.rolling_shutter_type;
    bcam.rolling_shutter_duration = render.rolling_shutter_duration;
    if render.use_border {
        bcam.border = render.border;
    }
    bcam.matrix = matrix;
    blender_camera_from_object(&mut bcam, data, None, skip_panorama, 0);
    blender_camera_sync(cam, &bcam, render.width, render.height, viewname, true);
}

/// Camera object choice: override, then unlocked viewport camera, then scene.
pub fn get_camera_object<'a>(
    override_object: Option<&'a str>,
    viewport_camera: Option<&'a str>,
    scene_camera: Option<&'a str>,
    scenelock: bool,
    persp_is_camob: bool,
) -> Option<&'a str> {
    if override_object.is_some() {
        return override_object;
    }
    if persp_is_camob && !scenelock && viewport_camera.is_some() {
        return viewport_camera;
    }
    scene_camera
}

pub fn sync_camera_motion(cam: &mut CyclesCamera, render: &RenderSettings,
                          data: Option<&BlenderCameraData>, matrix: Transform,
                          motion_time: f32) {
    let mut bcam = BlenderCamera::new(render.width, render.height);
    bcam.pixelaspect = render.pixel_aspect;
    bcam.matrix = matrix;
    blender_camera_from_object(&mut bcam, data, None, false, cam.motion.len());
    let tfm = blender_camera_matrix(matrix,
        cam.camera_type.unwrap_or(CameraType::Perspective),
        cam.panorama_type.unwrap_or(PanoramaType::Equirectangular));
    if motion_time == 0.0 {
        cam.matrix = tfm;
    }
    if !cam.motion.is_empty() {
        let center = cam.motion.len() / 2;
        let step = center as i32 + motion_time.round() as i32;
        if step >= 0 && (step as usize) < cam.motion.len() {
            cam.motion[step as usize] = tfm;
        }
    }
    if cam.camera_type == Some(CameraType::Perspective) {
        let (_, aspectratio, sensor_size) =
            blender_camera_viewplane(&bcam, render.width, render.height);
        let fov = 2.0 * ((0.5 * sensor_size) / bcam.lens.max(f32::EPSILON)
            / aspectratio.max(f32::EPSILON)).atan();
        if fov != cam.fov {
            if motion_time == 0.0 {
                cam.fov = fov;
            } else if motion_time == -1.0 {
                cam.fov_pre = fov;
                cam.use_perspective_motion = true;
            } else if motion_time == 1.0 {
                cam.fov_post = fov;
                cam.use_perspective_motion = true;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewPersp { CamOb, Ortho, Persp }

#[derive(Clone, Debug)]
pub struct ViewSettings {
    pub clip_start: f32,
    pub clip_end: f32,
    pub lens: f32,
    pub persp: ViewPersp,
    pub camzoom: f32,
    pub cam_offset: Float2,
    pub camroll: f32,
    pub flipped_x: bool,
    pub dist: f32,
    pub view_matrix_inverse: Transform,
    pub width: i32,
    pub height: i32,
}

pub fn blender_camera_from_view(bcam: &mut BlenderCamera, view: &ViewSettings,
                                render: &RenderSettings, has_camera_object: bool) {
    bcam.nearclip = view.clip_start;
    bcam.farclip = view.clip_end;
    bcam.lens = view.lens;
    bcam.shuttertime = render.motion_blur_shutter;
    bcam.shutter_curve = render.shutter_curve.clone();
    match view.persp {
        ViewPersp::CamOb => {
            if has_camera_object {
                bcam.use_aspect_override = true;
                bcam.aspect_override = (render.height as f32 * render.pixel_aspect[1])
                    / (render.width as f32 * render.pixel_aspect[0]).max(f32::EPSILON);
                let mut zoom = view.camzoom;
                zoom = 1.41421 + zoom / 50.0;
                zoom *= zoom;
                bcam.zoom = 2.0 / zoom;
                bcam.offset = view.cam_offset;
                bcam.roll = view.camroll;
                bcam.is_flipped_x = view.flipped_x;
            }
        }
        ViewPersp::Ortho => {
            bcam.farclip *= 0.5;
            bcam.nearclip = -bcam.farclip;
            let sensor_size = match bcam.sensor_fit {
                SensorFit::Vertical => bcam.sensor_height,
                _ => bcam.sensor_width,
            };
            bcam.camera_type = CameraType::Orthographic;
            bcam.ortho_scale = view.dist * sensor_size / view.lens.max(f32::EPSILON);
        }
        ViewPersp::Persp => {}
    }
    if view.persp != ViewPersp::CamOb {
        bcam.zoom *= 2.0;
    }
    bcam.matrix = view.view_matrix_inverse;
    bcam.full_width = view.width;
    bcam.full_height = view.height;
}

pub fn blender_camera_border_normalized(border: BoundBox2D, width: i32, height: i32)
    -> BoundBox2D
{
    BoundBox2D {
        left: border.left / width.max(1) as f32,
        right: border.right / width.max(1) as f32,
        bottom: border.bottom / height.max(1) as f32,
        top: border.top / height.max(1) as f32,
    }
}

pub fn blender_camera_border(bcam: &mut BlenderCamera,
                             camera_border: Option<BoundBox2D>,
                             render_border: Option<BoundBox2D>,
                             width: i32, height: i32) {
    if let Some(border) = camera_border {
        bcam.viewport_camera_border =
            blender_camera_border_normalized(border, width, height);
    }
    if let Some(border) = render_border {
        bcam.border = blender_camera_border_normalized(border, width, height).clamp();
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BufferParams {
    pub width: i32,
    pub height: i32,
    pub full_width: i32,
    pub full_height: i32,
    pub border: BoundBox2D,
}

pub fn get_buffer_params(cam: &CyclesCamera, use_border: bool) -> BufferParams {
    let border = if use_border { cam.border.clamp() } else { BoundBox2D::FULL };
    BufferParams {
        width: ((border.right - border.left) * cam.full_width as f32).round() as i32,
        height: ((border.top - border.bottom) * cam.full_height as f32).round() as i32,
        full_width: cam.full_width,
        full_height: cam.full_height,
        border,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn render() -> RenderSettings {
        RenderSettings { width: 1920, height: 1080, pixel_aspect: [1.0, 1.0],
            motion_blur_shutter: 0.5, motion_position: MotionPosition::Center,
            shutter_curve: vec![1.0; 4],
            rolling_shutter_type: RollingShutterType::None,
            rolling_shutter_duration: 0.1, use_border: false,
            border: BoundBox2D::FULL }
    }
    #[test]
    fn perspective_sync_and_fov() {
        let mut cam = CyclesCamera::default();
        sync_camera(&mut cam, &render(), Some(&BlenderCameraData::default()),
            TRANSFORM_IDENTITY, "left", false);
        assert_eq!(cam.camera_type, Some(CameraType::Perspective));
        assert!(cam.fov > 0.0 && cam.fov < PI);
        assert_eq!(cam.full_width, 1920);
        assert_eq!(cam.stereo_eye, StereoEye::None); // spherical stereo off
    }
    #[test]
    fn dof_aperture_and_parallel_convergence() {
        let mut data = BlenderCameraData::default();
        data.dof_enabled = true;
        data.dof_fstop = 2.0;
        data.convergence_parallel = true;
        let mut bcam = BlenderCamera::new(100, 100);
        blender_camera_from_object(&mut bcam, Some(&data), None, false, 0);
        assert!((bcam.aperturesize - 50.0e-3 / 4.0).abs() < 1e-9);
        assert_eq!(bcam.convergence_distance, f32::MAX);
    }
    #[test]
    fn custom_param_query() {
        let props = vec![
            ("gain".to_string(), CustomProp::Float(vec![2.0])),
            ("mode".to_string(), CustomProp::Enum(3, "fast".into())),
        ];
        let q = BlenderCameraParamQuery { props: &props };
        assert_eq!(q.get_float("gain"), Some(vec![2.0]));
        assert_eq!(q.get_int("mode"), Some(vec![3]));
        assert_eq!(q.get_string("mode").as_deref(), Some("fast"));
        assert!(q.has_param("gain") && !q.has_param("nope"));
    }
    #[test]
    fn view_ortho_and_border() {
        let mut bcam = BlenderCamera::new(800, 600);
        let view = ViewSettings { clip_start: 0.1, clip_end: 100.0, lens: 50.0,
            persp: ViewPersp::Ortho, camzoom: 0.0, cam_offset: [0.0; 2],
            camroll: 0.0, flipped_x: false, dist: 10.0,
            view_matrix_inverse: TRANSFORM_IDENTITY, width: 800, height: 600 };
        blender_camera_from_view(&mut bcam, &view, &render(), false);
        assert_eq!(bcam.camera_type, CameraType::Orthographic);
        assert_eq!(bcam.nearclip, -50.0);
        blender_camera_border(&mut bcam, None,
            Some(BoundBox2D { left: 0.0, right: 400.0, bottom: 0.0, top: 300.0 }),
            800, 600);
        assert_eq!(bcam.border.right, 0.5);
    }
}
