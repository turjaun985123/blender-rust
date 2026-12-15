// Rust port of `source/blender/makesdna/DNA_camera_types.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_camera_types.h";
pub const ORIGINAL_LINES: usize = 276;
pub const STATUS: &str = "written";


pub const DEFAULT_SENSOR_WIDTH: f32 = 36.0;
pub const DEFAULT_SENSOR_HEIGHT: f32 = 24.0;

/// `DEG2RADF` from `BLI_math_constants.hh`: `((_deg) * (float)(M_PI / 180.0))`.
/// A `const fn` so the DNA default values below keep the upstream expression.
pub const fn DEG2RADF(deg: f32) -> f32 { deg * ((core::f64::consts::PI / 180.0) as f32) }

/// Doubly-linked list head (first/last), as stored in .blend files.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first: None, last: core::ptr::null_mut() } }
}
impl<T: Clone> Clone for ListBaseT<T> {
    fn clone(&self) -> Self { Self { first: self.first.clone(), last: self.last } }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first.is_none() }
}

/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AssetMetaData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDOverrideLibrary { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDProperty { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ID_Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Image { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Library { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LibraryWeakReference { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct MovieClip { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Scene { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Text { pub _opaque: [u8; 0] }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCamera_Type {
    CAM_PERSP = 0,
    CAM_ORTHO = 1,
    CAM_PANO = 2,
    CAM_CUSTOM = 3,
}
impl Default for eCamera_Type { fn default() -> Self { Self::CAM_PERSP } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCamera_PanoType {
    CAM_PANORAMA_EQUIRECTANGULAR = 0,
    CAM_PANORAMA_FISHEYE_EQUIDISTANT = 1,
    CAM_PANORAMA_FISHEYE_EQUISOLID = 2,
    CAM_PANORAMA_MIRRORBALL = 3,
    CAM_PANORAMA_FISHEYE_LENS_POLYNOMIAL = 4,
    CAM_PANORAMA_EQUIANGULAR_CUBEMAP_FACE = 5,
    CAM_PANORAMA_CENTRAL_CYLINDRICAL = 6,
}
impl Default for eCamera_PanoType { fn default() -> Self { Self::CAM_PANORAMA_EQUIRECTANGULAR } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eCamera_CustomMode {
    CAM_CUSTOM_SHADER_INTERNAL = 0,
    CAM_CUSTOM_SHADER_EXTERNAL = 1,
}
impl Default for eCamera_CustomMode { fn default() -> Self { Self::CAM_CUSTOM_SHADER_INTERNAL } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCompositionGuideFlags(pub i16);
impl eCompositionGuideFlags {
    pub const COMPOSITION_GUIDES_CENTER: Self = Self(1);
    pub const COMPOSITION_GUIDES_CENTER_DIAG: Self = Self(2);
    pub const COMPOSITION_GUIDES_THIRDS: Self = Self(4);
    pub const COMPOSITION_GUIDES_GOLDEN: Self = Self(8);
    pub const COMPOSITION_GUIDES_GOLDEN_TRI_A: Self = Self(16);
    pub const COMPOSITION_GUIDES_GOLDEN_TRI_B: Self = Self(32);
    pub const COMPOSITION_GUIDES_HARMONY_TRI_A: Self = Self(64);
    pub const COMPOSITION_GUIDES_HARMONY_TRI_B: Self = Self(128);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCompositionGuideFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCompositionGuideFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCompositionGuideFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCompositionGuideFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCompositionGuideFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCompositionGuideFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCamera_Flag(pub i16);
impl eCamera_Flag {
    pub const CAM_SHOWLIMITS: Self = Self(1);
    pub const CAM_SHOWMIST: Self = Self(2);
    pub const CAM_SHOWPASSEPARTOUT: Self = Self(4);
    pub const CAM_SHOW_SAFE_MARGINS: Self = Self(8);
    pub const CAM_SHOWNAME: Self = Self(16);
    pub const CAM_ANGLETOGGLE: Self = Self(32);
    pub const CAM_DS_EXPAND: Self = Self(64);
    pub const CAM_PANORAMA: Self = Self(128);
    pub const CAM_SHOWSENSOR: Self = Self(256);
    pub const CAM_SHOW_SAFE_CENTER: Self = Self(512);
    pub const CAM_SHOW_BG_IMAGE: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCamera_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCamera_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCamera_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCamera_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCamera_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCamera_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCamera_SensorFit {
    CAMERA_SENSOR_FIT_AUTO = 0,
    CAMERA_SENSOR_FIT_HOR = 1,
    CAMERA_SENSOR_FIT_VERT = 2,
}
impl Default for eCamera_SensorFit { fn default() -> Self { Self::CAMERA_SENSOR_FIT_AUTO } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eCamera_Stereo_ConvergenceMode {
    CAM_S3D_OFFAXIS = 0,
    CAM_S3D_PARALLEL = 1,
    CAM_S3D_TOE = 2,
}
impl Default for eCamera_Stereo_ConvergenceMode { fn default() -> Self { Self::CAM_S3D_OFFAXIS } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eCamera_Stereo_Pivot {
    CAM_S3D_PIVOT_LEFT = 0,
    CAM_S3D_PIVOT_RIGHT = 1,
    CAM_S3D_PIVOT_CENTER = 2,
}
impl Default for eCamera_Stereo_Pivot { fn default() -> Self { Self::CAM_S3D_PIVOT_LEFT } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCamera_Stereo_Flag(pub i16);
impl eCamera_Stereo_Flag {
    pub const CAM_S3D_SPHERICAL: Self = Self(1);
    pub const CAM_S3D_POLE_MERGE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCamera_Stereo_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCamera_Stereo_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCamera_Stereo_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCamera_Stereo_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCamera_Stereo_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCamera_Stereo_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCamera_BGImage_Flag(pub i16);
impl eCamera_BGImage_Flag {
    pub const CAM_BGIMG_FLAG_EXPANDED: Self = Self(2);
    pub const CAM_BGIMG_FLAG_CAMERACLIP: Self = Self(4);
    pub const CAM_BGIMG_FLAG_DISABLED: Self = Self(8);
    pub const CAM_BGIMG_FLAG_FOREGROUND: Self = Self(16);
    pub const CAM_BGIMG_FLAG_CAMERA_ASPECT: Self = Self(32);
    pub const CAM_BGIMG_FLAG_CAMERA_CROP: Self = Self(64);
    pub const CAM_BGIMG_FLAG_FLIP_X: Self = Self(128);
    pub const CAM_BGIMG_FLAG_FLIP_Y: Self = Self(256);
    pub const CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCamera_BGImage_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCamera_BGImage_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCamera_BGImage_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCamera_BGImage_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCamera_BGImage_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCamera_BGImage_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eCamera_BGImage_Source {
    CAM_BGIMG_SOURCE_IMAGE = 0,
    CAM_BGIMG_SOURCE_MOVIE = 1,
}
impl Default for eCamera_BGImage_Source { fn default() -> Self { Self::CAM_BGIMG_SOURCE_IMAGE } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCamera_DOF_Flag(pub i16);
impl eCamera_DOF_Flag {
    pub const CAM_DOF_ENABLED: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCamera_DOF_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCamera_DOF_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCamera_DOF_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCamera_DOF_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCamera_DOF_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCamera_DOF_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CameraStereoSettings {
    pub interocular_distance: f32,
    pub convergence_distance: f32,
    pub convergence_mode: eCamera_Stereo_ConvergenceMode,
    pub pivot: eCamera_Stereo_Pivot,
    pub flag: eCamera_Stereo_Flag,
    pub _pad: [u8; 2],
    pub pole_merge_angle_from: f32,
    pub pole_merge_angle_to: f32,
}
impl Default for CameraStereoSettings {
    fn default() -> Self {
        Self {
            interocular_distance: 0.065,
            convergence_distance: 30.0 * 0.065,
            convergence_mode: eCamera_Stereo_ConvergenceMode::CAM_S3D_OFFAXIS,
            pivot: eCamera_Stereo_Pivot::CAM_S3D_PIVOT_LEFT,
            flag: eCamera_Stereo_Flag(0),
            _pad: core::array::from_fn(|_| 0),
            pole_merge_angle_from: DEG2RADF(60.0),
            pole_merge_angle_to: DEG2RADF(75.0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CameraBGImage {
    pub next: Option<Box<CameraBGImage>>,
    pub prev: Option<Box<CameraBGImage>>,
    pub ima: Option<Box<Image>>,
    pub iuser: ImageUser,
    pub clip: Option<Box<MovieClip>>,
    pub cuser: MovieClipUser,
    pub offset: [f32; 2],
    pub scale: f32,
    pub rotation: f32,
    pub alpha: f32,
    pub flag: eCamera_BGImage_Flag,
    pub source: eCamera_BGImage_Source,
}
impl Default for CameraBGImage {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            ima: None,
            iuser: Default::default(),
            clip: None,
            cuser: Default::default(),
            offset: core::array::from_fn(|_| 0.0),
            scale: 0.0,
            rotation: 0.0,
            alpha: 0.0,
            flag: eCamera_BGImage_Flag(0),
            source: eCamera_BGImage_Source::CAM_BGIMG_SOURCE_IMAGE,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CameraDOFSettings {
    pub focus_object: Option<Box<Object>>,
    pub focus_subtarget: [u8; 64],
    pub focus_distance: f32,
    pub aperture_fstop: f32,
    pub aperture_rotation: f32,
    pub aperture_ratio: f32,
    pub aperture_blades: i32,
    pub flag: eCamera_DOF_Flag,
    pub _pad: [u8; 2],
}
impl Default for CameraDOFSettings {
    fn default() -> Self {
        Self {
            focus_object: None,
            focus_subtarget: core::array::from_fn(|_| Default::default()),
            focus_distance: 10.0,
            aperture_fstop: 2.8,
            aperture_rotation: 0.0,
            aperture_ratio: 1.0,
            aperture_blades: 0,
            flag: eCamera_DOF_Flag(0),
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Camera_Runtime {
    pub drw_corners: [[[f32; 2]; 4]; 2],
    pub drw_tria: [[f32; 2]; 2],
    pub drw_depth: [f32; 2],
    pub drw_focusmat: [[f32; 4]; 4],
    pub drw_normalmat: [[f32; 4]; 4],
}
impl Default for Camera_Runtime {
    fn default() -> Self {
        Self {
            drw_corners: core::array::from_fn(|_| core::array::from_fn(|_| core::array::from_fn(|_| 0.0))),
            drw_tria: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            drw_depth: core::array::from_fn(|_| 0.0),
            drw_focusmat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            drw_normalmat: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Camera {
    pub id: ID,
    pub adt: Option<Box<AnimData>>,
    pub r#type: eCamera_Type,
    pub _pad0: [u8; 1],
    pub composition_guide_flags: eCompositionGuideFlags,
    pub flag: eCamera_Flag,
    pub _pad1: [u8; 2],
    pub passepartalpha: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub lens: f32,
    pub ortho_scale: f32,
    pub drawsize: f32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub shiftx: f32,
    pub shifty: f32,
    pub dof_distance: f32,
    pub sensor_fit: eCamera_SensorFit,
    pub panorama_type: eCamera_PanoType,
    pub _pad2: [u8; 6],
    pub fisheye_fov: f32,
    pub fisheye_lens: f32,
    pub latitude_min: f32,
    pub latitude_max: f32,
    pub longitude_min: f32,
    pub longitude_max: f32,
    pub fisheye_polynomial_k0: f32,
    pub fisheye_polynomial_k1: f32,
    pub fisheye_polynomial_k2: f32,
    pub fisheye_polynomial_k3: f32,
    pub fisheye_polynomial_k4: f32,
    pub central_cylindrical_range_u_min: f32,
    pub central_cylindrical_range_u_max: f32,
    pub central_cylindrical_range_v_min: f32,
    pub central_cylindrical_range_v_max: f32,
    pub central_cylindrical_radius: f32,
    pub _pad3: f32,
    pub custom_shader: Option<Box<Text>>,
    pub custom_filepath: [u8; 1024],
    pub custom_bytecode_hash: [u8; 64],
    pub custom_bytecode: *mut core::ffi::c_char,
    pub custom_mode: eCamera_CustomMode,
    pub _pad4: i32,
    pub dof_ob: Option<Box<Object>>,
    pub gpu_dof: GPUDOFSettings,
    pub dof: CameraDOFSettings,
    pub bg_images: ListBaseT<CameraBGImage>,
    pub stereo: CameraStereoSettings,
    pub composition_guide_color: [f32; 4],
    pub runtime: Camera_Runtime,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: None,
            r#type: eCamera_Type::CAM_PERSP,
            _pad0: core::array::from_fn(|_| 0),
            composition_guide_flags: eCompositionGuideFlags(0),
            flag: eCamera_Flag::CAM_SHOWPASSEPARTOUT,
            _pad1: core::array::from_fn(|_| 0),
            passepartalpha: 0.5,
            clip_start: 0.1,
            clip_end: 1000.0,
            lens: 50.0,
            ortho_scale: 6.0,
            drawsize: 1.0,
            sensor_x: DEFAULT_SENSOR_WIDTH,
            sensor_y: DEFAULT_SENSOR_HEIGHT,
            shiftx: 0.0,
            shifty: 0.0,
            dof_distance: 0.0,
            sensor_fit: eCamera_SensorFit::CAMERA_SENSOR_FIT_AUTO,
            panorama_type: eCamera_PanoType::CAM_PANORAMA_FISHEYE_EQUISOLID,
            _pad2: core::array::from_fn(|_| 0),
            fisheye_fov: core::f32::consts::PI,
            fisheye_lens: 10.5,
            latitude_min: -0.5 * core::f32::consts::PI,
            latitude_max: 0.5 * core::f32::consts::PI,
            longitude_min: -core::f32::consts::PI,
            longitude_max: core::f32::consts::PI,
            fisheye_polynomial_k0: -1.1735143712967577e-05,
            fisheye_polynomial_k1: -0.019988736953434998,
            fisheye_polynomial_k2: -3.3525322965709175e-06,
            fisheye_polynomial_k3: 3.099275275886036e-06,
            fisheye_polynomial_k4: -2.6064646454854524e-08,
            central_cylindrical_range_u_min: DEG2RADF(-180.0),
            central_cylindrical_range_u_max: DEG2RADF(180.0),
            central_cylindrical_range_v_min: -1.0,
            central_cylindrical_range_v_max: 1.0,
            central_cylindrical_radius: 1.0,
            _pad3: 0.0,
            custom_shader: None,
            custom_filepath: core::array::from_fn(|_| Default::default()),
            custom_bytecode_hash: core::array::from_fn(|_| Default::default()),
            custom_bytecode: core::ptr::null_mut(),
            custom_mode: eCamera_CustomMode::CAM_CUSTOM_SHADER_INTERNAL,
            _pad4: 0,
            dof_ob: None,
            gpu_dof: Default::default(),
            dof: Default::default(),
            bg_images: ListBaseT::default(),
            stereo: Default::default(),
            composition_guide_color: [0.5, 0.5, 0.5, 1.0],
            runtime: Default::default(),
        }
    }
}
impl Camera { pub const ID_TYPE: ID_Type = ID_Type::ID_CA; }

// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_image_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ImageUser {
    pub layer: i16,
    pub pass: i16,
    pub view: i16,
    pub multi_index: i16,
    pub tile: i32,
    pub frames: i32,
    pub offset: i32,
    pub sfra: i32,
    pub cycl: i8,
    pub _pad1: i8,
    pub flag: eImageUser_Flag,
    pub framenr: i32,
    pub scene: Option<Box<Scene>>,
    pub multiview_eye: i8,
    pub _pad2: [u8; 7],
}
impl Default for ImageUser {
    fn default() -> Self {
        Self {
            layer: 0,
            pass: 0,
            view: 0,
            multi_index: 0,
            tile: 0,
            frames: 0,
            offset: 0,
            sfra: 0,
            cycl: 0,
            _pad1: 0,
            flag: eImageUser_Flag(0),
            framenr: 0,
            scene: None,
            multiview_eye: 0,
            _pad2: core::array::from_fn(|_| 0),
        }
    }
}

// From DNA_image_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eImageUser_Flag(pub i16);
impl eImageUser_Flag {
    pub const IMA_ANIM_ALWAYS: Self = Self(1);
    pub const IMA_SHOW_SEQUENCER_SCENE: Self = Self(2);
    pub const IMA_NEED_FRAME_RECALC: Self = Self(8);
    pub const IMA_SHOW_STEREO: Self = Self(16);
    pub const IMA_USER_FRAME_IN_RANGE: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImageUser_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImageUser_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImageUser_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eImageUser_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eImageUser_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eImageUser_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_movieclip_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct MovieClipUser {
    pub framenr: i32,
    pub render_size: eMovieClipProxy_RenderSize,
    pub render_flag: eMovieClipProxy_RenderFlag,
}
impl Default for MovieClipUser {
    fn default() -> Self {
        Self {
            framenr: 1,
            render_size: eMovieClipProxy_RenderSize::MCLIP_PROXY_RENDER_SIZE_FULL,
            render_flag: eMovieClipProxy_RenderFlag(0),
        }
    }
}

// From DNA_movieclip_types.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eMovieClipProxy_RenderSize {
    MCLIP_PROXY_RENDER_SIZE_FULL = 0,
    MCLIP_PROXY_RENDER_SIZE_25 = 1,
    MCLIP_PROXY_RENDER_SIZE_50 = 2,
    MCLIP_PROXY_RENDER_SIZE_75 = 3,
    MCLIP_PROXY_RENDER_SIZE_100 = 4,
}
impl Default for eMovieClipProxy_RenderSize { fn default() -> Self { Self::MCLIP_PROXY_RENDER_SIZE_FULL } }

// From DNA_movieclip_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eMovieClipProxy_RenderFlag(pub i16);
impl eMovieClipProxy_RenderFlag {
    pub const MCLIP_PROXY_RENDER_UNDISTORT: Self = Self(1);
    pub const MCLIP_PROXY_RENDER_USE_FALLBACK_RENDER: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMovieClipProxy_RenderFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMovieClipProxy_RenderFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMovieClipProxy_RenderFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eMovieClipProxy_RenderFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMovieClipProxy_RenderFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eMovieClipProxy_RenderFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: Option<Box<ID>>,
    pub lib: Option<Box<Library>>,
    pub asset_data: Option<Box<AssetMetaData>>,
    pub name: [u8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: Option<Box<IDOverrideLibrary>>,
    pub orig_id: Option<Box<ID>>,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: Option<Box<LibraryWeakReference>>,
    pub runtime: Option<Box<ID_Runtime>>,
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: None,
            lib: None,
            asset_data: None,
            name: core::array::from_fn(|_| Default::default()),
            flag: 0,
            tag: 0,
            us: 0,
            icon_id: 0,
            recalc: 0,
            recalc_up_to_undo_push: 0,
            recalc_after_undo_push: 0,
            session_uid: 0,
            deep_hash: Default::default(),
            properties: None,
            system_properties: None,
            _pad1: core::ptr::null_mut(),
            override_library: None,
            orig_id: None,
            py_instance: core::ptr::null_mut(),
            library_weak_reference: None,
            runtime: None,
        }
    }
}
impl ID {
    /// Two-character type code packed from the first name bytes.
    pub fn id_type(&self) -> i16 { i16::from_le_bytes([self.name[0], self.name[1]]) }
}

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDHash {
    pub data: [u8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: Default::default(),
        }
    }
}
impl IDHash {
    pub fn hash(&self) -> u64 { u64::from_le_bytes(self.data[..8].try_into().unwrap()) }
    pub fn get_null() -> Self { Self::default() }
    pub fn is_null(&self) -> bool { *self == Self::get_null() }
}

// From DNA_gpu_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct GPUDOFSettings {
    pub focus_distance: f32,
    pub fstop: f32,
    pub focal_length: f32,
    pub sensor: f32,
    pub rotation: f32,
    pub ratio: f32,
    pub num_blades: i32,
    pub high_quality: i32,
}
impl Default for GPUDOFSettings {
    fn default() -> Self {
        Self {
            focus_distance: 0.0,
            fstop: 0.0,
            focal_length: 0.0,
            sensor: 0.0,
            rotation: 0.0,
            ratio: 0.0,
            num_blades: 0,
            high_quality: 0,
        }
    }
}

// From DNA_ID_enums.h:
/// Enumeration stored as `u16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ID_Type {
    ID_SCE = 17235,
    ID_LI = 18764,
    ID_OB = 16975,
    ID_ME = 17741,
    ID_CU_LEGACY = 21827,
    ID_MB = 16973,
    ID_MA = 16717,
    ID_TE = 17748,
    ID_IM = 19785,
    ID_LT = 21580,
    ID_LA = 16716,
    ID_CA = 16707,
    ID_KE = 17739,
    ID_WO = 20311,
    ID_SCR = 21075,
    ID_VF = 18006,
    ID_TXT = 22612,
    ID_SPK = 19283,
    ID_SO = 20307,
    ID_GR = 21063,
    ID_AR = 21057,
    ID_AC = 17217,
    ID_NT = 21582,
    ID_BR = 21058,
    ID_PA = 16720,
    ID_GD_LEGACY = 17479,
    ID_WM = 19799,
    ID_MC = 17229,
    ID_MSK = 21325,
    ID_LS = 21324,
    ID_PAL = 19536,
    ID_PC = 17232,
    ID_CF = 17987,
    ID_WS = 21335,
    ID_LP = 20556,
    ID_CV = 22083,
    ID_PT = 21584,
    ID_VO = 20310,
    ID_GP = 20551,
    ID_OV = 22095,
}
impl Default for ID_Type { fn default() -> Self { Self::ID_SCE } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_ecamera_type_values() {
        assert_eq!(eCamera_Type::CAM_PERSP as i64, 0);
        assert_eq!(eCamera_Type::CAM_ORTHO as i64, 1);
        assert_eq!(eCamera_Type::CAM_PANO as i64, 2);
    }
    #[test] fn enum_ecamera_panotype_values() {
        assert_eq!(eCamera_PanoType::CAM_PANORAMA_EQUIRECTANGULAR as i64, 0);
        assert_eq!(eCamera_PanoType::CAM_PANORAMA_FISHEYE_EQUIDISTANT as i64, 1);
        assert_eq!(eCamera_PanoType::CAM_PANORAMA_FISHEYE_EQUISOLID as i64, 2);
    }
    #[test] fn enum_ecamera_custommode_values() {
        assert_eq!(eCamera_CustomMode::CAM_CUSTOM_SHADER_INTERNAL as i64, 0);
        assert_eq!(eCamera_CustomMode::CAM_CUSTOM_SHADER_EXTERNAL as i64, 1);
    }
    #[test] fn enum_ecompositionguideflags_values() {
        assert_eq!(eCompositionGuideFlags::COMPOSITION_GUIDES_CENTER.bits(), 1);
        assert_eq!(eCompositionGuideFlags::COMPOSITION_GUIDES_CENTER_DIAG.bits(), 2);
        assert_eq!(eCompositionGuideFlags::COMPOSITION_GUIDES_THIRDS.bits(), 4);
    }
    #[test] fn enum_ecamera_flag_values() {
        assert_eq!(eCamera_Flag::CAM_SHOWLIMITS.bits(), 1);
        assert_eq!(eCamera_Flag::CAM_SHOWMIST.bits(), 2);
        assert_eq!(eCamera_Flag::CAM_SHOWPASSEPARTOUT.bits(), 4);
    }
    #[test] fn enum_ecamera_sensorfit_values() {
        assert_eq!(eCamera_SensorFit::CAMERA_SENSOR_FIT_AUTO as i64, 0);
        assert_eq!(eCamera_SensorFit::CAMERA_SENSOR_FIT_HOR as i64, 1);
        assert_eq!(eCamera_SensorFit::CAMERA_SENSOR_FIT_VERT as i64, 2);
    }
    #[test] fn enum_ecamera_stereo_convergencemode_values() {
        assert_eq!(eCamera_Stereo_ConvergenceMode::CAM_S3D_OFFAXIS as i64, 0);
        assert_eq!(eCamera_Stereo_ConvergenceMode::CAM_S3D_PARALLEL as i64, 1);
        assert_eq!(eCamera_Stereo_ConvergenceMode::CAM_S3D_TOE as i64, 2);
    }
    #[test] fn enum_ecamera_stereo_pivot_values() {
        assert_eq!(eCamera_Stereo_Pivot::CAM_S3D_PIVOT_LEFT as i64, 0);
        assert_eq!(eCamera_Stereo_Pivot::CAM_S3D_PIVOT_RIGHT as i64, 1);
        assert_eq!(eCamera_Stereo_Pivot::CAM_S3D_PIVOT_CENTER as i64, 2);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<CameraStereoSettings>(), 24, "CameraStereoSettings");
        assert_eq!(core::mem::size_of::<CameraBGImage>(), 112, "CameraBGImage");
        assert_eq!(core::mem::size_of::<CameraDOFSettings>(), 96, "CameraDOFSettings");
        assert_eq!(core::mem::size_of::<Camera_Runtime>(), 216, "Camera_Runtime");
        assert_eq!(core::mem::size_of::<Camera>(), 2064, "Camera");
    }
    #[test] fn struct_defaults() {
        assert_eq!(CameraDOFSettings::default().aperture_blades, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference && self.runtime == other.runtime
    }
}
