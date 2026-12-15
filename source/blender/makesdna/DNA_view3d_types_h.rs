// Rust port of upstream Blender file `source/blender/makesdna/DNA_view3d_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_view3d_types.h";
pub const ORIGINAL_LINES: u32 = 814;
pub const STATUS: &str = "written-partial: View3DCursor: template<typename T> T matrix() const; View3DCursor: method math::Quaternion rotation; View3DCursor: method void set_rotation; View3DCursor: method void set_matrix";

/// Build a fixed-size byte array from a string literal (NUL padded),
/// mirroring a C `char name[N] = "..."` initializer.
pub const fn dna_str<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < N { out[i] = bytes[i]; i += 1; }
    out
}

/// Intrusive doubly-linked list head (duplicated from DNA_listBase.h).
#[repr(C)]
#[derive(Copy, Debug, Default)]
pub struct ListBase { pub first_: *mut core::ffi::c_void, pub last_: *mut core::ffi::c_void }
impl ListBase { pub const DEFAULT_CONST: Self = Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() }; }

/// Viewer path list head (duplicated from DNA_viewer_path_types.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewerPath { pub path: ListBase }
impl ViewerPath { pub const DEFAULT_CONST: Self = Self { path: ListBase::DEFAULT_CONST }; }

/// Draw type (duplicated from DNA_object_enums.h; underlying char).
pub type eDrawType = u8;
pub const OB_BOUNDBOX: eDrawType = 1;
pub const OB_WIRE: eDrawType = 2;
pub const OB_SOLID: eDrawType = 3;
pub const OB_MATERIAL: eDrawType = 4;
pub const OB_TEXTURE: eDrawType = 5;
pub const OB_RENDER: eDrawType = 6;

