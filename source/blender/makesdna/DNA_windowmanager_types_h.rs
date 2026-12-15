// Rust port of upstream Blender file `source/blender/makesdna/DNA_windowmanager_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_windowmanager_types.h";
pub const ORIGINAL_LINES: u32 = 519;
pub const STATUS: &str = "written-partial: function-like macro WM_KEYCONFIG_ARRAY_P(wm)";

/// Build a fixed-size byte array from a string literal (NUL padded),
/// mirroring a C `char name[N] = "..."` initializer.
pub const fn dna_str<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < N { out[i] = bytes[i]; i += 1; }
    out
}

/// Data-block header (duplicated from DNA_ID.h; name is MAX_ID_NAME=258 bytes).
#[repr(C)]
#[derive(Copy, Debug)]
pub struct ID { pub next: *mut core::ffi::c_void, pub prev: *mut core::ffi::c_void, pub newid: *mut ID, pub lib: *mut Library, pub asset_data: *mut AssetMetaData, pub name: [u8; 258], pub flag: i16, pub tag: i32, pub us: i32, pub icon_id: i32, pub recalc: u32, pub recalc_up_to_undo_push: u32, pub recalc_after_undo_push: u32, pub session_uid: u32, pub deep_hash: IDHash, pub properties: *mut IDProperty, pub system_properties: *mut IDProperty, pub _pad1: *mut core::ffi::c_void, pub override_library: *mut IDOverrideLibrary, pub orig_id: *mut ID, pub py_instance: *mut core::ffi::c_void, pub library_weak_reference: *mut LibraryWeakReference, pub runtime: *mut ID_Runtime }
impl Default for ID { fn default() -> Self { Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut(), newid: core::ptr::null_mut(), lib: core::ptr::null_mut(), asset_data: core::ptr::null_mut(), name: [0; 258], flag: 0, tag: 0, us: 0, icon_id: 0, recalc: 0, recalc_up_to_undo_push: 0, recalc_after_undo_push: 0, session_uid: 0, deep_hash: IDHash::default(), properties: core::ptr::null_mut(), system_properties: core::ptr::null_mut(), _pad1: core::ptr::null_mut(), override_library: core::ptr::null_mut(), orig_id: core::ptr::null_mut(), py_instance: core::ptr::null_mut(), library_weak_reference: core::ptr::null_mut(), runtime: core::ptr::null_mut() } } }
impl ID { pub const DEFAULT_CONST: Self = Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut(), newid: core::ptr::null_mut(), lib: core::ptr::null_mut(), asset_data: core::ptr::null_mut(), name: [0; 258], flag: 0, tag: 0, us: 0, icon_id: 0, recalc: 0, recalc_up_to_undo_push: 0, recalc_after_undo_push: 0, session_uid: 0, deep_hash: IDHash::DEFAULT_CONST, properties: core::ptr::null_mut(), system_properties: core::ptr::null_mut(), _pad1: core::ptr::null_mut(), override_library: core::ptr::null_mut(), orig_id: core::ptr::null_mut(), py_instance: core::ptr::null_mut(), library_weak_reference: core::ptr::null_mut(), runtime: core::ptr::null_mut() }; }

/// 16-byte ID hash storage (duplicated from DNA_ID.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IDHash { pub data: [u8; 16] }
impl Default for IDHash { fn default() -> Self { Self { data: [0; 16] } } }
impl IDHash { pub const DEFAULT_CONST: Self = Self { data: [0; 16] }; }

/// ID type code (duplicated subset from DNA_ID_enums.h; MAKE_ID2(c,d) = d<<8|c).
pub type ID_Type = i32;

/// Intrusive doubly-linked list head (duplicated from DNA_listBase.h).
#[repr(C)]
#[derive(Copy, Debug, Default)]
pub struct ListBase { pub first_: *mut core::ffi::c_void, pub last_: *mut core::ffi::c_void }
impl ListBase { pub const DEFAULT_CONST: Self = Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() }; }

