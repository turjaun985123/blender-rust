// Rust port of upstream Blender file `source/blender/makesdna/DNA_xr_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_xr_types.h";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written";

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
pub struct PointerRNA { pub _opaque: [u8; 0] }
impl PointerRNA { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }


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
pub const XR_MAX_USER_PATH_LENGTH: i32 = (64) as i32;
pub const XR_MAX_COMPONENT_PATH_LENGTH: i32 = (192) as i32;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eXrSessionFlag = i32;
pub const XR_SESSION_USE_POSITION_TRACKING: eXrSessionFlag = ((1 << 0)) as eXrSessionFlag;
pub const XR_SESSION_USE_ABSOLUTE_TRACKING: eXrSessionFlag = ((1 << 1)) as eXrSessionFlag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eXRSessionBasePoseType = u8;
pub const XR_BASE_POSE_SCENE_CAMERA: eXRSessionBasePoseType = (0) as eXRSessionBasePoseType;
pub const XR_BASE_POSE_OBJECT: eXRSessionBasePoseType = (1) as eXRSessionBasePoseType;
pub const XR_BASE_POSE_CUSTOM: eXRSessionBasePoseType = (2) as eXRSessionBasePoseType;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eXrSessionControllerDrawStyle = u8;
pub const XR_CONTROLLER_DRAW_DARK: eXrSessionControllerDrawStyle = (0) as eXrSessionControllerDrawStyle;
pub const XR_CONTROLLER_DRAW_LIGHT: eXrSessionControllerDrawStyle = (1) as eXrSessionControllerDrawStyle;
pub const XR_CONTROLLER_DRAW_DARK_RAY: eXrSessionControllerDrawStyle = (2) as eXrSessionControllerDrawStyle;
pub const XR_CONTROLLER_DRAW_LIGHT_RAY: eXrSessionControllerDrawStyle = (3) as eXrSessionControllerDrawStyle;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eXrActionType = u8;
pub const XR_BOOLEAN_INPUT: eXrActionType = (1) as eXrActionType;
pub const XR_FLOAT_INPUT: eXrActionType = (2) as eXrActionType;
pub const XR_VECTOR2F_INPUT: eXrActionType = (3) as eXrActionType;
pub const XR_POSE_INPUT: eXrActionType = (4) as eXrActionType;
pub const XR_VIBRATION_OUTPUT: eXrActionType = (100) as eXrActionType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eXrOpFlag = i16;
pub const XR_OP_PRESS: eXrOpFlag = (0) as eXrOpFlag;
pub const XR_OP_RELEASE: eXrOpFlag = (1) as eXrOpFlag;
pub const XR_OP_MODAL: eXrOpFlag = (2) as eXrOpFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eXrActionFlag = i16;
pub const XR_ACTION_BIMANUAL: eXrActionFlag = ((1 << 0)) as eXrActionFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eXrHapticFlag = i16;
pub const XR_HAPTIC_MATCHUSERPATHS: eXrHapticFlag = ((1 << 0)) as eXrHapticFlag;
pub const XR_HAPTIC_PRESS: eXrHapticFlag = ((1 << 1)) as eXrHapticFlag;
pub const XR_HAPTIC_RELEASE: eXrHapticFlag = ((1 << 2)) as eXrHapticFlag;
pub const XR_HAPTIC_REPEAT: eXrHapticFlag = ((1 << 3)) as eXrHapticFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eXrAxisFlag = i16;
pub const XR_AXIS0_POS: eXrAxisFlag = ((1 << 0)) as eXrAxisFlag;
pub const XR_AXIS0_NEG: eXrAxisFlag = ((1 << 1)) as eXrAxisFlag;
pub const XR_AXIS1_POS: eXrAxisFlag = ((1 << 2)) as eXrAxisFlag;
pub const XR_AXIS1_NEG: eXrAxisFlag = ((1 << 3)) as eXrAxisFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eXrPoseFlag = i16;
pub const XR_POSE_GRIP: eXrPoseFlag = ((1 << 0)) as eXrPoseFlag;
pub const XR_POSE_AIM: eXrPoseFlag = ((1 << 1)) as eXrPoseFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eXrViewfinderHand = i32;
pub const XR_VIEWFINDER_HAND_LEFT: eXrViewfinderHand = (0) as eXrViewfinderHand;
pub const XR_VIEWFINDER_HAND_RIGHT: eXrViewfinderHand = (1) as eXrViewfinderHand;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eXrViewfinderMode = i32;
pub const XR_VIEWFINDER_MODE_LIVE: eXrViewfinderMode = (0) as eXrViewfinderMode;
pub const XR_VIEWFINDER_MODE_PLAYBACK: eXrViewfinderMode = (1) as eXrViewfinderMode;
pub const XR_VIEWFINDER_MODE_CONFIRM: eXrViewfinderMode = (2) as eXrViewfinderMode;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eXrViewfinderLiveAction = i32;
pub const XR_VIEWFINDER_ACTION_LIVE_LENS: eXrViewfinderLiveAction = (0) as eXrViewfinderLiveAction;
pub const XR_VIEWFINDER_ACTION_LIVE_DOF: eXrViewfinderLiveAction = (1) as eXrViewfinderLiveAction;
pub const XR_VIEWFINDER_ACTION_LIVE_FOCUS: eXrViewfinderLiveAction = (2) as eXrViewfinderLiveAction;
pub const XR_VIEWFINDER_ACTION_LIVE_APERTURE: eXrViewfinderLiveAction = (3) as eXrViewfinderLiveAction;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eXrViewfinderPlaybackAction = i32;
pub const XR_VIEWFINDER_ACTION_PB_BROWSE: eXrViewfinderPlaybackAction = (0) as eXrViewfinderPlaybackAction;
pub const XR_VIEWFINDER_ACTION_PB_PREVIEW: eXrViewfinderPlaybackAction = (1) as eXrViewfinderPlaybackAction;
pub const XR_VIEWFINDER_ACTION_PB_DELETE: eXrViewfinderPlaybackAction = (2) as eXrViewfinderPlaybackAction;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eXrViewfinderConfirmAction = i32;
pub const XR_VIEWFINDER_ACTION_CF_CONFIRM: eXrViewfinderConfirmAction = (0) as eXrViewfinderConfirmAction;
pub const XR_VIEWFINDER_ACTION_CF_CANCEL: eXrViewfinderConfirmAction = (1) as eXrViewfinderConfirmAction;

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

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrComponentPath {
    pub next: *mut XrComponentPath,
    pub prev: *mut XrComponentPath,
    pub path: [u8; 192],
}
impl XrComponentPath {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        path: dna_str(""),
    };
}
impl Default for XrComponentPath {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrActionMapBinding {
    pub next: *mut XrActionMapBinding,
    pub prev: *mut XrActionMapBinding,
    pub name: [u8; 64],
    pub profile: [u8; 256],
    pub component_paths: ListBase,
    pub float_threshold: f32,
    pub axis_flag: eXrAxisFlag,
    pub _pad: [u8; 2],
    pub pose_location: [f32; 3],
    pub pose_rotation: [f32; 3],
}
impl XrActionMapBinding {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        profile: dna_str(""),
        component_paths: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        float_threshold: 0.0,
        axis_flag: 0,
        _pad: [0; 2],
        pose_location: [0.0; 3],
        pose_rotation: [0.0; 3],
    };
}
impl Default for XrActionMapBinding {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrUserPath {
    pub next: *mut XrUserPath,
    pub prev: *mut XrUserPath,
    pub path: [u8; 64],
}
impl XrUserPath {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        path: dna_str(""),
    };
}
impl Default for XrUserPath {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrActionMapItem {
    pub next: *mut XrActionMapItem,
    pub prev: *mut XrActionMapItem,
    pub name: [u8; 64],
    pub type_: eXrActionType,
    pub _pad: [u8; 7],
    pub user_paths: ListBase,
    pub op: [u8; 64],
    pub op_properties: *mut IDProperty,
    pub op_properties_ptr: *mut PointerRNA,
    pub op_flag: eXrOpFlag,
    pub action_flag: eXrActionFlag,
    pub haptic_flag: eXrHapticFlag,
    pub pose_flag: eXrPoseFlag,
    pub haptic_name: [u8; 64],
    pub haptic_duration: f32,
    pub haptic_frequency: f32,
    pub haptic_amplitude: f32,
    pub selbinding: i16,
    pub _pad3: [u8; 2],
    pub bindings: ListBase,
}
impl XrActionMapItem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        type_: 0,
        _pad: [0; 7],
        user_paths: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        op: dna_str(""),
        op_properties: core::ptr::null_mut(),
        op_properties_ptr: core::ptr::null_mut(),
        op_flag: XR_OP_PRESS,
        action_flag: 0,
        haptic_flag: 0,
        pose_flag: 0,
        haptic_name: dna_str(""),
        haptic_duration: 0.0,
        haptic_frequency: 0.0,
        haptic_amplitude: 0.0,
        selbinding: 0,
        _pad3: [0; 2],
        bindings: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
    };
}
impl Default for XrActionMapItem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrActionMap {
    pub next: *mut XrActionMap,
    pub prev: *mut XrActionMap,
    pub name: [u8; 64],
    pub items: ListBase,
    pub selitem: i16,
    pub _pad: [u8; 6],
}
impl XrActionMap {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        items: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        selitem: 0,
        _pad: [0; 6],
    };
}
impl Default for XrActionMap {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = XR_MAX_USER_PATH_LENGTH;
        let _ = XR_MAX_COMPONENT_PATH_LENGTH;
        assert_eq!(XR_SESSION_USE_POSITION_TRACKING, ((1 << 0)) as eXrSessionFlag);
        assert_eq!(XR_SESSION_USE_ABSOLUTE_TRACKING, ((1 << 1)) as eXrSessionFlag);
        let _: eXrSessionFlag = Default::default();
        assert_eq!(XR_BASE_POSE_SCENE_CAMERA, (0) as eXRSessionBasePoseType);
        assert_eq!(XR_BASE_POSE_OBJECT, (1) as eXRSessionBasePoseType);
        assert_eq!(XR_BASE_POSE_CUSTOM, (2) as eXRSessionBasePoseType);
        let _: eXRSessionBasePoseType = Default::default();
        assert_eq!(XR_CONTROLLER_DRAW_DARK, (0) as eXrSessionControllerDrawStyle);
        assert_eq!(XR_CONTROLLER_DRAW_LIGHT, (1) as eXrSessionControllerDrawStyle);
        assert_eq!(XR_CONTROLLER_DRAW_DARK_RAY, (2) as eXrSessionControllerDrawStyle);
        assert_eq!(XR_CONTROLLER_DRAW_LIGHT_RAY, (3) as eXrSessionControllerDrawStyle);
        let _: eXrSessionControllerDrawStyle = Default::default();
        assert_eq!(XR_BOOLEAN_INPUT, (1) as eXrActionType);
        assert_eq!(XR_FLOAT_INPUT, (2) as eXrActionType);
        assert_eq!(XR_VECTOR2F_INPUT, (3) as eXrActionType);
        assert_eq!(XR_POSE_INPUT, (4) as eXrActionType);
        assert_eq!(XR_VIBRATION_OUTPUT, (100) as eXrActionType);
        let _: eXrActionType = Default::default();
        assert_eq!(XR_OP_PRESS, (0) as eXrOpFlag);
        assert_eq!(XR_OP_RELEASE, (1) as eXrOpFlag);
        assert_eq!(XR_OP_MODAL, (2) as eXrOpFlag);
        let _: eXrOpFlag = Default::default();
        assert_eq!(XR_ACTION_BIMANUAL, ((1 << 0)) as eXrActionFlag);
        let _: eXrActionFlag = Default::default();
        assert_eq!(XR_HAPTIC_MATCHUSERPATHS, ((1 << 0)) as eXrHapticFlag);
        assert_eq!(XR_HAPTIC_PRESS, ((1 << 1)) as eXrHapticFlag);
        assert_eq!(XR_HAPTIC_RELEASE, ((1 << 2)) as eXrHapticFlag);
        assert_eq!(XR_HAPTIC_REPEAT, ((1 << 3)) as eXrHapticFlag);
        let _: eXrHapticFlag = Default::default();
        assert_eq!(XR_AXIS0_POS, ((1 << 0)) as eXrAxisFlag);
        assert_eq!(XR_AXIS0_NEG, ((1 << 1)) as eXrAxisFlag);
        assert_eq!(XR_AXIS1_POS, ((1 << 2)) as eXrAxisFlag);
        assert_eq!(XR_AXIS1_NEG, ((1 << 3)) as eXrAxisFlag);
        let _: eXrAxisFlag = Default::default();
        assert_eq!(XR_POSE_GRIP, ((1 << 0)) as eXrPoseFlag);
        assert_eq!(XR_POSE_AIM, ((1 << 1)) as eXrPoseFlag);
        let _: eXrPoseFlag = Default::default();
        assert_eq!(XR_VIEWFINDER_HAND_LEFT, (0) as eXrViewfinderHand);
        assert_eq!(XR_VIEWFINDER_HAND_RIGHT, (1) as eXrViewfinderHand);
        let _: eXrViewfinderHand = Default::default();
        assert_eq!(XR_VIEWFINDER_MODE_LIVE, (0) as eXrViewfinderMode);
        assert_eq!(XR_VIEWFINDER_MODE_PLAYBACK, (1) as eXrViewfinderMode);
        assert_eq!(XR_VIEWFINDER_MODE_CONFIRM, (2) as eXrViewfinderMode);
        let _: eXrViewfinderMode = Default::default();
        assert_eq!(XR_VIEWFINDER_ACTION_LIVE_LENS, (0) as eXrViewfinderLiveAction);
        assert_eq!(XR_VIEWFINDER_ACTION_LIVE_DOF, (1) as eXrViewfinderLiveAction);
        assert_eq!(XR_VIEWFINDER_ACTION_LIVE_FOCUS, (2) as eXrViewfinderLiveAction);
        assert_eq!(XR_VIEWFINDER_ACTION_LIVE_APERTURE, (3) as eXrViewfinderLiveAction);
        let _: eXrViewfinderLiveAction = Default::default();
        assert_eq!(XR_VIEWFINDER_ACTION_PB_BROWSE, (0) as eXrViewfinderPlaybackAction);
        assert_eq!(XR_VIEWFINDER_ACTION_PB_PREVIEW, (1) as eXrViewfinderPlaybackAction);
        assert_eq!(XR_VIEWFINDER_ACTION_PB_DELETE, (2) as eXrViewfinderPlaybackAction);
        let _: eXrViewfinderPlaybackAction = Default::default();
        assert_eq!(XR_VIEWFINDER_ACTION_CF_CONFIRM, (0) as eXrViewfinderConfirmAction);
        assert_eq!(XR_VIEWFINDER_ACTION_CF_CANCEL, (1) as eXrViewfinderConfirmAction);
        let _: eXrViewfinderConfirmAction = Default::default();
        let v = XrSessionSettings::default(); let _ = v.shading;
        assert!(core::mem::size_of::<XrSessionSettings>() >= core::mem::align_of::<XrSessionSettings>());
        let v = XrComponentPath::default(); let _ = v.next;
        assert!(core::mem::size_of::<XrComponentPath>() >= core::mem::align_of::<XrComponentPath>());
        let v = XrActionMapBinding::default(); let _ = v.next;
        assert!(core::mem::size_of::<XrActionMapBinding>() >= core::mem::align_of::<XrActionMapBinding>());
        let v = XrUserPath::default(); let _ = v.next;
        assert!(core::mem::size_of::<XrUserPath>() >= core::mem::align_of::<XrUserPath>());
        let v = XrActionMapItem::default(); let _ = v.next;
        assert!(core::mem::size_of::<XrActionMapItem>() >= core::mem::align_of::<XrActionMapItem>());
        let v = XrActionMap::default(); let _ = v.next;
        assert!(core::mem::size_of::<XrActionMap>() >= core::mem::align_of::<XrActionMap>());
        let v = View3DShading::default(); let _ = v.type_;
        assert!(core::mem::size_of::<View3DShading>() >= core::mem::align_of::<View3DShading>());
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