/// Float rectangle (duplicated from DNA_vec_types.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl rctf { pub const DEFAULT_CONST: Self = Self { xmin: 0.0, xmax: 0.0, ymin: 0.0, ymax: 0.0 }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundBox { pub _opaque: [u8; 0] }
impl BoundBox { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IDProperty { pub _opaque: [u8; 0] }
impl IDProperty { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Object { pub _opaque: [u8; 0] }
impl Object { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegionView3DRuntime { pub _opaque: [u8; 0] }
impl RegionView3DRuntime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneStats { pub _opaque: [u8; 0] }
impl SceneStats { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceLink { pub _opaque: [u8; 0] }
impl SpaceLink { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct bGPdata { pub _opaque: [u8; 0] }
impl bGPdata { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }


/// Neighbour enum duplicated from DNA_view3d_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eV3DShadingBackgroundType = u8;
pub const V3D_SHADING_BACKGROUND_THEME: eV3DShadingBackgroundType = (0) as eV3DShadingBackgroundType;
pub const V3D_SHADING_BACKGROUND_WORLD: eV3DShadingBackgroundType = (1) as eV3DShadingBackgroundType;
pub const V3D_SHADING_BACKGROUND_VIEWPORT: eV3DShadingBackgroundType = (2) as eV3DShadingBackgroundType;

/// Neighbour enum duplicated from DNA_view3d_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eV3DShadingColorType = u8;
pub const V3D_SHADING_MATERIAL_COLOR: eV3DShadingColorType = (0) as eV3DShadingColorType;
pub const V3D_SHADING_RANDOM_COLOR: eV3DShadingColorType = (1) as eV3DShadingColorType;
pub const V3D_SHADING_SINGLE_COLOR: eV3DShadingColorType = (2) as eV3DShadingColorType;
pub const V3D_SHADING_TEXTURE_COLOR: eV3DShadingColorType = (3) as eV3DShadingColorType;
pub const V3D_SHADING_OBJECT_COLOR: eV3DShadingColorType = (4) as eV3DShadingColorType;
pub const V3D_SHADING_VERTEX_COLOR: eV3DShadingColorType = (5) as eV3DShadingColorType;

/// Neighbour enum duplicated from DNA_view3d_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eV3DShadingLightingMode = u8;
pub const V3D_LIGHTING_FLAT: eV3DShadingLightingMode = (0) as eV3DShadingLightingMode;
pub const V3D_LIGHTING_STUDIO: eV3DShadingLightingMode = (1) as eV3DShadingLightingMode;
pub const V3D_LIGHTING_MATCAP: eV3DShadingLightingMode = (2) as eV3DShadingLightingMode;

/// Constant duplicated from DNA_object_types.h.
pub const OB_PLAINAXES: u8 = (2) as u8;
/// Constant duplicated from DNA_action_types.h.
pub const ROT_MODE_XYZ: i16 = (1) as i16;
/// Constant duplicated from DNA_scene_enums.h.
pub const SCE_PASS_COMBINED: u32 = ((1 << 0)) as u32;
/// Constant duplicated from DNA_space_enums.h.
pub const SPACE_VIEW3D: u8 = (1) as u8;
/// Constant duplicated from DNA_scene_enums.h.
pub const STEREO_3D_ID: u8 = (2) as u8;
/// Whether a region view is one of the axis views (original macro).
pub fn rv3d_view_is_axis(view: eRegionView3D_View) -> bool {
    view >= RV3D_VIEW_FRONT && view <= RV3D_VIEW_BOTTOM
}

/// Whether viewport clipping is active (original macro; null checks become Option).
pub fn rv3d_clipping_enabled(v3d: Option<&View3D>, rv3d: Option<&RegionView3D>) -> bool {
    match (v3d, rv3d) {
        (Some(v3d), Some(rv3d)) => {
            (rv3d.rflag & RV3D_CLIPPING) != 0
                && (v3d.shading.type_ == OB_WIRE || v3d.shading.type_ == OB_SOLID)
                && !rv3d.clipbb.is_null()
        }
        _ => false,
    }
}

/// Whether shading uses scene lights (original macro).
pub fn v3d_uses_scene_lights(v3d: &View3D) -> bool {
    (v3d.shading.type_ == OB_MATERIAL && (v3d.shading.flag & V3D_SHADING_SCENE_LIGHTS) != 0)
        || (v3d.shading.type_ == OB_RENDER && (v3d.shading.flag & V3D_SHADING_SCENE_LIGHTS_RENDER) != 0)
}

/// Whether shading uses the scene world (original macro).
pub fn v3d_uses_scene_world(v3d: &View3D) -> bool {
    (v3d.shading.type_ == OB_MATERIAL && (v3d.shading.flag & V3D_SHADING_SCENE_WORLD) != 0)
        || (v3d.shading.type_ == OB_RENDER && (v3d.shading.flag & V3D_SHADING_SCENE_WORLD_RENDER) != 0)
}

pub const RV3D_CAMZOOM_MIN: i32 = (-30) as i32;
pub const RV3D_CAMZOOM_MAX: usize = (600) as usize;
pub const RV3D_CAMZOOM_MIN_FACTOR: f32 = (0.1657359312880714853) as f32;
pub const RV3D_CAMZOOM_MAX_FACTOR: f32 = (44.9852813742385702928) as f32;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eHandleDisplay = i32;
pub const CURVE_HANDLE_SELECTED: eHandleDisplay = (0) as eHandleDisplay;
pub const CURVE_HANDLE_ALL: eHandleDisplay = (1) as eHandleDisplay;
pub const CURVE_HANDLE_NONE: eHandleDisplay = (2) as eHandleDisplay;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView3D_StereoFlag = i16;
pub const V3D_S3D_DISPCAMERAS: eView3D_StereoFlag = (1 << 0) as eView3D_StereoFlag;
pub const V3D_S3D_DISPPLANE: eView3D_StereoFlag = (1 << 1) as eView3D_StereoFlag;
pub const V3D_S3D_DISPVOLUME: eView3D_StereoFlag = (1 << 2) as eView3D_StereoFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView3D_Flag = i16;
pub const V3D_LOCAL_COLLECTIONS: eView3D_Flag = (1 << 0) as eView3D_Flag;
pub const V3D_FLAG_UNUSED_1: eView3D_Flag = (1 << 1) as eView3D_Flag;
pub const V3D_HIDE_HELPLINES: eView3D_Flag = (1 << 2) as eView3D_Flag;
pub const V3D_FLAG_UNUSED_2: eView3D_Flag = (1 << 3) as eView3D_Flag;
pub const V3D_XR_SESSION_MIRROR: eView3D_Flag = (1 << 4) as eView3D_Flag;
pub const V3D_XR_SESSION_SURFACE: eView3D_Flag = (1 << 5) as eView3D_Flag;
pub const V3D_FLAG_UNUSED_10: eView3D_Flag = (1 << 10) as eView3D_Flag;
pub const V3D_SELECT_OUTLINE: eView3D_Flag = (1 << 11) as eView3D_Flag;
pub const V3D_FLAG_UNUSED_12: eView3D_Flag = (1 << 12) as eView3D_Flag;
pub const V3D_GLOBAL_STATS: eView3D_Flag = (1 << 13) as eView3D_Flag;
pub const V3D_DRAW_CENTERS: eView3D_Flag = ((1 << 15 as i16)) as eView3D_Flag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3D_Runtime_Flag = i32;
pub const V3D_RUNTIME_XR_SESSION_ROOT: eView3D_Runtime_Flag = ((1 << 0)) as eView3D_Runtime_Flag;
pub const V3D_RUNTIME_DEPTHBUF_OVERRIDDEN: eView3D_Runtime_Flag = ((1 << 1)) as eView3D_Runtime_Flag;
pub const V3D_RUNTIME_LOCAL_MAYBE_EMPTY: eView3D_Runtime_Flag = ((1 << 2)) as eView3D_Runtime_Flag;
pub const V3D_RUNTIME_OFS_LAST_CENTER_IS_VALID: eView3D_Runtime_Flag = ((1 << 3)) as eView3D_Runtime_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eRegionView3D_Persp = u8;
pub const RV3D_ORTHO: eRegionView3D_Persp = (0) as eRegionView3D_Persp;
pub const RV3D_PERSP: eRegionView3D_Persp = (1) as eRegionView3D_Persp;
pub const RV3D_CAMOB: eRegionView3D_Persp = (2) as eRegionView3D_Persp;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eRegionView3D_Flag = i16;
pub const RV3D_CLIPPING: eRegionView3D_Flag = (1 << 2) as eRegionView3D_Flag;
pub const RV3D_ZOFFSET_DISABLED: eRegionView3D_Flag = (1 << 6) as eRegionView3D_Flag;
pub const RV3D_WAS_CAMOB: eRegionView3D_Flag = (1 << 7) as eRegionView3D_Flag;
pub const RV3D_FLIP_X: eRegionView3D_Flag = (1 << 8) as eRegionView3D_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eRegionView3D_ViewLock = u8;
pub const RV3D_LOCK_ROTATION: eRegionView3D_ViewLock = ((1 << 0)) as eRegionView3D_ViewLock;
pub const RV3D_BOXVIEW: eRegionView3D_ViewLock = ((1 << 1)) as eRegionView3D_ViewLock;
pub const RV3D_BOXCLIP: eRegionView3D_ViewLock = ((1 << 2)) as eRegionView3D_ViewLock;
pub const RV3D_LOCK_LOCATION: eRegionView3D_ViewLock = ((1 << 3)) as eRegionView3D_ViewLock;
pub const RV3D_LOCK_ZOOM_AND_DOLLY: eRegionView3D_ViewLock = ((1 << 4)) as eRegionView3D_ViewLock;
pub const RV3D_LOCK_ANY_TRANSFORM: eRegionView3D_ViewLock = ((RV3D_LOCK_LOCATION | RV3D_LOCK_ROTATION | RV3D_LOCK_ZOOM_AND_DOLLY)) as eRegionView3D_ViewLock;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eRegionView3D_ViewLockQuad = u8;
pub const RV3D_VIEWLOCK_INIT: eRegionView3D_ViewLockQuad = (1 << 7) as eRegionView3D_ViewLockQuad;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eRegionView3D_View = u8;
pub const RV3D_VIEW_USER: eRegionView3D_View = (0) as eRegionView3D_View;
pub const RV3D_VIEW_FRONT: eRegionView3D_View = (1) as eRegionView3D_View;
pub const RV3D_VIEW_BACK: eRegionView3D_View = (2) as eRegionView3D_View;
pub const RV3D_VIEW_LEFT: eRegionView3D_View = (3) as eRegionView3D_View;
pub const RV3D_VIEW_RIGHT: eRegionView3D_View = (4) as eRegionView3D_View;
pub const RV3D_VIEW_TOP: eRegionView3D_View = (5) as eRegionView3D_View;
pub const RV3D_VIEW_BOTTOM: eRegionView3D_View = (6) as eRegionView3D_View;
pub const RV3D_VIEW_CAMERA: eRegionView3D_View = (8) as eRegionView3D_View;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eRegionView3D_ViewAxisRoll = u8;
pub const RV3D_VIEW_AXIS_ROLL_0: eRegionView3D_ViewAxisRoll = (0) as eRegionView3D_ViewAxisRoll;
pub const RV3D_VIEW_AXIS_ROLL_90: eRegionView3D_ViewAxisRoll = (1) as eRegionView3D_ViewAxisRoll;
pub const RV3D_VIEW_AXIS_ROLL_180: eRegionView3D_ViewAxisRoll = (2) as eRegionView3D_ViewAxisRoll;
pub const RV3D_VIEW_AXIS_ROLL_270: eRegionView3D_ViewAxisRoll = (3) as eRegionView3D_ViewAxisRoll;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eRegionView3D_NDOFFlag = u8;
pub const RV3D_NDOF_OFS_IS_VALID: eRegionView3D_NDOFFlag = ((1 << 0)) as eRegionView3D_NDOFFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3D_Flag2 = i32;
pub const V3D_HIDE_OVERLAYS: eView3D_Flag2 = (1 << 2) as eView3D_Flag2;
pub const V3D_SHOW_VIEWER: eView3D_Flag2 = (1 << 3) as eView3D_Flag2;
pub const V3D_SHOW_ANNOTATION: eView3D_Flag2 = (1 << 4) as eView3D_Flag2;
pub const V3D_LOCK_CAMERA: eView3D_Flag2 = (1 << 5) as eView3D_Flag2;
pub const V3D_FLAG2_UNUSED_6: eView3D_Flag2 = (1 << 6) as eView3D_Flag2;
pub const V3D_SHOW_RECONSTRUCTION: eView3D_Flag2 = (1 << 7) as eView3D_Flag2;
pub const V3D_SHOW_CAMERAPATH: eView3D_Flag2 = (1 << 8) as eView3D_Flag2;
pub const V3D_SHOW_BUNDLENAME: eView3D_Flag2 = (1 << 9) as eView3D_Flag2;
pub const V3D_FLAG2_UNUSED_10: eView3D_Flag2 = (1 << 10) as eView3D_Flag2;
pub const V3D_RENDER_BORDER: eView3D_Flag2 = (1 << 11) as eView3D_Flag2;
pub const V3D_FLAG2_UNUSED_12: eView3D_Flag2 = (1 << 12) as eView3D_Flag2;
pub const V3D_FLAG2_UNUSED_13: eView3D_Flag2 = (1 << 13) as eView3D_Flag2;
pub const V3D_FLAG2_UNUSED_14: eView3D_Flag2 = (1 << 14) as eView3D_Flag2;
pub const V3D_FLAG2_UNUSED_15: eView3D_Flag2 = (1 << 15) as eView3D_Flag2;
pub const V3D_XR_SHOW_CONTROLLERS: eView3D_Flag2 = (1 << 16) as eView3D_Flag2;
pub const V3D_XR_SHOW_CUSTOM_OVERLAYS: eView3D_Flag2 = (1 << 17) as eView3D_Flag2;
pub const V3D_SHOW_CAMERA_GUIDES: eView3D_Flag2 = ((1 << 18)) as eView3D_Flag2;
pub const V3D_SHOW_CAMERA_PASSEPARTOUT: eView3D_Flag2 = ((1 << 19)) as eView3D_Flag2;
pub const V3D_XR_SHOW_PASSTHROUGH: eView3D_Flag2 = (1 << 20) as eView3D_Flag2;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView3D_GPFlag = i16;
pub const V3D_GP_FADE_OBJECTS: eView3D_GPFlag = (1 << 0) as eView3D_GPFlag;
pub const V3D_GP_SHOW_GRID: eView3D_GPFlag = (1 << 1) as eView3D_GPFlag;
pub const V3D_GP_SHOW_EDIT_LINES: eView3D_GPFlag = (1 << 2) as eView3D_GPFlag;
pub const V3D_GP_SHOW_MULTIEDIT_LINES: eView3D_GPFlag = (1 << 3) as eView3D_GPFlag;
pub const V3D_GP_SHOW_ONION_SKIN: eView3D_GPFlag = (1 << 4) as eView3D_GPFlag;
pub const V3D_GP_FADE_NOACTIVE_LAYERS: eView3D_GPFlag = (1 << 5) as eView3D_GPFlag;
pub const V3D_GP_FADE_NOACTIVE_GPENCIL: eView3D_GPFlag = (1 << 6) as eView3D_GPFlag;
pub const V3D_GP_SHOW_STROKE_DIRECTION: eView3D_GPFlag = (1 << 7) as eView3D_GPFlag;
pub const V3D_GP_SHOW_MATERIAL_NAME: eView3D_GPFlag = (1 << 8) as eView3D_GPFlag;
pub const V3D_GP_SHOW_GRID_XRAY: eView3D_GPFlag = (1 << 9) as eView3D_GPFlag;
pub const V3D_GP_FORCE_STROKE_ORDER_3D: eView3D_GPFlag = (1 << 10) as eView3D_GPFlag;
pub const V3D_GP_ONION_SKIN_ACTIVE_OBJECT: eView3D_GPFlag = (1 << 11) as eView3D_GPFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView3DShading_Flag = i16;
pub const V3D_SHADING_OBJECT_OUTLINE: eView3DShading_Flag = ((1 << 0)) as eView3DShading_Flag;
pub const V3D_SHADING_XRAY: eView3DShading_Flag = ((1 << 1)) as eView3DShading_Flag;
pub const V3D_SHADING_SHADOW: eView3DShading_Flag = ((1 << 2)) as eView3DShading_Flag;
pub const V3D_SHADING_SCENE_LIGHTS: eView3DShading_Flag = ((1 << 3)) as eView3DShading_Flag;
pub const V3D_SHADING_SPECULAR_HIGHLIGHT: eView3DShading_Flag = ((1 << 4)) as eView3DShading_Flag;
pub const V3D_SHADING_CAVITY: eView3DShading_Flag = ((1 << 5)) as eView3DShading_Flag;
pub const V3D_SHADING_MATCAP_FLIP_X: eView3DShading_Flag = ((1 << 6)) as eView3DShading_Flag;
pub const V3D_SHADING_SCENE_WORLD: eView3DShading_Flag = ((1 << 7)) as eView3DShading_Flag;
pub const V3D_SHADING_XRAY_WIREFRAME: eView3DShading_Flag = ((1 << 8)) as eView3DShading_Flag;
pub const V3D_SHADING_WORLD_ORIENTATION: eView3DShading_Flag = ((1 << 9)) as eView3DShading_Flag;
pub const V3D_SHADING_BACKFACE_CULLING: eView3DShading_Flag = ((1 << 10)) as eView3DShading_Flag;
pub const V3D_SHADING_DEPTH_OF_FIELD: eView3DShading_Flag = ((1 << 11)) as eView3DShading_Flag;
pub const V3D_SHADING_SCENE_LIGHTS_RENDER: eView3DShading_Flag = ((1 << 12)) as eView3DShading_Flag;
pub const V3D_SHADING_SCENE_WORLD_RENDER: eView3DShading_Flag = ((1 << 13)) as eView3DShading_Flag;
pub const V3D_SHADING_STUDIOLIGHT_VIEW_ROTATION: eView3DShading_Flag = ((1 << 14)) as eView3DShading_Flag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView3D_DebugFlag = i16;
pub const V3D_DEBUG_FREEZE_CULLING: eView3D_DebugFlag = ((1 << 0)) as eView3D_DebugFlag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3DShading_CavityType = u8;
pub const V3D_SHADING_CAVITY_SSAO: eView3DShading_CavityType = (0) as eView3DShading_CavityType;
pub const V3D_SHADING_CAVITY_CURVATURE: eView3DShading_CavityType = (1) as eView3DShading_CavityType;
pub const V3D_SHADING_CAVITY_BOTH: eView3DShading_CavityType = (2) as eView3DShading_CavityType;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type View3DShadingUseCompositor = u8;
pub const V3D_SHADING_USE_COMPOSITOR_DISABLED: View3DShadingUseCompositor = (0) as View3DShadingUseCompositor;
pub const V3D_SHADING_USE_COMPOSITOR_CAMERA: View3DShadingUseCompositor = (1) as View3DShadingUseCompositor;
pub const V3D_SHADING_USE_COMPOSITOR_ALWAYS: View3DShadingUseCompositor = (2) as View3DShadingUseCompositor;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3DOverlay_Flag = i32;
pub const V3D_OVERLAY_FACE_ORIENTATION: eView3DOverlay_Flag = ((1 << 0)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_HIDE_CURSOR: eView3DOverlay_Flag = ((1 << 1)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_BONE_SELECT: eView3DOverlay_Flag = ((1 << 2)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_LOOK_DEV: eView3DOverlay_Flag = ((1 << 3)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_WIREFRAMES: eView3DOverlay_Flag = ((1 << 4)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_HIDE_TEXT: eView3DOverlay_Flag = ((1 << 5)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_HIDE_MOTION_PATHS: eView3DOverlay_Flag = ((1 << 6)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_ONION_SKINS: eView3DOverlay_Flag = ((1 << 7)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_HIDE_BONES: eView3DOverlay_Flag = ((1 << 8)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_HIDE_OBJECT_XTRAS: eView3DOverlay_Flag = ((1 << 9)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_HIDE_OBJECT_ORIGINS: eView3DOverlay_Flag = ((1 << 10)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_STATS: eView3DOverlay_Flag = ((1 << 11)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_FADE_INACTIVE: eView3DOverlay_Flag = ((1 << 12)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_VIEWER_ATTRIBUTE: eView3DOverlay_Flag = ((1 << 13)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_SCULPT_SHOW_MASK: eView3DOverlay_Flag = ((1 << 14)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_SCULPT_SHOW_FACE_SETS: eView3DOverlay_Flag = ((1 << 15)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_SCULPT_CURVES_CAGE: eView3DOverlay_Flag = ((1 << 16)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_SHOW_LIGHT_COLORS: eView3DOverlay_Flag = ((1 << 17)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_VIEWER_ATTRIBUTE_TEXT: eView3DOverlay_Flag = ((1 << 18)) as eView3DOverlay_Flag;
pub const V3D_OVERLAY_PERFORMANCE: eView3DOverlay_Flag = ((1 << 19)) as eView3DOverlay_Flag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3DOverlay_EditFlag = i32;
pub const V3D_OVERLAY_EDIT_VERT_NORMALS: eView3DOverlay_EditFlag = ((1 << 0)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_LOOP_NORMALS: eView3DOverlay_EditFlag = ((1 << 1)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_FACE_NORMALS: eView3DOverlay_EditFlag = ((1 << 2)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_RETOPOLOGY: eView3DOverlay_EditFlag = ((1 << 3)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_WEIGHT: eView3DOverlay_EditFlag = ((1 << 4)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_EDGES_DEPRECATED: eView3DOverlay_EditFlag = ((1 << 5)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_FACES: eView3DOverlay_EditFlag = ((1 << 6)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_FACE_DOT: eView3DOverlay_EditFlag = ((1 << 7)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_SEAMS: eView3DOverlay_EditFlag = ((1 << 8)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_SHARP: eView3DOverlay_EditFlag = ((1 << 9)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_CREASES: eView3DOverlay_EditFlag = ((1 << 10)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_BWEIGHTS: eView3DOverlay_EditFlag = ((1 << 11)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_FREESTYLE_EDGE: eView3DOverlay_EditFlag = ((1 << 12)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_FREESTYLE_FACE: eView3DOverlay_EditFlag = ((1 << 13)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_STATVIS: eView3DOverlay_EditFlag = ((1 << 14)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_EDGE_LEN: eView3DOverlay_EditFlag = ((1 << 15)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_EDGE_ANG: eView3DOverlay_EditFlag = ((1 << 16)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_FACE_ANG: eView3DOverlay_EditFlag = ((1 << 17)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_FACE_AREA: eView3DOverlay_EditFlag = ((1 << 18)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_INDICES: eView3DOverlay_EditFlag = ((1 << 19)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_CU_NORMALS: eView3DOverlay_EditFlag = ((1 << 21)) as eView3DOverlay_EditFlag;
pub const V3D_OVERLAY_EDIT_CONSTANT_SCREEN_SIZE_NORMALS: eView3DOverlay_EditFlag = ((1 << 22)) as eView3DOverlay_EditFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3DOverlay_PaintFlag = i32;
pub const V3D_OVERLAY_PAINT_WIRE: eView3DOverlay_PaintFlag = ((1 << 0)) as eView3DOverlay_PaintFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3DOverlay_WPaintFlag = i32;
pub const V3D_OVERLAY_WPAINT_CONTOURS: eView3DOverlay_WPaintFlag = ((1 << 0)) as eView3DOverlay_WPaintFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3D_Around = i32;
pub const V3D_AROUND_CENTER_BOUNDS: eView3D_Around = (0) as eView3D_Around;
pub const V3D_AROUND_CENTER_MEDIAN: eView3D_Around = (3) as eView3D_Around;
pub const V3D_AROUND_CURSOR: eView3D_Around = (1) as eView3D_Around;
pub const V3D_AROUND_LOCAL_ORIGINS: eView3D_Around = (2) as eView3D_Around;
pub const V3D_AROUND_ACTIVE: eView3D_Around = (4) as eView3D_Around;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3D_GridFlag = u8;
pub const V3D_SHOW_FLOOR: eView3D_GridFlag = (1 << 0) as eView3D_GridFlag;
pub const V3D_SHOW_X: eView3D_GridFlag = (1 << 1) as eView3D_GridFlag;
pub const V3D_SHOW_Y: eView3D_GridFlag = (1 << 2) as eView3D_GridFlag;
pub const V3D_SHOW_Z: eView3D_GridFlag = (1 << 3) as eView3D_GridFlag;
pub const V3D_SHOW_ORTHO_GRID: eView3D_GridFlag = (1 << 4) as eView3D_GridFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3D_Orientation = i32;
pub const V3D_ORIENT_GLOBAL: eView3D_Orientation = (0) as eView3D_Orientation;
pub const V3D_ORIENT_LOCAL: eView3D_Orientation = (1) as eView3D_Orientation;
pub const V3D_ORIENT_NORMAL: eView3D_Orientation = (2) as eView3D_Orientation;
pub const V3D_ORIENT_VIEW: eView3D_Orientation = (3) as eView3D_Orientation;
pub const V3D_ORIENT_GIMBAL: eView3D_Orientation = (4) as eView3D_Orientation;
pub const V3D_ORIENT_CURSOR: eView3D_Orientation = (5) as eView3D_Orientation;
pub const V3D_ORIENT_PARENT: eView3D_Orientation = (6) as eView3D_Orientation;
pub const V3D_ORIENT_CUSTOM: eView3D_Orientation = (1024) as eView3D_Orientation;
pub const V3D_ORIENT_CUSTOM_MATRIX: eView3D_Orientation = ((V3D_ORIENT_CUSTOM - 1)) as eView3D_Orientation;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3D_GizmoFlag = u8;
pub const V3D_GIZMO_HIDE: eView3D_GizmoFlag = ((1 << 0)) as eView3D_GizmoFlag;
pub const V3D_GIZMO_HIDE_NAVIGATE: eView3D_GizmoFlag = ((1 << 1)) as eView3D_GizmoFlag;
pub const V3D_GIZMO_HIDE_CONTEXT: eView3D_GizmoFlag = ((1 << 2)) as eView3D_GizmoFlag;
pub const V3D_GIZMO_HIDE_TOOL: eView3D_GizmoFlag = ((1 << 3)) as eView3D_GizmoFlag;
pub const V3D_GIZMO_HIDE_MODIFIER: eView3D_GizmoFlag = ((1 << 4)) as eView3D_GizmoFlag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3D_GizmoShowObject = u8;
pub const V3D_GIZMO_SHOW_OBJECT_TRANSLATE: eView3D_GizmoShowObject = ((1 << 0)) as eView3D_GizmoShowObject;
pub const V3D_GIZMO_SHOW_OBJECT_ROTATE: eView3D_GizmoShowObject = ((1 << 1)) as eView3D_GizmoShowObject;
pub const V3D_GIZMO_SHOW_OBJECT_SCALE: eView3D_GizmoShowObject = ((1 << 2)) as eView3D_GizmoShowObject;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3D_GizmoShowArmature = u8;
pub const V3D_GIZMO_SHOW_ARMATURE_BBONE: eView3D_GizmoShowArmature = ((1 << 0)) as eView3D_GizmoShowArmature;
pub const V3D_GIZMO_SHOW_ARMATURE_ROLL: eView3D_GizmoShowArmature = ((1 << 1)) as eView3D_GizmoShowArmature;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3D_GizmoShowEmpty = u8;
pub const V3D_GIZMO_SHOW_EMPTY_IMAGE: eView3D_GizmoShowEmpty = ((1 << 0)) as eView3D_GizmoShowEmpty;
pub const V3D_GIZMO_SHOW_EMPTY_FORCE_FIELD: eView3D_GizmoShowEmpty = ((1 << 1)) as eView3D_GizmoShowEmpty;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3D_GizmoShowLight = u8;
pub const V3D_GIZMO_SHOW_LIGHT_SIZE: eView3D_GizmoShowLight = ((1 << 0)) as eView3D_GizmoShowLight;
pub const V3D_GIZMO_SHOW_LIGHT_LOOK_AT: eView3D_GizmoShowLight = ((1 << 1)) as eView3D_GizmoShowLight;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3D_GizmoShowCamera = u8;
pub const V3D_GIZMO_SHOW_CAMERA_LENS: eView3D_GizmoShowCamera = ((1 << 0)) as eView3D_GizmoShowCamera;
pub const V3D_GIZMO_SHOW_CAMERA_DOF_DIST: eView3D_GizmoShowCamera = ((1 << 2)) as eView3D_GizmoShowCamera;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eV3DPlaceDepth = u8;
pub const V3D_PLACE_DEPTH_SURFACE: eV3DPlaceDepth = (0) as eV3DPlaceDepth;
pub const V3D_PLACE_DEPTH_CURSOR_PLANE: eV3DPlaceDepth = (1) as eV3DPlaceDepth;
pub const V3D_PLACE_DEPTH_CURSOR_VIEW: eV3DPlaceDepth = (2) as eV3DPlaceDepth;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eV3DPlaceOrient = u8;
pub const V3D_PLACE_ORIENT_SURFACE: eV3DPlaceOrient = (0) as eV3DPlaceOrient;
pub const V3D_PLACE_ORIENT_DEFAULT: eV3DPlaceOrient = (1) as eV3DPlaceOrient;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegionView3D {
    pub winmat: [[f32; 4]; 4],
    pub viewmat: [[f32; 4]; 4],
    pub viewinv: [[f32; 4]; 4],
    pub persmat: [[f32; 4]; 4],
    pub persinv: [[f32; 4]; 4],
    pub clip: [[f32; 4]; 6],
    pub clipbb: *mut BoundBox,
    pub localvd: *mut RegionView3D,
    pub gridview: f32,
    pub viewquat: [f32; 4],
    pub dist: f32,
    pub camdx: f32,
    pub camdy: f32,
    pub pixsize: f32,
    pub ofs: [f32; 3],
    pub camzoom: f32,
    pub camroll: f32,
    pub _pad9: [u8; 4],
    pub is_persp: u8,
    pub persp: eRegionView3D_Persp,
    pub view: eRegionView3D_View,
    pub view_axis_roll: eRegionView3D_ViewAxisRoll,
    pub viewlock: eRegionView3D_ViewLock,
    pub viewlock_quad: eRegionView3D_ViewLockQuad,
    pub rflag: eRegionView3D_Flag,
    pub ofs_lock: [f32; 2],
    pub lviewquat: [f32; 4],
    pub lpersp: eRegionView3D_Persp,
    pub lview: eRegionView3D_View,
    pub lview_axis_roll: eRegionView3D_ViewAxisRoll,
    pub ndof_flag: eRegionView3D_NDOFFlag,
    pub ndof_ofs: [f32; 3],
    pub _pad: [u8; 4],
    pub runtime: *mut RegionView3DRuntime,
}
impl RegionView3D {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        winmat: [[0.0; 4]; 4],
        viewmat: [[0.0; 4]; 4],
        viewinv: [[0.0; 4]; 4],
        persmat: [[0.0; 4]; 4],
        persinv: [[0.0; 4]; 4],
        clip: [[0.0; 4]; 6],
        clipbb: core::ptr::null_mut(),
        localvd: core::ptr::null_mut(),
        gridview: 0.0,
        viewquat: [0.0; 4],
        dist: 0.0,
        camdx: 0.0,
        camdy: 0.0,
        pixsize: 0.0,
        ofs: [0.0; 3],
        camzoom: 0.0,
        camroll: 0.0,
        _pad9: [0; 4],
        is_persp: 0,
        persp: RV3D_ORTHO,
        view: RV3D_VIEW_USER,
        view_axis_roll: RV3D_VIEW_AXIS_ROLL_0,
        viewlock: 0,
        viewlock_quad: 0,
        rflag: 0,
        ofs_lock: [0.0; 2],
        lviewquat: [0.0; 4],
        lpersp: RV3D_ORTHO,
        lview: RV3D_VIEW_USER,
        lview_axis_roll: RV3D_VIEW_AXIS_ROLL_0,
        ndof_flag: 0,
        ndof_ofs: [0.0; 3],
        _pad: [0; 4],
        runtime: core::ptr::null_mut(),
    };
}
impl Default for RegionView3D {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View3DCursor {
    pub location: [f32; 3],
    pub rotation_quaternion: [f32; 4],
    pub rotation_euler: [f32; 3],
    pub rotation_axis: [f32; 3],
    pub rotation_angle: f32,
    pub rotation_mode: i16,
    pub _pad: [u8; 6],
}
impl View3DCursor {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        location: [0.0; 3],
        rotation_quaternion: [1.0, 0.0, 0.0, 0.0],
        rotation_euler: [0.0; 3],
        rotation_axis: [0.0, 1.0, 0.0],
        rotation_angle: 0.0,
        rotation_mode: ROT_MODE_XYZ,
        _pad: [0; 6],
    };
}
impl Default for View3DCursor {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct View3DShading {
    pub type_: eDrawType,
    pub prev_type: eDrawType,
    pub prev_type_wire: eDrawType,
    pub color_type: eV3DShadingColorType,
    pub flag: eView3DShading_Flag,
    pub light: eV3DShadingLightingMode,
    pub background_type: eV3DShadingBackgroundType,
    pub cavity_type: eView3DShading_CavityType,
    pub wire_color_type: eV3DShadingColorType,
    pub use_compositor: View3DShadingUseCompositor,
    pub _pad: u8,
    pub studio_light: [u8; 256],
    pub lookdev_light: [u8; 256],
    pub matcap: [u8; 256],
    pub shadow_intensity: f32,
    pub single_color: [f32; 3],
    pub studiolight_rot_z: f32,
    pub studiolight_background: f32,
    pub studiolight_intensity: f32,
    pub studiolight_blur: f32,
    pub object_outline_color: [f32; 3],
    pub xray_alpha: f32,
    pub xray_alpha_wire: f32,
    pub cavity_valley_factor: f32,
    pub cavity_ridge_factor: f32,
    pub background_color: [f32; 3],
    pub curvature_ridge_factor: f32,
    pub curvature_valley_factor: f32,
    pub render_pass: i32,
    pub aov_name: [u8; 64],
    pub prop: *mut IDProperty,
    pub _pad2: *mut core::ffi::c_void,
}
impl View3DShading {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        type_: OB_SOLID,
        prev_type: OB_SOLID,
        prev_type_wire: eDrawType{},
        color_type: V3D_SHADING_MATERIAL_COLOR,
        flag: V3D_SHADING_SPECULAR_HIGHLIGHT | V3D_SHADING_XRAY_WIREFRAME |
                             V3D_SHADING_SCENE_LIGHTS_RENDER | V3D_SHADING_SCENE_WORLD_RENDER,
        light: V3D_LIGHTING_STUDIO,
        background_type: V3D_SHADING_BACKGROUND_THEME,
        cavity_type: V3D_SHADING_CAVITY_CURVATURE,
        wire_color_type: V3D_SHADING_SINGLE_COLOR,
        use_compositor: V3D_SHADING_USE_COMPOSITOR_DISABLED,
        _pad: 0,
        studio_light: dna_str(""),
        lookdev_light: dna_str(""),
        matcap: dna_str(""),
        shadow_intensity: 0.5,
        single_color: [0.8f, 0.8f, 0.8f],
        studiolight_rot_z: 0.0,
        studiolight_background: 0.0,
        studiolight_intensity: 1.0,
        studiolight_blur: 0.0,
        object_outline_color: [0.0; 3],
        xray_alpha: 0.5,
        xray_alpha_wire: 0.5,
        cavity_valley_factor: 1.0,
        cavity_ridge_factor: 1.0,
        background_color: [0.05f, 0.05f, 0.05f],
        curvature_ridge_factor: 1.0,
        curvature_valley_factor: 1.0,
        render_pass: SCE_PASS_COMBINED,
        aov_name: dna_str(""),
        prop: core::ptr::null_mut(),
        _pad2: core::ptr::null_mut(),
    };
}
impl Default for View3DShading {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View3DOverlay {
    pub flag: eView3DOverlay_Flag,
    pub edit_flag: eView3DOverlay_EditFlag,
    pub normals_length: f32,
    pub normals_constant_screen_size: f32,
    pub paint_flag: eView3DOverlay_PaintFlag,
    pub wpaint_flag: eView3DOverlay_WPaintFlag,
    pub texture_paint_mode_opacity: f32,
    pub vertex_paint_mode_opacity: f32,
    pub weight_paint_mode_opacity: f32,
    pub sculpt_mode_mask_opacity: f32,
    pub sculpt_mode_face_sets_opacity: f32,
    pub viewer_attribute_opacity: f32,
    pub xray_alpha_bone: f32,
    pub bone_wire_alpha: f32,
    pub fade_alpha: f32,
    pub wireframe_threshold: f32,
    pub wireframe_opacity: f32,
    pub retopology_offset: f32,
    pub gpencil_paper_opacity: f32,
    pub gpencil_grid_opacity: f32,
    pub gpencil_fade_layer: f32,
    pub gpencil_grid_color: [f32; 3],
    pub gpencil_grid_scale: [f32; 2],
    pub gpencil_grid_offset: [f32; 2],
    pub gpencil_grid_subdivisions: i32,
    pub gpencil_vertex_paint_opacity: f32,
    pub handle_display: eHandleDisplay,
    pub sculpt_curves_cage_opacity: f32,
}
impl View3DOverlay {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: V3D_OVERLAY_VIEWER_ATTRIBUTE | V3D_OVERLAY_SCULPT_SHOW_MASK |
                             V3D_OVERLAY_SCULPT_SHOW_FACE_SETS,
        edit_flag: V3D_OVERLAY_EDIT_FACES | V3D_OVERLAY_EDIT_SEAMS |
                                      V3D_OVERLAY_EDIT_SHARP | V3D_OVERLAY_EDIT_FREESTYLE_EDGE |
                                      V3D_OVERLAY_EDIT_FREESTYLE_FACE | V3D_OVERLAY_EDIT_CREASES |
                                      V3D_OVERLAY_EDIT_BWEIGHTS,
        normals_length: 0.1,
        normals_constant_screen_size: 7.0,
        paint_flag: 0,
        wpaint_flag: 0,
        texture_paint_mode_opacity: 1.0,
        vertex_paint_mode_opacity: 1.0,
        weight_paint_mode_opacity: 1.0,
        sculpt_mode_mask_opacity: 0.75,
        sculpt_mode_face_sets_opacity: 1.0,
        viewer_attribute_opacity: 1.0,
        xray_alpha_bone: 0.5,
        bone_wire_alpha: 1.0,
        fade_alpha: 0.40,
        wireframe_threshold: 1.0,
        wireframe_opacity: 1.0,
        retopology_offset: 0.01,
        gpencil_paper_opacity: 0.5,
        gpencil_grid_opacity: 0.9,
        gpencil_fade_layer: 0.0,
        gpencil_grid_color: [0.5f, 0.5f, 0.5f],
        gpencil_grid_scale: [1.0f, 1.0f],
        gpencil_grid_offset: [0.0f, 0.0f],
        gpencil_grid_subdivisions: 4,
        gpencil_vertex_paint_opacity: 1.0,
        handle_display: CURVE_HANDLE_SELECTED,
        sculpt_curves_cage_opacity: 0.0,
    };
}
impl Default for View3DOverlay {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct View3D_Runtime {
    pub properties_storage: *mut core::ffi::c_void,
    pub properties_storage_free: Option<extern "C" fn(*mut core::ffi::c_void)>,
    pub flag: i32,
    pub ofs_last_center: [f32; 3],
    pub local_stats: *mut SceneStats,
    pub last_sync_time: f32,
    pub last_submission_time: f32,
}
impl View3D_Runtime {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        properties_storage: core::ptr::null_mut(),
        properties_storage_free: None,
        flag: 0,
        ofs_last_center: [0.0; 3],
        local_stats: core::ptr::null_mut(),
        last_sync_time: 0.0,
        last_submission_time: 0.0,
    };
}
impl Default for View3D_Runtime {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View3D {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: u8,
    pub _pad0: [u8; 6],
    pub viewquat: [f32; 4],
    pub dist: f32,
    pub bundle_size: f32,
    pub bundle_drawtype: u8,
    pub drawtype: u8,
    pub _pad3: [u8; 1],
    pub multiview_eye: u8,
    pub object_type_exclude_viewport: i32,
    pub object_type_exclude_select: i32,
    pub persp: eRegionView3D_Persp,
    pub view: eRegionView3D_View,
    pub _pad8: [u8; 2],
    pub camera: *mut Object,
    pub ob_center: *mut Object,
    pub render_border: rctf,
    pub localvd: *mut View3D,
    pub ob_center_bone: [u8; 64],
    pub local_view_uid: u16,
    pub _pad6: [u8; 2],
    pub layact: i32,
    pub local_collections_uid: u16,
    pub _pad7: [i16; 2],
    pub debug_flag: i16,
    pub ob_center_cursor: i16,
    pub scenelock: i16,
    pub gp_flag: eView3D_GPFlag,
    pub flag: eView3D_Flag,
    pub flag2: eView3D_Flag2,
    pub lens: f32,
    pub grid: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub xr_vignette_aperture: f32,
    pub ofs: [f32; 2],
    pub _pad: [u8; 1],
    pub gizmo_flag: eView3D_GizmoFlag,
    pub gizmo_show_object: eView3D_GizmoShowObject,
    pub gizmo_show_armature: eView3D_GizmoShowArmature,
    pub gizmo_show_empty: eView3D_GizmoShowEmpty,
    pub gizmo_show_light: eView3D_GizmoShowLight,
    pub gizmo_show_camera: eView3D_GizmoShowCamera,
    pub gridflag: eView3D_GridFlag,
    pub gridlines: i16,
    pub gridsubdiv: i16,
    pub vertex_opacity: f32,
    pub gpd: *mut bGPdata,
    pub stereo3d_flag: eView3D_StereoFlag,
    pub stereo3d_camera: u8,
    pub _pad4: u8,
    pub stereo3d_convergence_factor: f32,
    pub stereo3d_volume_alpha: f32,
    pub stereo3d_convergence_alpha: f32,
    pub shading: View3DShading,
    pub overlay: View3DOverlay,
    pub viewer_path: ViewerPath,
    pub runtime: View3D_Runtime,
}
impl View3D {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: SPACE_VIEW3D,
        link_flag: 0,
        _pad0: [0; 6],
        viewquat: [0.0; 4],
        dist: 0.0,
        bundle_size: 0.2,
        bundle_drawtype: OB_PLAINAXES,
        drawtype: 0,
        _pad3: [0; 1],
        multiview_eye: 0,
        object_type_exclude_viewport: 0,
        object_type_exclude_select: 0,
        persp: eRegionView3D_Persp{},
        view: eRegionView3D_View{},
        _pad8: [0; 2],
        camera: core::ptr::null_mut(),
        ob_center: core::ptr::null_mut(),
        render_border: rctf::DEFAULT_CONST,
        localvd: core::ptr::null_mut(),
        ob_center_bone: dna_str(""),
        local_view_uid: 0,
        _pad6: [0; 2],
        layact: 0,
        local_collections_uid: 0,
        _pad7: [0; 2],
        debug_flag: 0,
        ob_center_cursor: 0,
        scenelock: true,
        gp_flag: V3D_GP_SHOW_EDIT_LINES,
        flag: V3D_SELECT_OUTLINE,
        flag2: V3D_SHOW_RECONSTRUCTION | V3D_SHOW_ANNOTATION | V3D_SHOW_VIEWER |
                        V3D_SHOW_CAMERA_GUIDES | V3D_SHOW_CAMERA_PASSEPARTOUT,
        lens: 50.0,
        grid: 1.0,
        clip_start: 0.01,
        clip_end: 1000.0,
        xr_vignette_aperture: 0.0,
        ofs: [0.0; 2],
        _pad: [0; 1],
        gizmo_flag: 0,
        gizmo_show_object: 0,
        gizmo_show_armature: 0,
        gizmo_show_empty: 0,
        gizmo_show_light: 0,
        gizmo_show_camera: 0,
        gridflag: V3D_SHOW_X | V3D_SHOW_Y | V3D_SHOW_FLOOR | V3D_SHOW_ORTHO_GRID,
        gridlines: 16,
        gridsubdiv: 10,
        vertex_opacity: 1.0,
        gpd: core::ptr::null_mut(),
        stereo3d_flag: V3D_S3D_DISPPLANE,
        stereo3d_camera: STEREO_3D_ID,
        _pad4: 0,
        stereo3d_convergence_factor: 0.0,
        stereo3d_volume_alpha: 0.05,
        stereo3d_convergence_alpha: 0.15,
        shading: View3DShading::DEFAULT_CONST,
        overlay: View3DOverlay::DEFAULT_CONST,
        viewer_path: ViewerPath::DEFAULT_CONST,
        runtime: View3D_Runtime::DEFAULT_CONST,
    };
}
impl Default for View3D {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = RV3D_CAMZOOM_MIN;
        let _ = RV3D_CAMZOOM_MAX;
        let _ = RV3D_CAMZOOM_MIN_FACTOR;
        let _ = RV3D_CAMZOOM_MAX_FACTOR;
        assert_eq!(CURVE_HANDLE_SELECTED, (0) as eHandleDisplay);
        assert_eq!(CURVE_HANDLE_ALL, (1) as eHandleDisplay);
        assert_eq!(CURVE_HANDLE_NONE, (2) as eHandleDisplay);
        let _: eHandleDisplay = Default::default();
        assert_eq!(V3D_S3D_DISPCAMERAS, (1 << 0) as eView3D_StereoFlag);
        assert_eq!(V3D_S3D_DISPPLANE, (1 << 1) as eView3D_StereoFlag);
        assert_eq!(V3D_S3D_DISPVOLUME, (1 << 2) as eView3D_StereoFlag);
        let _: eView3D_StereoFlag = Default::default();
        assert_eq!(V3D_LOCAL_COLLECTIONS, (1 << 0) as eView3D_Flag);
        assert_eq!(V3D_FLAG_UNUSED_1, (1 << 1) as eView3D_Flag);
        assert_eq!(V3D_HIDE_HELPLINES, (1 << 2) as eView3D_Flag);
        assert_eq!(V3D_FLAG_UNUSED_2, (1 << 3) as eView3D_Flag);
        assert_eq!(V3D_XR_SESSION_MIRROR, (1 << 4) as eView3D_Flag);
        assert_eq!(V3D_XR_SESSION_SURFACE, (1 << 5) as eView3D_Flag);
        assert_eq!(V3D_FLAG_UNUSED_10, (1 << 10) as eView3D_Flag);
        assert_eq!(V3D_SELECT_OUTLINE, (1 << 11) as eView3D_Flag);
        assert_eq!(V3D_FLAG_UNUSED_12, (1 << 12) as eView3D_Flag);
        assert_eq!(V3D_GLOBAL_STATS, (1 << 13) as eView3D_Flag);
        assert_eq!(V3D_DRAW_CENTERS, ((1 << 15 as i16)) as eView3D_Flag);
        let _: eView3D_Flag = Default::default();
        assert_eq!(V3D_RUNTIME_XR_SESSION_ROOT, ((1 << 0)) as eView3D_Runtime_Flag);
        assert_eq!(V3D_RUNTIME_DEPTHBUF_OVERRIDDEN, ((1 << 1)) as eView3D_Runtime_Flag);
        assert_eq!(V3D_RUNTIME_LOCAL_MAYBE_EMPTY, ((1 << 2)) as eView3D_Runtime_Flag);
        assert_eq!(V3D_RUNTIME_OFS_LAST_CENTER_IS_VALID, ((1 << 3)) as eView3D_Runtime_Flag);
        let _: eView3D_Runtime_Flag = Default::default();
        assert_eq!(RV3D_ORTHO, (0) as eRegionView3D_Persp);
        assert_eq!(RV3D_PERSP, (1) as eRegionView3D_Persp);
        assert_eq!(RV3D_CAMOB, (2) as eRegionView3D_Persp);
        let _: eRegionView3D_Persp = Default::default();
        assert_eq!(RV3D_CLIPPING, (1 << 2) as eRegionView3D_Flag);
        assert_eq!(RV3D_ZOFFSET_DISABLED, (1 << 6) as eRegionView3D_Flag);
        assert_eq!(RV3D_WAS_CAMOB, (1 << 7) as eRegionView3D_Flag);
        assert_eq!(RV3D_FLIP_X, (1 << 8) as eRegionView3D_Flag);
        let _: eRegionView3D_Flag = Default::default();
        assert_eq!(RV3D_LOCK_ROTATION, ((1 << 0)) as eRegionView3D_ViewLock);
        assert_eq!(RV3D_BOXVIEW, ((1 << 1)) as eRegionView3D_ViewLock);
        assert_eq!(RV3D_BOXCLIP, ((1 << 2)) as eRegionView3D_ViewLock);
        assert_eq!(RV3D_LOCK_LOCATION, ((1 << 3)) as eRegionView3D_ViewLock);
        assert_eq!(RV3D_LOCK_ZOOM_AND_DOLLY, ((1 << 4)) as eRegionView3D_ViewLock);
        assert_eq!(RV3D_LOCK_ANY_TRANSFORM, ((RV3D_LOCK_LOCATION | RV3D_LOCK_ROTATION | RV3D_LOCK_ZOOM_AND_DOLLY)) as eRegionView3D_ViewLock);
        let _: eRegionView3D_ViewLock = Default::default();
        assert_eq!(RV3D_VIEWLOCK_INIT, (1 << 7) as eRegionView3D_ViewLockQuad);
        let _: eRegionView3D_ViewLockQuad = Default::default();
        assert_eq!(RV3D_VIEW_USER, (0) as eRegionView3D_View);
        assert_eq!(RV3D_VIEW_FRONT, (1) as eRegionView3D_View);
        assert_eq!(RV3D_VIEW_BACK, (2) as eRegionView3D_View);
        assert_eq!(RV3D_VIEW_LEFT, (3) as eRegionView3D_View);
        assert_eq!(RV3D_VIEW_RIGHT, (4) as eRegionView3D_View);
        assert_eq!(RV3D_VIEW_TOP, (5) as eRegionView3D_View);
        assert_eq!(RV3D_VIEW_BOTTOM, (6) as eRegionView3D_View);
        assert_eq!(RV3D_VIEW_CAMERA, (8) as eRegionView3D_View);
        let _: eRegionView3D_View = Default::default();
        assert_eq!(RV3D_VIEW_AXIS_ROLL_0, (0) as eRegionView3D_ViewAxisRoll);
        assert_eq!(RV3D_VIEW_AXIS_ROLL_90, (1) as eRegionView3D_ViewAxisRoll);
        assert_eq!(RV3D_VIEW_AXIS_ROLL_180, (2) as eRegionView3D_ViewAxisRoll);
        assert_eq!(RV3D_VIEW_AXIS_ROLL_270, (3) as eRegionView3D_ViewAxisRoll);
        let _: eRegionView3D_ViewAxisRoll = Default::default();
        assert_eq!(RV3D_NDOF_OFS_IS_VALID, ((1 << 0)) as eRegionView3D_NDOFFlag);
        let _: eRegionView3D_NDOFFlag = Default::default();
        assert_eq!(V3D_HIDE_OVERLAYS, (1 << 2) as eView3D_Flag2);
        assert_eq!(V3D_SHOW_VIEWER, (1 << 3) as eView3D_Flag2);
        assert_eq!(V3D_SHOW_ANNOTATION, (1 << 4) as eView3D_Flag2);
        assert_eq!(V3D_LOCK_CAMERA, (1 << 5) as eView3D_Flag2);
        assert_eq!(V3D_FLAG2_UNUSED_6, (1 << 6) as eView3D_Flag2);
        assert_eq!(V3D_SHOW_RECONSTRUCTION, (1 << 7) as eView3D_Flag2);
        assert_eq!(V3D_SHOW_CAMERAPATH, (1 << 8) as eView3D_Flag2);
        assert_eq!(V3D_SHOW_BUNDLENAME, (1 << 9) as eView3D_Flag2);
        assert_eq!(V3D_FLAG2_UNUSED_10, (1 << 10) as eView3D_Flag2);
        assert_eq!(V3D_RENDER_BORDER, (1 << 11) as eView3D_Flag2);
        assert_eq!(V3D_FLAG2_UNUSED_12, (1 << 12) as eView3D_Flag2);
        assert_eq!(V3D_FLAG2_UNUSED_13, (1 << 13) as eView3D_Flag2);
        assert_eq!(V3D_FLAG2_UNUSED_14, (1 << 14) as eView3D_Flag2);
        assert_eq!(V3D_FLAG2_UNUSED_15, (1 << 15) as eView3D_Flag2);
        assert_eq!(V3D_XR_SHOW_CONTROLLERS, (1 << 16) as eView3D_Flag2);
        assert_eq!(V3D_XR_SHOW_CUSTOM_OVERLAYS, (1 << 17) as eView3D_Flag2);
        assert_eq!(V3D_SHOW_CAMERA_GUIDES, ((1 << 18)) as eView3D_Flag2);
        assert_eq!(V3D_SHOW_CAMERA_PASSEPARTOUT, ((1 << 19)) as eView3D_Flag2);
        assert_eq!(V3D_XR_SHOW_PASSTHROUGH, (1 << 20) as eView3D_Flag2);
        let _: eView3D_Flag2 = Default::default();
        assert_eq!(V3D_GP_FADE_OBJECTS, (1 << 0) as eView3D_GPFlag);
        assert_eq!(V3D_GP_SHOW_GRID, (1 << 1) as eView3D_GPFlag);
        assert_eq!(V3D_GP_SHOW_EDIT_LINES, (1 << 2) as eView3D_GPFlag);
        assert_eq!(V3D_GP_SHOW_MULTIEDIT_LINES, (1 << 3) as eView3D_GPFlag);
        assert_eq!(V3D_GP_SHOW_ONION_SKIN, (1 << 4) as eView3D_GPFlag);
        assert_eq!(V3D_GP_FADE_NOACTIVE_LAYERS, (1 << 5) as eView3D_GPFlag);
        assert_eq!(V3D_GP_FADE_NOACTIVE_GPENCIL, (1 << 6) as eView3D_GPFlag);
        assert_eq!(V3D_GP_SHOW_STROKE_DIRECTION, (1 << 7) as eView3D_GPFlag);
        assert_eq!(V3D_GP_SHOW_MATERIAL_NAME, (1 << 8) as eView3D_GPFlag);
        assert_eq!(V3D_GP_SHOW_GRID_XRAY, (1 << 9) as eView3D_GPFlag);
        assert_eq!(V3D_GP_FORCE_STROKE_ORDER_3D, (1 << 10) as eView3D_GPFlag);
        assert_eq!(V3D_GP_ONION_SKIN_ACTIVE_OBJECT, (1 << 11) as eView3D_GPFlag);
        let _: eView3D_GPFlag = Default::default();
        assert_eq!(V3D_SHADING_OBJECT_OUTLINE, ((1 << 0)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_XRAY, ((1 << 1)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_SHADOW, ((1 << 2)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_SCENE_LIGHTS, ((1 << 3)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_SPECULAR_HIGHLIGHT, ((1 << 4)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_CAVITY, ((1 << 5)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_MATCAP_FLIP_X, ((1 << 6)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_SCENE_WORLD, ((1 << 7)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_XRAY_WIREFRAME, ((1 << 8)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_WORLD_ORIENTATION, ((1 << 9)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_BACKFACE_CULLING, ((1 << 10)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_DEPTH_OF_FIELD, ((1 << 11)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_SCENE_LIGHTS_RENDER, ((1 << 12)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_SCENE_WORLD_RENDER, ((1 << 13)) as eView3DShading_Flag);
        assert_eq!(V3D_SHADING_STUDIOLIGHT_VIEW_ROTATION, ((1 << 14)) as eView3DShading_Flag);
        let _: eView3DShading_Flag = Default::default();
        assert_eq!(V3D_DEBUG_FREEZE_CULLING, ((1 << 0)) as eView3D_DebugFlag);
        let _: eView3D_DebugFlag = Default::default();
        assert_eq!(V3D_SHADING_CAVITY_SSAO, (0) as eView3DShading_CavityType);
        assert_eq!(V3D_SHADING_CAVITY_CURVATURE, (1) as eView3DShading_CavityType);
        assert_eq!(V3D_SHADING_CAVITY_BOTH, (2) as eView3DShading_CavityType);
        let _: eView3DShading_CavityType = Default::default();
        assert_eq!(V3D_SHADING_USE_COMPOSITOR_DISABLED, (0) as View3DShadingUseCompositor);
        assert_eq!(V3D_SHADING_USE_COMPOSITOR_CAMERA, (1) as View3DShadingUseCompositor);
        assert_eq!(V3D_SHADING_USE_COMPOSITOR_ALWAYS, (2) as View3DShadingUseCompositor);
        let _: View3DShadingUseCompositor = Default::default();
        assert_eq!(V3D_OVERLAY_FACE_ORIENTATION, ((1 << 0)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_HIDE_CURSOR, ((1 << 1)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_BONE_SELECT, ((1 << 2)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_LOOK_DEV, ((1 << 3)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_WIREFRAMES, ((1 << 4)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_HIDE_TEXT, ((1 << 5)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_HIDE_MOTION_PATHS, ((1 << 6)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_ONION_SKINS, ((1 << 7)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_HIDE_BONES, ((1 << 8)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_HIDE_OBJECT_XTRAS, ((1 << 9)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_HIDE_OBJECT_ORIGINS, ((1 << 10)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_STATS, ((1 << 11)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_FADE_INACTIVE, ((1 << 12)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_VIEWER_ATTRIBUTE, ((1 << 13)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_SCULPT_SHOW_MASK, ((1 << 14)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_SCULPT_SHOW_FACE_SETS, ((1 << 15)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_SCULPT_CURVES_CAGE, ((1 << 16)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_SHOW_LIGHT_COLORS, ((1 << 17)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_VIEWER_ATTRIBUTE_TEXT, ((1 << 18)) as eView3DOverlay_Flag);
        assert_eq!(V3D_OVERLAY_PERFORMANCE, ((1 << 19)) as eView3DOverlay_Flag);
        let _: eView3DOverlay_Flag = Default::default();
        assert_eq!(V3D_OVERLAY_EDIT_VERT_NORMALS, ((1 << 0)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_LOOP_NORMALS, ((1 << 1)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_FACE_NORMALS, ((1 << 2)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_RETOPOLOGY, ((1 << 3)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_WEIGHT, ((1 << 4)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_EDGES_DEPRECATED, ((1 << 5)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_FACES, ((1 << 6)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_FACE_DOT, ((1 << 7)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_SEAMS, ((1 << 8)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_SHARP, ((1 << 9)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_CREASES, ((1 << 10)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_BWEIGHTS, ((1 << 11)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_FREESTYLE_EDGE, ((1 << 12)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_FREESTYLE_FACE, ((1 << 13)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_STATVIS, ((1 << 14)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_EDGE_LEN, ((1 << 15)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_EDGE_ANG, ((1 << 16)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_FACE_ANG, ((1 << 17)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_FACE_AREA, ((1 << 18)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_INDICES, ((1 << 19)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_CU_NORMALS, ((1 << 21)) as eView3DOverlay_EditFlag);
        assert_eq!(V3D_OVERLAY_EDIT_CONSTANT_SCREEN_SIZE_NORMALS, ((1 << 22)) as eView3DOverlay_EditFlag);
        let _: eView3DOverlay_EditFlag = Default::default();
        assert_eq!(V3D_OVERLAY_PAINT_WIRE, ((1 << 0)) as eView3DOverlay_PaintFlag);
        let _: eView3DOverlay_PaintFlag = Default::default();
        assert_eq!(V3D_OVERLAY_WPAINT_CONTOURS, ((1 << 0)) as eView3DOverlay_WPaintFlag);
        let _: eView3DOverlay_WPaintFlag = Default::default();
        assert_eq!(V3D_AROUND_CENTER_BOUNDS, (0) as eView3D_Around);
        assert_eq!(V3D_AROUND_CENTER_MEDIAN, (3) as eView3D_Around);
        assert_eq!(V3D_AROUND_CURSOR, (1) as eView3D_Around);
        assert_eq!(V3D_AROUND_LOCAL_ORIGINS, (2) as eView3D_Around);
        assert_eq!(V3D_AROUND_ACTIVE, (4) as eView3D_Around);
        let _: eView3D_Around = Default::default();
        assert_eq!(V3D_SHOW_FLOOR, (1 << 0) as eView3D_GridFlag);
        assert_eq!(V3D_SHOW_X, (1 << 1) as eView3D_GridFlag);
        assert_eq!(V3D_SHOW_Y, (1 << 2) as eView3D_GridFlag);
        assert_eq!(V3D_SHOW_Z, (1 << 3) as eView3D_GridFlag);
        assert_eq!(V3D_SHOW_ORTHO_GRID, (1 << 4) as eView3D_GridFlag);
        let _: eView3D_GridFlag = Default::default();
        assert_eq!(V3D_ORIENT_GLOBAL, (0) as eView3D_Orientation);
        assert_eq!(V3D_ORIENT_LOCAL, (1) as eView3D_Orientation);
        assert_eq!(V3D_ORIENT_NORMAL, (2) as eView3D_Orientation);
        assert_eq!(V3D_ORIENT_VIEW, (3) as eView3D_Orientation);
        assert_eq!(V3D_ORIENT_GIMBAL, (4) as eView3D_Orientation);
        assert_eq!(V3D_ORIENT_CURSOR, (5) as eView3D_Orientation);
        assert_eq!(V3D_ORIENT_PARENT, (6) as eView3D_Orientation);
        assert_eq!(V3D_ORIENT_CUSTOM, (1024) as eView3D_Orientation);
        assert_eq!(V3D_ORIENT_CUSTOM_MATRIX, ((V3D_ORIENT_CUSTOM - 1)) as eView3D_Orientation);
        let _: eView3D_Orientation = Default::default();
        assert_eq!(V3D_GIZMO_HIDE, ((1 << 0)) as eView3D_GizmoFlag);
        assert_eq!(V3D_GIZMO_HIDE_NAVIGATE, ((1 << 1)) as eView3D_GizmoFlag);
        assert_eq!(V3D_GIZMO_HIDE_CONTEXT, ((1 << 2)) as eView3D_GizmoFlag);
        assert_eq!(V3D_GIZMO_HIDE_TOOL, ((1 << 3)) as eView3D_GizmoFlag);
        assert_eq!(V3D_GIZMO_HIDE_MODIFIER, ((1 << 4)) as eView3D_GizmoFlag);
        let _: eView3D_GizmoFlag = Default::default();
        assert_eq!(V3D_GIZMO_SHOW_OBJECT_TRANSLATE, ((1 << 0)) as eView3D_GizmoShowObject);
        assert_eq!(V3D_GIZMO_SHOW_OBJECT_ROTATE, ((1 << 1)) as eView3D_GizmoShowObject);
        assert_eq!(V3D_GIZMO_SHOW_OBJECT_SCALE, ((1 << 2)) as eView3D_GizmoShowObject);
        let _: eView3D_GizmoShowObject = Default::default();
        assert_eq!(V3D_GIZMO_SHOW_ARMATURE_BBONE, ((1 << 0)) as eView3D_GizmoShowArmature);
        assert_eq!(V3D_GIZMO_SHOW_ARMATURE_ROLL, ((1 << 1)) as eView3D_GizmoShowArmature);
        let _: eView3D_GizmoShowArmature = Default::default();
        assert_eq!(V3D_GIZMO_SHOW_EMPTY_IMAGE, ((1 << 0)) as eView3D_GizmoShowEmpty);
        assert_eq!(V3D_GIZMO_SHOW_EMPTY_FORCE_FIELD, ((1 << 1)) as eView3D_GizmoShowEmpty);
        let _: eView3D_GizmoShowEmpty = Default::default();
        assert_eq!(V3D_GIZMO_SHOW_LIGHT_SIZE, ((1 << 0)) as eView3D_GizmoShowLight);
        assert_eq!(V3D_GIZMO_SHOW_LIGHT_LOOK_AT, ((1 << 1)) as eView3D_GizmoShowLight);
        let _: eView3D_GizmoShowLight = Default::default();
        assert_eq!(V3D_GIZMO_SHOW_CAMERA_LENS, ((1 << 0)) as eView3D_GizmoShowCamera);
        assert_eq!(V3D_GIZMO_SHOW_CAMERA_DOF_DIST, ((1 << 2)) as eView3D_GizmoShowCamera);
        let _: eView3D_GizmoShowCamera = Default::default();
        assert_eq!(V3D_PLACE_DEPTH_SURFACE, (0) as eV3DPlaceDepth);
        assert_eq!(V3D_PLACE_DEPTH_CURSOR_PLANE, (1) as eV3DPlaceDepth);
        assert_eq!(V3D_PLACE_DEPTH_CURSOR_VIEW, (2) as eV3DPlaceDepth);
        let _: eV3DPlaceDepth = Default::default();
        assert_eq!(V3D_PLACE_ORIENT_SURFACE, (0) as eV3DPlaceOrient);
        assert_eq!(V3D_PLACE_ORIENT_DEFAULT, (1) as eV3DPlaceOrient);
        let _: eV3DPlaceOrient = Default::default();
        let v = RegionView3D::default(); let _ = v.winmat;
        assert!(core::mem::size_of::<RegionView3D>() >= core::mem::align_of::<RegionView3D>());
        let v = View3DCursor::default(); let _ = v.location;
        assert!(core::mem::size_of::<View3DCursor>() >= core::mem::align_of::<View3DCursor>());
        let v = View3DShading::default(); let _ = v.type_;
        assert!(core::mem::size_of::<View3DShading>() >= core::mem::align_of::<View3DShading>());
        let v = View3DOverlay::default(); let _ = v.flag;
        assert!(core::mem::size_of::<View3DOverlay>() >= core::mem::align_of::<View3DOverlay>());
        let v = View3D_Runtime::default(); let _ = v.properties_storage;
        assert!(core::mem::size_of::<View3D_Runtime>() >= core::mem::align_of::<View3D_Runtime>());
        let v = View3D::default(); let _ = v.next;
        assert!(core::mem::size_of::<View3D>() >= core::mem::align_of::<View3D>());
        assert_eq!(V3D_SHADING_BACKGROUND_THEME, (0) as eV3DShadingBackgroundType);
        assert_eq!(V3D_SHADING_BACKGROUND_WORLD, (1) as eV3DShadingBackgroundType);
        assert_eq!(V3D_SHADING_BACKGROUND_VIEWPORT, (2) as eV3DShadingBackgroundType);
        let _: eV3DShadingBackgroundType = Default::default();
        assert_eq!(V3D_SHADING_MATERIAL_COLOR, (0) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_RANDOM_COLOR, (1) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_SINGLE_COLOR, (2) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_TEXTURE_COLOR, (3) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_OBJECT_COLOR, (4) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_VERTEX_COLOR, (5) as eV3DShadingColorType);
        let _: eV3DShadingColorType = Default::default();
        assert_eq!(V3D_LIGHTING_FLAT, (0) as eV3DShadingLightingMode);
        assert_eq!(V3D_LIGHTING_STUDIO, (1) as eV3DShadingLightingMode);
        assert_eq!(V3D_LIGHTING_MATCAP, (2) as eV3DShadingLightingMode);
        let _: eV3DShadingLightingMode = Default::default();
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_
    }
}
impl Clone for View3DShading {
    fn clone(&self) -> Self {
        Self { type_: self.type_.clone(), prev_type: self.prev_type.clone(), prev_type_wire: self.prev_type_wire.clone(), color_type: self.color_type.clone(), flag: self.flag.clone(), light: self.light.clone(), background_type: self.background_type.clone(), cavity_type: self.cavity_type.clone(), wire_color_type: self.wire_color_type.clone(), use_compositor: self.use_compositor.clone(), _pad: self._pad.clone(), studio_light: self.studio_light.clone(), lookdev_light: self.lookdev_light.clone(), matcap: self.matcap.clone(), shadow_intensity: self.shadow_intensity.clone(), single_color: self.single_color.clone(), studiolight_rot_z: self.studiolight_rot_z.clone(), studiolight_background: self.studiolight_background.clone(), studiolight_intensity: self.studiolight_intensity.clone(), studiolight_blur: self.studiolight_blur.clone(), object_outline_color: self.object_outline_color.clone(), xray_alpha: self.xray_alpha.clone(), xray_alpha_wire: self.xray_alpha_wire.clone(), cavity_valley_factor: self.cavity_valley_factor.clone(), cavity_ridge_factor: self.cavity_ridge_factor.clone(), background_color: self.background_color.clone(), curvature_ridge_factor: self.curvature_ridge_factor.clone(), curvature_valley_factor: self.curvature_valley_factor.clone(), render_pass: self.render_pass.clone(), aov_name: self.aov_name.clone(), prop: self.prop.clone(), _pad2: self._pad2 }
    }
}
impl PartialEq for View3DShading {
    fn eq(&self, other: &Self) -> bool {
        self.type_ == other.type_ && self.prev_type == other.prev_type && self.prev_type_wire == other.prev_type_wire && self.color_type == other.color_type && self.flag == other.flag && self.light == other.light && self.background_type == other.background_type && self.cavity_type == other.cavity_type && self.wire_color_type == other.wire_color_type && self.use_compositor == other.use_compositor && self._pad == other._pad && self.studio_light == other.studio_light && self.lookdev_light == other.lookdev_light && self.matcap == other.matcap && self.shadow_intensity == other.shadow_intensity && self.single_color == other.single_color && self.studiolight_rot_z == other.studiolight_rot_z && self.studiolight_background == other.studiolight_background && self.studiolight_intensity == other.studiolight_intensity && self.studiolight_blur == other.studiolight_blur && self.object_outline_color == other.object_outline_color && self.xray_alpha == other.xray_alpha && self.xray_alpha_wire == other.xray_alpha_wire && self.cavity_valley_factor == other.cavity_valley_factor && self.cavity_ridge_factor == other.cavity_ridge_factor && self.background_color == other.background_color && self.curvature_ridge_factor == other.curvature_ridge_factor && self.curvature_valley_factor == other.curvature_valley_factor && self.render_pass == other.render_pass && self.aov_name == other.aov_name && self.prop == other.prop && self._pad2 == other._pad2
    }
}
impl Clone for View3D_Runtime {
    fn clone(&self) -> Self {
        Self { properties_storage: self.properties_storage, properties_storage_free: self.properties_storage_free, flag: self.flag.clone(), ofs_last_center: self.ofs_last_center.clone(), local_stats: self.local_stats.clone(), last_sync_time: self.last_sync_time.clone(), last_submission_time: self.last_submission_time.clone() }
    }
}
impl PartialEq for View3D_Runtime {
    fn eq(&self, other: &Self) -> bool {
        self.properties_storage == other.properties_storage && self.properties_storage_free == other.properties_storage_free && self.flag == other.flag && self.ofs_last_center == other.ofs_last_center && self.local_stats == other.local_stats && self.last_sync_time == other.last_sync_time && self.last_submission_time == other.last_submission_time
    }
}