/// Draw type (duplicated from DNA_object_enums.h; underlying char).
pub type eDrawType = u8;
pub const OB_BOUNDBOX: eDrawType = 1;
pub const OB_WIRE: eDrawType = 2;
pub const OB_SOLID: eDrawType = 3;
pub const OB_MATERIAL: eDrawType = 4;
pub const OB_TEXTURE: eDrawType = 5;
pub const OB_RENDER: eDrawType = 6;

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AssetMetaData { pub _opaque: [u8; 0] }
impl AssetMetaData { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IDOverrideLibrary { pub _opaque: [u8; 0] }
impl IDOverrideLibrary { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct ID_Runtime { pub _opaque: [u8; 0] }
impl ID_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Layout { pub _opaque: [u8; 0] }
impl Layout { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Library { pub _opaque: [u8; 0] }
impl Library { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LibraryWeakReference { pub _opaque: [u8; 0] }
impl LibraryWeakReference { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct PointerRNA { pub _opaque: [u8; 0] }
impl PointerRNA { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReportList { pub _opaque: [u8; 0] }
impl ReportList { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scene { pub _opaque: [u8; 0] }
impl Scene { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stereo3dFormat { pub _opaque: [u8; 0] }
impl Stereo3dFormat { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindowManagerRuntime { pub _opaque: [u8; 0] }
impl WindowManagerRuntime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindowRuntime { pub _opaque: [u8; 0] }
impl WindowRuntime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorkSpaceInstanceHook { pub _opaque: [u8; 0] }
impl WorkSpaceInstanceHook { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct bContext { pub _opaque: [u8; 0] }
impl bContext { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct bScreen { pub _opaque: [u8; 0] }
impl bScreen { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct wmEvent_ConsecutiveData { pub _opaque: [u8; 0] }
impl wmEvent_ConsecutiveData { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct wmOperatorType { pub _opaque: [u8; 0] }
impl wmOperatorType { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct wmTimer { pub _opaque: [u8; 0] }
impl wmTimer { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct wmXrRuntimeData { pub _opaque: [u8; 0] }
impl wmXrRuntimeData { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Constant duplicated from its defining DNA header.
pub const ID_WM: i32 = 19799;

/// Neighbour struct duplicated from DNA_screen_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrAreaMap {
    pub vertbase: ListBase,
    pub edgebase: ListBase,
    pub areabase: ListBase,
}
impl ScrAreaMap {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        vertbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        edgebase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        areabase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
    };
}
impl Default for ScrAreaMap {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour struct duplicated from DNA_xr_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrSessionSettings {
    pub shading: View3DShading,
    pub base_scale: f32,
    pub _pad: [u8; 3],
    pub base_pose_type: eXRSessionBasePoseType,
    pub base_pose_object: *mut Object,
    pub base_pose_location: [f32; 3],
    pub base_pose_angle: f32,
    pub draw_flags: u8,
    pub controller_draw_style: u8,
    pub viewfinder_enabled: u8,
    pub viewfinder_crosshair_enabled: u8,
    pub viewfinder_hand: u8,
    pub _pad2: [u8; 3],
    pub viewfinder_scale: f32,
    pub viewfinder_passepartout_overscan: f32,
    pub viewfinder_passepartout_opacity: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub flag: i32,
    pub object_type_exclude_viewport: i32,
    pub object_type_exclude_select: i32,
    pub fly_speed: f32,
    pub view_scale: f32,
}
impl XrSessionSettings {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        shading: View3DShading::DEFAULT_CONST,
        base_scale: 0.0,
        _pad: [0; 3],
        base_pose_type: XR_BASE_POSE_SCENE_CAMERA,
        base_pose_object: core::ptr::null_mut(),
        base_pose_location: [0.0; 3],
        base_pose_angle: 0.0,
        draw_flags: 0,
        controller_draw_style: 0,
        viewfinder_enabled: 0,
        viewfinder_crosshair_enabled: 0,
        viewfinder_hand: 0,
        _pad2: [0; 3],
        viewfinder_scale: 1.0,
        viewfinder_passepartout_overscan: 0.5,
        viewfinder_passepartout_opacity: 0.5,
        clip_start: 0.0,
        clip_end: 0.0,
        flag: 0,
        object_type_exclude_viewport: 0,
        object_type_exclude_select: 0,
        fly_speed: 0.0,
        view_scale: 1.0,
    };
}
impl Default for XrSessionSettings {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour enum duplicated from DNA_windowmanager_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eOperator_Flag = i16;
pub const OP_IS_INVOKE: eOperator_Flag = ((1 << 0)) as eOperator_Flag;
pub const OP_IS_REPEAT: eOperator_Flag = ((1 << 1)) as eOperator_Flag;
pub const OP_IS_REPEAT_LAST: eOperator_Flag = ((1 << 2)) as eOperator_Flag;
pub const OP_IS_MODAL_GRAB_CURSOR: eOperator_Flag = ((1 << 3)) as eOperator_Flag;
pub const OP_IS_MODAL_CURSOR_REGION: eOperator_Flag = ((1 << 4)) as eOperator_Flag;

/// Neighbour struct duplicated from DNA_view3d_types.h.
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
        prev_type_wire: 0,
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
        single_color: [0.8f32, 0.8f32, 0.8f32],
        studiolight_rot_z: 0.0,
        studiolight_background: 0.0,
        studiolight_intensity: 1.0,
        studiolight_blur: 0.0,
        object_outline_color: [0.0; 3],
        xray_alpha: 0.5,
        xray_alpha_wire: 0.5,
        cavity_valley_factor: 1.0,
        cavity_ridge_factor: 1.0,
        background_color: [0.05f32, 0.05f32, 0.05f32],
        curvature_ridge_factor: 1.0,
        curvature_valley_factor: 1.0,
        render_pass: SCE_PASS_COMBINED as i32,
        aov_name: dna_str(""),
        prop: core::ptr::null_mut(),
        _pad2: core::ptr::null_mut(),
    };
}
impl Default for View3DShading {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour enum duplicated from DNA_xr_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eXRSessionBasePoseType = u8;
pub const XR_BASE_POSE_SCENE_CAMERA: eXRSessionBasePoseType = (0) as eXRSessionBasePoseType;
pub const XR_BASE_POSE_OBJECT: eXRSessionBasePoseType = (1) as eXRSessionBasePoseType;
pub const XR_BASE_POSE_CUSTOM: eXRSessionBasePoseType = (2) as eXRSessionBasePoseType;

/// Neighbour enum duplicated from DNA_view3d_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type View3DShadingUseCompositor = u8;
pub const V3D_SHADING_USE_COMPOSITOR_DISABLED: View3DShadingUseCompositor = (0) as View3DShadingUseCompositor;
pub const V3D_SHADING_USE_COMPOSITOR_CAMERA: View3DShadingUseCompositor = (1) as View3DShadingUseCompositor;
pub const V3D_SHADING_USE_COMPOSITOR_ALWAYS: View3DShadingUseCompositor = (2) as View3DShadingUseCompositor;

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

/// Neighbour enum duplicated from DNA_view3d_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eView3DShading_CavityType = u8;
pub const V3D_SHADING_CAVITY_SSAO: eView3DShading_CavityType = (0) as eView3DShading_CavityType;
pub const V3D_SHADING_CAVITY_CURVATURE: eView3DShading_CavityType = (1) as eView3DShading_CavityType;
pub const V3D_SHADING_CAVITY_BOTH: eView3DShading_CavityType = (2) as eView3DShading_CavityType;

/// Neighbour enum duplicated from DNA_view3d_types.h.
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

/// Constant duplicated from DNA_scene_enums.h.
pub const SCE_PASS_COMBINED: u32 = ((1 << 0)) as u32;
pub const OP_MAX_TYPENAME: i32 = (64) as i32;
pub const KMAP_MAX_NAME: i32 = (64) as i32;
pub const WM_OUTLINER_SYNC_SELECT_FROM_ALL: i32 = ((WM_OUTLINER_SYNC_SELECT_FROM_OBJECT | WM_OUTLINER_SYNC_SELECT_FROM_EDIT_BONE |  WM_OUTLINER_SYNC_SELECT_FROM_POSE_BONE | WM_OUTLINER_SYNC_SELECT_FROM_SEQUENCE)) as i32;
pub const WM_KEYCONFIG_STR_DEFAULT: &str = "Blender";

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReportTimerInfo {
    pub widthfac: f32,
    pub flash_progress: f32,
}
impl ReportTimerInfo {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        widthfac: 0.0,
        flash_progress: 0.0,
    };
}
impl Default for ReportTimerInfo {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmXrData {
    pub runtime: *mut wmXrRuntimeData,
    pub session_settings: XrSessionSettings,
}
impl wmXrData {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        runtime: core::ptr::null_mut(),
        session_settings: XrSessionSettings::DEFAULT_CONST,
    };
}
impl Default for wmXrData {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eWM_ExtensionsUpdates = i32;
pub const WM_EXTENSIONS_UPDATE_UNSET: eWM_ExtensionsUpdates = (-2) as eWM_ExtensionsUpdates;
pub const WM_EXTENSIONS_UPDATE_CHECKING: eWM_ExtensionsUpdates = (-1) as eWM_ExtensionsUpdates;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eWM_InitFlag = u8;
pub const WM_INIT_FLAG_WINDOW: eWM_InitFlag = ((1 << 0)) as eWM_InitFlag;
pub const WM_INIT_FLAG_KEYCONFIG: eWM_InitFlag = ((1 << 1)) as eWM_InitFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eWM_OutlinerSyncSelectDirty = i16;
pub const WM_OUTLINER_SYNC_SELECT_FROM_OBJECT: eWM_OutlinerSyncSelectDirty = ((1 << 0)) as eWM_OutlinerSyncSelectDirty;
pub const WM_OUTLINER_SYNC_SELECT_FROM_EDIT_BONE: eWM_OutlinerSyncSelectDirty = ((1 << 1)) as eWM_OutlinerSyncSelectDirty;
pub const WM_OUTLINER_SYNC_SELECT_FROM_POSE_BONE: eWM_OutlinerSyncSelectDirty = ((1 << 2)) as eWM_OutlinerSyncSelectDirty;
pub const WM_OUTLINER_SYNC_SELECT_FROM_SEQUENCE: eWM_OutlinerSyncSelectDirty = ((1 << 3)) as eWM_OutlinerSyncSelectDirty;

pub const WMWINDOWMANAGER_ID_TYPE: ID_Type = ID_WM;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmWindowManager {
    pub id: ID,
    pub windows: ListBase,
    pub init_flag: eWM_InitFlag,
    pub _pad0: [u8; 1],
    pub file_saved: i16,
    pub op_undo_depth: i16,
    pub outliner_sync_select_dirty: eWM_OutlinerSyncSelectDirty,
    pub extensions_updates: eWM_ExtensionsUpdates,
    pub extensions_blocked: i32,
    pub autosavetimer: *mut wmTimer,
    pub autosave_scheduled: u8,
    pub _pad2: [u8; 7],
    pub xr: wmXrData,
    pub runtime: *mut WindowManagerRuntime,
}
impl wmWindowManager {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: ID::DEFAULT_CONST,
        windows: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        init_flag: 0,
        _pad0: [0; 1],
        file_saved: 0,
        op_undo_depth: 0,
        outliner_sync_select_dirty: 0,
        extensions_updates: 0,
        extensions_blocked: 0,
        autosavetimer: core::ptr::null_mut(),
        autosave_scheduled: 0,
        _pad2: [0; 7],
        xr: wmXrData::DEFAULT_CONST,
        runtime: core::ptr::null_mut(),
    };
}
impl Default for wmWindowManager {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmWindow {
    pub next: *mut wmWindow,
    pub prev: *mut wmWindow,
    pub parent: *mut wmWindow,
    pub scene: *mut Scene,
    pub new_scene: *mut Scene,
    pub view_layer_name: [u8; 64],
    pub unpinned_scene: *mut Scene,
    pub workspace_hook: *mut WorkSpaceInstanceHook,
    pub global_areas: ScrAreaMap,
    pub screen: *mut bScreen,
    pub winid: i32,
    pub posx: i16,
    pub posy: i16,
    pub sizex: i16,
    pub sizey: i16,
    pub windowstate: u8,
    pub active: u8,
    pub cursor: i16,
    pub lastcursor: i16,
    pub modalcursor: i16,
    pub grabcursor: i16,
    pub pie_event_type_lock: i16,
    pub pie_event_type_last: i16,
    pub tag_cursor_refresh: u8,
    pub event_queue_check_click: u8,
    pub event_queue_check_drag: u8,
    pub event_queue_check_drag_handled: u8,
    pub event_queue_consecutive_gesture_type: i16,
    pub event_queue_consecutive_gesture_xy: [i32; 2],
    pub event_queue_consecutive_gesture_data: *mut wmEvent_ConsecutiveData,
    pub addmousemove: u8,
    pub _pad1: [u8; 7],
    pub stereo3d_format: *mut Stereo3dFormat,
    pub runtime: *mut WindowRuntime,
}
impl wmWindow {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        parent: core::ptr::null_mut(),
        scene: core::ptr::null_mut(),
        new_scene: core::ptr::null_mut(),
        view_layer_name: dna_str(""),
        unpinned_scene: core::ptr::null_mut(),
        workspace_hook: core::ptr::null_mut(),
        global_areas: ScrAreaMap::DEFAULT_CONST,
        screen: core::ptr::null_mut(),
        winid: 0,
        posx: 0,
        posy: 0,
        sizex: 0,
        sizey: 0,
        windowstate: 0,
        active: 0,
        cursor: 0,
        lastcursor: 0,
        modalcursor: 0,
        grabcursor: 0,
        pie_event_type_lock: 0,
        pie_event_type_last: 0,
        tag_cursor_refresh: 0,
        event_queue_check_click: 0,
        event_queue_check_drag: 0,
        event_queue_check_drag_handled: 0,
        event_queue_consecutive_gesture_type: 0,
        event_queue_consecutive_gesture_xy: [0; 2],
        event_queue_consecutive_gesture_data: core::ptr::null_mut(),
        addmousemove: 0,
        _pad1: [0; 7],
        stereo3d_format: core::ptr::null_mut(),
        runtime: core::ptr::null_mut(),
    };
}
impl Default for wmWindow {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmOperatorTypeMacro {
    pub next: *mut wmOperatorTypeMacro,
    pub prev: *mut wmOperatorTypeMacro,
    pub idname: [u8; 64],
    pub properties: *mut IDProperty,
    pub ptr: *mut PointerRNA,
}
impl wmOperatorTypeMacro {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        idname: dna_str(""),
        properties: core::ptr::null_mut(),
        ptr: core::ptr::null_mut(),
    };
}
impl Default for wmOperatorTypeMacro {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eKMI_Flag = u8;
pub const KMI_INACTIVE: eKMI_Flag = ((1 << 0)) as eKMI_Flag;
pub const KMI_EXPANDED: eKMI_Flag = ((1 << 1)) as eKMI_Flag;
pub const KMI_USER_MODIFIED: eKMI_Flag = ((1 << 2)) as eKMI_Flag;
pub const KMI_UPDATE: eKMI_Flag = ((1 << 3)) as eKMI_Flag;
pub const KMI_REPEAT_IGNORE: eKMI_Flag = ((1 << 4)) as eKMI_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eKMI_MapType = u8;
pub const KMI_TYPE_KEYBOARD: eKMI_MapType = (0) as eKMI_MapType;
pub const KMI_TYPE_MOUSE: eKMI_MapType = (1) as eKMI_MapType;
pub const KMI_TYPE_TEXTINPUT: eKMI_MapType = (3) as eKMI_MapType;
pub const KMI_TYPE_TIMER: eKMI_MapType = (4) as eKMI_MapType;
pub const KMI_TYPE_NDOF: eKMI_MapType = (5) as eKMI_MapType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eKeyMap_Flag = i16;
pub const KEYMAP_MODAL: eKeyMap_Flag = ((1 << 0)) as eKeyMap_Flag;
pub const KEYMAP_USER: eKeyMap_Flag = ((1 << 1)) as eKeyMap_Flag;
pub const KEYMAP_EXPANDED: eKeyMap_Flag = ((1 << 2)) as eKeyMap_Flag;
pub const KEYMAP_CHILDREN_EXPANDED: eKeyMap_Flag = ((1 << 3)) as eKeyMap_Flag;
pub const KEYMAP_DIFF: eKeyMap_Flag = ((1 << 4)) as eKeyMap_Flag;
pub const KEYMAP_USER_MODIFIED: eKeyMap_Flag = ((1 << 5)) as eKeyMap_Flag;
pub const KEYMAP_UPDATE: eKeyMap_Flag = ((1 << 6)) as eKeyMap_Flag;
pub const KEYMAP_TOOL: eKeyMap_Flag = ((1 << 7)) as eKeyMap_Flag;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmKeyMapItem {
    pub next: *mut wmKeyMapItem,
    pub prev: *mut wmKeyMapItem,
    pub idname: [u8; 64],
    pub properties: *mut IDProperty,
    pub propvalue_str: [u8; 64],
    pub propvalue: i16,
    pub type_: i16,
    pub val: i8,
    pub direction: i8,
    pub shift: i8,
    pub ctrl: i8,
    pub alt: i8,
    pub oskey: i8,
    pub hyper: i8,
    pub _pad0: [u8; 7],
    pub keymodifier: i16,
    pub flag: eKMI_Flag,
    pub maptype: eKMI_MapType,
    pub id: i16,
    pub ptr: *mut PointerRNA,
}
impl wmKeyMapItem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        idname: dna_str(""),
        properties: core::ptr::null_mut(),
        propvalue_str: dna_str(""),
        propvalue: 0,
        type_: 0,
        val: 0,
        direction: 0,
        shift: 0,
        ctrl: 0,
        alt: 0,
        oskey: 0,
        hyper: 0,
        _pad0: [0; 7],
        keymodifier: 0,
        flag: 0,
        maptype: KMI_TYPE_KEYBOARD,
        id: 0,
        ptr: core::ptr::null_mut(),
    };
}
impl Default for wmKeyMapItem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmKeyMapDiffItem {
    pub next: *mut wmKeyMapDiffItem,
    pub prev: *mut wmKeyMapDiffItem,
    pub remove_item: *mut wmKeyMapItem,
    pub add_item: *mut wmKeyMapItem,
}
impl wmKeyMapDiffItem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        remove_item: core::ptr::null_mut(),
        add_item: core::ptr::null_mut(),
    };
}
impl Default for wmKeyMapDiffItem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct wmKeyMap {
    pub next: *mut wmKeyMap,
    pub prev: *mut wmKeyMap,
    pub items: ListBase,
    pub diff_items: ListBase,
    pub idname: [u8; 64],
    pub spaceid: i16,
    pub regionid: i16,
    pub owner_id: [u8; 128],
    pub flag: eKeyMap_Flag,
    pub kmi_id: i16,
    pub poll: Option<extern "C" fn(*mut bContext) -> bool>,
    pub poll_modal_item: Option<extern "C" fn(*mut wmOperator, i32) -> bool>,
    pub modal_items: *mut core::ffi::c_void,
    pub modal_items_num: i32,
    pub _pad1: [u8; 4],
}
impl wmKeyMap {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        items: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        diff_items: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        idname: dna_str(""),
        spaceid: 0,
        regionid: 0,
        owner_id: dna_str(""),
        flag: 0,
        kmi_id: 0,
        poll: None,
        poll_modal_item: None,
        modal_items: core::ptr::null_mut(),
        modal_items_num: 0,
        _pad1: [0; 4],
    };
}
impl Default for wmKeyMap {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmKeyConfigPref {
    pub next: *mut wmKeyConfigPref,
    pub prev: *mut wmKeyConfigPref,
    pub idname: [u8; 64],
    pub prop: *mut IDProperty,
}
impl wmKeyConfigPref {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        idname: dna_str(""),
        prop: core::ptr::null_mut(),
    };
}
impl Default for wmKeyConfigPref {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eKeyConf_Flag = i16;
pub const KEYCONF_USER: eKeyConf_Flag = ((1 << 1)) as eKeyConf_Flag;
pub const KEYCONF_INIT_DEFAULT: eKeyConf_Flag = ((1 << 2)) as eKeyConf_Flag;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct wmKeyConfig {
    pub next: *mut wmKeyConfig,
    pub prev: *mut wmKeyConfig,
    pub idname: [u8; 64],
    pub basename: [u8; 64],
    pub keymaps: ListBase,
    pub actkeymap: i32,
    pub flag: eKeyConf_Flag,
    pub _pad0: [u8; 2],
}
impl wmKeyConfig {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        idname: dna_str(""),
        basename: dna_str(""),
        keymaps: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        actkeymap: 0,
        flag: 0,
        _pad0: [0; 2],
    };
}
impl Default for wmKeyConfig {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct wmOperator {
    pub next: *mut wmOperator,
    pub prev: *mut wmOperator,
    pub idname: [u8; 64],
    pub properties: *mut IDProperty,
    pub type_: *mut wmOperatorType,
    pub customdata: *mut core::ffi::c_void,
    pub py_instance: *mut core::ffi::c_void,
    pub ptr: *mut PointerRNA,
    pub reports: *mut ReportList,
    pub macro_: ListBase,
    pub opm: *mut wmOperator,
    pub layout: *mut Layout,
    pub flag: eOperator_Flag,
    pub _pad: [u8; 6],
}
impl wmOperator {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        idname: dna_str(""),
        properties: core::ptr::null_mut(),
        type_: core::ptr::null_mut(),
        customdata: core::ptr::null_mut(),
        py_instance: core::ptr::null_mut(),
        ptr: core::ptr::null_mut(),
        reports: core::ptr::null_mut(),
        macro_: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        opm: core::ptr::null_mut(),
        layout: core::ptr::null_mut(),
        flag: 0,
        _pad: [0; 6],
    };
}
impl Default for wmOperator {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = OP_MAX_TYPENAME;
        let _ = KMAP_MAX_NAME;
        let _ = WM_OUTLINER_SYNC_SELECT_FROM_ALL;
        let _ = WM_KEYCONFIG_STR_DEFAULT;
        let _ = core::mem::size_of::<wmWindow>();
        let v = ReportTimerInfo::default(); let _ = v.widthfac;
        assert!(core::mem::size_of::<ReportTimerInfo>() >= core::mem::align_of::<ReportTimerInfo>());
        let v = wmXrData::default(); let _ = v.runtime;
        assert!(core::mem::size_of::<wmXrData>() >= core::mem::align_of::<wmXrData>());
        assert_eq!(WM_EXTENSIONS_UPDATE_UNSET, (-2) as eWM_ExtensionsUpdates);
        assert_eq!(WM_EXTENSIONS_UPDATE_CHECKING, (-1) as eWM_ExtensionsUpdates);
        let _: eWM_ExtensionsUpdates = Default::default();
        assert_eq!(WM_INIT_FLAG_WINDOW, ((1 << 0)) as eWM_InitFlag);
        assert_eq!(WM_INIT_FLAG_KEYCONFIG, ((1 << 1)) as eWM_InitFlag);
        let _: eWM_InitFlag = Default::default();
        assert_eq!(WM_OUTLINER_SYNC_SELECT_FROM_OBJECT, ((1 << 0)) as eWM_OutlinerSyncSelectDirty);
        assert_eq!(WM_OUTLINER_SYNC_SELECT_FROM_EDIT_BONE, ((1 << 1)) as eWM_OutlinerSyncSelectDirty);
        assert_eq!(WM_OUTLINER_SYNC_SELECT_FROM_POSE_BONE, ((1 << 2)) as eWM_OutlinerSyncSelectDirty);
        assert_eq!(WM_OUTLINER_SYNC_SELECT_FROM_SEQUENCE, ((1 << 3)) as eWM_OutlinerSyncSelectDirty);
        let _: eWM_OutlinerSyncSelectDirty = Default::default();
        let v = wmWindowManager::default(); let _ = v.id;
        assert!(core::mem::size_of::<wmWindowManager>() >= core::mem::align_of::<wmWindowManager>());
        let v = wmWindow::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmWindow>() >= core::mem::align_of::<wmWindow>());
        let v = wmOperatorTypeMacro::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmOperatorTypeMacro>() >= core::mem::align_of::<wmOperatorTypeMacro>());
        assert_eq!(KMI_INACTIVE, ((1 << 0)) as eKMI_Flag);
        assert_eq!(KMI_EXPANDED, ((1 << 1)) as eKMI_Flag);
        assert_eq!(KMI_USER_MODIFIED, ((1 << 2)) as eKMI_Flag);
        assert_eq!(KMI_UPDATE, ((1 << 3)) as eKMI_Flag);
        assert_eq!(KMI_REPEAT_IGNORE, ((1 << 4)) as eKMI_Flag);
        let _: eKMI_Flag = Default::default();
        assert_eq!(KMI_TYPE_KEYBOARD, (0) as eKMI_MapType);
        assert_eq!(KMI_TYPE_MOUSE, (1) as eKMI_MapType);
        assert_eq!(KMI_TYPE_TEXTINPUT, (3) as eKMI_MapType);
        assert_eq!(KMI_TYPE_TIMER, (4) as eKMI_MapType);
        assert_eq!(KMI_TYPE_NDOF, (5) as eKMI_MapType);
        let _: eKMI_MapType = Default::default();
        assert_eq!(KEYMAP_MODAL, ((1 << 0)) as eKeyMap_Flag);
        assert_eq!(KEYMAP_USER, ((1 << 1)) as eKeyMap_Flag);
        assert_eq!(KEYMAP_EXPANDED, ((1 << 2)) as eKeyMap_Flag);
        assert_eq!(KEYMAP_CHILDREN_EXPANDED, ((1 << 3)) as eKeyMap_Flag);
        assert_eq!(KEYMAP_DIFF, ((1 << 4)) as eKeyMap_Flag);
        assert_eq!(KEYMAP_USER_MODIFIED, ((1 << 5)) as eKeyMap_Flag);
        assert_eq!(KEYMAP_UPDATE, ((1 << 6)) as eKeyMap_Flag);
        assert_eq!(KEYMAP_TOOL, ((1 << 7)) as eKeyMap_Flag);
        let _: eKeyMap_Flag = Default::default();
        let v = wmKeyMapItem::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmKeyMapItem>() >= core::mem::align_of::<wmKeyMapItem>());
        let v = wmKeyMapDiffItem::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmKeyMapDiffItem>() >= core::mem::align_of::<wmKeyMapDiffItem>());
        let v = wmKeyMap::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmKeyMap>() >= core::mem::align_of::<wmKeyMap>());
        let v = wmKeyConfigPref::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmKeyConfigPref>() >= core::mem::align_of::<wmKeyConfigPref>());
        assert_eq!(KEYCONF_USER, ((1 << 1)) as eKeyConf_Flag);
        assert_eq!(KEYCONF_INIT_DEFAULT, ((1 << 2)) as eKeyConf_Flag);
        let _: eKeyConf_Flag = Default::default();
        let v = wmKeyConfig::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmKeyConfig>() >= core::mem::align_of::<wmKeyConfig>());
        let v = wmOperator::default(); let _ = v.next;
        assert!(core::mem::size_of::<wmOperator>() >= core::mem::align_of::<wmOperator>());
        let v = ScrAreaMap::default(); let _ = v.vertbase;
        assert!(core::mem::size_of::<ScrAreaMap>() >= core::mem::align_of::<ScrAreaMap>());
        let v = XrSessionSettings::default(); let _ = v.shading;
        assert!(core::mem::size_of::<XrSessionSettings>() >= core::mem::align_of::<XrSessionSettings>());
        assert_eq!(OP_IS_INVOKE, ((1 << 0)) as eOperator_Flag);
        assert_eq!(OP_IS_REPEAT, ((1 << 1)) as eOperator_Flag);
        assert_eq!(OP_IS_REPEAT_LAST, ((1 << 2)) as eOperator_Flag);
        assert_eq!(OP_IS_MODAL_GRAB_CURSOR, ((1 << 3)) as eOperator_Flag);
        assert_eq!(OP_IS_MODAL_CURSOR_REGION, ((1 << 4)) as eOperator_Flag);
        let _: eOperator_Flag = Default::default();
        let v = View3DShading::default(); let _ = v.type_;
        assert!(core::mem::size_of::<View3DShading>() >= core::mem::align_of::<View3DShading>());
        assert_eq!(XR_BASE_POSE_SCENE_CAMERA, (0) as eXRSessionBasePoseType);
        assert_eq!(XR_BASE_POSE_OBJECT, (1) as eXRSessionBasePoseType);
        assert_eq!(XR_BASE_POSE_CUSTOM, (2) as eXRSessionBasePoseType);
        let _: eXRSessionBasePoseType = Default::default();
        assert_eq!(V3D_SHADING_USE_COMPOSITOR_DISABLED, (0) as View3DShadingUseCompositor);
        assert_eq!(V3D_SHADING_USE_COMPOSITOR_CAMERA, (1) as View3DShadingUseCompositor);
        assert_eq!(V3D_SHADING_USE_COMPOSITOR_ALWAYS, (2) as View3DShadingUseCompositor);
        let _: View3DShadingUseCompositor = Default::default();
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
        assert_eq!(V3D_SHADING_CAVITY_SSAO, (0) as eView3DShading_CavityType);
        assert_eq!(V3D_SHADING_CAVITY_CURVATURE, (1) as eView3DShading_CavityType);
        assert_eq!(V3D_SHADING_CAVITY_BOTH, (2) as eView3DShading_CavityType);
        let _: eView3DShading_CavityType = Default::default();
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
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone(), runtime: self.runtime }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference && self.runtime == other.runtime
    }
}
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_, last_: self.last_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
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
impl Clone for wmKeyMap {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), items: self.items.clone(), diff_items: self.diff_items.clone(), idname: self.idname.clone(), spaceid: self.spaceid.clone(), regionid: self.regionid.clone(), owner_id: self.owner_id.clone(), flag: self.flag.clone(), kmi_id: self.kmi_id.clone(), poll: self.poll.clone(), poll_modal_item: self.poll_modal_item.clone(), modal_items: self.modal_items, modal_items_num: self.modal_items_num.clone(), _pad1: self._pad1.clone() }
    }
}
impl PartialEq for wmKeyMap {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.items == other.items && self.diff_items == other.diff_items && self.idname == other.idname && self.spaceid == other.spaceid && self.regionid == other.regionid && self.owner_id == other.owner_id && self.flag == other.flag && self.kmi_id == other.kmi_id && self.poll == other.poll && self.poll_modal_item == other.poll_modal_item && self.modal_items == other.modal_items && self.modal_items_num == other.modal_items_num && self._pad1 == other._pad1
    }
}
impl Clone for wmOperator {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), idname: self.idname.clone(), properties: self.properties.clone(), type_: self.type_.clone(), customdata: self.customdata, py_instance: self.py_instance, ptr: self.ptr.clone(), reports: self.reports.clone(), macro_: self.macro_.clone(), opm: self.opm.clone(), layout: self.layout.clone(), flag: self.flag.clone(), _pad: self._pad.clone() }
    }
}
impl PartialEq for wmOperator {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.idname == other.idname && self.properties == other.properties && self.type_ == other.type_ && self.customdata == other.customdata && self.py_instance == other.py_instance && self.ptr == other.ptr && self.reports == other.reports && self.macro_ == other.macro_ && self.opm == other.opm && self.layout == other.layout && self.flag == other.flag && self._pad == other._pad
    }
}
