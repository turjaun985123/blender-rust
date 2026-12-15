// Rust port of upstream Blender file `source/blender/makesdna/DNA_userdef_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_userdef_types.h";
pub const ORIGINAL_LINES: u32 = 1354;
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

/// Asset access mode (duplicated from DNA_asset_types.h; underlying i8).
pub type AssetAccess = i8;
pub const ASSET_ACCESS_ONLINE_AND_OFFLINE: AssetAccess = 0;
pub const ASSET_ACCESS_ONLY_ONLINE: AssetAccess = 1;
pub const ASSET_ACCESS_ONLY_OFFLINE: AssetAccess = 2;

/// Intrusive doubly-linked list head (duplicated from DNA_listBase.h).
#[repr(C)]
#[derive(Copy, Debug, Default)]
pub struct ListBase { pub first_: *mut core::ffi::c_void, pub last_: *mut core::ffi::c_void }
impl ListBase { pub const DEFAULT_CONST: Self = Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() }; }

/// RFC 4122 UUID fields (duplicated from DNA_uuid_types.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct bUUID { pub time_low: u32, pub time_mid: u16, pub time_hi_and_version: u16, pub clock_seq_hi_and_reserved: u8, pub clock_seq_low: u8, pub node: [u8; 6] }
impl bUUID { pub const DEFAULT_CONST: Self = Self { time_low: 0, time_mid: 0, time_hi_and_version: 0, clock_seq_hi_and_reserved: 0, clock_seq_low: 0, node: [0; 6] }; }

/// Float rectangle (duplicated from DNA_vec_types.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl rctf { pub const DEFAULT_CONST: Self = Self { xmin: 0.0, xmax: 0.0, ymin: 0.0, ymax: 0.0 }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IDProperty { pub _opaque: [u8; 0] }
impl IDProperty { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }


/// Neighbour struct duplicated from DNA_colorband_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorBand {
    pub tot: i16,
    pub cur: i16,
    pub ipotype: eColorBand_Interp,
    pub ipotype_hue: eColorBand_HueInterp,
    pub color_mode: eColorBand_ColorMode,
    pub _pad: [u8; 1],
    pub data: [CBData; 32],
}
impl ColorBand {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        tot: 0,
        cur: 0,
        ipotype: COLBAND_INTERP_LINEAR,
        ipotype_hue: COLBAND_HUE_NEAR,
        color_mode: COLBAND_BLEND_RGB,
        _pad: [0; 1],
        data: [CBData::DEFAULT_CONST; 32],
    };
}
impl Default for ColorBand {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour enum duplicated from DNA_curve_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eBezTriple_Handle = u8;
pub const HD_FREE: eBezTriple_Handle = (0) as eBezTriple_Handle;
pub const HD_AUTO: eBezTriple_Handle = (1) as eBezTriple_Handle;
pub const HD_VECT: eBezTriple_Handle = (2) as eBezTriple_Handle;
pub const HD_ALIGN: eBezTriple_Handle = (3) as eBezTriple_Handle;
pub const HD_AUTO_ANIM: eBezTriple_Handle = (4) as eBezTriple_Handle;
pub const HD_ALIGN_DOUBLESIDE: eBezTriple_Handle = (5) as eBezTriple_Handle;

/// Neighbour enum duplicated from DNA_curve_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eBezTriple_Interpolation = u8;
pub const BEZT_IPO_CONST: eBezTriple_Interpolation = (0) as eBezTriple_Interpolation;
pub const BEZT_IPO_LIN: eBezTriple_Interpolation = (1) as eBezTriple_Interpolation;
pub const BEZT_IPO_BEZ: eBezTriple_Interpolation = (2) as eBezTriple_Interpolation;
pub const BEZT_IPO_BACK: eBezTriple_Interpolation = (3) as eBezTriple_Interpolation;
pub const BEZT_IPO_BOUNCE: eBezTriple_Interpolation = (4) as eBezTriple_Interpolation;
pub const BEZT_IPO_CIRC: eBezTriple_Interpolation = (5) as eBezTriple_Interpolation;
pub const BEZT_IPO_CUBIC: eBezTriple_Interpolation = (6) as eBezTriple_Interpolation;
pub const BEZT_IPO_ELASTIC: eBezTriple_Interpolation = (7) as eBezTriple_Interpolation;
pub const BEZT_IPO_EXPO: eBezTriple_Interpolation = (8) as eBezTriple_Interpolation;
pub const BEZT_IPO_QUAD: eBezTriple_Interpolation = (9) as eBezTriple_Interpolation;
pub const BEZT_IPO_QUART: eBezTriple_Interpolation = (10) as eBezTriple_Interpolation;
pub const BEZT_IPO_QUINT: eBezTriple_Interpolation = (11) as eBezTriple_Interpolation;
pub const BEZT_IPO_SINE: eBezTriple_Interpolation = (12) as eBezTriple_Interpolation;

/// Neighbour enum duplicated from DNA_anim_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eFCurve_Smoothing = u8;
pub const FCURVE_SMOOTH_NONE: eFCurve_Smoothing = (0) as eFCurve_Smoothing;
pub const FCURVE_SMOOTH_CONT_ACCEL: eFCurve_Smoothing = (1) as eFCurve_Smoothing;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eFileDetails = u8;
pub const FILE_DETAILS_SIZE: eFileDetails = ((1 << 0)) as eFileDetails;
pub const FILE_DETAILS_DATETIME: eFileDetails = ((1 << 1)) as eFileDetails;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileDisplayType = i16;
pub const FILE_DEFAULTDISPLAY: eFileDisplayType = (0) as eFileDisplayType;
pub const FILE_VERTICALDISPLAY: eFileDisplayType = (1) as eFileDisplayType;
pub const FILE_HORIZONTALDISPLAY: eFileDisplayType = (2) as eFileDisplayType;
pub const FILE_IMGDISPLAY: eFileDisplayType = (3) as eFileDisplayType;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileSel_Params_Flag = i16;
pub const FILE_PARAMS_FLAG_UNUSED_1: eFileSel_Params_Flag = ((1 << 0)) as eFileSel_Params_Flag;
pub const FILE_RELPATH: eFileSel_Params_Flag = ((1 << 1)) as eFileSel_Params_Flag;
pub const FILE_LINK: eFileSel_Params_Flag = ((1 << 2)) as eFileSel_Params_Flag;
pub const FILE_HIDE_DOT: eFileSel_Params_Flag = ((1 << 3)) as eFileSel_Params_Flag;
pub const FILE_AUTOSELECT: eFileSel_Params_Flag = ((1 << 4)) as eFileSel_Params_Flag;
pub const FILE_ACTIVE_COLLECTION: eFileSel_Params_Flag = ((1 << 5)) as eFileSel_Params_Flag;
pub const FILE_PARAMS_FLAG_UNUSED_2: eFileSel_Params_Flag = ((1 << 6)) as eFileSel_Params_Flag;
pub const FILE_DIRSEL_ONLY: eFileSel_Params_Flag = ((1 << 7)) as eFileSel_Params_Flag;
pub const FILE_FILTER: eFileSel_Params_Flag = ((1 << 8)) as eFileSel_Params_Flag;
pub const FILE_PARAMS_FLAG_UNUSED_3: eFileSel_Params_Flag = ((1 << 9)) as eFileSel_Params_Flag;
pub const FILE_PATH_TOKENS_ALLOW: eFileSel_Params_Flag = ((1 << 10)) as eFileSel_Params_Flag;
pub const FILE_SORT_INVERT: eFileSel_Params_Flag = ((1 << 11)) as eFileSel_Params_Flag;
pub const FILE_HIDE_TOOL_PROPS: eFileSel_Params_Flag = ((1 << 12)) as eFileSel_Params_Flag;
pub const FILE_CHECK_EXISTING: eFileSel_Params_Flag = ((1 << 13)) as eFileSel_Params_Flag;
pub const FILE_ASSETS_ONLY: eFileSel_Params_Flag = ((1 << 14)) as eFileSel_Params_Flag;
pub const FILE_FILTER_ASSET_CATALOG: eFileSel_Params_Flag = ((1 << 15 as i16)) as eFileSel_Params_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileSortType = i16;
pub const FILE_SORT_DEFAULT: eFileSortType = (0) as eFileSortType;
pub const FILE_SORT_ALPHA: eFileSortType = (1) as eFileSortType;
pub const FILE_SORT_EXTENSION: eFileSortType = (2) as eFileSortType;
pub const FILE_SORT_TIME: eFileSortType = (3) as eFileSortType;
pub const FILE_SORT_SIZE: eFileSortType = (4) as eFileSortType;
pub const FILE_SORT_ASSET_CATALOG: eFileSortType = (5) as eFileSortType;

/// Neighbour struct duplicated from DNA_colorband_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CBData {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub pos: f32,
    pub cur: i32,
}
impl CBData {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
        pos: 0.0,
        cur: 0,
    };
}
impl Default for CBData {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour enum duplicated from DNA_colorband_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eColorBand_ColorMode = u8;
pub const COLBAND_BLEND_RGB: eColorBand_ColorMode = (0) as eColorBand_ColorMode;
pub const COLBAND_BLEND_HSV: eColorBand_ColorMode = (1) as eColorBand_ColorMode;
pub const COLBAND_BLEND_HSL: eColorBand_ColorMode = (2) as eColorBand_ColorMode;

/// Neighbour enum duplicated from DNA_colorband_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eColorBand_HueInterp = u8;
pub const COLBAND_HUE_NEAR: eColorBand_HueInterp = (0) as eColorBand_HueInterp;
pub const COLBAND_HUE_FAR: eColorBand_HueInterp = (1) as eColorBand_HueInterp;
pub const COLBAND_HUE_CW: eColorBand_HueInterp = (2) as eColorBand_HueInterp;
pub const COLBAND_HUE_CCW: eColorBand_HueInterp = (3) as eColorBand_HueInterp;

/// Neighbour enum duplicated from DNA_colorband_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eColorBand_Interp = u8;
pub const COLBAND_INTERP_LINEAR: eColorBand_Interp = (0) as eColorBand_Interp;
pub const COLBAND_INTERP_EASE: eColorBand_Interp = (1) as eColorBand_Interp;
pub const COLBAND_INTERP_B_SPLINE: eColorBand_Interp = (2) as eColorBand_Interp;
pub const COLBAND_INTERP_CARDINAL: eColorBand_Interp = (3) as eColorBand_Interp;
pub const COLBAND_INTERP_CONSTANT: eColorBand_Interp = (4) as eColorBand_Interp;

/// Constant duplicated from DNA_asset_types.h.
pub const ASSET_IMPORT_PACK: i32 = (3) as i32;
/// Constant duplicated from DNA_asset_types.h.
pub const ASSET_LIBRARY_RELATIVE_PATH: i32 = ((1 << 0)) as i32;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_ALL: u64 = ((FILTER_ID_AC | FILTER_ID_AR | FILTER_ID_BR | FILTER_ID_CA | FILTER_ID_CU_LEGACY |     FILTER_ID_GD_LEGACY | FILTER_ID_GR | FILTER_ID_IM | FILTER_ID_LA | FILTER_ID_LS |     FILTER_ID_LT | FILTER_ID_MA | FILTER_ID_MB | FILTER_ID_MC | FILTER_ID_ME | FILTER_ID_MSK |     FILTER_ID_NT | FILTER_ID_OB | FILTER_ID_PA | FILTER_ID_PAL | FILTER_ID_PC | FILTER_ID_SCE |     FILTER_ID_SPK | FILTER_ID_SO | FILTER_ID_TE | FILTER_ID_TXT | FILTER_ID_VF | FILTER_ID_WO |     FILTER_ID_CF | FILTER_ID_WS | FILTER_ID_LP | FILTER_ID_CV | FILTER_ID_PT | FILTER_ID_VO |     FILTER_ID_SIM | FILTER_ID_KE | FILTER_ID_SCR | FILTER_ID_WM | FILTER_ID_LI | FILTER_ID_GP |     FILTER_ID_IP | FILTER_ID_OV)) as u64;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_ACT: i32 = ((1 << 10)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_ARM: i32 = ((1 << 9)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_CAMERA: i32 = ((1 << 18)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_CURVE: i32 = ((1 << 1)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_CURVES: i32 = ((1 << 14)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_FONT: i32 = ((1 << 3)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_GPENCIL: i32 = ((1 << 13)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_LAMP: i32 = ((1 << 5)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_LATTICE: i32 = ((1 << 17)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_LIGHTPROBE: i32 = ((1 << 12)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_MBALL: i32 = ((1 << 4)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_MESH: i32 = ((1 << 0)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_POINTCLOUD: i32 = ((1 << 15)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_SPEAKER: i32 = ((1 << 19)) as i32;
/// Constant duplicated from DNA_userdef_enums.h.
pub const USER_DUP_SURF: i32 = ((1 << 2)) as i32;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_AC: u64 = ((1 << 0)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_AR: u64 = ((1 << 1)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_BR: u64 = ((1 << 2)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_CA: u64 = ((1 << 3)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_CF: u64 = ((1 << 28)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_CU_LEGACY: u64 = ((1 << 4)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_CV: u64 = (((1u64 << 32))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_GD_LEGACY: u64 = ((1 << 5)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_GP: u64 = (((1u64 << 40))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_GR: u64 = ((1 << 6)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_IM: u64 = ((1 << 7)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_IP: u64 = (((1u64 << 41))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_KE: u64 = (((1u64 << 36))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_LA: u64 = ((1 << 8)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_LI: u64 = (((1u64 << 39))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_LP: u64 = (((1u64 << 31))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_LS: u64 = ((1 << 9)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_LT: u64 = ((1 << 10)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_MA: u64 = ((1 << 11)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_MB: u64 = ((1 << 12)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_MC: u64 = ((1 << 13)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_ME: u64 = ((1 << 14)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_MSK: u64 = ((1 << 15)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_NT: u64 = ((1 << 16)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_OB: u64 = ((1 << 17)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_OV: u64 = (((1u64 << 42))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_PA: u64 = ((1 << 27)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_PAL: u64 = ((1 << 18)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_PC: u64 = ((1 << 19)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_PT: u64 = (((1u64 << 33))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_SCE: u64 = ((1 << 20)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_SCR: u64 = (((1u64 << 37))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_SIM: u64 = (((1u64 << 35))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_SO: u64 = ((1 << 22)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_SPK: u64 = ((1 << 21)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_TE: u64 = ((1 << 23)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_TXT: u64 = ((1 << 24)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_VF: u64 = ((1 << 25)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_VO: u64 = (((1u64 << 34))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_WM: u64 = (((1u64 << 38))) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_WO: u64 = ((1 << 26)) as u64;
/// Constant duplicated from DNA_ID.h.
pub const FILTER_ID_WS: u64 = ((1 << 29)) as u64;
/// Clamp a frame number at zero when negative frames are disallowed (original macro).
pub fn framenumber_min_clamp(cfra: &mut i32, user_flag: eUserPref_Flag) {
    if (user_flag & USER_NONEGFRAMES) != 0 && *cfra < 0 { *cfra = 0; }
}

/// Whether NDOF navigation orbits around the center (original macro).
pub fn ndof_is_orbit_around_center_mode(userdef: &UserDef) -> bool {
    userdef.ndof_navigation_mode == NDOF_NAVIGATION_MODE_OBJECT
}

/// Whether the NDOF horizon is locked (original macro).
pub fn ndof_is_horizon_locked(userdef: &UserDef) -> bool {
    userdef.ndof_navigation_mode == NDOF_NAVIGATION_MODE_DRONE
        || (userdef.ndof_flag & NDOF_LOCK_HORIZON) != 0
}

pub const NDOF_PIXELS_PER_SECOND: f32 = (600.0) as f32;
/// Read an experimental toggle by accessor (original member-name macro).
pub fn user_experimental_test(userdef: &UserDef, member: impl Fn(&UserDef_Experimental) -> u8) -> bool {
    member(&userdef.experimental) != 0
}

/// Read a developer toggle, gated on the developer UI flag (original macro).
pub fn user_developer_tool_test(userdef: &UserDef, member: impl Fn(&UserDef_Experimental) -> u8) -> bool {
    (userdef.flag & USER_DEVELOPER_UI) != 0 && member(&userdef.experimental) != 0
}


/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eUserPref_Flag = i32;
pub const USER_AUTOSAVE: eUserPref_Flag = ((1 << 0)) as eUserPref_Flag;
pub const USER_FLAG_NUMINPUT_ADVANCED: eUserPref_Flag = ((1 << 1)) as eUserPref_Flag;
pub const USER_FLAG_RECENT_SEARCHES_DISABLE: eUserPref_Flag = ((1 << 2)) as eUserPref_Flag;
pub const USER_MENU_CLOSE_LEAVE: eUserPref_Flag = ((1 << 3)) as eUserPref_Flag;
pub const USER_FLAG_UNUSED_4: eUserPref_Flag = ((1 << 4)) as eUserPref_Flag;
pub const USER_TRACKBALL: eUserPref_Flag = ((1 << 5)) as eUserPref_Flag;
pub const USER_FLAG_UNUSED_6: eUserPref_Flag = ((1 << 6)) as eUserPref_Flag;
pub const USER_FLAG_UNUSED_7: eUserPref_Flag = ((1 << 7)) as eUserPref_Flag;
pub const USER_MAT_ON_OB: eUserPref_Flag = ((1 << 8)) as eUserPref_Flag;
pub const USER_INTERNET_ALLOW: eUserPref_Flag = ((1 << 9)) as eUserPref_Flag;
pub const USER_DEVELOPER_UI: eUserPref_Flag = ((1 << 10)) as eUserPref_Flag;
pub const USER_TOOLTIPS: eUserPref_Flag = ((1 << 11)) as eUserPref_Flag;
pub const USER_TWOBUTTONMOUSE: eUserPref_Flag = ((1 << 12)) as eUserPref_Flag;
pub const USER_NONUMPAD: eUserPref_Flag = ((1 << 13)) as eUserPref_Flag;
pub const USER_ADD_CURSORALIGNED: eUserPref_Flag = ((1 << 14)) as eUserPref_Flag;
pub const USER_FILECOMPRESS: eUserPref_Flag = ((1 << 15)) as eUserPref_Flag;
pub const USER_FLAG_UNUSED_5: eUserPref_Flag = ((1 << 16)) as eUserPref_Flag;
pub const USER_CUSTOM_RANGE: eUserPref_Flag = ((1 << 17)) as eUserPref_Flag;
pub const USER_ADD_EDITMODE: eUserPref_Flag = ((1 << 18)) as eUserPref_Flag;
pub const USER_ADD_VIEWALIGNED: eUserPref_Flag = ((1 << 19)) as eUserPref_Flag;
pub const USER_RELPATHS: eUserPref_Flag = ((1 << 20)) as eUserPref_Flag;
pub const USER_RELEASECONFIRM: eUserPref_Flag = ((1 << 21)) as eUserPref_Flag;
pub const USER_SCRIPT_AUTOEXEC_DISABLE: eUserPref_Flag = ((1 << 22)) as eUserPref_Flag;
pub const USER_FILENOUI: eUserPref_Flag = ((1 << 23)) as eUserPref_Flag;
pub const USER_NONEGFRAMES: eUserPref_Flag = ((1 << 24)) as eUserPref_Flag;
pub const USER_TXT_TABSTOSPACES_DISABLE: eUserPref_Flag = ((1 << 25)) as eUserPref_Flag;
pub const USER_TOOLTIPS_PYTHON: eUserPref_Flag = ((1 << 26)) as eUserPref_Flag;
pub const USER_FLAG_UNUSED_27: eUserPref_Flag = ((1 << 27)) as eUserPref_Flag;
pub const USER_HIDE_DOT_DATABLOCK: eUserPref_Flag = ((1 << 28)) as eUserPref_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserPref_AssetFlag = u8;
pub const USER_ASSETS_USE_ONLINE_ESSENTIALS: eUserPref_AssetFlag = (1 << 0) as eUserPref_AssetFlag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserPref_ExtensionFlag = u8;
pub const USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED: eUserPref_ExtensionFlag = (1 << 0) as eUserPref_ExtensionFlag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_File_Preview_Type = u8;
pub const USER_FILE_PREVIEW_NONE: eUserpref_File_Preview_Type = (0) as eUserpref_File_Preview_Type;
pub const USER_FILE_PREVIEW_AUTO: eUserpref_File_Preview_Type = USER_FILE_PREVIEW_NONE + 1;
pub const USER_FILE_PREVIEW_SCREENSHOT: eUserpref_File_Preview_Type = USER_FILE_PREVIEW_AUTO + 1;
pub const USER_FILE_PREVIEW_CAMERA: eUserpref_File_Preview_Type = USER_FILE_PREVIEW_SCREENSHOT + 1;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_Save_Modified_Images = u8;
pub const USER_SAVE_MODIFIED_IMAGES_ASK: eUserpref_Save_Modified_Images = (0) as eUserpref_Save_Modified_Images;
pub const USER_SAVE_MODIFIED_IMAGES_ALWAYS: eUserpref_Save_Modified_Images = USER_SAVE_MODIFIED_IMAGES_ASK + 1;
pub const USER_SAVE_MODIFIED_IMAGES_NEVER: eUserpref_Save_Modified_Images = USER_SAVE_MODIFIED_IMAGES_ALWAYS + 1;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserPref_PrefFlag = u8;
pub const USER_PREF_FLAG_SAVE: eUserPref_PrefFlag = ((1 << 0)) as eUserPref_PrefFlag;
pub const USER_PREF_FLAG_PROJECT_SAVE: eUserPref_PrefFlag = ((1 << 1)) as eUserPref_PrefFlag;
pub const USER_PREF_FLAG_PROJECT_REMEMBER: eUserPref_PrefFlag = ((1 << 2)) as eUserPref_PrefFlag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eViewZoom_Style = u8;
pub const USER_ZOOM_CONTINUE: eViewZoom_Style = (0) as eViewZoom_Style;
pub const USER_ZOOM_SCALE: eViewZoom_Style = (1) as eViewZoom_Style;
pub const USER_ZOOM_DOLLY: eViewZoom_Style = (2) as eViewZoom_Style;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eViewNavigation_Method = u8;
pub const VIEW_NAVIGATION_WALK: eViewNavigation_Method = (0) as eViewNavigation_Method;
pub const VIEW_NAVIGATION_FLY: eViewNavigation_Method = (1) as eViewNavigation_Method;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_MiniAxisType = u8;
pub const USER_MINI_AXIS_TYPE_GIZMO: eUserpref_MiniAxisType = (0) as eUserpref_MiniAxisType;
pub const USER_MINI_AXIS_TYPE_MINIMAL: eUserpref_MiniAxisType = (1) as eUserpref_MiniAxisType;
pub const USER_MINI_AXIS_TYPE_NONE: eUserpref_MiniAxisType = (2) as eUserpref_MiniAxisType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eWalkNavigation_Flag = i16;
pub const USER_WALK_GRAVITY: eWalkNavigation_Flag = ((1 << 0)) as eWalkNavigation_Flag;
pub const USER_WALK_MOUSE_REVERSE: eWalkNavigation_Flag = ((1 << 1)) as eWalkNavigation_Flag;

/// Stored as `u32` in DNA; values below are the serialized discriminants.
pub type eUserpref_UI_Flag = u32;
pub const USER_NO_MULTITOUCH_GESTURES: eUserpref_UI_Flag = ((1 << 0)) as eUserpref_UI_Flag;
pub const USER_REDUCE_MOTION: eUserpref_UI_Flag = ((1 << 1)) as eUserpref_UI_Flag;
pub const USER_WHEELZOOMDIR: eUserpref_UI_Flag = ((1 << 2)) as eUserpref_UI_Flag;
pub const USER_FILTERFILEEXTS: eUserpref_UI_Flag = ((1 << 3)) as eUserpref_UI_Flag;
pub const USER_DRAWVIEWINFO: eUserpref_UI_Flag = ((1 << 4)) as eUserpref_UI_Flag;
pub const USER_PLAINMENUS: eUserpref_UI_Flag = ((1 << 5)) as eUserpref_UI_Flag;
pub const USER_LOCK_CURSOR_ADJUST: eUserpref_UI_Flag = ((1 << 6)) as eUserpref_UI_Flag;
pub const USER_HEADER_BOTTOM: eUserpref_UI_Flag = ((1 << 7)) as eUserpref_UI_Flag;
pub const USER_HEADER_FROM_PREF: eUserpref_UI_Flag = ((1 << 8)) as eUserpref_UI_Flag;
pub const USER_MENUOPENAUTO: eUserpref_UI_Flag = ((1 << 9)) as eUserpref_UI_Flag;
pub const USER_DEPTH_CURSOR: eUserpref_UI_Flag = ((1 << 10)) as eUserpref_UI_Flag;
pub const USER_AUTOPERSP: eUserpref_UI_Flag = ((1 << 11)) as eUserpref_UI_Flag;
pub const USER_NODE_AUTO_OFFSET: eUserpref_UI_Flag = ((1 << 12)) as eUserpref_UI_Flag;
pub const USER_GLOBALUNDO: eUserpref_UI_Flag = ((1 << 13)) as eUserpref_UI_Flag;
pub const USER_ORBIT_SELECTION: eUserpref_UI_Flag = ((1 << 14)) as eUserpref_UI_Flag;
pub const USER_DEPTH_NAVIGATE: eUserpref_UI_Flag = ((1 << 15)) as eUserpref_UI_Flag;
pub const USER_HIDE_DOT: eUserpref_UI_Flag = ((1 << 16)) as eUserpref_UI_Flag;
pub const USER_SHOW_GIZMO_NAVIGATE: eUserpref_UI_Flag = ((1 << 17)) as eUserpref_UI_Flag;
pub const USER_SHOW_VIEWPORTNAME: eUserpref_UI_Flag = ((1 << 18)) as eUserpref_UI_Flag;
pub const USER_AREA_CORNER_HANDLE: eUserpref_UI_Flag = ((1 << 19)) as eUserpref_UI_Flag;
pub const USER_ZOOM_TO_MOUSEPOS: eUserpref_UI_Flag = ((1 << 20)) as eUserpref_UI_Flag;
pub const USER_SHOW_FPS: eUserpref_UI_Flag = ((1 << 21)) as eUserpref_UI_Flag;
pub const USER_REGISTER_ALL_USERS: eUserpref_UI_Flag = ((1 << 22)) as eUserpref_UI_Flag;
pub const USER_FILTER_BRUSHES_BY_TOOL: eUserpref_UI_Flag = ((1 << 23)) as eUserpref_UI_Flag;
pub const USER_CONTINUOUS_MOUSE: eUserpref_UI_Flag = ((1 << 24)) as eUserpref_UI_Flag;
pub const USER_ZOOM_INVERT: eUserpref_UI_Flag = ((1 << 25)) as eUserpref_UI_Flag;
pub const USER_ZOOM_HORIZ: eUserpref_UI_Flag = ((1 << 26)) as eUserpref_UI_Flag;
pub const USER_SPLASH_DISABLE: eUserpref_UI_Flag = ((1 << 27)) as eUserpref_UI_Flag;
pub const USER_HIDE_RECENT: eUserpref_UI_Flag = ((1 << 28)) as eUserpref_UI_Flag;
pub const USER_SHOW_THUMBNAILS: eUserpref_UI_Flag = ((1 << 29)) as eUserpref_UI_Flag;
pub const USER_SAVE_PROMPT: eUserpref_UI_Flag = ((1 << 30)) as eUserpref_UI_Flag;
pub const USER_HIDE_SYSTEM_BOOKMARKS: eUserpref_UI_Flag = (((1u64 << 31))) as eUserpref_UI_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_UI_Flag2 = u8;
pub const USER_ALWAYS_SHOW_NUMBER_ARROWS: eUserpref_UI_Flag2 = ((1 << 0)) as eUserpref_UI_Flag2;
pub const USER_REGION_OVERLAP: eUserpref_UI_Flag2 = ((1 << 1)) as eUserpref_UI_Flag2;
pub const USER_UIFLAG2_UNUSED_2: eUserpref_UI_Flag2 = ((1 << 2)) as eUserpref_UI_Flag2;
pub const USER_UIFLAG2_UNUSED_3: eUserpref_UI_Flag2 = ((1 << 3)) as eUserpref_UI_Flag2;
pub const USER_UIFLAG2_UNUSED_4: eUserpref_UI_Flag2 = ((1 << 4)) as eUserpref_UI_Flag2;
pub const USER_UIFLAG2_PANEL_TABS_COMPACT: eUserpref_UI_Flag2 = ((1 << 5)) as eUserpref_UI_Flag2;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_GPU_Flag = u8;
pub const USER_GPU_FLAG_WORKBENCH_RT_SHADOWS: eUserpref_GPU_Flag = ((1 << 0)) as eUserpref_GPU_Flag;
pub const USER_GPU_FLAG_NO_EDIT_MODE_SMOOTH_WIRE: eUserpref_GPU_Flag = ((1 << 1)) as eUserpref_GPU_Flag;
pub const USER_GPU_FLAG_OVERLAY_SMOOTH_WIRE: eUserpref_GPU_Flag = ((1 << 2)) as eUserpref_GPU_Flag;
pub const USER_GPU_FLAG_SUBDIVISION_EVALUATION: eUserpref_GPU_Flag = ((1 << 3)) as eUserpref_GPU_Flag;
pub const USER_GPU_FLAG_FRESNEL_EDIT: eUserpref_GPU_Flag = ((1 << 4)) as eUserpref_GPU_Flag;
pub const USER_GPU_FLAG_VIDEO_DECODING: eUserpref_GPU_Flag = ((1 << 5)) as eUserpref_GPU_Flag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserPref_GPUBackendType = i16;
pub const USER_GPU_BACKEND_OPENGL: eUserPref_GPUBackendType = (1 << 0) as eUserPref_GPUBackendType;
pub const USER_GPU_BACKEND_METAL: eUserPref_GPUBackendType = (1 << 1) as eUserPref_GPUBackendType;
pub const USER_GPU_BACKEND_VULKAN: eUserPref_GPUBackendType = (1 << 3) as eUserPref_GPUBackendType;
#[cfg(target_os = "macos")]
pub const USER_GPU_BACKEND_DEFAULT: eUserPref_GPUBackendType = USER_GPU_BACKEND_METAL;
#[cfg(all(target_os = "windows", target_arch = "aarch64"))]
pub const USER_GPU_BACKEND_DEFAULT: eUserPref_GPUBackendType = USER_GPU_BACKEND_OPENGL;
#[cfg(not(any(target_os = "macos", all(target_os = "windows", target_arch = "aarch64"))))]
pub const USER_GPU_BACKEND_DEFAULT: eUserPref_GPUBackendType = USER_GPU_BACKEND_VULKAN;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserpref_TabletAPI = i16;
pub const USER_TABLET_AUTOMATIC: eUserpref_TabletAPI = (0) as eUserpref_TabletAPI;
pub const USER_TABLET_NATIVE: eUserpref_TabletAPI = (1) as eUserpref_TabletAPI;
pub const USER_TABLET_WINTAB: eUserpref_TabletAPI = (2) as eUserpref_TabletAPI;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eUserPref_Tablet_Flags = i32;
pub const USER_TABLET_SHOW_DEBUG_VALUES: eUserPref_Tablet_Flags = ((1 << 0)) as eUserPref_Tablet_Flags;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_APP_Flag = u8;
pub const USER_APP_LOCK_CORNER_SPLIT: eUserpref_APP_Flag = ((1 << 0)) as eUserpref_APP_Flag;
pub const USER_APP_HIDE_REGION_TOGGLE: eUserpref_APP_Flag = ((1 << 1)) as eUserpref_APP_Flag;
pub const USER_APP_LOCK_EDGE_RESIZE: eUserpref_APP_Flag = ((1 << 2)) as eUserpref_APP_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_StatusBar_Flag = u8;
pub const STATUSBAR_SHOW_MEMORY: eUserpref_StatusBar_Flag = ((1 << 0)) as eUserpref_StatusBar_Flag;
pub const STATUSBAR_SHOW_VRAM: eUserpref_StatusBar_Flag = ((1 << 1)) as eUserpref_StatusBar_Flag;
pub const STATUSBAR_SHOW_STATS: eUserpref_StatusBar_Flag = ((1 << 2)) as eUserpref_StatusBar_Flag;
pub const STATUSBAR_SHOW_VERSION: eUserpref_StatusBar_Flag = ((1 << 3)) as eUserpref_StatusBar_Flag;
pub const STATUSBAR_SHOW_SCENE_DURATION: eUserpref_StatusBar_Flag = ((1 << 4)) as eUserpref_StatusBar_Flag;
pub const STATUSBAR_SHOW_EXTENSIONS_UPDATES: eUserpref_StatusBar_Flag = ((1 << 5)) as eUserpref_StatusBar_Flag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eAutokey_Mode = i16;
pub const AUTOKEY_ON: eAutokey_Mode = (1) as eAutokey_Mode;
pub const AUTOKEY_MODE_NORMAL: eAutokey_Mode = (3) as eAutokey_Mode;
pub const AUTOKEY_MODE_EDITKEYS: eAutokey_Mode = (5) as eAutokey_Mode;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eZoomFrame_Mode = u8;
pub const ZOOM_FRAME_MODE_KEEP_RANGE: eZoomFrame_Mode = (0) as eZoomFrame_Mode;
pub const ZOOM_FRAME_MODE_SECONDS: eZoomFrame_Mode = (1) as eZoomFrame_Mode;
pub const ZOOM_FRAME_MODE_KEYFRAMES: eZoomFrame_Mode = (2) as eZoomFrame_Mode;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eKeying_Flag = i16;
pub const KEYING_FLAG_VISUALKEY: eKeying_Flag = ((1 << 2)) as eKeying_Flag;
pub const KEYING_FLAG_XYZ2RGB: eKeying_Flag = ((1 << 3)) as eKeying_Flag;
pub const KEYING_FLAG_CYCLEAWARE: eKeying_Flag = ((1 << 8)) as eKeying_Flag;
pub const AUTOKEY_FLAG_INSERTAVAILABLE: eKeying_Flag = ((1 << 0)) as eKeying_Flag;
pub const AUTOKEY_FLAG_INSERTNEEDED: eKeying_Flag = ((1 << 1)) as eKeying_Flag;
pub const AUTOKEY_FLAG_ONLYKEYINGSET: eKeying_Flag = ((1 << 6)) as eKeying_Flag;
pub const AUTOKEY_FLAG_NOWARNING: eKeying_Flag = ((1 << 7)) as eKeying_Flag;
pub const AUTOKEY_FLAG_LAYERED_RECORD: eKeying_Flag = ((1 << 10)) as eKeying_Flag;
pub const MANUALKEY_FLAG_INSERTNEEDED: eKeying_Flag = ((1 << 11)) as eKeying_Flag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eKeyInsertChannels = i16;
pub const USER_ANIM_KEY_CHANNEL_LOCATION: eKeyInsertChannels = ((1 << 0)) as eKeyInsertChannels;
pub const USER_ANIM_KEY_CHANNEL_ROTATION: eKeyInsertChannels = ((1 << 1)) as eKeyInsertChannels;
pub const USER_ANIM_KEY_CHANNEL_SCALE: eKeyInsertChannels = ((1 << 2)) as eKeyInsertChannels;
pub const USER_ANIM_KEY_CHANNEL_ROTATION_MODE: eKeyInsertChannels = ((1 << 3)) as eKeyInsertChannels;
pub const USER_ANIM_KEY_CHANNEL_CUSTOM_PROPERTIES: eKeyInsertChannels = ((1 << 4)) as eKeyInsertChannels;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserpref_Anim_Flags = i16;
pub const USER_ANIM_SHOW_CHANNEL_GROUP_COLORS: eUserpref_Anim_Flags = ((1 << 0)) as eUserpref_Anim_Flags;
pub const USER_ANIM_ONLY_SHOW_SELECTED_CURVE_KEYS: eUserpref_Anim_Flags = ((1 << 1)) as eUserpref_Anim_Flags;
pub const USER_ANIM_HIGH_QUALITY_DRAWING: eUserpref_Anim_Flags = ((1 << 2)) as eUserpref_Anim_Flags;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eFixToCam_Flags = u8;
pub const FIX_TO_CAM_FLAG_USE_LOC: eFixToCam_Flags = ((1 << 0)) as eFixToCam_Flags;
pub const FIX_TO_CAM_FLAG_USE_ROT: eFixToCam_Flags = ((1 << 1)) as eFixToCam_Flags;
pub const FIX_TO_CAM_FLAG_USE_SCALE: eFixToCam_Flags = ((1 << 2)) as eFixToCam_Flags;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserpref_Translation_Flags = i16;
pub const USER_TR_TOOLTIPS: eUserpref_Translation_Flags = ((1 << 0)) as eUserpref_Translation_Flags;
pub const USER_TR_IFACE: eUserpref_Translation_Flags = ((1 << 1)) as eUserpref_Translation_Flags;
pub const USER_TR_REPORTS: eUserpref_Translation_Flags = ((1 << 2)) as eUserpref_Translation_Flags;
pub const USER_TR_UNUSED_3: eUserpref_Translation_Flags = ((1 << 3)) as eUserpref_Translation_Flags;
pub const USER_TR_UNUSED_4: eUserpref_Translation_Flags = ((1 << 4)) as eUserpref_Translation_Flags;
pub const USER_DOTRANSLATE_DEPRECATED: eUserpref_Translation_Flags = ((1 << 5)) as eUserpref_Translation_Flags;
pub const USER_TR_UNUSED_6: eUserpref_Translation_Flags = ((1 << 6)) as eUserpref_Translation_Flags;
pub const USER_TR_UNUSED_7: eUserpref_Translation_Flags = ((1 << 7)) as eUserpref_Translation_Flags;
pub const USER_TR_NEWDATANAME: eUserpref_Translation_Flags = ((1 << 8)) as eUserpref_Translation_Flags;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eTextEdit_Flags = u8;
pub const USER_TEXT_EDIT_AUTO_CLOSE: eTextEdit_Flags = ((1 << 0)) as eTextEdit_Flags;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eText_Draw_Options = u8;
pub const USER_TEXT_DISABLE_AA: eText_Draw_Options = ((1 << 0)) as eText_Draw_Options;
pub const USER_TEXT_HINTING_NONE: eText_Draw_Options = ((1 << 1)) as eText_Draw_Options;
pub const USER_TEXT_HINTING_SLIGHT: eText_Draw_Options = ((1 << 2)) as eText_Draw_Options;
pub const USER_TEXT_HINTING_FULL: eText_Draw_Options = ((1 << 3)) as eText_Draw_Options;
pub const USER_TEXT_RENDER_SUBPIXELAA: eText_Draw_Options = ((1 << 4)) as eText_Draw_Options;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eGP_UserdefSettings = i16;
pub const GP_PAINT_UNUSED_0: eGP_UserdefSettings = ((1 << 0)) as eGP_UserdefSettings;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_Gizmo_Flag = u8;
pub const USER_GIZMO_DRAW: eUserpref_Gizmo_Flag = ((1 << 0)) as eUserpref_Gizmo_Flag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eColorPicker_Types = i16;
pub const USER_CP_CIRCLE_HSV: eColorPicker_Types = (0) as eColorPicker_Types;
pub const USER_CP_SQUARE_SV: eColorPicker_Types = (1) as eColorPicker_Types;
pub const USER_CP_SQUARE_HS: eColorPicker_Types = (2) as eColorPicker_Types;
pub const USER_CP_SQUARE_HV: eColorPicker_Types = (3) as eColorPicker_Types;
pub const USER_CP_CIRCLE_HSL: eColorPicker_Types = (4) as eColorPicker_Types;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTimecodeStyles = i16;
pub const USER_TIMECODE_MINIMAL: eTimecodeStyles = (0) as eTimecodeStyles;
pub const USER_TIMECODE_SMPTE_MSF: eTimecodeStyles = (1) as eTimecodeStyles;
pub const USER_TIMECODE_SMPTE_FULL: eTimecodeStyles = (2) as eTimecodeStyles;
pub const USER_TIMECODE_MILLISECONDS: eTimecodeStyles = (3) as eTimecodeStyles;
pub const USER_TIMECODE_SECONDS_ONLY: eTimecodeStyles = (4) as eTimecodeStyles;
pub const USER_TIMECODE_SUBRIP: eTimecodeStyles = (100) as eTimecodeStyles;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eNdof_Flag = i32;
pub const NDOF_SHOW_GUIDE_ORBIT_AXIS: eNdof_Flag = ((1 << 0)) as eNdof_Flag;
pub const NDOF_FLY_HELICOPTER: eNdof_Flag = ((1 << 1)) as eNdof_Flag;
pub const NDOF_LOCK_HORIZON: eNdof_Flag = ((1 << 2)) as eNdof_Flag;
pub const NDOF_SHOULD_PAN: eNdof_Flag = ((1 << 3)) as eNdof_Flag;
pub const NDOF_SHOULD_ZOOM: eNdof_Flag = ((1 << 4)) as eNdof_Flag;
pub const NDOF_SHOULD_ROTATE: eNdof_Flag = ((1 << 5)) as eNdof_Flag;
pub const NDOF_SWAP_YZ_AXIS: eNdof_Flag = ((1 << 7)) as eNdof_Flag;
pub const NDOF_ROTX_INVERT_AXIS: eNdof_Flag = ((1 << 9)) as eNdof_Flag;
pub const NDOF_ROTY_INVERT_AXIS: eNdof_Flag = ((1 << 10)) as eNdof_Flag;
pub const NDOF_ROTZ_INVERT_AXIS: eNdof_Flag = ((1 << 11)) as eNdof_Flag;
pub const NDOF_PANX_INVERT_AXIS: eNdof_Flag = ((1 << 12)) as eNdof_Flag;
pub const NDOF_PANY_INVERT_AXIS: eNdof_Flag = ((1 << 13)) as eNdof_Flag;
pub const NDOF_PANZ_INVERT_AXIS: eNdof_Flag = ((1 << 14)) as eNdof_Flag;
pub const NDOF_TURNTABLE: eNdof_Flag = ((1 << 15)) as eNdof_Flag;
pub const NDOF_CAMERA_PAN_ZOOM: eNdof_Flag = ((1 << 16)) as eNdof_Flag;
pub const NDOF_ORBIT_CENTER_AUTO: eNdof_Flag = ((1 << 17)) as eNdof_Flag;
pub const NDOF_ORBIT_CENTER_SELECTED: eNdof_Flag = ((1 << 18)) as eNdof_Flag;
pub const NDOF_SHOW_GUIDE_ORBIT_CENTER: eNdof_Flag = ((1 << 19)) as eNdof_Flag;
pub const NDOF_FLY_SPEED_AUTO: eNdof_Flag = ((1 << 20)) as eNdof_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eNdof_Navigation_Mode = u8;
pub const NDOF_NAVIGATION_MODE_OBJECT: eNdof_Navigation_Mode = (0) as eNdof_Navigation_Mode;
pub const NDOF_NAVIGATION_MODE_FLY: eNdof_Navigation_Mode = (1) as eNdof_Navigation_Mode;
pub const NDOF_NAVIGATION_MODE_DRONE: eNdof_Navigation_Mode = (2) as eNdof_Navigation_Mode;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eMultiSample_Type = i16;
pub const USER_MULTISAMPLE_NONE: eMultiSample_Type = (0) as eMultiSample_Type;
pub const USER_MULTISAMPLE_2: eMultiSample_Type = (2) as eMultiSample_Type;
pub const USER_MULTISAMPLE_4: eMultiSample_Type = (4) as eMultiSample_Type;
pub const USER_MULTISAMPLE_8: eMultiSample_Type = (8) as eMultiSample_Type;
pub const USER_MULTISAMPLE_16: eMultiSample_Type = (16) as eMultiSample_Type;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eUserpref_VirtualPixel = i32;
pub const VIRTUAL_PIXEL_NATIVE: eUserpref_VirtualPixel = (0) as eUserpref_VirtualPixel;
pub const VIRTUAL_PIXEL_DOUBLE: eUserpref_VirtualPixel = (1) as eUserpref_VirtualPixel;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_FactorDisplay = u8;
pub const USER_FACTOR_AS_FACTOR: eUserpref_FactorDisplay = (0) as eUserpref_FactorDisplay;
pub const USER_FACTOR_AS_PERCENTAGE: eUserpref_FactorDisplay = (1) as eUserpref_FactorDisplay;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserpref_XrNavigationFlags = i16;
pub const USER_XR_NAV_SNAP_TURN: eUserpref_XrNavigationFlags = ((1 << 0)) as eUserpref_XrNavigationFlags;
pub const USER_XR_NAV_INVERT_ROTATION: eUserpref_XrNavigationFlags = ((1 << 1)) as eUserpref_XrNavigationFlags;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_RenderDisplayType = u8;
pub const USER_RENDER_DISPLAY_NONE: eUserpref_RenderDisplayType = (0) as eUserpref_RenderDisplayType;
pub const USER_RENDER_DISPLAY_SCREEN: eUserpref_RenderDisplayType = (1) as eUserpref_RenderDisplayType;
pub const USER_RENDER_DISPLAY_AREA: eUserpref_RenderDisplayType = (2) as eUserpref_RenderDisplayType;
pub const USER_RENDER_DISPLAY_WINDOW: eUserpref_RenderDisplayType = (3) as eUserpref_RenderDisplayType;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_TempSpaceDisplayType = u8;
pub const USER_TEMP_SPACE_DISPLAY_FULLSCREEN: eUserpref_TempSpaceDisplayType = (0) as eUserpref_TempSpaceDisplayType;
pub const USER_TEMP_SPACE_DISPLAY_WINDOW: eUserpref_TempSpaceDisplayType = (1) as eUserpref_TempSpaceDisplayType;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_EmulateMMBMod = u8;
pub const USER_EMU_MMB_MOD_ALT: eUserpref_EmulateMMBMod = (0) as eUserpref_EmulateMMBMod;
pub const USER_EMU_MMB_MOD_OSKEY: eUserpref_EmulateMMBMod = (1) as eUserpref_EmulateMMBMod;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_TrackpadScrollDir = u8;
pub const USER_TRACKPAD_SCROLL_DIR_TRADITIONAL: eUserpref_TrackpadScrollDir = (0) as eUserpref_TrackpadScrollDir;
pub const USER_TRACKPAD_SCROLL_DIR_NATURAL: eUserpref_TrackpadScrollDir = (1) as eUserpref_TrackpadScrollDir;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserpref_DiskCacheCompression = u8;
pub const USER_SEQ_DISK_CACHE_COMPRESSION_NONE: eUserpref_DiskCacheCompression = (0) as eUserpref_DiskCacheCompression;
pub const USER_SEQ_DISK_CACHE_COMPRESSION_LOW: eUserpref_DiskCacheCompression = (1) as eUserpref_DiskCacheCompression;
pub const USER_SEQ_DISK_CACHE_COMPRESSION_HIGH: eUserpref_DiskCacheCompression = (2) as eUserpref_DiskCacheCompression;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserpref_SeqProxySetup = i16;
pub const USER_SEQ_PROXY_SETUP_MANUAL: eUserpref_SeqProxySetup = (0) as eUserpref_SeqProxySetup;
pub const USER_SEQ_PROXY_SETUP_AUTOMATIC: eUserpref_SeqProxySetup = (1) as eUserpref_SeqProxySetup;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserpref_VideoDecodingDevice = i16;
pub const USER_VIDEO_DECODING_DEVICE_AUTOMATIC: eUserpref_VideoDecodingDevice = (0) as eUserpref_VideoDecodingDevice;
pub const USER_VIDEO_DECODING_DEVICE_VIDEOTOOLBOX: eUserpref_VideoDecodingDevice = (1) as eUserpref_VideoDecodingDevice;
pub const USER_VIDEO_DECODING_DEVICE_D3D11VA: eUserpref_VideoDecodingDevice = (2) as eUserpref_VideoDecodingDevice;
pub const USER_VIDEO_DECODING_DEVICE_CUDA: eUserpref_VideoDecodingDevice = (3) as eUserpref_VideoDecodingDevice;
pub const USER_VIDEO_DECODING_DEVICE_VULKAN: eUserpref_VideoDecodingDevice = (4) as eUserpref_VideoDecodingDevice;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eUserpref_SeqEditorFlags = i32;
pub const USER_SEQ_ED_UNUSED_0: eUserpref_SeqEditorFlags = ((1 << 0)) as eUserpref_SeqEditorFlags;
pub const USER_SEQ_ED_CONNECT_STRIPS_BY_DEFAULT: eUserpref_SeqEditorFlags = ((1 << 1)) as eUserpref_SeqEditorFlags;
pub const USER_SEQ_ED_CLAMP_STRIPS_BY_DEFAULT: eUserpref_SeqEditorFlags = ((1 << 2)) as eUserpref_SeqEditorFlags;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserpref_ShaderCompileMethod = i16;
pub const USER_SHADER_COMPILE_THREAD: eUserpref_ShaderCompileMethod = (0) as eUserpref_ShaderCompileMethod;
pub const USER_SHADER_COMPILE_SUBPROCESS: eUserpref_ShaderCompileMethod = (1) as eUserpref_ShaderCompileMethod;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eUserpref_Language = i16;
pub const ULANGUAGE_AUTO: eUserpref_Language = (0) as eUserpref_Language;
pub const ULANGUAGE_ENGLISH: eUserpref_Language = (1) as eUserpref_Language;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bAddon {
    pub next: *mut bAddon,
    pub prev: *mut bAddon,
    pub module: [u8; 128],
    pub prop: *mut IDProperty,
}
impl bAddon {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        module: dna_str(""),
        prop: core::ptr::null_mut(),
    };
}
impl Default for bAddon {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type ePathCompare_Flag = u8;
pub const USER_PATHCMP_GLOB: ePathCompare_Flag = ((1 << 0)) as ePathCompare_Flag;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bPathCompare {
    pub next: *mut bPathCompare,
    pub prev: *mut bPathCompare,
    pub path: [u8; 768],
    pub flag: ePathCompare_Flag,
    pub _pad0: [u8; 7],
}
impl bPathCompare {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        path: dna_str(""),
        flag: 0,
        _pad0: [0; 7],
    };
}
impl Default for bPathCompare {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserMenu_Type = u8;
pub const USER_MENU_TYPE_SEP: eUserMenu_Type = (1) as eUserMenu_Type;
pub const USER_MENU_TYPE_OPERATOR: eUserMenu_Type = (2) as eUserMenu_Type;
pub const USER_MENU_TYPE_MENU: eUserMenu_Type = (3) as eUserMenu_Type;
pub const USER_MENU_TYPE_PROP: eUserMenu_Type = (4) as eUserMenu_Type;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserMenu {
    pub next: *mut bUserMenu,
    pub prev: *mut bUserMenu,
    pub space_type: u8,
    pub _pad0: [u8; 7],
    pub context: [u8; 64],
    pub items: ListBase,
}
impl bUserMenu {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        space_type: 0,
        _pad0: [0; 7],
        context: dna_str(""),
        items: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
    };
}
impl Default for bUserMenu {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserMenuItem {
    pub next: *mut bUserMenuItem,
    pub prev: *mut bUserMenuItem,
    pub ui_name: [u8; 64],
    pub type_: eUserMenu_Type,
    pub _pad0: [u8; 7],
}
impl bUserMenuItem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        ui_name: dna_str(""),
        type_: 0,
        _pad0: [0; 7],
    };
}
impl Default for bUserMenuItem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserMenuItem_Op {
    pub item: bUserMenuItem,
    pub op_idname: [u8; 64],
    pub prop: *mut IDProperty,
    pub op_prop_enum: [u8; 64],
    pub opcontext: u8,
    pub _pad0: [u8; 7],
}
impl bUserMenuItem_Op {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        item: bUserMenuItem::DEFAULT_CONST,
        op_idname: dna_str(""),
        prop: core::ptr::null_mut(),
        op_prop_enum: dna_str(""),
        opcontext: 0,
        _pad0: [0; 7],
    };
}
impl Default for bUserMenuItem_Op {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserMenuItem_Menu {
    pub item: bUserMenuItem,
    pub mt_idname: [u8; 64],
}
impl bUserMenuItem_Menu {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        item: bUserMenuItem::DEFAULT_CONST,
        mt_idname: dna_str(""),
    };
}
impl Default for bUserMenuItem_Menu {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserMenuItem_Prop {
    pub item: bUserMenuItem,
    pub context_data_path: [u8; 256],
    pub prop_id: [u8; 64],
    pub prop_index: i32,
    pub _pad0: [u8; 4],
}
impl bUserMenuItem_Prop {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        item: bUserMenuItem::DEFAULT_CONST,
        context_data_path: dna_str(""),
        prop_id: dna_str(""),
        prop_index: 0,
        _pad0: [0; 4],
    };
}
impl Default for bUserMenuItem_Prop {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserAssetLibrary {
    pub next: *mut bUserAssetLibrary,
    pub prev: *mut bUserAssetLibrary,
    pub name: [u8; 64],
    pub dirpath: [u8; 1024],
    pub resolved_dirpath: [u8; 1024],
    pub remote_url: [u8; 1024],
    pub auth_token: *mut u8,
    pub uuid: bUUID,
    pub invalid_uuid: *mut u8,
    pub extension_id: [u8; 128],
    pub import_method: i16,
    pub flag: i16,
    pub _pad0: [u8; 4],
}
impl bUserAssetLibrary {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        dirpath: dna_str(""),
        resolved_dirpath: dna_str(""),
        remote_url: [0; 1024],
        auth_token: core::ptr::null_mut(),
        uuid: bUUID::DEFAULT_CONST,
        invalid_uuid: core::ptr::null_mut(),
        extension_id: dna_str(""),
        import_method: ASSET_IMPORT_PACK as i16,
        flag: ASSET_LIBRARY_RELATIVE_PATH as i16,
        _pad0: [0; 4],
    };
}
impl Default for bUserAssetLibrary {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserExtensionRepo_Flag = u8;
pub const USER_EXTENSION_REPO_FLAG_NO_CACHE: eUserExtensionRepo_Flag = (1 << 0) as eUserExtensionRepo_Flag;
pub const USER_EXTENSION_REPO_FLAG_DISABLED: eUserExtensionRepo_Flag = (1 << 1) as eUserExtensionRepo_Flag;
pub const USER_EXTENSION_REPO_FLAG_USE_CUSTOM_DIRECTORY: eUserExtensionRepo_Flag = (1 << 2) as eUserExtensionRepo_Flag;
pub const USER_EXTENSION_REPO_FLAG_USE_REMOTE_URL: eUserExtensionRepo_Flag = (1 << 3) as eUserExtensionRepo_Flag;
pub const USER_EXTENSION_REPO_FLAG_SYNC_ON_STARTUP: eUserExtensionRepo_Flag = (1 << 4) as eUserExtensionRepo_Flag;
pub const USER_EXTENSION_REPO_FLAG_USE_ACCESS_TOKEN: eUserExtensionRepo_Flag = (1 << 5) as eUserExtensionRepo_Flag;
pub const USER_EXTENSION_REPO_FLAG_ASSET_LIBRARIES_COLLAPSED: eUserExtensionRepo_Flag = (1 << 6) as eUserExtensionRepo_Flag;
pub const USER_EXTENSION_REPO_FLAG_USE_ACCESS_TOKEN_ASSET_LIBRARIES: eUserExtensionRepo_Flag = (1 << 7) as eUserExtensionRepo_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserExtensionRepo_Source = u8;
pub const USER_EXTENSION_REPO_SOURCE_USER: eUserExtensionRepo_Source = (0) as eUserExtensionRepo_Source;
pub const USER_EXTENSION_REPO_SOURCE_SYSTEM: eUserExtensionRepo_Source = (1) as eUserExtensionRepo_Source;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserExtensionRepo {
    pub next: *mut bUserExtensionRepo,
    pub prev: *mut bUserExtensionRepo,
    pub name: [u8; 64],
    pub module: [u8; 48],
    pub access_token: *mut u8,
    pub custom_dirpath: [u8; 1024],
    pub remote_url: [u8; 1024],
    pub flag: eUserExtensionRepo_Flag,
    pub source: eUserExtensionRepo_Source,
    pub _pad0: [u8; 6],
}
impl bUserExtensionRepo {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        module: dna_str(""),
        access_token: core::ptr::null_mut(),
        custom_dirpath: dna_str(""),
        remote_url: dna_str(""),
        flag: 0,
        source: 0,
        _pad0: [0; 6],
    };
}
impl Default for bUserExtensionRepo {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidLight {
    pub flag: i32,
    pub smooth: f32,
    pub col: [f32; 4],
    pub spec: [f32; 4],
    pub vec: [f32; 4],
}
impl SolidLight {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: 0,
        smooth: 0.0,
        col: [0.8f32, 0.8f32, 0.8f32, 0.0f32],
        spec: [0.8f32, 0.8f32, 0.8f32, 0.0f32],
        vec: [0.0f32, 0.0f32, 1.0f32, 0.0f32],
    };
}
impl Default for SolidLight {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkNavigation {
    pub mouse_speed: f32,
    pub walk_speed: f32,
    pub walk_speed_factor: f32,
    pub view_height: f32,
    pub jump_height: f32,
    pub teleport_time: f32,
    pub flag: eWalkNavigation_Flag,
    pub _pad0: [u8; 6],
}
impl WalkNavigation {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        mouse_speed: 1.0,
        walk_speed: 2.5,
        walk_speed_factor: 5.0,
        view_height: 1.6,
        jump_height: 0.4,
        teleport_time: 0.2,
        flag: 0,
        _pad0: [0; 6],
    };
}
impl Default for WalkNavigation {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrNavigation {
    pub vignette_intensity: f32,
    pub turn_speed: f32,
    pub turn_amount: f32,
    pub flag: eUserpref_XrNavigationFlags,
    pub _pad0: [u8; 2],
}
impl XrNavigation {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        vignette_intensity: 70.0,
        turn_speed: ((60 as f64) * (core::f64::consts::PI / 180.0)) as f32,
        turn_amount: ((30 as f64) * (core::f64::consts::PI / 180.0)) as f32,
        flag: USER_XR_NAV_SNAP_TURN,
        _pad0: [0; 2],
    };
}
impl Default for XrNavigation {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserDef_Runtime {
    pub is_dirty: u8,
    pub _pad0: [u8; 7],
}
impl UserDef_Runtime {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        is_dirty: 0,
        _pad0: [0; 7],
    };
}
impl Default for UserDef_Runtime {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserPref_Section = u8;
pub const USER_SECTION_INTERFACE: eUserPref_Section = (0) as eUserPref_Section;
pub const USER_SECTION_EDITING: eUserPref_Section = (1) as eUserPref_Section;
pub const USER_SECTION_SAVE_LOAD: eUserPref_Section = (2) as eUserPref_Section;
pub const USER_SECTION_SYSTEM: eUserPref_Section = (3) as eUserPref_Section;
pub const USER_SECTION_THEME: eUserPref_Section = (4) as eUserPref_Section;
pub const USER_SECTION_INPUT: eUserPref_Section = (5) as eUserPref_Section;
pub const USER_SECTION_ADDONS: eUserPref_Section = (6) as eUserPref_Section;
pub const USER_SECTION_LIGHT: eUserPref_Section = (7) as eUserPref_Section;
pub const USER_SECTION_KEYMAP: eUserPref_Section = (8) as eUserPref_Section;
pub const USER_SECTION_WORKSPACE_CONFIG: eUserPref_Section = (9) as eUserPref_Section;
pub const USER_SECTION_WORKSPACE_ADDONS: eUserPref_Section = (10) as eUserPref_Section;
pub const USER_SECTION_WORKSPACE_KEYMAPS: eUserPref_Section = (11) as eUserPref_Section;
pub const USER_SECTION_VIEWPORT: eUserPref_Section = (12) as eUserPref_Section;
pub const USER_SECTION_ANIMATION: eUserPref_Section = (13) as eUserPref_Section;
pub const USER_SECTION_NAVIGATION: eUserPref_Section = (14) as eUserPref_Section;
pub const USER_SECTION_FILE_PATHS: eUserPref_Section = (15) as eUserPref_Section;
pub const USER_SECTION_EXPERIMENTAL: eUserPref_Section = (16) as eUserPref_Section;
pub const USER_SECTION_EXTENSIONS: eUserPref_Section = (17) as eUserPref_Section;
pub const USER_SECTION_DEVELOPER_TOOLS: eUserPref_Section = (18) as eUserPref_Section;
pub const USER_SECTION_ASSETS: eUserPref_Section = (19) as eUserPref_Section;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eUserPref_SpaceData_Flag = u8;
pub const USER_SPACEDATA_INPUT_HIDE_UI_KEYCONFIG: eUserPref_SpaceData_Flag = ((1 << 0)) as eUserPref_SpaceData_Flag;
pub const USER_SPACEDATA_ADDONS_SHOW_ONLY_ENABLED: eUserPref_SpaceData_Flag = ((1 << 1)) as eUserPref_SpaceData_Flag;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserDef_SpaceData {
    pub section_active: eUserPref_Section,
    pub flag: eUserPref_SpaceData_Flag,
    pub _pad0: [u8; 6],
}
impl UserDef_SpaceData {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        section_active: USER_SECTION_INTERFACE,
        flag: 0,
        _pad0: [0; 6],
    };
}
impl Default for UserDef_SpaceData {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserDef_FileSpaceData {
    pub display_type: eFileDisplayType,
    pub sort_type: eFileSortType,
    pub thumbnail_size: i32,
    pub details_flags: eFileDetails,
    pub _pad: [u8; 5],
    pub flag: eFileSel_Params_Flag,
    pub filter_id: u64,
}
impl UserDef_FileSpaceData {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        display_type: FILE_VERTICALDISPLAY,
        sort_type: FILE_SORT_ALPHA,
        thumbnail_size: 96,
        details_flags: FILE_DETAILS_SIZE |
                               FILE_DETAILS_DATETIME,
        _pad: [0; 5],
        flag: FILE_HIDE_DOT,
        filter_id: FILTER_ID_ALL,
    };
}
impl Default for UserDef_FileSpaceData {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserDef_TempWinBounds {
    pub file: rctf,
    pub userpref: rctf,
    pub image: rctf,
    pub graph: rctf,
    pub info: rctf,
    pub project: rctf,
    pub outliner: rctf,
}
impl UserDef_TempWinBounds {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        file: rctf { xmin: 100.0, xmax: 1160.0, ymin: 350.0, ymax: 950.0 },
        userpref: rctf { xmin: 100.0, xmax: 940.0, ymin: 350.0, ymax: 900.0 },
        image: rctf { xmin: 50.0, xmax: 1360.0, ymin: 50.0, ymax: 830.0 },
        graph: rctf { xmin: 50.0, xmax: 950.0, ymin: 200.0, ymax: 780.0 },
        info: rctf { xmin: 100.0, xmax: 1000.0, ymin: 300.0, ymax: 880.0 },
        project: rctf { xmin: 100.0, xmax: 800.0, ymin: 500.0, ymax: 850.0 },
        outliner: rctf { xmin: 100.0, xmax: 550.0, ymin: 350.0, ymax: 800.0 },
    };
}
impl Default for UserDef_TempWinBounds {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserDef_Experimental {
    pub use_undo_legacy: u8,
    pub no_override_auto_resync: u8,
    pub use_cycles_debug: u8,
    pub use_eevee_debug: u8,
    pub show_asset_debug_info: u8,
    pub no_asset_indexing: u8,
    pub use_viewport_debug: u8,
    pub use_all_linked_data_direct: u8,
    pub use_extensions_debug: u8,
    pub use_recompute_usercount_on_save_debug: u8,
    pub write_legacy_blend_file_format: u8,
    pub no_data_block_packing: u8,
    pub use_paint_debug: u8,
    pub use_video_decoding_debug: u8,
    pub SANITIZE_AFTER_HERE: u8,
    pub use_new_curves_tools: u8,
    pub use_extended_asset_browser: u8,
    pub use_3d_texture_paint: u8,
    pub use_shader_node_previews: u8,
    pub use_new_animfilter: u8,
    pub use_remote_asset_libraries: u8,
    pub use_dynamic_overrides: u8,
    pub use_new_datablock_id_selector: u8,
    pub _pad: [u8; 1],
}
impl UserDef_Experimental {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        use_undo_legacy: 0,
        no_override_auto_resync: 0,
        use_cycles_debug: 0,
        use_eevee_debug: 0,
        show_asset_debug_info: 0,
        no_asset_indexing: 0,
        use_viewport_debug: 0,
        use_all_linked_data_direct: 0,
        use_extensions_debug: 0,
        use_recompute_usercount_on_save_debug: 0,
        write_legacy_blend_file_format: 0,
        no_data_block_packing: 0,
        use_paint_debug: 0,
        use_video_decoding_debug: 0,
        SANITIZE_AFTER_HERE: 0,
        use_new_curves_tools: 0,
        use_extended_asset_browser: 0,
        use_3d_texture_paint: 0,
        use_shader_node_previews: 0,
        use_new_animfilter: 0,
        use_remote_asset_libraries: 1,
        use_dynamic_overrides: 0,
        use_new_datablock_id_selector: 0,
        _pad: [0; 1],
    };
}
impl Default for UserDef_Experimental {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserScriptDirectory {
    pub next: *mut bUserScriptDirectory,
    pub prev: *mut bUserScriptDirectory,
    pub name: [u8; 64],
    pub dir_path: [u8; 768],
}
impl bUserScriptDirectory {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        dir_path: dna_str(""),
    };
}
impl Default for bUserScriptDirectory {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bUserAssetShelfSettings {
    pub next: *mut bUserAssetShelfSettings,
    pub prev: *mut bUserAssetShelfSettings,
    pub shelf_idname: [u8; 64],
    pub enabled_catalog_paths: ListBase,
}
impl bUserAssetShelfSettings {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        shelf_idname: dna_str(""),
        enabled_catalog_paths: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
    };
}
impl Default for bUserAssetShelfSettings {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserDef {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub flag: eUserPref_Flag,
    pub dupflag: u32,
    pub pref_flag: eUserPref_PrefFlag,
    pub savetime: u8,
    pub mouse_emulate_3_button_modifier: eUserpref_EmulateMMBMod,
    pub trackpad_scroll_direction: eUserpref_TrackpadScrollDir,
    pub tempdir: [u8; 768],
    pub fontdir: [u8; 768],
    pub renderdir: [u8; 1024],
    pub render_cachedir: [u8; 768],
    pub textudir: [u8; 768],
    pub texture_cachedir: [u8; 768],
    pub pythondir_legacy: [u8; 768],
    pub sounddir: [u8; 768],
    pub i18ndir: [u8; 768],
    pub image_editor: [u8; 1024],
    pub text_editor: [u8; 1024],
    pub text_editor_args: [u8; 256],
    pub anim_player: [u8; 1024],
    pub anim_player_preset: i32,
    pub v2d_min_gridsize: i16,
    pub timecode_style: eTimecodeStyles,
    pub versions: i16,
    pub dbl_click_time: i16,
    pub asset_access: AssetAccess,
    pub _pad0: u8,
    pub border_width: u8,
    pub mini_axis_type: eUserpref_MiniAxisType,
    pub uiflag: eUserpref_UI_Flag,
    pub uiflag2: eUserpref_UI_Flag2,
    pub gpu_flag: eUserpref_GPU_Flag,
    pub date_format: u8,
    pub time_format: u8,
    pub _pad8: [u8; 4],
    pub app_flag: eUserpref_APP_Flag,
    pub viewzoom: eViewZoom_Style,
    pub language: eUserpref_Language,
    pub mixbufsize: i32,
    pub audiodevice: i32,
    pub audiorate: i32,
    pub audioformat: i32,
    pub audiochannels: i32,
    pub ui_scale: f32,
    pub ui_line_width: i32,
    pub dpi: i32,
    pub scale_factor: f32,
    pub inv_scale_factor: f32,
    pub pixelsize: f32,
    pub virtual_pixel: eUserpref_VirtualPixel,
    pub scrollback: i32,
    pub node_margin: u8,
    pub node_preview_res: u8,
    pub transopts: eUserpref_Translation_Flags,
    pub menuthreshold1: i16,
    pub menuthreshold2: i16,
    pub app_template: [u8; 64],
    pub themes: ListBase,
    pub uifonts: ListBase,
    pub uistyles: ListBase,
    pub user_keymaps: ListBase,
    pub user_keyconfig_prefs: ListBase,
    pub addons: ListBase,
    pub autoexec_paths: ListBase,
    pub script_directories: ListBase,
    pub user_menus: ListBase,
    pub asset_libraries: ListBase,
    pub extension_repos: ListBase,
    pub asset_shelves_settings: ListBase,
    pub keyconfigstr: [u8; 64],
    pub active_extension_repo: i16,
    pub extension_flag: eUserPref_ExtensionFlag,
    pub network_timeout: u8,
    pub network_connection_limit: u8,
    pub _pad2: [u8; 1],
    pub active_asset_library: i16,
    pub asset_flag: eUserPref_AssetFlag,
    pub _pad14: [u8; 1],
    pub undosteps: i16,
    pub undomemory: i32,
    pub gpu_viewport_quality: f32,
    pub gp_manhattandist: i16,
    pub gp_euclideandist: i16,
    pub gp_eraser: i16,
    pub gp_settings: eGP_UserdefSettings,
    pub _pad13: [u8; 4],
    pub light_param: [SolidLight; 4],
    pub light_ambient: [f32; 3],
    pub gizmo_flag: eUserpref_Gizmo_Flag,
    pub gizmo_size: u8,
    pub gizmo_size_navigate_v3d: u8,
    pub noodle_curving: u8,
    pub _pad3: [u8; 4],
    pub edit_studio_light: i16,
    pub lookdev_sphere_size: i16,
    pub vbotimeout: i16,
    pub vbocollectrate: i16,
    pub textimeout: i16,
    pub texcollectrate: i16,
    pub memcachelimit: i32,
    pub nodes_stack_limit: i32,
    pub prefetchframes: i32,
    pub pad_rot_angle: f32,
    pub rvisize: i16,
    pub rvibright: i16,
    pub recent_files: i16,
    pub smooth_viewtx: i16,
    pub glreslimit: i16,
    pub color_picker_type: eColorPicker_Types,
    pub auto_smoothing_new: eFCurve_Smoothing,
    pub ipo_new: eBezTriple_Interpolation,
    pub keyhandles_new: eBezTriple_Handle,
    pub _pad11: [u8; 4],
    pub view_frame_type: eZoomFrame_Mode,
    pub view_frame_keyframes: i32,
    pub view_frame_seconds: f32,
    pub gpu_preferred_index: i32,
    pub gpu_preferred_vendor_id: u32,
    pub gpu_preferred_device_id: u32,
    pub gpu_shader_workers: i16,
    pub shader_compilation_method: eUserpref_ShaderCompileMethod,
    pub _pad16: [u8; 2],
    pub gpu_backend: eUserPref_GPUBackendType,
    pub playback_fps_samples: i16,
    pub widget_unit: i16,
    pub anisotropic_filter: i16,
    pub tablet_api: eUserpref_TabletAPI,
    pub pressure_threshold_max: f32,
    pub pressure_softness: f32,
    pub tablet_flag: eUserPref_Tablet_Flags,
    pub ndof_translation_sensitivity: f32,
    pub ndof_rotation_sensitivity: f32,
    pub ndof_deadzone: f32,
    pub ndof_flag: eNdof_Flag,
    pub ndof_navigation_mode: eNdof_Navigation_Mode,
    pub _pad17: [u8; 3],
    pub glalphaclip: f32,
    pub autokey_mode: eAutokey_Mode,
    pub keying_flag: eKeying_Flag,
    pub key_insert_channels: eKeyInsertChannels,
    pub _pad15: [u8; 2],
    pub animation_flag: eUserpref_Anim_Flags,
    pub text_render: eText_Draw_Options,
    pub navigation_mode: eViewNavigation_Method,
    pub view_rotate_sensitivity_turntable: f32,
    pub view_rotate_sensitivity_trackball: f32,
    pub coba_weight: ColorBand,
    pub sculpt_paint_overlay_col: [f32; 3],
    pub gpencil_new_layer_col: [f32; 4],
    pub drag_threshold_mouse: u8,
    pub drag_threshold_tablet: u8,
    pub drag_threshold: u8,
    pub move_threshold: u8,
    pub font_path_ui: [u8; 1024],
    pub font_path_ui_mono: [u8; 1024],
    pub compute_device_type: i32,
    pub fcu_inactive_alpha: f32,
    pub pie_tap_timeout: i16,
    pub pie_initial_timeout: i16,
    pub pie_animation_timeout: i16,
    pub pie_menu_confirm: i16,
    pub pie_menu_radius: i16,
    pub pie_menu_threshold: i16,
    pub sequencer_editor_flag: eUserpref_SeqEditorFlags,
    pub factor_display_type: eUserpref_FactorDisplay,
    pub viewport_aa: u8,
    pub render_display_type: eUserpref_RenderDisplayType,
    pub filebrowser_display_type: eUserpref_TempSpaceDisplayType,
    pub preferences_display_type: eUserpref_TempSpaceDisplayType,
    pub _pad18: [u8; 3],
    pub sequencer_default_strip_length: f32,
    pub sequencer_proxy_setup: eUserpref_SeqProxySetup,
    pub video_decoding_device: eUserpref_VideoDecodingDevice,
    pub collection_instance_empty_size: f32,
    pub text_flag: eTextEdit_Flags,
    pub save_modified_images: eUserpref_Save_Modified_Images,
    pub file_preview_type: eUserpref_File_Preview_Type,
    pub statusbar_flag: eUserpref_StatusBar_Flag,
    pub walk_navigation: WalkNavigation,
    pub xr_navigation: XrNavigation,
    pub space_data: UserDef_SpaceData,
    pub file_space_data: UserDef_FileSpaceData,
    pub stored_bounds: UserDef_TempWinBounds,
    pub experimental: UserDef_Experimental,
    pub runtime: UserDef_Runtime,
}
impl UserDef {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        versionfile: 0,
        subversionfile: 0,
        flag: USER_AUTOSAVE | USER_TOOLTIPS | USER_RELPATHS | USER_RELEASECONFIRM |
                        USER_SCRIPT_AUTOEXEC_DISABLE | USER_NONEGFRAMES | USER_FILECOMPRESS |
                        USER_HIDE_DOT_DATABLOCK,
        dupflag: (USER_DUP_MESH | USER_DUP_CURVE | USER_DUP_SURF | USER_DUP_LATTICE |
                         USER_DUP_FONT | USER_DUP_MBALL | USER_DUP_LAMP | USER_DUP_ARM |
                         USER_DUP_CAMERA | USER_DUP_SPEAKER | USER_DUP_ACT | USER_DUP_LIGHTPROBE |
                         USER_DUP_GPENCIL | USER_DUP_CURVES | USER_DUP_POINTCLOUD) as u32,
        pref_flag: USER_PREF_FLAG_SAVE | USER_PREF_FLAG_PROJECT_SAVE,
        savetime: 2,
        mouse_emulate_3_button_modifier: 0,
        trackpad_scroll_direction: 0,
        tempdir: dna_str(""),
        fontdir: dna_str("//"),
        renderdir: dna_str("//"),
        render_cachedir: dna_str(""),
        textudir: dna_str("//"),
        texture_cachedir: dna_str(""),
        pythondir_legacy: dna_str(""),
        sounddir: dna_str("//"),
        i18ndir: dna_str(""),
        image_editor: dna_str(""),
        text_editor: dna_str(""),
        text_editor_args: dna_str(""),
        anim_player: dna_str(""),
        anim_player_preset: 0,
        v2d_min_gridsize: 45,
        timecode_style: USER_TIMECODE_MINIMAL,
        versions: 1,
        dbl_click_time: 350,
        asset_access: ASSET_ACCESS_ONLINE_AND_OFFLINE,
        _pad0: 0,
        border_width: 2,
        mini_axis_type: USER_MINI_AXIS_TYPE_GIZMO,
        uiflag: USER_FILTERFILEEXTS | USER_DRAWVIEWINFO | USER_PLAINMENUS |
                             USER_LOCK_CURSOR_ADJUST | USER_DEPTH_CURSOR | USER_AUTOPERSP |
                             USER_NODE_AUTO_OFFSET | USER_GLOBALUNDO | USER_SHOW_GIZMO_NAVIGATE |
                             USER_SHOW_VIEWPORTNAME | USER_SHOW_FPS | USER_CONTINUOUS_MOUSE |
                             USER_SAVE_PROMPT,
        uiflag2: USER_REGION_OVERLAP,
        gpu_flag: USER_GPU_FLAG_OVERLAY_SMOOTH_WIRE |
                                USER_GPU_FLAG_SUBDIVISION_EVALUATION,
        date_format: 0,
        time_format: 0,
        _pad8: [0; 4],
        app_flag: 0,
        viewzoom: USER_ZOOM_DOLLY,
        language: ULANGUAGE_ENGLISH,
        mixbufsize: 2048,
        audiodevice: 0,
        audiorate: 48000,
        audioformat: 0x24,
        audiochannels: 2,
        ui_scale: 1.0,
        ui_line_width: 0,
        dpi: 0,
        scale_factor: 0.0,
        inv_scale_factor: 0.0,
        pixelsize: 1.0,
        virtual_pixel: 0,
        scrollback: 256,
        node_margin: 40,
        node_preview_res: 120,
        transopts: USER_TR_TOOLTIPS | USER_TR_IFACE | USER_TR_REPORTS |
                                          USER_TR_NEWDATANAME,
        menuthreshold1: 5,
        menuthreshold2: 2,
        app_template: dna_str(""),
        themes: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        uifonts: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        uistyles: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        user_keymaps: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        user_keyconfig_prefs: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        addons: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        autoexec_paths: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        script_directories: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        user_menus: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        asset_libraries: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        extension_repos: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        asset_shelves_settings: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        keyconfigstr: dna_str("Blender"),
        active_extension_repo: 0,
        extension_flag: 0,
        network_timeout: 10,
        network_connection_limit: 5,
        _pad2: [0; 1],
        active_asset_library: 0,
        asset_flag: USER_ASSETS_USE_ONLINE_ESSENTIALS,
        _pad14: [0; 1],
        undosteps: 32,
        undomemory: 0,
        gpu_viewport_quality: 0.0,
        gp_manhattandist: 1,
        gp_euclideandist: 2,
        gp_eraser: 25,
        gp_settings: 0,
        _pad13: [0; 4],
        light_param: [SolidLight::DEFAULT_CONST; 4],
        light_ambient: [0.0; 3],
        gizmo_flag: USER_GIZMO_DRAW,
        gizmo_size: 75,
        gizmo_size_navigate_v3d: 80,
        noodle_curving: 4,
        _pad3: [0; 4],
        edit_studio_light: 0,
        lookdev_sphere_size: 150,
        vbotimeout: 120,
        vbocollectrate: 60,
        textimeout: 120,
        texcollectrate: 60,
        memcachelimit: 4096,
        nodes_stack_limit: 100,
        prefetchframes: 0,
        pad_rot_angle: 15.0,
        rvisize: 25,
        rvibright: 8,
        recent_files: 200,
        smooth_viewtx: 200,
        glreslimit: 0,
        color_picker_type: USER_CP_CIRCLE_HSV,
        auto_smoothing_new: FCURVE_SMOOTH_CONT_ACCEL,
        ipo_new: BEZT_IPO_BEZ,
        keyhandles_new: HD_AUTO_ANIM,
        _pad11: [0; 4],
        view_frame_type: ZOOM_FRAME_MODE_KEEP_RANGE,
        view_frame_keyframes: 1,
        view_frame_seconds: 0.0,
        gpu_preferred_index: 0,
        gpu_preferred_vendor_id: 0,
        gpu_preferred_device_id: 0,
        gpu_shader_workers: 0,
        shader_compilation_method: USER_SHADER_COMPILE_THREAD,
        _pad16: [0; 2],
        gpu_backend: USER_GPU_BACKEND_DEFAULT,
        playback_fps_samples: 8,
        widget_unit: 0,
        anisotropic_filter: 2,
        tablet_api: USER_TABLET_AUTOMATIC,
        pressure_threshold_max: 1.0,
        pressure_softness: 0.0,
        tablet_flag: 0,
        ndof_translation_sensitivity: 4.0,
        ndof_rotation_sensitivity: 4.0,
        ndof_deadzone: 0.0,
        ndof_flag: NDOF_SHOW_GUIDE_ORBIT_CENTER | NDOF_ORBIT_CENTER_AUTO |
                         NDOF_LOCK_HORIZON | NDOF_SHOULD_PAN | NDOF_SHOULD_ZOOM |
                         NDOF_SHOULD_ROTATE | NDOF_CAMERA_PAN_ZOOM,
        ndof_navigation_mode: 0,
        _pad17: [0; 3],
        glalphaclip: 0.004,
        autokey_mode: AUTOKEY_MODE_NORMAL & !AUTOKEY_ON,
        keying_flag: KEYING_FLAG_XYZ2RGB | AUTOKEY_FLAG_INSERTNEEDED |
                             AUTOKEY_FLAG_INSERTAVAILABLE,
        key_insert_channels: USER_ANIM_KEY_CHANNEL_LOCATION |
                                           USER_ANIM_KEY_CHANNEL_ROTATION |
                                           USER_ANIM_KEY_CHANNEL_SCALE |
                                           USER_ANIM_KEY_CHANNEL_CUSTOM_PROPERTIES,
        _pad15: [0; 2],
        animation_flag: USER_ANIM_HIGH_QUALITY_DRAWING,
        text_render: 0,
        navigation_mode: VIEW_NAVIGATION_WALK,
        view_rotate_sensitivity_turntable: ((0.4 as f64) * (core::f64::consts::PI / 180.0)) as f32,
        view_rotate_sensitivity_trackball: 1.0,
        coba_weight: ColorBand::DEFAULT_CONST,
        sculpt_paint_overlay_col: [0.0, 0.0, 0.0],
        gpencil_new_layer_col: [0.38, 0.61, 0.78, 0.9],
        drag_threshold_mouse: 3,
        drag_threshold_tablet: 10,
        drag_threshold: 30,
        move_threshold: 2,
        font_path_ui: dna_str(""),
        font_path_ui_mono: dna_str(""),
        compute_device_type: 0,
        fcu_inactive_alpha: 0.25,
        pie_tap_timeout: 20,
        pie_initial_timeout: 0,
        pie_animation_timeout: 6,
        pie_menu_confirm: 0,
        pie_menu_radius: 100,
        pie_menu_threshold: 12,
        sequencer_editor_flag: USER_SEQ_ED_CONNECT_STRIPS_BY_DEFAULT,
        factor_display_type: USER_FACTOR_AS_FACTOR,
        viewport_aa: 8,
        render_display_type: USER_RENDER_DISPLAY_WINDOW,
        filebrowser_display_type: USER_TEMP_SPACE_DISPLAY_WINDOW,
        preferences_display_type: USER_TEMP_SPACE_DISPLAY_WINDOW,
        _pad18: [0; 3],
        sequencer_default_strip_length: 1.0,
        sequencer_proxy_setup: USER_SEQ_PROXY_SETUP_AUTOMATIC,
        video_decoding_device: USER_VIDEO_DECODING_DEVICE_AUTOMATIC,
        collection_instance_empty_size: 1.0,
        text_flag: 0,
        save_modified_images: USER_SAVE_MODIFIED_IMAGES_ASK,
        file_preview_type: USER_FILE_PREVIEW_AUTO,
        statusbar_flag: STATUSBAR_SHOW_VERSION | STATUSBAR_SHOW_EXTENSIONS_UPDATES,
        walk_navigation: WalkNavigation::DEFAULT_CONST,
        xr_navigation: XrNavigation::DEFAULT_CONST,
        space_data: UserDef_SpaceData::DEFAULT_CONST,
        file_space_data: UserDef_FileSpaceData::DEFAULT_CONST,
        stored_bounds: UserDef_TempWinBounds::DEFAULT_CONST,
        experimental: UserDef_Experimental::DEFAULT_CONST,
        runtime: UserDef_Runtime::DEFAULT_CONST,
    };
}
impl Default for UserDef {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// The global user preferences (original extern declaration).
/// Wrapped in UnsafeCell because UserDef holds raw pointers; access
/// follows the same single-threaded UI convention as the original.
pub struct UserDefGlobal(pub core::cell::UnsafeCell<UserDef>);
// SAFETY: mirrors the original global; callers must uphold its
// single-threaded UI access convention, as in C++.
unsafe impl Sync for UserDefGlobal {}
pub static U: UserDefGlobal = UserDefGlobal(core::cell::UnsafeCell::new(UserDef::DEFAULT_CONST));


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = NDOF_PIXELS_PER_SECOND;
        assert_eq!(USER_AUTOSAVE, ((1 << 0)) as eUserPref_Flag);
        assert_eq!(USER_FLAG_NUMINPUT_ADVANCED, ((1 << 1)) as eUserPref_Flag);
        assert_eq!(USER_FLAG_RECENT_SEARCHES_DISABLE, ((1 << 2)) as eUserPref_Flag);
        assert_eq!(USER_MENU_CLOSE_LEAVE, ((1 << 3)) as eUserPref_Flag);
        assert_eq!(USER_FLAG_UNUSED_4, ((1 << 4)) as eUserPref_Flag);
        assert_eq!(USER_TRACKBALL, ((1 << 5)) as eUserPref_Flag);
        assert_eq!(USER_FLAG_UNUSED_6, ((1 << 6)) as eUserPref_Flag);
        assert_eq!(USER_FLAG_UNUSED_7, ((1 << 7)) as eUserPref_Flag);
        assert_eq!(USER_MAT_ON_OB, ((1 << 8)) as eUserPref_Flag);
        assert_eq!(USER_INTERNET_ALLOW, ((1 << 9)) as eUserPref_Flag);
        assert_eq!(USER_DEVELOPER_UI, ((1 << 10)) as eUserPref_Flag);
        assert_eq!(USER_TOOLTIPS, ((1 << 11)) as eUserPref_Flag);
        assert_eq!(USER_TWOBUTTONMOUSE, ((1 << 12)) as eUserPref_Flag);
        assert_eq!(USER_NONUMPAD, ((1 << 13)) as eUserPref_Flag);
        assert_eq!(USER_ADD_CURSORALIGNED, ((1 << 14)) as eUserPref_Flag);
        assert_eq!(USER_FILECOMPRESS, ((1 << 15)) as eUserPref_Flag);
        assert_eq!(USER_FLAG_UNUSED_5, ((1 << 16)) as eUserPref_Flag);
        assert_eq!(USER_CUSTOM_RANGE, ((1 << 17)) as eUserPref_Flag);
        assert_eq!(USER_ADD_EDITMODE, ((1 << 18)) as eUserPref_Flag);
        assert_eq!(USER_ADD_VIEWALIGNED, ((1 << 19)) as eUserPref_Flag);
        assert_eq!(USER_RELPATHS, ((1 << 20)) as eUserPref_Flag);
        assert_eq!(USER_RELEASECONFIRM, ((1 << 21)) as eUserPref_Flag);
        assert_eq!(USER_SCRIPT_AUTOEXEC_DISABLE, ((1 << 22)) as eUserPref_Flag);
        assert_eq!(USER_FILENOUI, ((1 << 23)) as eUserPref_Flag);
        assert_eq!(USER_NONEGFRAMES, ((1 << 24)) as eUserPref_Flag);
        assert_eq!(USER_TXT_TABSTOSPACES_DISABLE, ((1 << 25)) as eUserPref_Flag);
        assert_eq!(USER_TOOLTIPS_PYTHON, ((1 << 26)) as eUserPref_Flag);
        assert_eq!(USER_FLAG_UNUSED_27, ((1 << 27)) as eUserPref_Flag);
        assert_eq!(USER_HIDE_DOT_DATABLOCK, ((1 << 28)) as eUserPref_Flag);
        let _: eUserPref_Flag = Default::default();
        assert_eq!(USER_ASSETS_USE_ONLINE_ESSENTIALS, (1 << 0) as eUserPref_AssetFlag);
        let _: eUserPref_AssetFlag = Default::default();
        assert_eq!(USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED, (1 << 0) as eUserPref_ExtensionFlag);
        let _: eUserPref_ExtensionFlag = Default::default();
        assert_eq!(USER_FILE_PREVIEW_NONE, (0) as eUserpref_File_Preview_Type);
        let _: eUserpref_File_Preview_Type = Default::default();
        assert_eq!(USER_SAVE_MODIFIED_IMAGES_ASK, (0) as eUserpref_Save_Modified_Images);
        let _: eUserpref_Save_Modified_Images = Default::default();
        assert_eq!(USER_PREF_FLAG_SAVE, ((1 << 0)) as eUserPref_PrefFlag);
        assert_eq!(USER_PREF_FLAG_PROJECT_SAVE, ((1 << 1)) as eUserPref_PrefFlag);
        assert_eq!(USER_PREF_FLAG_PROJECT_REMEMBER, ((1 << 2)) as eUserPref_PrefFlag);
        let _: eUserPref_PrefFlag = Default::default();
        assert_eq!(USER_ZOOM_CONTINUE, (0) as eViewZoom_Style);
        assert_eq!(USER_ZOOM_SCALE, (1) as eViewZoom_Style);
        assert_eq!(USER_ZOOM_DOLLY, (2) as eViewZoom_Style);
        let _: eViewZoom_Style = Default::default();
        assert_eq!(VIEW_NAVIGATION_WALK, (0) as eViewNavigation_Method);
        assert_eq!(VIEW_NAVIGATION_FLY, (1) as eViewNavigation_Method);
        let _: eViewNavigation_Method = Default::default();
        assert_eq!(USER_MINI_AXIS_TYPE_GIZMO, (0) as eUserpref_MiniAxisType);
        assert_eq!(USER_MINI_AXIS_TYPE_MINIMAL, (1) as eUserpref_MiniAxisType);
        assert_eq!(USER_MINI_AXIS_TYPE_NONE, (2) as eUserpref_MiniAxisType);
        let _: eUserpref_MiniAxisType = Default::default();
        assert_eq!(USER_WALK_GRAVITY, ((1 << 0)) as eWalkNavigation_Flag);
        assert_eq!(USER_WALK_MOUSE_REVERSE, ((1 << 1)) as eWalkNavigation_Flag);
        let _: eWalkNavigation_Flag = Default::default();
        assert_eq!(USER_NO_MULTITOUCH_GESTURES, ((1 << 0)) as eUserpref_UI_Flag);
        assert_eq!(USER_REDUCE_MOTION, ((1 << 1)) as eUserpref_UI_Flag);
        assert_eq!(USER_WHEELZOOMDIR, ((1 << 2)) as eUserpref_UI_Flag);
        assert_eq!(USER_FILTERFILEEXTS, ((1 << 3)) as eUserpref_UI_Flag);
        assert_eq!(USER_DRAWVIEWINFO, ((1 << 4)) as eUserpref_UI_Flag);
        assert_eq!(USER_PLAINMENUS, ((1 << 5)) as eUserpref_UI_Flag);
        assert_eq!(USER_LOCK_CURSOR_ADJUST, ((1 << 6)) as eUserpref_UI_Flag);
        assert_eq!(USER_HEADER_BOTTOM, ((1 << 7)) as eUserpref_UI_Flag);
        assert_eq!(USER_HEADER_FROM_PREF, ((1 << 8)) as eUserpref_UI_Flag);
        assert_eq!(USER_MENUOPENAUTO, ((1 << 9)) as eUserpref_UI_Flag);
        assert_eq!(USER_DEPTH_CURSOR, ((1 << 10)) as eUserpref_UI_Flag);
        assert_eq!(USER_AUTOPERSP, ((1 << 11)) as eUserpref_UI_Flag);
        assert_eq!(USER_NODE_AUTO_OFFSET, ((1 << 12)) as eUserpref_UI_Flag);
        assert_eq!(USER_GLOBALUNDO, ((1 << 13)) as eUserpref_UI_Flag);
        assert_eq!(USER_ORBIT_SELECTION, ((1 << 14)) as eUserpref_UI_Flag);
        assert_eq!(USER_DEPTH_NAVIGATE, ((1 << 15)) as eUserpref_UI_Flag);
        assert_eq!(USER_HIDE_DOT, ((1 << 16)) as eUserpref_UI_Flag);
        assert_eq!(USER_SHOW_GIZMO_NAVIGATE, ((1 << 17)) as eUserpref_UI_Flag);
        assert_eq!(USER_SHOW_VIEWPORTNAME, ((1 << 18)) as eUserpref_UI_Flag);
        assert_eq!(USER_AREA_CORNER_HANDLE, ((1 << 19)) as eUserpref_UI_Flag);
        assert_eq!(USER_ZOOM_TO_MOUSEPOS, ((1 << 20)) as eUserpref_UI_Flag);
        assert_eq!(USER_SHOW_FPS, ((1 << 21)) as eUserpref_UI_Flag);
        assert_eq!(USER_REGISTER_ALL_USERS, ((1 << 22)) as eUserpref_UI_Flag);
        assert_eq!(USER_FILTER_BRUSHES_BY_TOOL, ((1 << 23)) as eUserpref_UI_Flag);
        assert_eq!(USER_CONTINUOUS_MOUSE, ((1 << 24)) as eUserpref_UI_Flag);
        assert_eq!(USER_ZOOM_INVERT, ((1 << 25)) as eUserpref_UI_Flag);
        assert_eq!(USER_ZOOM_HORIZ, ((1 << 26)) as eUserpref_UI_Flag);
        assert_eq!(USER_SPLASH_DISABLE, ((1 << 27)) as eUserpref_UI_Flag);
        assert_eq!(USER_HIDE_RECENT, ((1 << 28)) as eUserpref_UI_Flag);
        assert_eq!(USER_SHOW_THUMBNAILS, ((1 << 29)) as eUserpref_UI_Flag);
        assert_eq!(USER_SAVE_PROMPT, ((1 << 30)) as eUserpref_UI_Flag);
        assert_eq!(USER_HIDE_SYSTEM_BOOKMARKS, (((1u64 << 31))) as eUserpref_UI_Flag);
        let _: eUserpref_UI_Flag = Default::default();
        assert_eq!(USER_ALWAYS_SHOW_NUMBER_ARROWS, ((1 << 0)) as eUserpref_UI_Flag2);
        assert_eq!(USER_REGION_OVERLAP, ((1 << 1)) as eUserpref_UI_Flag2);
        assert_eq!(USER_UIFLAG2_UNUSED_2, ((1 << 2)) as eUserpref_UI_Flag2);
        assert_eq!(USER_UIFLAG2_UNUSED_3, ((1 << 3)) as eUserpref_UI_Flag2);
        assert_eq!(USER_UIFLAG2_UNUSED_4, ((1 << 4)) as eUserpref_UI_Flag2);
        assert_eq!(USER_UIFLAG2_PANEL_TABS_COMPACT, ((1 << 5)) as eUserpref_UI_Flag2);
        let _: eUserpref_UI_Flag2 = Default::default();
        assert_eq!(USER_GPU_FLAG_WORKBENCH_RT_SHADOWS, ((1 << 0)) as eUserpref_GPU_Flag);
        assert_eq!(USER_GPU_FLAG_NO_EDIT_MODE_SMOOTH_WIRE, ((1 << 1)) as eUserpref_GPU_Flag);
        assert_eq!(USER_GPU_FLAG_OVERLAY_SMOOTH_WIRE, ((1 << 2)) as eUserpref_GPU_Flag);
        assert_eq!(USER_GPU_FLAG_SUBDIVISION_EVALUATION, ((1 << 3)) as eUserpref_GPU_Flag);
        assert_eq!(USER_GPU_FLAG_FRESNEL_EDIT, ((1 << 4)) as eUserpref_GPU_Flag);
        assert_eq!(USER_GPU_FLAG_VIDEO_DECODING, ((1 << 5)) as eUserpref_GPU_Flag);
        let _: eUserpref_GPU_Flag = Default::default();
        assert_eq!(USER_GPU_BACKEND_OPENGL, (1 << 0) as eUserPref_GPUBackendType);
        assert_eq!(USER_GPU_BACKEND_METAL, (1 << 1) as eUserPref_GPUBackendType);
        assert_eq!(USER_GPU_BACKEND_VULKAN, (1 << 3) as eUserPref_GPUBackendType);
        let _: eUserPref_GPUBackendType = Default::default();
        assert_eq!(USER_TABLET_AUTOMATIC, (0) as eUserpref_TabletAPI);
        assert_eq!(USER_TABLET_NATIVE, (1) as eUserpref_TabletAPI);
        assert_eq!(USER_TABLET_WINTAB, (2) as eUserpref_TabletAPI);
        let _: eUserpref_TabletAPI = Default::default();
        assert_eq!(USER_TABLET_SHOW_DEBUG_VALUES, ((1 << 0)) as eUserPref_Tablet_Flags);
        let _: eUserPref_Tablet_Flags = Default::default();
        assert_eq!(USER_APP_LOCK_CORNER_SPLIT, ((1 << 0)) as eUserpref_APP_Flag);
        assert_eq!(USER_APP_HIDE_REGION_TOGGLE, ((1 << 1)) as eUserpref_APP_Flag);
        assert_eq!(USER_APP_LOCK_EDGE_RESIZE, ((1 << 2)) as eUserpref_APP_Flag);
        let _: eUserpref_APP_Flag = Default::default();
        assert_eq!(STATUSBAR_SHOW_MEMORY, ((1 << 0)) as eUserpref_StatusBar_Flag);
        assert_eq!(STATUSBAR_SHOW_VRAM, ((1 << 1)) as eUserpref_StatusBar_Flag);
        assert_eq!(STATUSBAR_SHOW_STATS, ((1 << 2)) as eUserpref_StatusBar_Flag);
        assert_eq!(STATUSBAR_SHOW_VERSION, ((1 << 3)) as eUserpref_StatusBar_Flag);
        assert_eq!(STATUSBAR_SHOW_SCENE_DURATION, ((1 << 4)) as eUserpref_StatusBar_Flag);
        assert_eq!(STATUSBAR_SHOW_EXTENSIONS_UPDATES, ((1 << 5)) as eUserpref_StatusBar_Flag);
        let _: eUserpref_StatusBar_Flag = Default::default();
        assert_eq!(AUTOKEY_ON, (1) as eAutokey_Mode);
        assert_eq!(AUTOKEY_MODE_NORMAL, (3) as eAutokey_Mode);
        assert_eq!(AUTOKEY_MODE_EDITKEYS, (5) as eAutokey_Mode);
        let _: eAutokey_Mode = Default::default();
        assert_eq!(ZOOM_FRAME_MODE_KEEP_RANGE, (0) as eZoomFrame_Mode);
        assert_eq!(ZOOM_FRAME_MODE_SECONDS, (1) as eZoomFrame_Mode);
        assert_eq!(ZOOM_FRAME_MODE_KEYFRAMES, (2) as eZoomFrame_Mode);
        let _: eZoomFrame_Mode = Default::default();
        assert_eq!(KEYING_FLAG_VISUALKEY, ((1 << 2)) as eKeying_Flag);
        assert_eq!(KEYING_FLAG_XYZ2RGB, ((1 << 3)) as eKeying_Flag);
        assert_eq!(KEYING_FLAG_CYCLEAWARE, ((1 << 8)) as eKeying_Flag);
        assert_eq!(AUTOKEY_FLAG_INSERTAVAILABLE, ((1 << 0)) as eKeying_Flag);
        assert_eq!(AUTOKEY_FLAG_INSERTNEEDED, ((1 << 1)) as eKeying_Flag);
        assert_eq!(AUTOKEY_FLAG_ONLYKEYINGSET, ((1 << 6)) as eKeying_Flag);
        assert_eq!(AUTOKEY_FLAG_NOWARNING, ((1 << 7)) as eKeying_Flag);
        assert_eq!(AUTOKEY_FLAG_LAYERED_RECORD, ((1 << 10)) as eKeying_Flag);
        assert_eq!(MANUALKEY_FLAG_INSERTNEEDED, ((1 << 11)) as eKeying_Flag);
        let _: eKeying_Flag = Default::default();
        assert_eq!(USER_ANIM_KEY_CHANNEL_LOCATION, ((1 << 0)) as eKeyInsertChannels);
        assert_eq!(USER_ANIM_KEY_CHANNEL_ROTATION, ((1 << 1)) as eKeyInsertChannels);
        assert_eq!(USER_ANIM_KEY_CHANNEL_SCALE, ((1 << 2)) as eKeyInsertChannels);
        assert_eq!(USER_ANIM_KEY_CHANNEL_ROTATION_MODE, ((1 << 3)) as eKeyInsertChannels);
        assert_eq!(USER_ANIM_KEY_CHANNEL_CUSTOM_PROPERTIES, ((1 << 4)) as eKeyInsertChannels);
        let _: eKeyInsertChannels = Default::default();
        assert_eq!(USER_ANIM_SHOW_CHANNEL_GROUP_COLORS, ((1 << 0)) as eUserpref_Anim_Flags);
        assert_eq!(USER_ANIM_ONLY_SHOW_SELECTED_CURVE_KEYS, ((1 << 1)) as eUserpref_Anim_Flags);
        assert_eq!(USER_ANIM_HIGH_QUALITY_DRAWING, ((1 << 2)) as eUserpref_Anim_Flags);
        let _: eUserpref_Anim_Flags = Default::default();
        assert_eq!(FIX_TO_CAM_FLAG_USE_LOC, ((1 << 0)) as eFixToCam_Flags);
        assert_eq!(FIX_TO_CAM_FLAG_USE_ROT, ((1 << 1)) as eFixToCam_Flags);
        assert_eq!(FIX_TO_CAM_FLAG_USE_SCALE, ((1 << 2)) as eFixToCam_Flags);
        let _: eFixToCam_Flags = Default::default();
        assert_eq!(USER_TR_TOOLTIPS, ((1 << 0)) as eUserpref_Translation_Flags);
        assert_eq!(USER_TR_IFACE, ((1 << 1)) as eUserpref_Translation_Flags);
        assert_eq!(USER_TR_REPORTS, ((1 << 2)) as eUserpref_Translation_Flags);
        assert_eq!(USER_TR_UNUSED_3, ((1 << 3)) as eUserpref_Translation_Flags);
        assert_eq!(USER_TR_UNUSED_4, ((1 << 4)) as eUserpref_Translation_Flags);
        assert_eq!(USER_DOTRANSLATE_DEPRECATED, ((1 << 5)) as eUserpref_Translation_Flags);
        assert_eq!(USER_TR_UNUSED_6, ((1 << 6)) as eUserpref_Translation_Flags);
        assert_eq!(USER_TR_UNUSED_7, ((1 << 7)) as eUserpref_Translation_Flags);
        assert_eq!(USER_TR_NEWDATANAME, ((1 << 8)) as eUserpref_Translation_Flags);
        let _: eUserpref_Translation_Flags = Default::default();
        assert_eq!(USER_TEXT_EDIT_AUTO_CLOSE, ((1 << 0)) as eTextEdit_Flags);
        let _: eTextEdit_Flags = Default::default();
        assert_eq!(USER_TEXT_DISABLE_AA, ((1 << 0)) as eText_Draw_Options);
        assert_eq!(USER_TEXT_HINTING_NONE, ((1 << 1)) as eText_Draw_Options);
        assert_eq!(USER_TEXT_HINTING_SLIGHT, ((1 << 2)) as eText_Draw_Options);
        assert_eq!(USER_TEXT_HINTING_FULL, ((1 << 3)) as eText_Draw_Options);
        assert_eq!(USER_TEXT_RENDER_SUBPIXELAA, ((1 << 4)) as eText_Draw_Options);
        let _: eText_Draw_Options = Default::default();
        assert_eq!(GP_PAINT_UNUSED_0, ((1 << 0)) as eGP_UserdefSettings);
        let _: eGP_UserdefSettings = Default::default();
        assert_eq!(USER_GIZMO_DRAW, ((1 << 0)) as eUserpref_Gizmo_Flag);
        let _: eUserpref_Gizmo_Flag = Default::default();
        assert_eq!(USER_CP_CIRCLE_HSV, (0) as eColorPicker_Types);
        assert_eq!(USER_CP_SQUARE_SV, (1) as eColorPicker_Types);
        assert_eq!(USER_CP_SQUARE_HS, (2) as eColorPicker_Types);
        assert_eq!(USER_CP_SQUARE_HV, (3) as eColorPicker_Types);
        assert_eq!(USER_CP_CIRCLE_HSL, (4) as eColorPicker_Types);
        let _: eColorPicker_Types = Default::default();
        assert_eq!(USER_TIMECODE_MINIMAL, (0) as eTimecodeStyles);
        assert_eq!(USER_TIMECODE_SMPTE_MSF, (1) as eTimecodeStyles);
        assert_eq!(USER_TIMECODE_SMPTE_FULL, (2) as eTimecodeStyles);
        assert_eq!(USER_TIMECODE_MILLISECONDS, (3) as eTimecodeStyles);
        assert_eq!(USER_TIMECODE_SECONDS_ONLY, (4) as eTimecodeStyles);
        assert_eq!(USER_TIMECODE_SUBRIP, (100) as eTimecodeStyles);
        let _: eTimecodeStyles = Default::default();
        assert_eq!(NDOF_SHOW_GUIDE_ORBIT_AXIS, ((1 << 0)) as eNdof_Flag);
        assert_eq!(NDOF_FLY_HELICOPTER, ((1 << 1)) as eNdof_Flag);
        assert_eq!(NDOF_LOCK_HORIZON, ((1 << 2)) as eNdof_Flag);
        assert_eq!(NDOF_SHOULD_PAN, ((1 << 3)) as eNdof_Flag);
        assert_eq!(NDOF_SHOULD_ZOOM, ((1 << 4)) as eNdof_Flag);
        assert_eq!(NDOF_SHOULD_ROTATE, ((1 << 5)) as eNdof_Flag);
        assert_eq!(NDOF_SWAP_YZ_AXIS, ((1 << 7)) as eNdof_Flag);
        assert_eq!(NDOF_ROTX_INVERT_AXIS, ((1 << 9)) as eNdof_Flag);
        assert_eq!(NDOF_ROTY_INVERT_AXIS, ((1 << 10)) as eNdof_Flag);
        assert_eq!(NDOF_ROTZ_INVERT_AXIS, ((1 << 11)) as eNdof_Flag);
        assert_eq!(NDOF_PANX_INVERT_AXIS, ((1 << 12)) as eNdof_Flag);
        assert_eq!(NDOF_PANY_INVERT_AXIS, ((1 << 13)) as eNdof_Flag);
        assert_eq!(NDOF_PANZ_INVERT_AXIS, ((1 << 14)) as eNdof_Flag);
        assert_eq!(NDOF_TURNTABLE, ((1 << 15)) as eNdof_Flag);
        assert_eq!(NDOF_CAMERA_PAN_ZOOM, ((1 << 16)) as eNdof_Flag);
        assert_eq!(NDOF_ORBIT_CENTER_AUTO, ((1 << 17)) as eNdof_Flag);
        assert_eq!(NDOF_ORBIT_CENTER_SELECTED, ((1 << 18)) as eNdof_Flag);
        assert_eq!(NDOF_SHOW_GUIDE_ORBIT_CENTER, ((1 << 19)) as eNdof_Flag);
        assert_eq!(NDOF_FLY_SPEED_AUTO, ((1 << 20)) as eNdof_Flag);
        let _: eNdof_Flag = Default::default();
        assert_eq!(NDOF_NAVIGATION_MODE_OBJECT, (0) as eNdof_Navigation_Mode);
        assert_eq!(NDOF_NAVIGATION_MODE_FLY, (1) as eNdof_Navigation_Mode);
        assert_eq!(NDOF_NAVIGATION_MODE_DRONE, (2) as eNdof_Navigation_Mode);
        let _: eNdof_Navigation_Mode = Default::default();
        assert_eq!(USER_MULTISAMPLE_NONE, (0) as eMultiSample_Type);
        assert_eq!(USER_MULTISAMPLE_2, (2) as eMultiSample_Type);
        assert_eq!(USER_MULTISAMPLE_4, (4) as eMultiSample_Type);
        assert_eq!(USER_MULTISAMPLE_8, (8) as eMultiSample_Type);
        assert_eq!(USER_MULTISAMPLE_16, (16) as eMultiSample_Type);
        let _: eMultiSample_Type = Default::default();
        assert_eq!(VIRTUAL_PIXEL_NATIVE, (0) as eUserpref_VirtualPixel);
        assert_eq!(VIRTUAL_PIXEL_DOUBLE, (1) as eUserpref_VirtualPixel);
        let _: eUserpref_VirtualPixel = Default::default();
        assert_eq!(USER_FACTOR_AS_FACTOR, (0) as eUserpref_FactorDisplay);
        assert_eq!(USER_FACTOR_AS_PERCENTAGE, (1) as eUserpref_FactorDisplay);
        let _: eUserpref_FactorDisplay = Default::default();
        assert_eq!(USER_XR_NAV_SNAP_TURN, ((1 << 0)) as eUserpref_XrNavigationFlags);
        assert_eq!(USER_XR_NAV_INVERT_ROTATION, ((1 << 1)) as eUserpref_XrNavigationFlags);
        let _: eUserpref_XrNavigationFlags = Default::default();
        assert_eq!(USER_RENDER_DISPLAY_NONE, (0) as eUserpref_RenderDisplayType);
        assert_eq!(USER_RENDER_DISPLAY_SCREEN, (1) as eUserpref_RenderDisplayType);
        assert_eq!(USER_RENDER_DISPLAY_AREA, (2) as eUserpref_RenderDisplayType);
        assert_eq!(USER_RENDER_DISPLAY_WINDOW, (3) as eUserpref_RenderDisplayType);
        let _: eUserpref_RenderDisplayType = Default::default();
        assert_eq!(USER_TEMP_SPACE_DISPLAY_FULLSCREEN, (0) as eUserpref_TempSpaceDisplayType);
        assert_eq!(USER_TEMP_SPACE_DISPLAY_WINDOW, (1) as eUserpref_TempSpaceDisplayType);
        let _: eUserpref_TempSpaceDisplayType = Default::default();
        assert_eq!(USER_EMU_MMB_MOD_ALT, (0) as eUserpref_EmulateMMBMod);
        assert_eq!(USER_EMU_MMB_MOD_OSKEY, (1) as eUserpref_EmulateMMBMod);
        let _: eUserpref_EmulateMMBMod = Default::default();
        assert_eq!(USER_TRACKPAD_SCROLL_DIR_TRADITIONAL, (0) as eUserpref_TrackpadScrollDir);
        assert_eq!(USER_TRACKPAD_SCROLL_DIR_NATURAL, (1) as eUserpref_TrackpadScrollDir);
        let _: eUserpref_TrackpadScrollDir = Default::default();
        assert_eq!(USER_SEQ_DISK_CACHE_COMPRESSION_NONE, (0) as eUserpref_DiskCacheCompression);
        assert_eq!(USER_SEQ_DISK_CACHE_COMPRESSION_LOW, (1) as eUserpref_DiskCacheCompression);
        assert_eq!(USER_SEQ_DISK_CACHE_COMPRESSION_HIGH, (2) as eUserpref_DiskCacheCompression);
        let _: eUserpref_DiskCacheCompression = Default::default();
        assert_eq!(USER_SEQ_PROXY_SETUP_MANUAL, (0) as eUserpref_SeqProxySetup);
        assert_eq!(USER_SEQ_PROXY_SETUP_AUTOMATIC, (1) as eUserpref_SeqProxySetup);
        let _: eUserpref_SeqProxySetup = Default::default();
        assert_eq!(USER_VIDEO_DECODING_DEVICE_AUTOMATIC, (0) as eUserpref_VideoDecodingDevice);
        assert_eq!(USER_VIDEO_DECODING_DEVICE_VIDEOTOOLBOX, (1) as eUserpref_VideoDecodingDevice);
        assert_eq!(USER_VIDEO_DECODING_DEVICE_D3D11VA, (2) as eUserpref_VideoDecodingDevice);
        assert_eq!(USER_VIDEO_DECODING_DEVICE_CUDA, (3) as eUserpref_VideoDecodingDevice);
        assert_eq!(USER_VIDEO_DECODING_DEVICE_VULKAN, (4) as eUserpref_VideoDecodingDevice);
        let _: eUserpref_VideoDecodingDevice = Default::default();
        assert_eq!(USER_SEQ_ED_UNUSED_0, ((1 << 0)) as eUserpref_SeqEditorFlags);
        assert_eq!(USER_SEQ_ED_CONNECT_STRIPS_BY_DEFAULT, ((1 << 1)) as eUserpref_SeqEditorFlags);
        assert_eq!(USER_SEQ_ED_CLAMP_STRIPS_BY_DEFAULT, ((1 << 2)) as eUserpref_SeqEditorFlags);
        let _: eUserpref_SeqEditorFlags = Default::default();
        assert_eq!(USER_SHADER_COMPILE_THREAD, (0) as eUserpref_ShaderCompileMethod);
        assert_eq!(USER_SHADER_COMPILE_SUBPROCESS, (1) as eUserpref_ShaderCompileMethod);
        let _: eUserpref_ShaderCompileMethod = Default::default();
        assert_eq!(ULANGUAGE_AUTO, (0) as eUserpref_Language);
        assert_eq!(ULANGUAGE_ENGLISH, (1) as eUserpref_Language);
        let _: eUserpref_Language = Default::default();
        let v = bAddon::default(); let _ = v.next;
        assert!(core::mem::size_of::<bAddon>() >= core::mem::align_of::<bAddon>());
        assert_eq!(USER_PATHCMP_GLOB, ((1 << 0)) as ePathCompare_Flag);
        let _: ePathCompare_Flag = Default::default();
        let v = bPathCompare::default(); let _ = v.next;
        assert!(core::mem::size_of::<bPathCompare>() >= core::mem::align_of::<bPathCompare>());
        assert_eq!(USER_MENU_TYPE_SEP, (1) as eUserMenu_Type);
        assert_eq!(USER_MENU_TYPE_OPERATOR, (2) as eUserMenu_Type);
        assert_eq!(USER_MENU_TYPE_MENU, (3) as eUserMenu_Type);
        assert_eq!(USER_MENU_TYPE_PROP, (4) as eUserMenu_Type);
        let _: eUserMenu_Type = Default::default();
        let v = bUserMenu::default(); let _ = v.next;
        assert!(core::mem::size_of::<bUserMenu>() >= core::mem::align_of::<bUserMenu>());
        let v = bUserMenuItem::default(); let _ = v.next;
        assert!(core::mem::size_of::<bUserMenuItem>() >= core::mem::align_of::<bUserMenuItem>());
        let v = bUserMenuItem_Op::default(); let _ = v.item;
        assert!(core::mem::size_of::<bUserMenuItem_Op>() >= core::mem::align_of::<bUserMenuItem_Op>());
        let v = bUserMenuItem_Menu::default(); let _ = v.item;
        assert!(core::mem::size_of::<bUserMenuItem_Menu>() >= core::mem::align_of::<bUserMenuItem_Menu>());
        let v = bUserMenuItem_Prop::default(); let _ = v.item;
        assert!(core::mem::size_of::<bUserMenuItem_Prop>() >= core::mem::align_of::<bUserMenuItem_Prop>());
        let v = bUserAssetLibrary::default(); let _ = v.next;
        assert!(core::mem::size_of::<bUserAssetLibrary>() >= core::mem::align_of::<bUserAssetLibrary>());
        assert_eq!(USER_EXTENSION_REPO_FLAG_NO_CACHE, (1 << 0) as eUserExtensionRepo_Flag);
        assert_eq!(USER_EXTENSION_REPO_FLAG_DISABLED, (1 << 1) as eUserExtensionRepo_Flag);
        assert_eq!(USER_EXTENSION_REPO_FLAG_USE_CUSTOM_DIRECTORY, (1 << 2) as eUserExtensionRepo_Flag);
        assert_eq!(USER_EXTENSION_REPO_FLAG_USE_REMOTE_URL, (1 << 3) as eUserExtensionRepo_Flag);
        assert_eq!(USER_EXTENSION_REPO_FLAG_SYNC_ON_STARTUP, (1 << 4) as eUserExtensionRepo_Flag);
        assert_eq!(USER_EXTENSION_REPO_FLAG_USE_ACCESS_TOKEN, (1 << 5) as eUserExtensionRepo_Flag);
        assert_eq!(USER_EXTENSION_REPO_FLAG_ASSET_LIBRARIES_COLLAPSED, (1 << 6) as eUserExtensionRepo_Flag);
        assert_eq!(USER_EXTENSION_REPO_FLAG_USE_ACCESS_TOKEN_ASSET_LIBRARIES, (1 << 7) as eUserExtensionRepo_Flag);
        let _: eUserExtensionRepo_Flag = Default::default();
        assert_eq!(USER_EXTENSION_REPO_SOURCE_USER, (0) as eUserExtensionRepo_Source);
        assert_eq!(USER_EXTENSION_REPO_SOURCE_SYSTEM, (1) as eUserExtensionRepo_Source);
        let _: eUserExtensionRepo_Source = Default::default();
        let v = bUserExtensionRepo::default(); let _ = v.next;
        assert!(core::mem::size_of::<bUserExtensionRepo>() >= core::mem::align_of::<bUserExtensionRepo>());
        let v = SolidLight::default(); let _ = v.flag;
        assert!(core::mem::size_of::<SolidLight>() >= core::mem::align_of::<SolidLight>());
        let v = WalkNavigation::default(); let _ = v.mouse_speed;
        assert!(core::mem::size_of::<WalkNavigation>() >= core::mem::align_of::<WalkNavigation>());
        let v = XrNavigation::default(); let _ = v.vignette_intensity;
        assert!(core::mem::size_of::<XrNavigation>() >= core::mem::align_of::<XrNavigation>());
        let v = UserDef_Runtime::default(); let _ = v.is_dirty;
        assert!(core::mem::size_of::<UserDef_Runtime>() >= core::mem::align_of::<UserDef_Runtime>());
        assert_eq!(USER_SECTION_INTERFACE, (0) as eUserPref_Section);
        assert_eq!(USER_SECTION_EDITING, (1) as eUserPref_Section);
        assert_eq!(USER_SECTION_SAVE_LOAD, (2) as eUserPref_Section);
        assert_eq!(USER_SECTION_SYSTEM, (3) as eUserPref_Section);
        assert_eq!(USER_SECTION_THEME, (4) as eUserPref_Section);
        assert_eq!(USER_SECTION_INPUT, (5) as eUserPref_Section);
        assert_eq!(USER_SECTION_ADDONS, (6) as eUserPref_Section);
        assert_eq!(USER_SECTION_LIGHT, (7) as eUserPref_Section);
        assert_eq!(USER_SECTION_KEYMAP, (8) as eUserPref_Section);
        assert_eq!(USER_SECTION_WORKSPACE_CONFIG, (9) as eUserPref_Section);
        assert_eq!(USER_SECTION_WORKSPACE_ADDONS, (10) as eUserPref_Section);
        assert_eq!(USER_SECTION_WORKSPACE_KEYMAPS, (11) as eUserPref_Section);
        assert_eq!(USER_SECTION_VIEWPORT, (12) as eUserPref_Section);
        assert_eq!(USER_SECTION_ANIMATION, (13) as eUserPref_Section);
        assert_eq!(USER_SECTION_NAVIGATION, (14) as eUserPref_Section);
        assert_eq!(USER_SECTION_FILE_PATHS, (15) as eUserPref_Section);
        assert_eq!(USER_SECTION_EXPERIMENTAL, (16) as eUserPref_Section);
        assert_eq!(USER_SECTION_EXTENSIONS, (17) as eUserPref_Section);
        assert_eq!(USER_SECTION_DEVELOPER_TOOLS, (18) as eUserPref_Section);
        assert_eq!(USER_SECTION_ASSETS, (19) as eUserPref_Section);
        let _: eUserPref_Section = Default::default();
        assert_eq!(USER_SPACEDATA_INPUT_HIDE_UI_KEYCONFIG, ((1 << 0)) as eUserPref_SpaceData_Flag);
        assert_eq!(USER_SPACEDATA_ADDONS_SHOW_ONLY_ENABLED, ((1 << 1)) as eUserPref_SpaceData_Flag);
        let _: eUserPref_SpaceData_Flag = Default::default();
        let v = UserDef_SpaceData::default(); let _ = v.section_active;
        assert!(core::mem::size_of::<UserDef_SpaceData>() >= core::mem::align_of::<UserDef_SpaceData>());
        let v = UserDef_FileSpaceData::default(); let _ = v.display_type;
        assert!(core::mem::size_of::<UserDef_FileSpaceData>() >= core::mem::align_of::<UserDef_FileSpaceData>());
        let v = UserDef_TempWinBounds::default(); let _ = v.file;
        assert!(core::mem::size_of::<UserDef_TempWinBounds>() >= core::mem::align_of::<UserDef_TempWinBounds>());
        let v = UserDef_Experimental::default(); let _ = v.use_undo_legacy;
        assert!(core::mem::size_of::<UserDef_Experimental>() >= core::mem::align_of::<UserDef_Experimental>());
        let v = bUserScriptDirectory::default(); let _ = v.next;
        assert!(core::mem::size_of::<bUserScriptDirectory>() >= core::mem::align_of::<bUserScriptDirectory>());
        let v = bUserAssetShelfSettings::default(); let _ = v.next;
        assert!(core::mem::size_of::<bUserAssetShelfSettings>() >= core::mem::align_of::<bUserAssetShelfSettings>());
        let v = UserDef::default(); let _ = v.versionfile;
        assert!(core::mem::size_of::<UserDef>() >= core::mem::align_of::<UserDef>());
        let v = ColorBand::default(); let _ = v.tot;
        assert!(core::mem::size_of::<ColorBand>() >= core::mem::align_of::<ColorBand>());
        assert_eq!(HD_FREE, (0) as eBezTriple_Handle);
        assert_eq!(HD_AUTO, (1) as eBezTriple_Handle);
        assert_eq!(HD_VECT, (2) as eBezTriple_Handle);
        assert_eq!(HD_ALIGN, (3) as eBezTriple_Handle);
        assert_eq!(HD_AUTO_ANIM, (4) as eBezTriple_Handle);
        assert_eq!(HD_ALIGN_DOUBLESIDE, (5) as eBezTriple_Handle);
        let _: eBezTriple_Handle = Default::default();
        assert_eq!(BEZT_IPO_CONST, (0) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_LIN, (1) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_BEZ, (2) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_BACK, (3) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_BOUNCE, (4) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_CIRC, (5) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_CUBIC, (6) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_ELASTIC, (7) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_EXPO, (8) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_QUAD, (9) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_QUART, (10) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_QUINT, (11) as eBezTriple_Interpolation);
        assert_eq!(BEZT_IPO_SINE, (12) as eBezTriple_Interpolation);
        let _: eBezTriple_Interpolation = Default::default();
        assert_eq!(FCURVE_SMOOTH_NONE, (0) as eFCurve_Smoothing);
        assert_eq!(FCURVE_SMOOTH_CONT_ACCEL, (1) as eFCurve_Smoothing);
        let _: eFCurve_Smoothing = Default::default();
        assert_eq!(FILE_DETAILS_SIZE, ((1 << 0)) as eFileDetails);
        assert_eq!(FILE_DETAILS_DATETIME, ((1 << 1)) as eFileDetails);
        let _: eFileDetails = Default::default();
        assert_eq!(FILE_DEFAULTDISPLAY, (0) as eFileDisplayType);
        assert_eq!(FILE_VERTICALDISPLAY, (1) as eFileDisplayType);
        assert_eq!(FILE_HORIZONTALDISPLAY, (2) as eFileDisplayType);
        assert_eq!(FILE_IMGDISPLAY, (3) as eFileDisplayType);
        let _: eFileDisplayType = Default::default();
        assert_eq!(FILE_PARAMS_FLAG_UNUSED_1, ((1 << 0)) as eFileSel_Params_Flag);
        assert_eq!(FILE_RELPATH, ((1 << 1)) as eFileSel_Params_Flag);
        assert_eq!(FILE_LINK, ((1 << 2)) as eFileSel_Params_Flag);
        assert_eq!(FILE_HIDE_DOT, ((1 << 3)) as eFileSel_Params_Flag);
        assert_eq!(FILE_AUTOSELECT, ((1 << 4)) as eFileSel_Params_Flag);
        assert_eq!(FILE_ACTIVE_COLLECTION, ((1 << 5)) as eFileSel_Params_Flag);
        assert_eq!(FILE_PARAMS_FLAG_UNUSED_2, ((1 << 6)) as eFileSel_Params_Flag);
        assert_eq!(FILE_DIRSEL_ONLY, ((1 << 7)) as eFileSel_Params_Flag);
        assert_eq!(FILE_FILTER, ((1 << 8)) as eFileSel_Params_Flag);
        assert_eq!(FILE_PARAMS_FLAG_UNUSED_3, ((1 << 9)) as eFileSel_Params_Flag);
        assert_eq!(FILE_PATH_TOKENS_ALLOW, ((1 << 10)) as eFileSel_Params_Flag);
        assert_eq!(FILE_SORT_INVERT, ((1 << 11)) as eFileSel_Params_Flag);
        assert_eq!(FILE_HIDE_TOOL_PROPS, ((1 << 12)) as eFileSel_Params_Flag);
        assert_eq!(FILE_CHECK_EXISTING, ((1 << 13)) as eFileSel_Params_Flag);
        assert_eq!(FILE_ASSETS_ONLY, ((1 << 14)) as eFileSel_Params_Flag);
        assert_eq!(FILE_FILTER_ASSET_CATALOG, ((1 << 15 as i16)) as eFileSel_Params_Flag);
        let _: eFileSel_Params_Flag = Default::default();
        assert_eq!(FILE_SORT_DEFAULT, (0) as eFileSortType);
        assert_eq!(FILE_SORT_ALPHA, (1) as eFileSortType);
        assert_eq!(FILE_SORT_EXTENSION, (2) as eFileSortType);
        assert_eq!(FILE_SORT_TIME, (3) as eFileSortType);
        assert_eq!(FILE_SORT_SIZE, (4) as eFileSortType);
        assert_eq!(FILE_SORT_ASSET_CATALOG, (5) as eFileSortType);
        let _: eFileSortType = Default::default();
        let v = CBData::default(); let _ = v.r;
        assert!(core::mem::size_of::<CBData>() >= core::mem::align_of::<CBData>());
        assert_eq!(COLBAND_BLEND_RGB, (0) as eColorBand_ColorMode);
        assert_eq!(COLBAND_BLEND_HSV, (1) as eColorBand_ColorMode);
        assert_eq!(COLBAND_BLEND_HSL, (2) as eColorBand_ColorMode);
        let _: eColorBand_ColorMode = Default::default();
        assert_eq!(COLBAND_HUE_NEAR, (0) as eColorBand_HueInterp);
        assert_eq!(COLBAND_HUE_FAR, (1) as eColorBand_HueInterp);
        assert_eq!(COLBAND_HUE_CW, (2) as eColorBand_HueInterp);
        assert_eq!(COLBAND_HUE_CCW, (3) as eColorBand_HueInterp);
        let _: eColorBand_HueInterp = Default::default();
        assert_eq!(COLBAND_INTERP_LINEAR, (0) as eColorBand_Interp);
        assert_eq!(COLBAND_INTERP_EASE, (1) as eColorBand_Interp);
        assert_eq!(COLBAND_INTERP_B_SPLINE, (2) as eColorBand_Interp);
        assert_eq!(COLBAND_INTERP_CARDINAL, (3) as eColorBand_Interp);
        assert_eq!(COLBAND_INTERP_CONSTANT, (4) as eColorBand_Interp);
        let _: eColorBand_Interp = Default::default();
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
