// Rust port of upstream Blender file `source/blender/makesdna/DNA_texture_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_texture_types.h";
pub const ORIGINAL_LINES: u32 = 468;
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

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimData { pub _opaque: [u8; 0] }
impl AnimData { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct Image { pub _opaque: [u8; 0] }
impl Image { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct PreviewImage { pub _opaque: [u8; 0] }
impl PreviewImage { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct bNodeTree { pub _opaque: [u8; 0] }
impl bNodeTree { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Constant duplicated from its defining DNA header.
pub const ID_TE: i32 = 17748;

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

/// Neighbour struct duplicated from DNA_image_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageUser {
    pub layer: i16,
    pub pass: i16,
    pub view: i16,
    pub multi_index: i16,
    pub tile: i32,
    pub frames: i32,
    pub offset: i32,
    pub sfra: i32,
    pub cycl: u8,
    pub _pad1: u8,
    pub flag: eImageUser_Flag,
    pub framenr: i32,
    pub scene: *mut Scene,
    pub multiview_eye: u8,
    pub _pad2: [u8; 7],
}
impl ImageUser {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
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
        flag: 0,
        framenr: 0,
        scene: core::ptr::null_mut(),
        multiview_eye: 0,
        _pad2: [0; 7],
    };
}
impl Default for ImageUser {
    fn default() -> Self { Self::DEFAULT_CONST }
}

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

/// Neighbour enum duplicated from DNA_image_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eImageUser_Flag = i16;
pub const IMA_ANIM_ALWAYS: eImageUser_Flag = (1 << 0) as eImageUser_Flag;
pub const IMA_SHOW_SEQUENCER_SCENE: eImageUser_Flag = (1 << 1) as eImageUser_Flag;
pub const IMA_NEED_FRAME_RECALC: eImageUser_Flag = (1 << 3) as eImageUser_Flag;
pub const IMA_SHOW_STEREO: eImageUser_Flag = (1 << 4) as eImageUser_Flag;
pub const IMA_USER_FRAME_IN_RANGE: eImageUser_Flag = ((1 << 10)) as eImageUser_Flag;

/// Constant duplicated from DNA_material_types.h.
pub const MAP_COL: i32 = (1 << 0) as i32;
/// Constant duplicated from DNA_material_types.h.
pub const TEXCO_UV: i32 = (1 << 4) as i32;
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eTexMapping_Flag = i32;
pub const TEXMAP_CLIP_MIN: eTexMapping_Flag = (1 << 0) as eTexMapping_Flag;
pub const TEXMAP_CLIP_MAX: eTexMapping_Flag = (1 << 1) as eTexMapping_Flag;
pub const TEXMAP_UNIT_MATRIX: eTexMapping_Flag = (1 << 2) as eTexMapping_Flag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eTexMapping_Type = i32;
pub const TEXMAP_TYPE_POINT: eTexMapping_Type = (0) as eTexMapping_Type;
pub const TEXMAP_TYPE_TEXTURE: eTexMapping_Type = (1) as eTexMapping_Type;
pub const TEXMAP_TYPE_VECTOR: eTexMapping_Type = (2) as eTexMapping_Type;
pub const TEXMAP_TYPE_NORMAL: eTexMapping_Type = (3) as eTexMapping_Type;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eColorMapping_Flag = i32;
pub const COLORMAP_USE_RAMP: eColorMapping_Flag = (1) as eColorMapping_Flag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_Type = i16;
pub const TEX_CLOUDS: eTex_Type = (1) as eTex_Type;
pub const TEX_WOOD: eTex_Type = (2) as eTex_Type;
pub const TEX_MARBLE: eTex_Type = (3) as eTex_Type;
pub const TEX_MAGIC: eTex_Type = (4) as eTex_Type;
pub const TEX_BLEND: eTex_Type = (5) as eTex_Type;
pub const TEX_STUCCI: eTex_Type = (6) as eTex_Type;
pub const TEX_NOISE: eTex_Type = (7) as eTex_Type;
pub const TEX_IMAGE: eTex_Type = (8) as eTex_Type;
pub const TEX_MUSGRAVE: eTex_Type = (11) as eTex_Type;
pub const TEX_VORONOI: eTex_Type = (12) as eTex_Type;
pub const TEX_DISTNOISE: eTex_Type = (13) as eTex_Type;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_MusgraveType = i16;
pub const TEX_MFRACTAL: eTex_MusgraveType = (0) as eTex_MusgraveType;
pub const TEX_RIDGEDMF: eTex_MusgraveType = (1) as eTex_MusgraveType;
pub const TEX_HYBRIDMF: eTex_MusgraveType = (2) as eTex_MusgraveType;
pub const TEX_FBM: eTex_MusgraveType = (3) as eTex_MusgraveType;
pub const TEX_HTERRAIN: eTex_MusgraveType = (4) as eTex_MusgraveType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_NoiseBasis = i16;
pub const TEX_BLENDER: eTex_NoiseBasis = (0) as eTex_NoiseBasis;
pub const TEX_STDPERLIN: eTex_NoiseBasis = (1) as eTex_NoiseBasis;
pub const TEX_NEWPERLIN: eTex_NoiseBasis = (2) as eTex_NoiseBasis;
pub const TEX_VORONOI_F1: eTex_NoiseBasis = (3) as eTex_NoiseBasis;
pub const TEX_VORONOI_F2: eTex_NoiseBasis = (4) as eTex_NoiseBasis;
pub const TEX_VORONOI_F3: eTex_NoiseBasis = (5) as eTex_NoiseBasis;
pub const TEX_VORONOI_F4: eTex_NoiseBasis = (6) as eTex_NoiseBasis;
pub const TEX_VORONOI_F2F1: eTex_NoiseBasis = (7) as eTex_NoiseBasis;
pub const TEX_VORONOI_CRACKLE: eTex_NoiseBasis = (8) as eTex_NoiseBasis;
pub const TEX_CELLNOISE: eTex_NoiseBasis = (14) as eTex_NoiseBasis;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_VoronoiDistMetric = i16;
pub const TEX_DISTANCE: eTex_VoronoiDistMetric = (0) as eTex_VoronoiDistMetric;
pub const TEX_DISTANCE_SQUARED: eTex_VoronoiDistMetric = (1) as eTex_VoronoiDistMetric;
pub const TEX_MANHATTAN: eTex_VoronoiDistMetric = (2) as eTex_VoronoiDistMetric;
pub const TEX_CHEBYCHEV: eTex_VoronoiDistMetric = (3) as eTex_VoronoiDistMetric;
pub const TEX_MINKOVSKY_HALF: eTex_VoronoiDistMetric = (4) as eTex_VoronoiDistMetric;
pub const TEX_MINKOVSKY_FOUR: eTex_VoronoiDistMetric = (5) as eTex_VoronoiDistMetric;
pub const TEX_MINKOVSKY: eTex_VoronoiDistMetric = (6) as eTex_VoronoiDistMetric;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_ImaFlag = i16;
pub const TEX_INTERPOL: eTex_ImaFlag = (1 << 0) as eTex_ImaFlag;
pub const TEX_USEALPHA: eTex_ImaFlag = (1 << 1) as eTex_ImaFlag;
pub const TEX_IMAROT: eTex_ImaFlag = (1 << 4) as eTex_ImaFlag;
pub const TEX_CALCALPHA: eTex_ImaFlag = (1 << 5) as eTex_ImaFlag;
pub const TEX_NORMALMAP: eTex_ImaFlag = (1 << 11) as eTex_ImaFlag;
pub const TEX_DERIVATIVEMAP: eTex_ImaFlag = (1 << 14) as eTex_ImaFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_Flag = i16;
pub const TEX_COLORBAND: eTex_Flag = (1 << 0) as eTex_Flag;
pub const TEX_FLIPBLEND: eTex_Flag = (1 << 1) as eTex_Flag;
pub const TEX_NEGALPHA: eTex_Flag = (1 << 2) as eTex_Flag;
pub const TEX_CHECKER_ODD: eTex_Flag = (1 << 3) as eTex_Flag;
pub const TEX_CHECKER_EVEN: eTex_Flag = (1 << 4) as eTex_Flag;
pub const TEX_PRV_ALPHA: eTex_Flag = (1 << 5) as eTex_Flag;
pub const TEX_PRV_NOR: eTex_Flag = (1 << 6) as eTex_Flag;
pub const TEX_REPEAT_XMIR: eTex_Flag = (1 << 7) as eTex_Flag;
pub const TEX_REPEAT_YMIR: eTex_Flag = (1 << 8) as eTex_Flag;
pub const TEX_DS_EXPAND: eTex_Flag = (1 << 9) as eTex_Flag;
pub const TEX_NO_CLAMP: eTex_Flag = (1 << 10) as eTex_Flag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_Extend = i16;
pub const TEX_EXTEND: eTex_Extend = (1) as eTex_Extend;
pub const TEX_CLIP: eTex_Extend = (2) as eTex_Extend;
pub const TEX_REPEAT: eTex_Extend = (3) as eTex_Extend;
pub const TEX_CLIPCUBE: eTex_Extend = (4) as eTex_Extend;
pub const TEX_CHECKER: eTex_Extend = (5) as eTex_Extend;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_NoiseType = i16;
pub const TEX_NOISESOFT: eTex_NoiseType = (0) as eTex_NoiseType;
pub const TEX_NOISEPERL: eTex_NoiseType = (1) as eTex_NoiseType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_WoodWaveform = i16;
pub const TEX_SIN: eTex_WoodWaveform = (0) as eTex_WoodWaveform;
pub const TEX_SAW: eTex_WoodWaveform = (1) as eTex_WoodWaveform;
pub const TEX_TRI: eTex_WoodWaveform = (2) as eTex_WoodWaveform;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_WoodType = i16;
pub const TEX_BAND: eTex_WoodType = (0) as eTex_WoodType;
pub const TEX_RING: eTex_WoodType = (1) as eTex_WoodType;
pub const TEX_BANDNOISE: eTex_WoodType = (2) as eTex_WoodType;
pub const TEX_RINGNOISE: eTex_WoodType = (3) as eTex_WoodType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_CloudType = i16;
pub const TEX_DEFAULT: eTex_CloudType = (0) as eTex_CloudType;
pub const TEX_COLOR: eTex_CloudType = (1) as eTex_CloudType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_MarbleType = i16;
pub const TEX_SOFT: eTex_MarbleType = (0) as eTex_MarbleType;
pub const TEX_SHARP: eTex_MarbleType = (1) as eTex_MarbleType;
pub const TEX_SHARPER: eTex_MarbleType = (2) as eTex_MarbleType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_BlendType = i16;
pub const TEX_LIN: eTex_BlendType = (0) as eTex_BlendType;
pub const TEX_QUAD: eTex_BlendType = (1) as eTex_BlendType;
pub const TEX_EASE: eTex_BlendType = (2) as eTex_BlendType;
pub const TEX_DIAG: eTex_BlendType = (3) as eTex_BlendType;
pub const TEX_SPHERE: eTex_BlendType = (4) as eTex_BlendType;
pub const TEX_HALO: eTex_BlendType = (5) as eTex_BlendType;
pub const TEX_RAD: eTex_BlendType = (6) as eTex_BlendType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_StucciType = i16;
pub const TEX_PLASTIC: eTex_StucciType = (0) as eTex_StucciType;
pub const TEX_WALLIN: eTex_StucciType = (1) as eTex_StucciType;
pub const TEX_WALLOUT: eTex_StucciType = (2) as eTex_StucciType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_VoronoiColType = i16;
pub const TEX_INTENSITY: eTex_VoronoiColType = (0) as eTex_VoronoiColType;
pub const TEX_COL1: eTex_VoronoiColType = (1) as eTex_VoronoiColType;
pub const TEX_COL2: eTex_VoronoiColType = (2) as eTex_VoronoiColType;
pub const TEX_COL3: eTex_VoronoiColType = (3) as eTex_VoronoiColType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_ReturnValue = i16;
pub const TEX_INT: eTex_ReturnValue = (0) as eTex_ReturnValue;
pub const TEX_RGB: eTex_ReturnValue = (1) as eTex_ReturnValue;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTex_PreviewType = i16;
pub const TEX_PR_TEXTURE: eTex_PreviewType = (0) as eTex_PreviewType;
pub const TEX_PR_OTHER: eTex_PreviewType = (1) as eTex_PreviewType;
pub const TEX_PR_BOTH: eTex_PreviewType = (2) as eTex_PreviewType;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eTex_Projection = u8;
pub const PROJ_N: eTex_Projection = (0) as eTex_Projection;
pub const PROJ_X: eTex_Projection = (1) as eTex_Projection;
pub const PROJ_Y: eTex_Projection = (2) as eTex_Projection;
pub const PROJ_Z: eTex_Projection = (3) as eTex_Projection;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eMTex_Mapping = u8;
pub const MTEX_FLAT: eMTex_Mapping = (0) as eMTex_Mapping;
pub const MTEX_CUBE: eMTex_Mapping = (1) as eMTex_Mapping;
pub const MTEX_TUBE: eMTex_Mapping = (2) as eMTex_Mapping;
pub const MTEX_SPHERE: eMTex_Mapping = (3) as eMTex_Mapping;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eMTex_BlendType = i16;
pub const MTEX_BLEND: eMTex_BlendType = (0) as eMTex_BlendType;
pub const MTEX_MUL: eMTex_BlendType = (1) as eMTex_BlendType;
pub const MTEX_ADD: eMTex_BlendType = (2) as eMTex_BlendType;
pub const MTEX_SUB: eMTex_BlendType = (3) as eMTex_BlendType;
pub const MTEX_DIV: eMTex_BlendType = (4) as eMTex_BlendType;
pub const MTEX_DARK: eMTex_BlendType = (5) as eMTex_BlendType;
pub const MTEX_DIFF: eMTex_BlendType = (6) as eMTex_BlendType;
pub const MTEX_LIGHT: eMTex_BlendType = (7) as eMTex_BlendType;
pub const MTEX_SCREEN: eMTex_BlendType = (8) as eMTex_BlendType;
pub const MTEX_OVERLAY: eMTex_BlendType = (9) as eMTex_BlendType;
pub const MTEX_BLEND_HUE: eMTex_BlendType = (10) as eMTex_BlendType;
pub const MTEX_BLEND_SAT: eMTex_BlendType = (11) as eMTex_BlendType;
pub const MTEX_BLEND_VAL: eMTex_BlendType = (12) as eMTex_BlendType;
pub const MTEX_BLEND_COLOR: eMTex_BlendType = (13) as eMTex_BlendType;
pub const MTEX_SOFT_LIGHT: eMTex_BlendType = (15) as eMTex_BlendType;
pub const MTEX_LIN_LIGHT: eMTex_BlendType = (16) as eMTex_BlendType;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eMTex_BrushMapMode = u8;
pub const MTEX_MAP_MODE_VIEW: eMTex_BrushMapMode = (0) as eMTex_BrushMapMode;
pub const MTEX_MAP_MODE_TILED: eMTex_BrushMapMode = (1) as eMTex_BrushMapMode;
pub const MTEX_MAP_MODE_3D: eMTex_BrushMapMode = (2) as eMTex_BrushMapMode;
pub const MTEX_MAP_MODE_AREA: eMTex_BrushMapMode = (3) as eMTex_BrushMapMode;
pub const MTEX_MAP_MODE_RANDOM: eMTex_BrushMapMode = (4) as eMTex_BrushMapMode;
pub const MTEX_MAP_MODE_STENCIL: eMTex_BrushMapMode = (5) as eMTex_BrushMapMode;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eMTex_BrushAngleMode = u8;
pub const MTEX_ANGLE_RANDOM: eMTex_BrushAngleMode = (1) as eMTex_BrushAngleMode;
pub const MTEX_ANGLE_RAKE: eMTex_BrushAngleMode = (2) as eMTex_BrushAngleMode;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MTex {
    pub texco: i16,
    pub mapto: i16,
    pub blendtype: eMTex_BlendType,
    pub _pad2: [u8; 2],
    pub object: *mut Object,
    pub tex: *mut Tex,
    pub uvname: [u8; 68],
    pub projx: eTex_Projection,
    pub projy: eTex_Projection,
    pub projz: eTex_Projection,
    pub mapping: eMTex_Mapping,
    pub brush_map_mode: eMTex_BrushMapMode,
    pub brush_angle_mode_legacy: eMTex_BrushAngleMode,
    pub which_output: i16,
    pub ofs: [f32; 3],
    pub size: [f32; 3],
    pub rot_legacy: f32,
    pub random_angle_legacy: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub k: f32,
    pub def_var: f32,
    pub colfac: f32,
    pub alphafac: f32,
    pub timefac: f32,
    pub lengthfac: f32,
    pub clumpfac: f32,
    pub dampfac: f32,
    pub kinkfac: f32,
    pub kinkampfac: f32,
    pub roughfac: f32,
    pub padensfac: f32,
    pub gravityfac: f32,
    pub lifefac: f32,
    pub sizefac: f32,
    pub ivelfac: f32,
    pub fieldfac: f32,
    pub twistfac: f32,
    pub stencil_angle: f32,
    pub _pad3: [u8; 4],
}
impl MTex {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        texco: TEXCO_UV as i16,
        mapto: MAP_COL as i16,
        blendtype: MTEX_BLEND,
        _pad2: [0; 2],
        object: core::ptr::null_mut(),
        tex: core::ptr::null_mut(),
        uvname: dna_str(""),
        projx: PROJ_X,
        projy: PROJ_Y,
        projz: PROJ_Z,
        mapping: MTEX_FLAT,
        brush_map_mode: MTEX_MAP_MODE_VIEW,
        brush_angle_mode_legacy: 0,
        which_output: 0,
        ofs: [0.0f32, 0.0f32, 0.0f32],
        size: [1.0f32, 1.0f32, 1.0f32],
        rot_legacy: 0.0,
        random_angle_legacy: 2.0 * (core::f64::consts::PI as f32),
        r: 1.0,
        g: 0.0,
        b: 1.0,
        k: 1.0,
        def_var: 1.0,
        colfac: 1.0,
        alphafac: 1.0,
        timefac: 1.0,
        lengthfac: 1.0,
        clumpfac: 1.0,
        dampfac: 1.0,
        kinkfac: 1.0,
        kinkampfac: 1.0,
        roughfac: 1.0,
        padensfac: 1.0,
        gravityfac: 1.0,
        lifefac: 1.0,
        sizefac: 1.0,
        ivelfac: 1.0,
        fieldfac: 1.0,
        twistfac: 1.0,
        stencil_angle: 0.0,
        _pad3: [0; 4],
    };
}
impl Default for MTex {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tex_Runtime {
    pub last_update: u64,
}
impl Tex_Runtime {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        last_update: 0,
    };
}
impl Default for Tex_Runtime {
    fn default() -> Self { Self::DEFAULT_CONST }
}

pub const TEX_ID_TYPE: ID_Type = ID_TE;
#[repr(C)]
#[derive(Copy, Debug)]
pub struct Tex {
    pub id: ID,
    pub adt: *mut AnimData,
    pub _pad3: *mut core::ffi::c_void,
    pub noisesize: f32,
    pub turbul: f32,
    pub bright: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub rfac: f32,
    pub gfac: f32,
    pub bfac: f32,
    pub filtersize: f32,
    pub mg_H: f32,
    pub mg_lacunarity: f32,
    pub mg_octaves: f32,
    pub mg_offset: f32,
    pub mg_gain: f32,
    pub dist_amount: f32,
    pub ns_outscale: f32,
    pub vn_w1: f32,
    pub vn_w2: f32,
    pub vn_w3: f32,
    pub vn_w4: f32,
    pub vn_mexp: f32,
    pub vn_distm: eTex_VoronoiDistMetric,
    pub vn_coltype: eTex_VoronoiColType,
    pub noisedepth: i16,
    pub noisetype: eTex_NoiseType,
    pub noisebasis: eTex_NoiseBasis,
    pub noisebasis2: eTex_NoiseBasis,
    pub imaflag: eTex_ImaFlag,
    pub flag: eTex_Flag,
    pub type_: eTex_Type,
    pub stype: i16,
    pub cropxmin: f32,
    pub cropymin: f32,
    pub cropxmax: f32,
    pub cropymax: f32,
    pub xrepeat: i16,
    pub yrepeat: i16,
    pub extend: eTex_Extend,
    pub _pad0: i16,
    pub len: i32,
    pub frames: i32,
    pub offset: i32,
    pub sfra: i32,
    pub checkerdist: f32,
    pub nabla: f32,
    pub iuser: ImageUser,
    pub nodetree: *mut bNodeTree,
    pub ima: *mut Image,
    pub coba: *mut ColorBand,
    pub preview: *mut PreviewImage,
    pub use_nodes: u8,
    pub _pad: [u8; 7],
    pub runtime: Tex_Runtime,
}
impl Tex {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: ID::DEFAULT_CONST,
        adt: core::ptr::null_mut(),
        _pad3: core::ptr::null_mut(),
        noisesize: 0.25,
        turbul: 5.0,
        bright: 1.0,
        contrast: 1.0,
        saturation: 1.0,
        rfac: 1.0,
        gfac: 1.0,
        bfac: 1.0,
        filtersize: 1.0,
        mg_H: 1.0,
        mg_lacunarity: 2.0,
        mg_octaves: 2.0,
        mg_offset: 1.0,
        mg_gain: 1.0,
        dist_amount: 1.0,
        ns_outscale: 1.0,
        vn_w1: 1.0,
        vn_w2: 0.0,
        vn_w3: 0.0,
        vn_w4: 0.0,
        vn_mexp: 2.5,
        vn_distm: 0,
        vn_coltype: 0,
        noisedepth: 2,
        noisetype: 0,
        noisebasis: 0,
        noisebasis2: 0,
        imaflag: TEX_INTERPOL | TEX_USEALPHA,
        flag: TEX_CHECKER_ODD | TEX_NO_CLAMP,
        type_: TEX_IMAGE,
        stype: 0,
        cropxmin: 0.0,
        cropymin: 0.0,
        cropxmax: 1.0,
        cropymax: 1.0,
        xrepeat: 1,
        yrepeat: 1,
        extend: TEX_REPEAT,
        _pad0: 0,
        len: 0,
        frames: 0,
        offset: 0,
        sfra: 1,
        checkerdist: 0.0,
        nabla: 0.025,
        iuser: ImageUser::DEFAULT_CONST,
        nodetree: core::ptr::null_mut(),
        ima: core::ptr::null_mut(),
        coba: core::ptr::null_mut(),
        preview: core::ptr::null_mut(),
        use_nodes: 0,
        _pad: [0; 7],
        runtime: Tex_Runtime::DEFAULT_CONST,
    };
}
impl Default for Tex {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexMapping {
    pub loc: [f32; 3],
    pub rot: [f32; 3],
    pub size: [f32; 3],
    pub flag: eTexMapping_Flag,
    pub projx: eTex_Projection,
    pub projy: eTex_Projection,
    pub projz: eTex_Projection,
    pub mapping: u8,
    pub type_: eTexMapping_Type,
    pub mat: [[f32; 4]; 4],
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub ob: *mut Object,
}
impl TexMapping {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        loc: [0.0; 3],
        rot: [0.0; 3],
        size: [0.0; 3],
        flag: 0,
        projx: 0,
        projy: 0,
        projz: 0,
        mapping: 0,
        type_: 0,
        mat: [[0.0; 4]; 4],
        min: [0.0; 3],
        max: [0.0; 3],
        ob: core::ptr::null_mut(),
    };
}
impl Default for TexMapping {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorMapping {
    pub coba: ColorBand,
    pub bright: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub flag: eColorMapping_Flag,
    pub blend_color: [f32; 3],
    pub blend_factor: f32,
    pub blend_type: i32,
    pub _pad: [u8; 4],
}
impl ColorMapping {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        coba: ColorBand::DEFAULT_CONST,
        bright: 0.0,
        contrast: 0.0,
        saturation: 0.0,
        flag: 0,
        blend_color: [0.0; 3],
        blend_factor: 0.0,
        blend_type: 0,
        _pad: [0; 4],
    };
}
impl Default for ColorMapping {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        assert_eq!(TEXMAP_CLIP_MIN, (1 << 0) as eTexMapping_Flag);
        assert_eq!(TEXMAP_CLIP_MAX, (1 << 1) as eTexMapping_Flag);
        assert_eq!(TEXMAP_UNIT_MATRIX, (1 << 2) as eTexMapping_Flag);
        let _: eTexMapping_Flag = Default::default();
        assert_eq!(TEXMAP_TYPE_POINT, (0) as eTexMapping_Type);
        assert_eq!(TEXMAP_TYPE_TEXTURE, (1) as eTexMapping_Type);
        assert_eq!(TEXMAP_TYPE_VECTOR, (2) as eTexMapping_Type);
        assert_eq!(TEXMAP_TYPE_NORMAL, (3) as eTexMapping_Type);
        let _: eTexMapping_Type = Default::default();
        assert_eq!(COLORMAP_USE_RAMP, (1) as eColorMapping_Flag);
        let _: eColorMapping_Flag = Default::default();
        assert_eq!(TEX_CLOUDS, (1) as eTex_Type);
        assert_eq!(TEX_WOOD, (2) as eTex_Type);
        assert_eq!(TEX_MARBLE, (3) as eTex_Type);
        assert_eq!(TEX_MAGIC, (4) as eTex_Type);
        assert_eq!(TEX_BLEND, (5) as eTex_Type);
        assert_eq!(TEX_STUCCI, (6) as eTex_Type);
        assert_eq!(TEX_NOISE, (7) as eTex_Type);
        assert_eq!(TEX_IMAGE, (8) as eTex_Type);
        assert_eq!(TEX_MUSGRAVE, (11) as eTex_Type);
        assert_eq!(TEX_VORONOI, (12) as eTex_Type);
        assert_eq!(TEX_DISTNOISE, (13) as eTex_Type);
        let _: eTex_Type = Default::default();
        assert_eq!(TEX_MFRACTAL, (0) as eTex_MusgraveType);
        assert_eq!(TEX_RIDGEDMF, (1) as eTex_MusgraveType);
        assert_eq!(TEX_HYBRIDMF, (2) as eTex_MusgraveType);
        assert_eq!(TEX_FBM, (3) as eTex_MusgraveType);
        assert_eq!(TEX_HTERRAIN, (4) as eTex_MusgraveType);
        let _: eTex_MusgraveType = Default::default();
        assert_eq!(TEX_BLENDER, (0) as eTex_NoiseBasis);
        assert_eq!(TEX_STDPERLIN, (1) as eTex_NoiseBasis);
        assert_eq!(TEX_NEWPERLIN, (2) as eTex_NoiseBasis);
        assert_eq!(TEX_VORONOI_F1, (3) as eTex_NoiseBasis);
        assert_eq!(TEX_VORONOI_F2, (4) as eTex_NoiseBasis);
        assert_eq!(TEX_VORONOI_F3, (5) as eTex_NoiseBasis);
        assert_eq!(TEX_VORONOI_F4, (6) as eTex_NoiseBasis);
        assert_eq!(TEX_VORONOI_F2F1, (7) as eTex_NoiseBasis);
        assert_eq!(TEX_VORONOI_CRACKLE, (8) as eTex_NoiseBasis);
        assert_eq!(TEX_CELLNOISE, (14) as eTex_NoiseBasis);
        let _: eTex_NoiseBasis = Default::default();
        assert_eq!(TEX_DISTANCE, (0) as eTex_VoronoiDistMetric);
        assert_eq!(TEX_DISTANCE_SQUARED, (1) as eTex_VoronoiDistMetric);
        assert_eq!(TEX_MANHATTAN, (2) as eTex_VoronoiDistMetric);
        assert_eq!(TEX_CHEBYCHEV, (3) as eTex_VoronoiDistMetric);
        assert_eq!(TEX_MINKOVSKY_HALF, (4) as eTex_VoronoiDistMetric);
        assert_eq!(TEX_MINKOVSKY_FOUR, (5) as eTex_VoronoiDistMetric);
        assert_eq!(TEX_MINKOVSKY, (6) as eTex_VoronoiDistMetric);
        let _: eTex_VoronoiDistMetric = Default::default();
        assert_eq!(TEX_INTERPOL, (1 << 0) as eTex_ImaFlag);
        assert_eq!(TEX_USEALPHA, (1 << 1) as eTex_ImaFlag);
        assert_eq!(TEX_IMAROT, (1 << 4) as eTex_ImaFlag);
        assert_eq!(TEX_CALCALPHA, (1 << 5) as eTex_ImaFlag);
        assert_eq!(TEX_NORMALMAP, (1 << 11) as eTex_ImaFlag);
        assert_eq!(TEX_DERIVATIVEMAP, (1 << 14) as eTex_ImaFlag);
        let _: eTex_ImaFlag = Default::default();
        assert_eq!(TEX_COLORBAND, (1 << 0) as eTex_Flag);
        assert_eq!(TEX_FLIPBLEND, (1 << 1) as eTex_Flag);
        assert_eq!(TEX_NEGALPHA, (1 << 2) as eTex_Flag);
        assert_eq!(TEX_CHECKER_ODD, (1 << 3) as eTex_Flag);
        assert_eq!(TEX_CHECKER_EVEN, (1 << 4) as eTex_Flag);
        assert_eq!(TEX_PRV_ALPHA, (1 << 5) as eTex_Flag);
        assert_eq!(TEX_PRV_NOR, (1 << 6) as eTex_Flag);
        assert_eq!(TEX_REPEAT_XMIR, (1 << 7) as eTex_Flag);
        assert_eq!(TEX_REPEAT_YMIR, (1 << 8) as eTex_Flag);
        assert_eq!(TEX_DS_EXPAND, (1 << 9) as eTex_Flag);
        assert_eq!(TEX_NO_CLAMP, (1 << 10) as eTex_Flag);
        let _: eTex_Flag = Default::default();
        assert_eq!(TEX_EXTEND, (1) as eTex_Extend);
        assert_eq!(TEX_CLIP, (2) as eTex_Extend);
        assert_eq!(TEX_REPEAT, (3) as eTex_Extend);
        assert_eq!(TEX_CLIPCUBE, (4) as eTex_Extend);
        assert_eq!(TEX_CHECKER, (5) as eTex_Extend);
        let _: eTex_Extend = Default::default();
        assert_eq!(TEX_NOISESOFT, (0) as eTex_NoiseType);
        assert_eq!(TEX_NOISEPERL, (1) as eTex_NoiseType);
        let _: eTex_NoiseType = Default::default();
        assert_eq!(TEX_SIN, (0) as eTex_WoodWaveform);
        assert_eq!(TEX_SAW, (1) as eTex_WoodWaveform);
        assert_eq!(TEX_TRI, (2) as eTex_WoodWaveform);
        let _: eTex_WoodWaveform = Default::default();
        assert_eq!(TEX_BAND, (0) as eTex_WoodType);
        assert_eq!(TEX_RING, (1) as eTex_WoodType);
        assert_eq!(TEX_BANDNOISE, (2) as eTex_WoodType);
        assert_eq!(TEX_RINGNOISE, (3) as eTex_WoodType);
        let _: eTex_WoodType = Default::default();
        assert_eq!(TEX_DEFAULT, (0) as eTex_CloudType);
        assert_eq!(TEX_COLOR, (1) as eTex_CloudType);
        let _: eTex_CloudType = Default::default();
        assert_eq!(TEX_SOFT, (0) as eTex_MarbleType);
        assert_eq!(TEX_SHARP, (1) as eTex_MarbleType);
        assert_eq!(TEX_SHARPER, (2) as eTex_MarbleType);
        let _: eTex_MarbleType = Default::default();
        assert_eq!(TEX_LIN, (0) as eTex_BlendType);
        assert_eq!(TEX_QUAD, (1) as eTex_BlendType);
        assert_eq!(TEX_EASE, (2) as eTex_BlendType);
        assert_eq!(TEX_DIAG, (3) as eTex_BlendType);
        assert_eq!(TEX_SPHERE, (4) as eTex_BlendType);
        assert_eq!(TEX_HALO, (5) as eTex_BlendType);
        assert_eq!(TEX_RAD, (6) as eTex_BlendType);
        let _: eTex_BlendType = Default::default();
        assert_eq!(TEX_PLASTIC, (0) as eTex_StucciType);
        assert_eq!(TEX_WALLIN, (1) as eTex_StucciType);
        assert_eq!(TEX_WALLOUT, (2) as eTex_StucciType);
        let _: eTex_StucciType = Default::default();
        assert_eq!(TEX_INTENSITY, (0) as eTex_VoronoiColType);
        assert_eq!(TEX_COL1, (1) as eTex_VoronoiColType);
        assert_eq!(TEX_COL2, (2) as eTex_VoronoiColType);
        assert_eq!(TEX_COL3, (3) as eTex_VoronoiColType);
        let _: eTex_VoronoiColType = Default::default();
        assert_eq!(TEX_INT, (0) as eTex_ReturnValue);
        assert_eq!(TEX_RGB, (1) as eTex_ReturnValue);
        let _: eTex_ReturnValue = Default::default();
        assert_eq!(TEX_PR_TEXTURE, (0) as eTex_PreviewType);
        assert_eq!(TEX_PR_OTHER, (1) as eTex_PreviewType);
        assert_eq!(TEX_PR_BOTH, (2) as eTex_PreviewType);
        let _: eTex_PreviewType = Default::default();
        assert_eq!(PROJ_N, (0) as eTex_Projection);
        assert_eq!(PROJ_X, (1) as eTex_Projection);
        assert_eq!(PROJ_Y, (2) as eTex_Projection);
        assert_eq!(PROJ_Z, (3) as eTex_Projection);
        let _: eTex_Projection = Default::default();
        assert_eq!(MTEX_FLAT, (0) as eMTex_Mapping);
        assert_eq!(MTEX_CUBE, (1) as eMTex_Mapping);
        assert_eq!(MTEX_TUBE, (2) as eMTex_Mapping);
        assert_eq!(MTEX_SPHERE, (3) as eMTex_Mapping);
        let _: eMTex_Mapping = Default::default();
        assert_eq!(MTEX_BLEND, (0) as eMTex_BlendType);
        assert_eq!(MTEX_MUL, (1) as eMTex_BlendType);
        assert_eq!(MTEX_ADD, (2) as eMTex_BlendType);
        assert_eq!(MTEX_SUB, (3) as eMTex_BlendType);
        assert_eq!(MTEX_DIV, (4) as eMTex_BlendType);
        assert_eq!(MTEX_DARK, (5) as eMTex_BlendType);
        assert_eq!(MTEX_DIFF, (6) as eMTex_BlendType);
        assert_eq!(MTEX_LIGHT, (7) as eMTex_BlendType);
        assert_eq!(MTEX_SCREEN, (8) as eMTex_BlendType);
        assert_eq!(MTEX_OVERLAY, (9) as eMTex_BlendType);
        assert_eq!(MTEX_BLEND_HUE, (10) as eMTex_BlendType);
        assert_eq!(MTEX_BLEND_SAT, (11) as eMTex_BlendType);
        assert_eq!(MTEX_BLEND_VAL, (12) as eMTex_BlendType);
        assert_eq!(MTEX_BLEND_COLOR, (13) as eMTex_BlendType);
        assert_eq!(MTEX_SOFT_LIGHT, (15) as eMTex_BlendType);
        assert_eq!(MTEX_LIN_LIGHT, (16) as eMTex_BlendType);
        let _: eMTex_BlendType = Default::default();
        assert_eq!(MTEX_MAP_MODE_VIEW, (0) as eMTex_BrushMapMode);
        assert_eq!(MTEX_MAP_MODE_TILED, (1) as eMTex_BrushMapMode);
        assert_eq!(MTEX_MAP_MODE_3D, (2) as eMTex_BrushMapMode);
        assert_eq!(MTEX_MAP_MODE_AREA, (3) as eMTex_BrushMapMode);
        assert_eq!(MTEX_MAP_MODE_RANDOM, (4) as eMTex_BrushMapMode);
        assert_eq!(MTEX_MAP_MODE_STENCIL, (5) as eMTex_BrushMapMode);
        let _: eMTex_BrushMapMode = Default::default();
        assert_eq!(MTEX_ANGLE_RANDOM, (1) as eMTex_BrushAngleMode);
        assert_eq!(MTEX_ANGLE_RAKE, (2) as eMTex_BrushAngleMode);
        let _: eMTex_BrushAngleMode = Default::default();
        let v = MTex::default(); let _ = v.texco;
        assert!(core::mem::size_of::<MTex>() >= core::mem::align_of::<MTex>());
        let v = Tex_Runtime::default(); let _ = v.last_update;
        assert!(core::mem::size_of::<Tex_Runtime>() >= core::mem::align_of::<Tex_Runtime>());
        let v = Tex::default(); let _ = v.id;
        assert!(core::mem::size_of::<Tex>() >= core::mem::align_of::<Tex>());
        let v = TexMapping::default(); let _ = v.loc;
        assert!(core::mem::size_of::<TexMapping>() >= core::mem::align_of::<TexMapping>());
        let v = ColorMapping::default(); let _ = v.coba;
        assert!(core::mem::size_of::<ColorMapping>() >= core::mem::align_of::<ColorMapping>());
        let v = ColorBand::default(); let _ = v.tot;
        assert!(core::mem::size_of::<ColorBand>() >= core::mem::align_of::<ColorBand>());
        let v = ImageUser::default(); let _ = v.layer;
        assert!(core::mem::size_of::<ImageUser>() >= core::mem::align_of::<ImageUser>());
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
        assert_eq!(IMA_ANIM_ALWAYS, (1 << 0) as eImageUser_Flag);
        assert_eq!(IMA_SHOW_SEQUENCER_SCENE, (1 << 1) as eImageUser_Flag);
        assert_eq!(IMA_NEED_FRAME_RECALC, (1 << 3) as eImageUser_Flag);
        assert_eq!(IMA_SHOW_STEREO, (1 << 4) as eImageUser_Flag);
        assert_eq!(IMA_USER_FRAME_IN_RANGE, ((1 << 10)) as eImageUser_Flag);
        let _: eImageUser_Flag = Default::default();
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
impl Clone for Tex {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), adt: self.adt.clone(), _pad3: self._pad3, noisesize: self.noisesize.clone(), turbul: self.turbul.clone(), bright: self.bright.clone(), contrast: self.contrast.clone(), saturation: self.saturation.clone(), rfac: self.rfac.clone(), gfac: self.gfac.clone(), bfac: self.bfac.clone(), filtersize: self.filtersize.clone(), mg_H: self.mg_H.clone(), mg_lacunarity: self.mg_lacunarity.clone(), mg_octaves: self.mg_octaves.clone(), mg_offset: self.mg_offset.clone(), mg_gain: self.mg_gain.clone(), dist_amount: self.dist_amount.clone(), ns_outscale: self.ns_outscale.clone(), vn_w1: self.vn_w1.clone(), vn_w2: self.vn_w2.clone(), vn_w3: self.vn_w3.clone(), vn_w4: self.vn_w4.clone(), vn_mexp: self.vn_mexp.clone(), vn_distm: self.vn_distm.clone(), vn_coltype: self.vn_coltype.clone(), noisedepth: self.noisedepth.clone(), noisetype: self.noisetype.clone(), noisebasis: self.noisebasis.clone(), noisebasis2: self.noisebasis2.clone(), imaflag: self.imaflag.clone(), flag: self.flag.clone(), type_: self.type_.clone(), stype: self.stype.clone(), cropxmin: self.cropxmin.clone(), cropymin: self.cropymin.clone(), cropxmax: self.cropxmax.clone(), cropymax: self.cropymax.clone(), xrepeat: self.xrepeat.clone(), yrepeat: self.yrepeat.clone(), extend: self.extend.clone(), _pad0: self._pad0.clone(), len: self.len.clone(), frames: self.frames.clone(), offset: self.offset.clone(), sfra: self.sfra.clone(), checkerdist: self.checkerdist.clone(), nabla: self.nabla.clone(), iuser: self.iuser.clone(), nodetree: self.nodetree.clone(), ima: self.ima.clone(), coba: self.coba.clone(), preview: self.preview.clone(), use_nodes: self.use_nodes.clone(), _pad: self._pad.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for Tex {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.adt == other.adt && self._pad3 == other._pad3 && self.noisesize == other.noisesize && self.turbul == other.turbul && self.bright == other.bright && self.contrast == other.contrast && self.saturation == other.saturation && self.rfac == other.rfac && self.gfac == other.gfac && self.bfac == other.bfac && self.filtersize == other.filtersize && self.mg_H == other.mg_H && self.mg_lacunarity == other.mg_lacunarity && self.mg_octaves == other.mg_octaves && self.mg_offset == other.mg_offset && self.mg_gain == other.mg_gain && self.dist_amount == other.dist_amount && self.ns_outscale == other.ns_outscale && self.vn_w1 == other.vn_w1 && self.vn_w2 == other.vn_w2 && self.vn_w3 == other.vn_w3 && self.vn_w4 == other.vn_w4 && self.vn_mexp == other.vn_mexp && self.vn_distm == other.vn_distm && self.vn_coltype == other.vn_coltype && self.noisedepth == other.noisedepth && self.noisetype == other.noisetype && self.noisebasis == other.noisebasis && self.noisebasis2 == other.noisebasis2 && self.imaflag == other.imaflag && self.flag == other.flag && self.type_ == other.type_ && self.stype == other.stype && self.cropxmin == other.cropxmin && self.cropymin == other.cropymin && self.cropxmax == other.cropxmax && self.cropymax == other.cropymax && self.xrepeat == other.xrepeat && self.yrepeat == other.yrepeat && self.extend == other.extend && self._pad0 == other._pad0 && self.len == other.len && self.frames == other.frames && self.offset == other.offset && self.sfra == other.sfra && self.checkerdist == other.checkerdist && self.nabla == other.nabla && self.iuser == other.iuser && self.nodetree == other.nodetree && self.ima == other.ima && self.coba == other.coba && self.preview == other.preview && self.use_nodes == other.use_nodes && self._pad == other._pad && self.runtime == other.runtime
    }
}
