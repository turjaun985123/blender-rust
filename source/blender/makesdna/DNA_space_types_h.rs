// Rust port of upstream Blender file `source/blender/makesdna/DNA_space_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_space_types.h";
pub const ORIGINAL_LINES: u32 = 1338;
pub const STATUS: &str = "written-partial: SpreadsheetInstanceID: method uint64_t hash";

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

/// Asset library reference (duplicated from DNA_asset_types.h).
pub type eAssetLibraryType = i16;
pub const ASSET_LIBRARY_LOCAL: eAssetLibraryType = 1;
pub const ASSET_LIBRARY_ALL: eAssetLibraryType = 2;
pub const ASSET_LIBRARY_ESSENTIALS: eAssetLibraryType = 3;
pub const ASSET_LIBRARY_ONLINE_ESSENTIALS: eAssetLibraryType = 4;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssetLibraryReference { pub type_: eAssetLibraryType, pub _pad1: [u8; 2], pub custom_library_index: i32 }
impl Default for AssetLibraryReference { fn default() -> Self { Self { type_: ASSET_LIBRARY_LOCAL, _pad1: [0; 2], custom_library_index: -1 } } }
impl AssetLibraryReference { pub const DEFAULT_CONST: Self = Self { type_: ASSET_LIBRARY_LOCAL, _pad1: [0; 2], custom_library_index: -1 }; }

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

/// Integer rectangle (duplicated from DNA_vec_types.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl rcti { pub const DEFAULT_CONST: Self = Self { xmin: 0, xmax: 0, ymin: 0, ymax: 0 }; }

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
pub struct AssetRepresentation { pub _opaque: [u8; 0] }
impl AssetRepresentation { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BLI_mempool { pub _opaque: [u8; 0] }
impl BLI_mempool { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FileFolderLists { pub _opaque: [u8; 0] }
impl FileFolderLists { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FileLayout { pub _opaque: [u8; 0] }
impl FileLayout { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FileList { pub _opaque: [u8; 0] }
impl FileList { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct ImBuf { pub _opaque: [u8; 0] }
impl ImBuf { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct Mask { pub _opaque: [u8; 0] }
impl Mask { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovieClip { pub _opaque: [u8; 0] }
impl MovieClip { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovieTrackingTrack { pub _opaque: [u8; 0] }
impl MovieTrackingTrack { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct SmoothView2DStore { pub _opaque: [u8; 0] }
impl SmoothView2DStore { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceConsole_Runtime { pub _opaque: [u8; 0] }
impl SpaceConsole_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceFile_Runtime { pub _opaque: [u8; 0] }
impl SpaceFile_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceGraph_Runtime { pub _opaque: [u8; 0] }
impl SpaceGraph_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceNode_Runtime { pub _opaque: [u8; 0] }
impl SpaceNode_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceOutliner_Runtime { pub _opaque: [u8; 0] }
impl SpaceOutliner_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceProperties_Runtime { pub _opaque: [u8; 0] }
impl SpaceProperties_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceSeq_Runtime { pub _opaque: [u8; 0] }
impl SpaceSeq_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceSpreadsheet_Runtime { pub _opaque: [u8; 0] }
impl SpaceSpreadsheet_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceText_Runtime { pub _opaque: [u8; 0] }
impl SpaceText_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpaceUserPref_Runtime { pub _opaque: [u8; 0] }
impl SpaceUserPref_Runtime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpreadsheetColumnRuntime { pub _opaque: [u8; 0] }
impl SpreadsheetColumnRuntime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Text { pub _opaque: [u8; 0] }
impl Text { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct bDopeSheet { pub _opaque: [u8; 0] }
impl bDopeSheet { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct bGPdata { pub _opaque: [u8; 0] }
impl bGPdata { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct bNodeTree { pub _opaque: [u8; 0] }
impl bNodeTree { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct wmOperator { pub _opaque: [u8; 0] }
impl wmOperator { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct wmTimer { pub _opaque: [u8; 0] }
impl wmTimer { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Identity 4x4 default (duplicated from DNA_vec_defaults.h).
pub const _DNA_DEFAULT_UNIT_M4: [[f32; 4]; 4] = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];

/// Neighbour struct duplicated from DNA_color_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Histogram {
    pub channels: i32,
    pub x_resolution: i32,
    pub data_luma: [f32; 256],
    pub data_r: [f32; 256],
    pub data_g: [f32; 256],
    pub data_b: [f32; 256],
    pub data_a: [f32; 256],
    pub xmax: f32,
    pub ymax: f32,
    pub mode: eHistogram_Mode,
    pub flag: eHistogram_Flag,
    pub height: i32,
    pub co: [[f32; 2]; 2],
}
impl Histogram {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        channels: 0,
        x_resolution: 0,
        data_luma: [0.0; 256],
        data_r: [0.0; 256],
        data_g: [0.0; 256],
        data_b: [0.0; 256],
        data_a: [0.0; 256],
        xmax: 0.0,
        ymax: 0.0,
        mode: 0,
        flag: 0,
        height: 0,
        co: [[0.0; 2]; 2],
    };
}
impl Default for Histogram {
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

/// Neighbour enum duplicated from DNA_mask_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type MaskDrawFlag = u8;
pub const MASK_DRAWFLAG_SMOOTH_DEPRECATED: MaskDrawFlag = (1 << 0) as MaskDrawFlag;
pub const MASK_DRAWFLAG_OVERLAY: MaskDrawFlag = (1 << 1) as MaskDrawFlag;
pub const MASK_DRAWFLAG_SPLINE: MaskDrawFlag = (1 << 2) as MaskDrawFlag;

/// Neighbour enum duplicated from DNA_mask_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type MaskDrawType = u8;
pub const MASK_DT_OUTLINE: MaskDrawType = (0) as MaskDrawType;
pub const MASK_DT_DASH: MaskDrawType = (1) as MaskDrawType;
pub const MASK_DT_BLACK: MaskDrawType = (2) as MaskDrawType;
pub const MASK_DT_WHITE: MaskDrawType = (3) as MaskDrawType;

/// Neighbour enum duplicated from DNA_mask_types.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type MaskOverlayMode = u8;
pub const MASK_OVERLAY_ALPHACHANNEL: MaskOverlayMode = (0) as MaskOverlayMode;
pub const MASK_OVERLAY_COMBINED: MaskOverlayMode = (1) as MaskOverlayMode;

/// Neighbour struct duplicated from DNA_movieclip_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieClipScopes {
    pub ok: i16,
    pub use_track_mask: i16,
    pub track_preview_height: i32,
    pub frame_width: i32,
    pub frame_height: i32,
    pub undist_marker: MovieTrackingMarker,
    pub track_search: *mut ImBuf,
    pub track_preview: *mut ImBuf,
    pub track_pos: [f32; 2],
    pub track_disabled: i16,
    pub track_locked: i16,
    pub scene_framenr: i32,
    pub track: *mut MovieTrackingTrack,
    pub marker: *mut MovieTrackingMarker,
    pub slide_scale: [f32; 2],
}
impl MovieClipScopes {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        ok: 0,
        use_track_mask: 0,
        track_preview_height: 120,
        frame_width: 0,
        frame_height: 0,
        undist_marker: MovieTrackingMarker::DEFAULT_CONST,
        track_search: core::ptr::null_mut(),
        track_preview: core::ptr::null_mut(),
        track_pos: [0.0, 0.0],
        track_disabled: 0,
        track_locked: 0,
        scene_framenr: 0,
        track: core::ptr::null_mut(),
        marker: core::ptr::null_mut(),
        slide_scale: [0.0f, 0.0f],
    };
}
impl Default for MovieClipScopes {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour struct duplicated from DNA_movieclip_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieClipUser {
    pub framenr: i32,
    pub render_size: eMovieClipProxy_RenderSize,
    pub render_flag: eMovieClipProxy_RenderFlag,
}
impl MovieClipUser {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        framenr: 1,
        render_size: MCLIP_PROXY_RENDER_SIZE_FULL,
        render_flag: 0,
    };
}
impl Default for MovieClipUser {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour struct duplicated from DNA_color_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scopes {
    pub ok: i32,
    pub sample_full: i32,
    pub sample_lines: i32,
    pub wavefrm_mode: eScopes_WaveformMode,
    pub vecscope_mode: eScopes_VecscopeMode,
    pub wavefrm_height: i32,
    pub vecscope_height: i32,
    pub waveform_tot: i32,
    pub accuracy: f32,
    pub wavefrm_alpha: f32,
    pub wavefrm_yfac: f32,
    pub vecscope_alpha: f32,
    pub minmax: [[f32; 2]; 3],
    pub hist: Histogram,
    pub waveform_1: *mut f32,
    pub waveform_2: *mut f32,
    pub waveform_3: *mut f32,
    pub vecscope: *mut f32,
    pub vecscope_rgb: *mut f32,
}
impl Scopes {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        ok: 0,
        sample_full: 0,
        sample_lines: 0,
        wavefrm_mode: 0,
        vecscope_mode: 0,
        wavefrm_height: 0,
        vecscope_height: 0,
        waveform_tot: 0,
        accuracy: 0.0,
        wavefrm_alpha: 0.0,
        wavefrm_yfac: 0.0,
        vecscope_alpha: 0.0,
        minmax: [[0.0; 2]; 3],
        hist: Histogram::DEFAULT_CONST,
        waveform_1: core::ptr::null_mut(),
        waveform_2: core::ptr::null_mut(),
        waveform_3: core::ptr::null_mut(),
        vecscope: core::ptr::null_mut(),
        vecscope_rgb: core::ptr::null_mut(),
    };
}
impl Default for Scopes {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour struct duplicated from DNA_action_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceChannelDNAIdentifier {
    pub channel_owner_id: *mut ID,
    pub channel_parent_id: *mut ID,
    pub source_rna_path: *mut u8,
}
impl SpaceChannelDNAIdentifier {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        channel_owner_id: core::ptr::null_mut(),
        channel_parent_id: core::ptr::null_mut(),
        source_rna_path: core::ptr::null_mut(),
    };
}
impl Default for SpaceChannelDNAIdentifier {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour struct duplicated from DNA_view2d_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View2D {
    pub tot: rctf,
    pub cur: rctf,
    pub vert: rcti,
    pub hor: rcti,
    pub mask: rcti,
    pub min: [f32; 2],
    pub max: [f32; 2],
    pub minzoom: f32,
    pub maxzoom: f32,
    pub scroll: eView2D_Scroll,
    pub scroll_ui: eView2D_ScrollUI,
    pub keeptot: eView2D_KeepTot,
    pub keepzoom: eView2D_KeepZoom,
    pub keepofs: eView2D_KeepOfs,
    pub flag: eView2D_Flag,
    pub align: eView2D_Align,
    pub winx: i16,
    pub winy: i16,
    pub oldwinx: i16,
    pub oldwiny: i16,
    pub around: i16,
    pub alpha_vert: u8,
    pub alpha_hor: u8,
    pub _pad: [u8; 2],
    pub page_size_y: f32,
    pub sms: *mut SmoothView2DStore,
    pub smooth_timer: *mut wmTimer,
}
impl View2D {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        tot: rctf::DEFAULT_CONST,
        cur: rctf::DEFAULT_CONST,
        vert: rcti::DEFAULT_CONST,
        hor: rcti::DEFAULT_CONST,
        mask: rcti::DEFAULT_CONST,
        min: [0.0; 2],
        max: [0.0; 2],
        minzoom: 0.0,
        maxzoom: 0.0,
        scroll: 0,
        scroll_ui: 0,
        keeptot: 0,
        keepzoom: 0,
        keepofs: 0,
        flag: 0,
        align: 0,
        winx: 0,
        winy: 0,
        oldwinx: 0,
        oldwiny: 0,
        around: 0,
        alpha_vert: 0,
        alpha_hor: 0,
        _pad: [0; 2],
        page_size_y: 0.0,
        sms: core::ptr::null_mut(),
        smooth_timer: core::ptr::null_mut(),
    };
}
impl Default for View2D {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour struct duplicated from DNA_node_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bNodeInstanceKey {
    pub value: u32,
    pub operator: bool,
}
impl bNodeInstanceKey {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        value: 0,
        operator: =(const bNodeInstanceKey &other) const
  {
    return value == other.value;
  }
  bool operator!=(const bNodeInstanceKey &other) const
  {
    return !(*this == other);
  }

  uint64_t hash() const
  {
    return value;
  },
    };
}
impl Default for bNodeInstanceKey {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour enum duplicated from DNA_camera_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eCompositionGuideFlags = i16;
pub const COMPOSITION_GUIDES_CENTER: eCompositionGuideFlags = ((1 << 0)) as eCompositionGuideFlags;
pub const COMPOSITION_GUIDES_CENTER_DIAG: eCompositionGuideFlags = ((1 << 1)) as eCompositionGuideFlags;
pub const COMPOSITION_GUIDES_THIRDS: eCompositionGuideFlags = ((1 << 2)) as eCompositionGuideFlags;
pub const COMPOSITION_GUIDES_GOLDEN: eCompositionGuideFlags = ((1 << 3)) as eCompositionGuideFlags;
pub const COMPOSITION_GUIDES_GOLDEN_TRI_A: eCompositionGuideFlags = ((1 << 4)) as eCompositionGuideFlags;
pub const COMPOSITION_GUIDES_GOLDEN_TRI_B: eCompositionGuideFlags = ((1 << 5)) as eCompositionGuideFlags;
pub const COMPOSITION_GUIDES_HARMONY_TRI_A: eCompositionGuideFlags = ((1 << 6)) as eCompositionGuideFlags;
pub const COMPOSITION_GUIDES_HARMONY_TRI_B: eCompositionGuideFlags = ((1 << 7)) as eCompositionGuideFlags;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileAssetImportFlags = i16;
pub const FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_LINK: eFileAssetImportFlags = ((1 << 0)) as eFileAssetImportFlags;
pub const FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_APPEND: eFileAssetImportFlags = ((1 << 1)) as eFileAssetImportFlags;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileAssetImportMethod = i16;
pub const FILE_ASSET_IMPORT_LINK: eFileAssetImportMethod = (0) as eFileAssetImportMethod;
pub const FILE_ASSET_IMPORT_APPEND: eFileAssetImportMethod = (1) as eFileAssetImportMethod;
pub const FILE_ASSET_IMPORT_APPEND_REUSE: eFileAssetImportMethod = (2) as eFileAssetImportMethod;
pub const FILE_ASSET_IMPORT_FOLLOW_PREFS: eFileAssetImportMethod = (3) as eFileAssetImportMethod;
pub const FILE_ASSET_IMPORT_PACK: eFileAssetImportMethod = (4) as eFileAssetImportMethod;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eFileBrowse_Mode = u8;
pub const FILE_BROWSE_MODE_FILES: eFileBrowse_Mode = (0) as eFileBrowse_Mode;
pub const FILE_BROWSE_MODE_ASSETS: eFileBrowse_Mode = (1) as eFileBrowse_Mode;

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
pub type eFileEntry_Flag = i16;
pub const FILE_ENTRY_INVALID_PREVIEW: eFileEntry_Flag = (1 << 0) as eFileEntry_Flag;
pub const FILE_ENTRY_NAME_FREE: eFileEntry_Flag = (1 << 1) as eFileEntry_Flag;
pub const FILE_ENTRY_PREVIEW_LOADING: eFileEntry_Flag = (1 << 2) as eFileEntry_Flag;
pub const FILE_ENTRY_BLENDERLIB_NO_PREVIEW: eFileEntry_Flag = (1 << 3) as eFileEntry_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eFileSel_AssetParams_Flag = i32;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileSel_Params_AssetCatalogVisibility = i16;
pub const FILE_SHOW_ASSETS_ALL_CATALOGS: eFileSel_Params_AssetCatalogVisibility = 0;
pub const FILE_SHOW_ASSETS_FROM_CATALOG: eFileSel_Params_AssetCatalogVisibility = FILE_SHOW_ASSETS_ALL_CATALOGS + 1;
pub const FILE_SHOW_ASSETS_WITHOUT_CATALOG: eFileSel_Params_AssetCatalogVisibility = FILE_SHOW_ASSETS_FROM_CATALOG + 1;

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
pub type eFileSel_Params_RenameFlag = i16;
pub const FILE_PARAMS_RENAME_PENDING: eFileSel_Params_RenameFlag = (1 << 0) as eFileSel_Params_RenameFlag;
pub const FILE_PARAMS_RENAME_ACTIVE: eFileSel_Params_RenameFlag = (1 << 1) as eFileSel_Params_RenameFlag;
pub const FILE_PARAMS_RENAME_POSTSCROLL_PENDING: eFileSel_Params_RenameFlag = (1 << 2) as eFileSel_Params_RenameFlag;
pub const FILE_PARAMS_RENAME_POSTSCROLL_ACTIVE: eFileSel_Params_RenameFlag = (1 << 3) as eFileSel_Params_RenameFlag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileSelectType = i16;
pub const FILE_LOADLIB: eFileSelectType = (1) as eFileSelectType;
pub const FILE_MAIN_ASSET: eFileSelectType = (3) as eFileSelectType;
pub const FILE_ASSET_LIBRARY: eFileSelectType = (4) as eFileSelectType;
pub const FILE_ASSET_LIBRARY_ALL: eFileSelectType = (5) as eFileSelectType;
pub const FILE_ASSET_LIBRARY_REMOTE: eFileSelectType = (6) as eFileSelectType;
pub const FILE_ASSET_LIBRARY_ESSENTIALS: eFileSelectType = (7) as eFileSelectType;
pub const FILE_UNIX: eFileSelectType = (8) as eFileSelectType;
pub const FILE_BLENDER: eFileSelectType = (8) as eFileSelectType;
pub const FILE_SPECIAL: eFileSelectType = (9) as eFileSelectType;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileSortType = i16;
pub const FILE_SORT_DEFAULT: eFileSortType = (0) as eFileSortType;
pub const FILE_SORT_ALPHA: eFileSortType = (1) as eFileSortType;
pub const FILE_SORT_EXTENSION: eFileSortType = (2) as eFileSortType;
pub const FILE_SORT_TIME: eFileSortType = (3) as eFileSortType;
pub const FILE_SORT_SIZE: eFileSortType = (4) as eFileSortType;
pub const FILE_SORT_ASSET_CATALOG: eFileSortType = (5) as eFileSortType;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eFileTags = i16;
pub const FILE_TAG_REBUILD_MAIN_FILES: eFileTags = ((1 << 0)) as eFileTags;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eGraphEdit_Flag = i32;
pub const SIPO_NOTRANSKEYCULL: eGraphEdit_Flag = ((1 << 1)) as eGraphEdit_Flag;
pub const SIPO_NOHANDLES: eGraphEdit_Flag = ((1 << 2)) as eGraphEdit_Flag;
pub const SIPO_AUTOLOCK_AXIS: eGraphEdit_Flag = ((1 << 3)) as eGraphEdit_Flag;
pub const SIPO_DRAWTIME: eGraphEdit_Flag = ((1 << 4)) as eGraphEdit_Flag;
pub const SIPO_SLIDERS: eGraphEdit_Flag = ((1 << 7)) as eGraphEdit_Flag;
pub const SIPO_NODRAWCURSOR: eGraphEdit_Flag = ((1 << 8)) as eGraphEdit_Flag;
pub const SIPO_SELVHANDLESONLY: eGraphEdit_Flag = ((1 << 9)) as eGraphEdit_Flag;
pub const SIPO_NOREALTIMEUPDATES: eGraphEdit_Flag = ((1 << 11)) as eGraphEdit_Flag;
pub const SIPO_NORMALIZE: eGraphEdit_Flag = ((1 << 14)) as eGraphEdit_Flag;
pub const SIPO_NORMALIZE_FREEZE: eGraphEdit_Flag = ((1 << 15)) as eGraphEdit_Flag;
pub const SIPO_SHOW_MARKERS: eGraphEdit_Flag = ((1 << 16)) as eGraphEdit_Flag;
pub const SIPO_NO_DRAW_EXTRAPOLATION: eGraphEdit_Flag = ((1 << 17)) as eGraphEdit_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eGraphEdit_Mode = i16;
pub const SIPO_MODE_ANIMATION: eGraphEdit_Mode = (0) as eGraphEdit_Mode;
pub const SIPO_MODE_DRIVERS: eGraphEdit_Mode = (1) as eGraphEdit_Mode;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceButtons_Context = i16;
pub const BCONTEXT_SEPARATOR: eSpaceButtons_Context = (-1) as eSpaceButtons_Context;
pub const BCONTEXT_RENDER: eSpaceButtons_Context = (0) as eSpaceButtons_Context;
pub const BCONTEXT_SCENE: eSpaceButtons_Context = (1) as eSpaceButtons_Context;
pub const BCONTEXT_WORLD: eSpaceButtons_Context = (2) as eSpaceButtons_Context;
pub const BCONTEXT_OBJECT: eSpaceButtons_Context = (3) as eSpaceButtons_Context;
pub const BCONTEXT_DATA: eSpaceButtons_Context = (4) as eSpaceButtons_Context;
pub const BCONTEXT_MATERIAL: eSpaceButtons_Context = (5) as eSpaceButtons_Context;
pub const BCONTEXT_TEXTURE: eSpaceButtons_Context = (6) as eSpaceButtons_Context;
pub const BCONTEXT_PARTICLE: eSpaceButtons_Context = (7) as eSpaceButtons_Context;
pub const BCONTEXT_PHYSICS: eSpaceButtons_Context = (8) as eSpaceButtons_Context;
pub const BCONTEXT_BONE: eSpaceButtons_Context = (9) as eSpaceButtons_Context;
pub const BCONTEXT_MODIFIER: eSpaceButtons_Context = (10) as eSpaceButtons_Context;
pub const BCONTEXT_CONSTRAINT: eSpaceButtons_Context = (11) as eSpaceButtons_Context;
pub const BCONTEXT_BONE_CONSTRAINT: eSpaceButtons_Context = (12) as eSpaceButtons_Context;
pub const BCONTEXT_VIEW_LAYER: eSpaceButtons_Context = (13) as eSpaceButtons_Context;
pub const BCONTEXT_TOOL: eSpaceButtons_Context = (14) as eSpaceButtons_Context;
pub const BCONTEXT_SHADERFX: eSpaceButtons_Context = (15) as eSpaceButtons_Context;
pub const BCONTEXT_OUTPUT: eSpaceButtons_Context = (16) as eSpaceButtons_Context;
pub const BCONTEXT_COLLECTION: eSpaceButtons_Context = (17) as eSpaceButtons_Context;
pub const BCONTEXT_STRIP: eSpaceButtons_Context = (18) as eSpaceButtons_Context;
pub const BCONTEXT_STRIP_MODIFIER: eSpaceButtons_Context = (19) as eSpaceButtons_Context;
pub const BCONTEXT_COMPOSITOR: eSpaceButtons_Context = (20) as eSpaceButtons_Context;
pub const BCONTEXT_TOT: eSpaceButtons_Context = BCONTEXT_COMPOSITOR + 1;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceButtons_Flag = u8;
pub const SB_PIN_CONTEXT: eSpaceButtons_Flag = ((1 << 1)) as eSpaceButtons_Flag;
pub const SB_FLAG_UNUSED_2: eSpaceButtons_Flag = ((1 << 2)) as eSpaceButtons_Flag;
pub const SB_FLAG_UNUSED_3: eSpaceButtons_Flag = ((1 << 3)) as eSpaceButtons_Flag;
pub const SB_TEX_USER_LIMITED: eSpaceButtons_Flag = ((1 << 3)) as eSpaceButtons_Flag;
pub const SB_SHADING_CONTEXT: eSpaceButtons_Flag = ((1 << 4)) as eSpaceButtons_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceButtons_OutlinerSync = u8;
pub const PROPERTIES_SYNC_AUTO: eSpaceButtons_OutlinerSync = (0) as eSpaceButtons_OutlinerSync;
pub const PROPERTIES_SYNC_NEVER: eSpaceButtons_OutlinerSync = (1) as eSpaceButtons_OutlinerSync;
pub const PROPERTIES_SYNC_ALWAYS: eSpaceButtons_OutlinerSync = (2) as eSpaceButtons_OutlinerSync;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceClip_Flag = i32;
pub const SC_SHOW_MARKER_PATTERN: eSpaceClip_Flag = ((1 << 0)) as eSpaceClip_Flag;
pub const SC_SHOW_MARKER_SEARCH: eSpaceClip_Flag = ((1 << 1)) as eSpaceClip_Flag;
pub const SC_LOCK_SELECTION: eSpaceClip_Flag = ((1 << 2)) as eSpaceClip_Flag;
pub const SC_SHOW_TINY_MARKER: eSpaceClip_Flag = ((1 << 3)) as eSpaceClip_Flag;
pub const SC_SHOW_TRACK_PATH: eSpaceClip_Flag = ((1 << 4)) as eSpaceClip_Flag;
pub const SC_SHOW_BUNDLES: eSpaceClip_Flag = ((1 << 5)) as eSpaceClip_Flag;
pub const SC_MUTE_FOOTAGE: eSpaceClip_Flag = ((1 << 6)) as eSpaceClip_Flag;
pub const SC_HIDE_DISABLED: eSpaceClip_Flag = ((1 << 7)) as eSpaceClip_Flag;
pub const SC_SHOW_NAMES: eSpaceClip_Flag = ((1 << 8)) as eSpaceClip_Flag;
pub const SC_SHOW_GRID: eSpaceClip_Flag = ((1 << 9)) as eSpaceClip_Flag;
pub const SC_SHOW_STABLE: eSpaceClip_Flag = ((1 << 10)) as eSpaceClip_Flag;
pub const SC_MANUAL_CALIBRATION: eSpaceClip_Flag = ((1 << 11)) as eSpaceClip_Flag;
pub const SC_SHOW_ANNOTATION: eSpaceClip_Flag = ((1 << 12)) as eSpaceClip_Flag;
pub const SC_SHOW_FILTERS: eSpaceClip_Flag = ((1 << 13)) as eSpaceClip_Flag;
pub const SC_SHOW_GRAPH_FRAMES: eSpaceClip_Flag = ((1 << 14)) as eSpaceClip_Flag;
pub const SC_SHOW_GRAPH_TRACKS_MOTION: eSpaceClip_Flag = ((1 << 15)) as eSpaceClip_Flag;
pub const SC_LOCK_TIMECURSOR: eSpaceClip_Flag = ((1 << 17)) as eSpaceClip_Flag;
pub const SC_SHOW_SECONDS: eSpaceClip_Flag = ((1 << 18)) as eSpaceClip_Flag;
pub const SC_SHOW_GRAPH_SEL_ONLY: eSpaceClip_Flag = ((1 << 19)) as eSpaceClip_Flag;
pub const SC_SHOW_GRAPH_HIDDEN: eSpaceClip_Flag = ((1 << 20)) as eSpaceClip_Flag;
pub const SC_SHOW_GRAPH_TRACKS_ERROR: eSpaceClip_Flag = ((1 << 21)) as eSpaceClip_Flag;
pub const SC_SHOW_METADATA: eSpaceClip_Flag = ((1 << 22)) as eSpaceClip_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceClip_GPencil_Source = i16;
pub const SC_GPENCIL_SRC_CLIP: eSpaceClip_GPencil_Source = (0) as eSpaceClip_GPencil_Source;
pub const SC_GPENCIL_SRC_TRACK: eSpaceClip_GPencil_Source = (1) as eSpaceClip_GPencil_Source;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceClip_Gizmo_Flag = u8;
pub const SCLIP_GIZMO_HIDE: eSpaceClip_Gizmo_Flag = ((1 << 0)) as eSpaceClip_Gizmo_Flag;
pub const SCLIP_GIZMO_HIDE_NAVIGATE: eSpaceClip_Gizmo_Flag = ((1 << 1)) as eSpaceClip_Gizmo_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceClip_Mode = i16;
pub const SC_MODE_TRACKING: eSpaceClip_Mode = (0) as eSpaceClip_Mode;
pub const SC_MODE_MASKEDIT: eSpaceClip_Mode = (3) as eSpaceClip_Mode;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceClip_View = i16;
pub const SC_VIEW_CLIP: eSpaceClip_View = (0) as eSpaceClip_View;
pub const SC_VIEW_GRAPH: eSpaceClip_View = (1) as eSpaceClip_View;
pub const SC_VIEW_DOPESHEET: eSpaceClip_View = (2) as eSpaceClip_View;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceImageOverlay_Flag = i32;
pub const SI_OVERLAY_SHOW_OVERLAYS: eSpaceImageOverlay_Flag = ((1 << 0)) as eSpaceImageOverlay_Flag;
pub const SI_OVERLAY_SHOW_GRID_BACKGROUND: eSpaceImageOverlay_Flag = ((1 << 1)) as eSpaceImageOverlay_Flag;
pub const SI_OVERLAY_DRAW_RENDER_REGION: eSpaceImageOverlay_Flag = ((1 << 2)) as eSpaceImageOverlay_Flag;
pub const SI_OVERLAY_DRAW_TEXT_INFO: eSpaceImageOverlay_Flag = ((1 << 3)) as eSpaceImageOverlay_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceImage_Flag = i32;
pub const SI_FLAG_UNUSED_0: eSpaceImage_Flag = ((1 << 0)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_1: eSpaceImage_Flag = ((1 << 1)) as eSpaceImage_Flag;
pub const SI_CLIP_UV: eSpaceImage_Flag = ((1 << 2)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_3: eSpaceImage_Flag = ((1 << 3)) as eSpaceImage_Flag;
pub const SI_NO_DRAWFACES: eSpaceImage_Flag = ((1 << 4)) as eSpaceImage_Flag;
pub const SI_DRAWSHADOW: eSpaceImage_Flag = ((1 << 5)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_6: eSpaceImage_Flag = ((1 << 6)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_7: eSpaceImage_Flag = ((1 << 7)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_8: eSpaceImage_Flag = ((1 << 8)) as eSpaceImage_Flag;
pub const SI_COORDFLOATS: eSpaceImage_Flag = ((1 << 9)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_10: eSpaceImage_Flag = ((1 << 10)) as eSpaceImage_Flag;
pub const SI_LIVE_UNWRAP: eSpaceImage_Flag = ((1 << 11)) as eSpaceImage_Flag;
pub const SI_USE_ALPHA: eSpaceImage_Flag = ((1 << 12)) as eSpaceImage_Flag;
pub const SI_SHOW_ALPHA: eSpaceImage_Flag = ((1 << 13)) as eSpaceImage_Flag;
pub const SI_SHOW_ZBUF: eSpaceImage_Flag = ((1 << 14)) as eSpaceImage_Flag;
pub const SI_PREVSPACE: eSpaceImage_Flag = ((1 << 15)) as eSpaceImage_Flag;
pub const SI_FULLWINDOW: eSpaceImage_Flag = ((1 << 16)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_17: eSpaceImage_Flag = ((1 << 17)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_18: eSpaceImage_Flag = ((1 << 18)) as eSpaceImage_Flag;
pub const SI_DRAW_TILE: eSpaceImage_Flag = ((1 << 19)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_20: eSpaceImage_Flag = ((1 << 20)) as eSpaceImage_Flag;
pub const SI_DRAW_STRETCH: eSpaceImage_Flag = ((1 << 21)) as eSpaceImage_Flag;
pub const SI_SHOW_GPENCIL: eSpaceImage_Flag = ((1 << 22)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_23: eSpaceImage_Flag = ((1 << 23)) as eSpaceImage_Flag;
pub const SI_FLAG_UNUSED_24: eSpaceImage_Flag = ((1 << 24)) as eSpaceImage_Flag;
pub const SI_NO_DRAW_TEXPAINT: eSpaceImage_Flag = ((1 << 25)) as eSpaceImage_Flag;
pub const SI_DRAW_METADATA: eSpaceImage_Flag = ((1 << 26)) as eSpaceImage_Flag;
pub const SI_SHOW_R: eSpaceImage_Flag = ((1 << 27)) as eSpaceImage_Flag;
pub const SI_SHOW_G: eSpaceImage_Flag = ((1 << 28)) as eSpaceImage_Flag;
pub const SI_SHOW_B: eSpaceImage_Flag = ((1 << 29)) as eSpaceImage_Flag;
pub const SI_GRID_OVER_IMAGE: eSpaceImage_Flag = ((1 << 30)) as eSpaceImage_Flag;
pub const SI_NO_DRAW_UV_GUIDE: eSpaceImage_Flag = (((1u64 << 31))) as eSpaceImage_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceImage_Gizmo_Flag = u8;
pub const SI_GIZMO_HIDE: eSpaceImage_Gizmo_Flag = ((1 << 0)) as eSpaceImage_Gizmo_Flag;
pub const SI_GIZMO_HIDE_NAVIGATE: eSpaceImage_Gizmo_Flag = ((1 << 1)) as eSpaceImage_Gizmo_Flag;
pub const SI_GIZMO_HIDE_ACTIVE_NODE: eSpaceImage_Gizmo_Flag = ((1 << 2)) as eSpaceImage_Gizmo_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceImage_GridShapeSource = u8;
pub const SI_GRID_SHAPE_DYNAMIC: eSpaceImage_GridShapeSource = (0) as eSpaceImage_GridShapeSource;
pub const SI_GRID_SHAPE_FIXED: eSpaceImage_GridShapeSource = (1) as eSpaceImage_GridShapeSource;
pub const SI_GRID_SHAPE_PIXEL: eSpaceImage_GridShapeSource = (2) as eSpaceImage_GridShapeSource;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceImage_Mode = u8;
pub const SI_MODE_VIEW: eSpaceImage_Mode = (0) as eSpaceImage_Mode;
pub const SI_MODE_PAINT: eSpaceImage_Mode = (1) as eSpaceImage_Mode;
pub const SI_MODE_MASK: eSpaceImage_Mode = (2) as eSpaceImage_Mode;
pub const SI_MODE_UV: eSpaceImage_Mode = (3) as eSpaceImage_Mode;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceImage_PixelRoundMode = u8;
pub const SI_PIXEL_ROUND_DISABLED: eSpaceImage_PixelRoundMode = (0) as eSpaceImage_PixelRoundMode;
pub const SI_PIXEL_ROUND_CENTER: eSpaceImage_PixelRoundMode = (1) as eSpaceImage_PixelRoundMode;
pub const SI_PIXEL_ROUND_CORNER: eSpaceImage_PixelRoundMode = (2) as eSpaceImage_PixelRoundMode;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceImage_UVDT = u8;
pub const SI_UVDT_OUTLINE: eSpaceImage_UVDT = (0) as eSpaceImage_UVDT;
pub const SI_UVDT_DASH: eSpaceImage_UVDT = (1) as eSpaceImage_UVDT;
pub const SI_UVDT_BLACK: eSpaceImage_UVDT = (2) as eSpaceImage_UVDT;
pub const SI_UVDT_WHITE: eSpaceImage_UVDT = (3) as eSpaceImage_UVDT;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceImage_UVDT_Stretch = u8;
pub const SI_UVDT_STRETCH_ANGLE: eSpaceImage_UVDT_Stretch = (0) as eSpaceImage_UVDT_Stretch;
pub const SI_UVDT_STRETCH_AREA: eSpaceImage_UVDT_Stretch = (1) as eSpaceImage_UVDT_Stretch;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceNla_Flag = i16;
pub const SNLA_FLAG_UNUSED_0: eSpaceNla_Flag = ((1 << 0)) as eSpaceNla_Flag;
pub const SNLA_FLAG_UNUSED_1: eSpaceNla_Flag = ((1 << 1)) as eSpaceNla_Flag;
pub const SNLA_DRAWTIME: eSpaceNla_Flag = ((1 << 2)) as eSpaceNla_Flag;
pub const SNLA_FLAG_UNUSED_3: eSpaceNla_Flag = ((1 << 3)) as eSpaceNla_Flag;
pub const SNLA_NOSTRIPCURVES: eSpaceNla_Flag = ((1 << 5)) as eSpaceNla_Flag;
pub const SNLA_NOREALTIMEUPDATES: eSpaceNla_Flag = ((1 << 6)) as eSpaceNla_Flag;
pub const SNLA_NOLOCALMARKERS: eSpaceNla_Flag = ((1 << 7)) as eSpaceNla_Flag;
pub const SNLA_SHOW_MARKERS: eSpaceNla_Flag = ((1 << 8)) as eSpaceNla_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceNodeOverlay_Flag = i32;
pub const SN_OVERLAY_SHOW_OVERLAYS: eSpaceNodeOverlay_Flag = ((1 << 1)) as eSpaceNodeOverlay_Flag;
pub const SN_OVERLAY_SHOW_WIRE_COLORS: eSpaceNodeOverlay_Flag = ((1 << 2)) as eSpaceNodeOverlay_Flag;
pub const SN_OVERLAY_SHOW_TIMINGS: eSpaceNodeOverlay_Flag = ((1 << 3)) as eSpaceNodeOverlay_Flag;
pub const SN_OVERLAY_SHOW_PATH: eSpaceNodeOverlay_Flag = ((1 << 4)) as eSpaceNodeOverlay_Flag;
pub const SN_OVERLAY_SHOW_NAMED_ATTRIBUTES: eSpaceNodeOverlay_Flag = ((1 << 5)) as eSpaceNodeOverlay_Flag;
pub const SN_OVERLAY_SHOW_PREVIEWS: eSpaceNodeOverlay_Flag = ((1 << 6)) as eSpaceNodeOverlay_Flag;
pub const SN_OVERLAY_SHOW_REROUTE_AUTO_LABELS: eSpaceNodeOverlay_Flag = ((1 << 7)) as eSpaceNodeOverlay_Flag;
pub const SN_OVERLAY_SHOW_RENDER_REGION: eSpaceNodeOverlay_Flag = ((1 << 8)) as eSpaceNodeOverlay_Flag;
pub const SN_OVERLAY_SHOW_TEXT_INFO: eSpaceNodeOverlay_Flag = ((1 << 9)) as eSpaceNodeOverlay_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceNodeOverlay_preview_shape = i32;
pub const SN_OVERLAY_PREVIEW_FLAT: eSpaceNodeOverlay_preview_shape = (0) as eSpaceNodeOverlay_preview_shape;
pub const SN_OVERLAY_PREVIEW_3D: eSpaceNodeOverlay_preview_shape = (1) as eSpaceNodeOverlay_preview_shape;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceNode_Flag = i16;
pub const SNODE_BACKDRAW: eSpaceNode_Flag = ((1 << 1)) as eSpaceNode_Flag;
pub const SNODE_SHOW_GPENCIL: eSpaceNode_Flag = ((1 << 2)) as eSpaceNode_Flag;
pub const SNODE_USE_ALPHA: eSpaceNode_Flag = ((1 << 3)) as eSpaceNode_Flag;
pub const SNODE_SHOW_ALPHA: eSpaceNode_Flag = ((1 << 4)) as eSpaceNode_Flag;
pub const SNODE_SHOW_R: eSpaceNode_Flag = ((1 << 7)) as eSpaceNode_Flag;
pub const SNODE_SHOW_G: eSpaceNode_Flag = ((1 << 8)) as eSpaceNode_Flag;
pub const SNODE_SHOW_B: eSpaceNode_Flag = ((1 << 9)) as eSpaceNode_Flag;
pub const SNODE_FLAG_UNUSED_5: eSpaceNode_Flag = ((1 << 5)) as eSpaceNode_Flag;
pub const SNODE_FLAG_UNUSED_6: eSpaceNode_Flag = ((1 << 6)) as eSpaceNode_Flag;
pub const SNODE_FLAG_UNUSED_10: eSpaceNode_Flag = ((1 << 10)) as eSpaceNode_Flag;
pub const SNODE_FLAG_UNUSED_11: eSpaceNode_Flag = ((1 << 11)) as eSpaceNode_Flag;
pub const SNODE_PIN: eSpaceNode_Flag = ((1 << 12)) as eSpaceNode_Flag;
pub const SNODE_FLAG_UNUSED_12: eSpaceNode_Flag = ((1 << 13)) as eSpaceNode_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceNode_Gizmo_Flag = u8;
pub const SNODE_GIZMO_HIDE: eSpaceNode_Gizmo_Flag = ((1 << 0)) as eSpaceNode_Gizmo_Flag;
pub const SNODE_GIZMO_HIDE_ACTIVE_NODE: eSpaceNode_Gizmo_Flag = ((1 << 1)) as eSpaceNode_Gizmo_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceNode_InsertOffsetDir = u8;
pub const SNODE_INSERTOFS_DIR_RIGHT: eSpaceNode_InsertOffsetDir = (0) as eSpaceNode_InsertOffsetDir;
pub const SNODE_INSERTOFS_DIR_LEFT: eSpaceNode_InsertOffsetDir = (1) as eSpaceNode_InsertOffsetDir;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceNode_ShaderFrom = u8;
pub const SNODE_SHADER_OBJECT: eSpaceNode_ShaderFrom = (0) as eSpaceNode_ShaderFrom;
pub const SNODE_SHADER_WORLD: eSpaceNode_ShaderFrom = (1) as eSpaceNode_ShaderFrom;
pub const SNODE_SHADER_LINESTYLE: eSpaceNode_ShaderFrom = (2) as eSpaceNode_ShaderFrom;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceNode_TexFrom = i16;
pub const SNODE_TEX_WORLD: eSpaceNode_TexFrom = (1) as eSpaceNode_TexFrom;
pub const SNODE_TEX_BRUSH: eSpaceNode_TexFrom = (2) as eSpaceNode_TexFrom;
pub const SNODE_TEX_LINESTYLE: eSpaceNode_TexFrom = (3) as eSpaceNode_TexFrom;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_Filter = i32;
pub const SO_FILTER_SEARCH: eSpaceOutliner_Filter = ((1 << 0)) as eSpaceOutliner_Filter;
pub const SO_FILTER_CLEARED_1: eSpaceOutliner_Filter = ((1 << 1)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OBJECT: eSpaceOutliner_Filter = ((1 << 2)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_CONTENT: eSpaceOutliner_Filter = ((1 << 3)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_CHILDREN: eSpaceOutliner_Filter = ((1 << 4)) as eSpaceOutliner_Filter;
pub const SO_FILTER_UNUSED_5: eSpaceOutliner_Filter = ((1 << 5)) as eSpaceOutliner_Filter;
pub const SO_FILTER_SHOW_SYSTEM_OVERRIDES: eSpaceOutliner_Filter = (SO_FILTER_UNUSED_5) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_MESH: eSpaceOutliner_Filter = ((1 << 6)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_ARMATURE: eSpaceOutliner_Filter = ((1 << 7)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_EMPTY: eSpaceOutliner_Filter = ((1 << 8)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_LAMP: eSpaceOutliner_Filter = ((1 << 9)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_CAMERA: eSpaceOutliner_Filter = ((1 << 10)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_OTHERS: eSpaceOutliner_Filter = ((1 << 11)) as eSpaceOutliner_Filter;
pub const SO_FILTER_OB_STATE_SELECTABLE: eSpaceOutliner_Filter = ((1 << 12)) as eSpaceOutliner_Filter;
pub const SO_FILTER_OB_STATE_VISIBLE: eSpaceOutliner_Filter = ((1 << 13)) as eSpaceOutliner_Filter;
pub const SO_FILTER_OB_STATE_INVERSE: eSpaceOutliner_Filter = ((1 << 14)) as eSpaceOutliner_Filter;
pub const SO_FILTER_OB_STATE_SELECTED: eSpaceOutliner_Filter = ((1 << 15)) as eSpaceOutliner_Filter;
pub const SO_FILTER_OB_STATE_ACTIVE: eSpaceOutliner_Filter = ((1 << 16)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_COLLECTION: eSpaceOutliner_Filter = ((1 << 17)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_VIEW_LAYERS: eSpaceOutliner_Filter = ((1 << 18)) as eSpaceOutliner_Filter;
pub const SO_FILTER_ID_TYPE: eSpaceOutliner_Filter = ((1 << 19)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_GREASE_PENCIL: eSpaceOutliner_Filter = ((1 << 20)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_DATA: eSpaceOutliner_Filter = ((1 << 21)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_ANIMATION: eSpaceOutliner_Filter = ((1 << 22)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_CONSTRAINTS: eSpaceOutliner_Filter = ((1 << 23)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_SHAPE_KEYS: eSpaceOutliner_Filter = ((1 << 24)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_MATERIAL: eSpaceOutliner_Filter = ((1 << 25)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_DEFGROUP: eSpaceOutliner_Filter = ((1 << 26)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_OB_MODIFIERS: eSpaceOutliner_Filter = ((1 << 27)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_ARMATURE_BONE_COLLECTION: eSpaceOutliner_Filter = ((1 << 28)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_GREASE_PENCIL_EFFECTS: eSpaceOutliner_Filter = ((1 << 29)) as eSpaceOutliner_Filter;
pub const SO_FILTER_NO_POSE_BONES: eSpaceOutliner_Filter = ((1 << 30)) as eSpaceOutliner_Filter;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_Flag = i16;
pub const SO_FLAG_UNUSED_1: eSpaceOutliner_Flag = ((1 << 2)) as eSpaceOutliner_Flag;
pub const SO_FLAG_UNUSED_4: eSpaceOutliner_Flag = ((1 << 4)) as eSpaceOutliner_Flag;
pub const SO_SYNC_SELECT: eSpaceOutliner_Flag = ((1 << 5)) as eSpaceOutliner_Flag;
pub const SO_MODE_COLUMN: eSpaceOutliner_Flag = ((1 << 6)) as eSpaceOutliner_Flag;
pub const SO_SCROLL_TO_ACTIVE: eSpaceOutliner_Flag = ((1 << 7)) as eSpaceOutliner_Flag;
pub const SO_EXPAND_ON_FOCUS: eSpaceOutliner_Flag = ((1 << 8)) as eSpaceOutliner_Flag;
pub const SO_USERS_COLUMN: eSpaceOutliner_Flag = ((1 << 9)) as eSpaceOutliner_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_LibOverrideViewMode = i16;
pub const SO_LIB_OVERRIDE_VIEW_PROPERTIES: eSpaceOutliner_LibOverrideViewMode = (0) as eSpaceOutliner_LibOverrideViewMode;
pub const SO_LIB_OVERRIDE_VIEW_HIERARCHIES: eSpaceOutliner_LibOverrideViewMode = (1) as eSpaceOutliner_LibOverrideViewMode;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_Mode = i16;
pub const SO_SCENES: eSpaceOutliner_Mode = (0) as eSpaceOutliner_Mode;
pub const SO_LIBRARIES: eSpaceOutliner_Mode = (7) as eSpaceOutliner_Mode;
pub const SO_SEQUENCE: eSpaceOutliner_Mode = (10) as eSpaceOutliner_Mode;
pub const SO_DATA_API: eSpaceOutliner_Mode = (11) as eSpaceOutliner_Mode;
pub const SO_ID_ORPHANS: eSpaceOutliner_Mode = (14) as eSpaceOutliner_Mode;
pub const SO_VIEW_LAYER: eSpaceOutliner_Mode = (15) as eSpaceOutliner_Mode;
pub const SO_OVERRIDES_LIBRARY: eSpaceOutliner_Mode = (16) as eSpaceOutliner_Mode;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_Search_Flags = u8;
pub const SO_FIND_CASE_SENSITIVE: eSpaceOutliner_Search_Flags = ((1 << 0)) as eSpaceOutliner_Search_Flags;
pub const SO_FIND_COMPLETE: eSpaceOutliner_Search_Flags = ((1 << 1)) as eSpaceOutliner_Search_Flags;
pub const SO_SEARCH_RECURSIVE: eSpaceOutliner_Search_Flags = ((1 << 2)) as eSpaceOutliner_Search_Flags;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_ShowRestrictFlag = u8;
pub const SO_RESTRICT_ENABLE: eSpaceOutliner_ShowRestrictFlag = ((1 << 0)) as eSpaceOutliner_ShowRestrictFlag;
pub const SO_RESTRICT_SELECT: eSpaceOutliner_ShowRestrictFlag = ((1 << 1)) as eSpaceOutliner_ShowRestrictFlag;
pub const SO_RESTRICT_HIDE: eSpaceOutliner_ShowRestrictFlag = ((1 << 2)) as eSpaceOutliner_ShowRestrictFlag;
pub const SO_RESTRICT_VIEWPORT: eSpaceOutliner_ShowRestrictFlag = ((1 << 3)) as eSpaceOutliner_ShowRestrictFlag;
pub const SO_RESTRICT_RENDER: eSpaceOutliner_ShowRestrictFlag = ((1 << 4)) as eSpaceOutliner_ShowRestrictFlag;
pub const SO_RESTRICT_HOLDOUT: eSpaceOutliner_ShowRestrictFlag = ((1 << 5)) as eSpaceOutliner_ShowRestrictFlag;
pub const SO_RESTRICT_INDIRECT_ONLY: eSpaceOutliner_ShowRestrictFlag = ((1 << 6)) as eSpaceOutliner_ShowRestrictFlag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_SortMethod = i16;
pub const SO_SORT_NONE: eSpaceOutliner_SortMethod = (0) as eSpaceOutliner_SortMethod;
pub const SO_SORT_ALPHA: eSpaceOutliner_SortMethod = (1) as eSpaceOutliner_SortMethod;
pub const SO_SORT_CUSTOM: eSpaceOutliner_SortMethod = (2) as eSpaceOutliner_SortMethod;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_StateFilter = u8;
pub const SO_FILTER_OB_ALL: eSpaceOutliner_StateFilter = (0) as eSpaceOutliner_StateFilter;
pub const SO_FILTER_OB_VISIBLE: eSpaceOutliner_StateFilter = (1) as eSpaceOutliner_StateFilter;
pub const SO_FILTER_OB_HIDDEN: eSpaceOutliner_StateFilter = (2) as eSpaceOutliner_StateFilter;
pub const SO_FILTER_OB_SELECTED: eSpaceOutliner_StateFilter = (3) as eSpaceOutliner_StateFilter;
pub const SO_FILTER_OB_ACTIVE: eSpaceOutliner_StateFilter = (4) as eSpaceOutliner_StateFilter;
pub const SO_FILTER_OB_SELECTABLE: eSpaceOutliner_StateFilter = (5) as eSpaceOutliner_StateFilter;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceOutliner_StoreFlag = i16;
pub const SO_TREESTORE_CLEANUP: eSpaceOutliner_StoreFlag = ((1 << 0)) as eSpaceOutliner_StoreFlag;
pub const SO_TREESTORE_UNUSED_1: eSpaceOutliner_StoreFlag = ((1 << 1)) as eSpaceOutliner_StoreFlag;
pub const SO_TREESTORE_REBUILD: eSpaceOutliner_StoreFlag = ((1 << 2)) as eSpaceOutliner_StoreFlag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_Displays = u8;
pub const SEQ_VIEW_SEQUENCE: eSpaceSeq_Displays = (1) as eSpaceSeq_Displays;
pub const SEQ_VIEW_PREVIEW: eSpaceSeq_Displays = (2) as eSpaceSeq_Displays;
pub const SEQ_VIEW_SEQUENCE_PREVIEW: eSpaceSeq_Displays = (3) as eSpaceSeq_Displays;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_DrawFlag = u8;
pub const SEQ_DRAW_UNUSED_0: eSpaceSeq_DrawFlag = ((1 << 0)) as eSpaceSeq_DrawFlag;
pub const SEQ_DRAW_UNUSED_1: eSpaceSeq_DrawFlag = ((1 << 1)) as eSpaceSeq_DrawFlag;
pub const SEQ_DRAW_EDIT_POINT_PREVIEW: eSpaceSeq_DrawFlag = ((1 << 2)) as eSpaceSeq_DrawFlag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_Flag = i32;
pub const SEQ_DRAWFRAMES: eSpaceSeq_Flag = ((1 << 0)) as eSpaceSeq_Flag;
pub const SEQ_MARKER_TRANS: eSpaceSeq_Flag = ((1 << 1)) as eSpaceSeq_Flag;
pub const SEQ_DRAW_COLOR_SEPARATED_UNUSED_2: eSpaceSeq_Flag = ((1 << 2)) as eSpaceSeq_Flag;
pub const SEQ_CLAMP_VIEW: eSpaceSeq_Flag = ((1 << 3)) as eSpaceSeq_Flag;
pub const SPACE_SEQ_DESELECT_STRIP_HANDLE: eSpaceSeq_Flag = ((1 << 4)) as eSpaceSeq_Flag;
pub const SPACE_SEQ_FLAG_UNUSED_5: eSpaceSeq_Flag = ((1 << 5)) as eSpaceSeq_Flag;
pub const SEQ_USE_ALPHA: eSpaceSeq_Flag = ((1 << 6)) as eSpaceSeq_Flag;
pub const SPACE_SEQ_FLAG_UNUSED_10: eSpaceSeq_Flag = ((1 << 10)) as eSpaceSeq_Flag;
pub const SEQ_SHOW_MARKERS: eSpaceSeq_Flag = ((1 << 11)) as eSpaceSeq_Flag;
pub const SEQ_ZOOM_TO_FIT: eSpaceSeq_Flag = ((1 << 12)) as eSpaceSeq_Flag;
pub const SEQ_SHOW_OVERLAY: eSpaceSeq_Flag = ((1 << 13)) as eSpaceSeq_Flag;
pub const SPACE_SEQ_FLAG_UNUSED_14: eSpaceSeq_Flag = ((1 << 14)) as eSpaceSeq_Flag;
pub const SPACE_SEQ_FLAG_UNUSED_15: eSpaceSeq_Flag = ((1 << 15)) as eSpaceSeq_Flag;
pub const SPACE_SEQ_FLAG_UNUSED_16: eSpaceSeq_Flag = ((1 << 16)) as eSpaceSeq_Flag;
pub const SEQ_USE_PROXIES: eSpaceSeq_Flag = ((1 << 17)) as eSpaceSeq_Flag;
pub const SEQ_SHOW_GRID: eSpaceSeq_Flag = ((1 << 18)) as eSpaceSeq_Flag;
pub const SEQ_SHOW_SCRUBBING_REGION: eSpaceSeq_Flag = ((1 << 19)) as eSpaceSeq_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_Gizmo_Flag = u8;
pub const SEQ_GIZMO_HIDE: eSpaceSeq_Gizmo_Flag = ((1 << 0)) as eSpaceSeq_Gizmo_Flag;
pub const SEQ_GIZMO_HIDE_NAVIGATE: eSpaceSeq_Gizmo_Flag = ((1 << 1)) as eSpaceSeq_Gizmo_Flag;
pub const SEQ_GIZMO_HIDE_CONTEXT: eSpaceSeq_Gizmo_Flag = ((1 << 2)) as eSpaceSeq_Gizmo_Flag;
pub const SEQ_GIZMO_HIDE_TOOL: eSpaceSeq_Gizmo_Flag = ((1 << 3)) as eSpaceSeq_Gizmo_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_OverlayFrameType = u8;
pub const SEQ_OVERLAY_FRAME_TYPE_RECT: eSpaceSeq_OverlayFrameType = (0) as eSpaceSeq_OverlayFrameType;
pub const SEQ_OVERLAY_FRAME_TYPE_REFERENCE: eSpaceSeq_OverlayFrameType = (1) as eSpaceSeq_OverlayFrameType;
pub const SEQ_OVERLAY_FRAME_TYPE_CURRENT: eSpaceSeq_OverlayFrameType = (2) as eSpaceSeq_OverlayFrameType;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_Proxy_RenderSize = i16;
pub const SEQ_RENDER_SIZE_NONE: eSpaceSeq_Proxy_RenderSize = (-1) as eSpaceSeq_Proxy_RenderSize;
pub const SEQ_RENDER_SIZE_SCENE: eSpaceSeq_Proxy_RenderSize = (0) as eSpaceSeq_Proxy_RenderSize;
pub const SEQ_RENDER_SIZE_PROXY_25: eSpaceSeq_Proxy_RenderSize = (25) as eSpaceSeq_Proxy_RenderSize;
pub const SEQ_RENDER_SIZE_PROXY_50: eSpaceSeq_Proxy_RenderSize = (50) as eSpaceSeq_Proxy_RenderSize;
pub const SEQ_RENDER_SIZE_PROXY_75: eSpaceSeq_Proxy_RenderSize = (75) as eSpaceSeq_Proxy_RenderSize;
pub const SEQ_RENDER_SIZE_PROXY_100: eSpaceSeq_Proxy_RenderSize = (99) as eSpaceSeq_Proxy_RenderSize;
pub const SEQ_RENDER_SIZE_FULL_DEPRECATED: eSpaceSeq_Proxy_RenderSize = (100) as eSpaceSeq_Proxy_RenderSize;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_RegionType = i16;
pub const SEQ_DRAW_IMG_IMBUF: eSpaceSeq_RegionType = (1) as eSpaceSeq_RegionType;
pub const SEQ_DRAW_IMG_WAVEFORM: eSpaceSeq_RegionType = (2) as eSpaceSeq_RegionType;
pub const SEQ_DRAW_IMG_VECTORSCOPE: eSpaceSeq_RegionType = (3) as eSpaceSeq_RegionType;
pub const SEQ_DRAW_IMG_HISTOGRAM: eSpaceSeq_RegionType = (4) as eSpaceSeq_RegionType;
pub const SEQ_DRAW_IMG_RGBPARADE: eSpaceSeq_RegionType = (5) as eSpaceSeq_RegionType;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_SequencerCacheOverlay_Flag = i32;
pub const SEQ_CACHE_SHOW: eSpaceSeq_SequencerCacheOverlay_Flag = ((1 << 1)) as eSpaceSeq_SequencerCacheOverlay_Flag;
pub const SEQ_CACHE_SHOW_RAW: eSpaceSeq_SequencerCacheOverlay_Flag = ((1 << 2)) as eSpaceSeq_SequencerCacheOverlay_Flag;
pub const SEQ_CACHE_SHOW_FINAL_OUT: eSpaceSeq_SequencerCacheOverlay_Flag = ((1 << 5)) as eSpaceSeq_SequencerCacheOverlay_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_SequencerPreviewOverlay_Flag = i32;
pub const SEQ_PREVIEW_SHOW_2D_CURSOR: eSpaceSeq_SequencerPreviewOverlay_Flag = ((1 << 1)) as eSpaceSeq_SequencerPreviewOverlay_Flag;
pub const SEQ_PREVIEW_SHOW_OUTLINE_SELECTED: eSpaceSeq_SequencerPreviewOverlay_Flag = ((1 << 2)) as eSpaceSeq_SequencerPreviewOverlay_Flag;
pub const SEQ_PREVIEW_SHOW_SAFE_MARGINS: eSpaceSeq_SequencerPreviewOverlay_Flag = ((1 << 3)) as eSpaceSeq_SequencerPreviewOverlay_Flag;
pub const SEQ_PREVIEW_SHOW_GPENCIL: eSpaceSeq_SequencerPreviewOverlay_Flag = ((1 << 4)) as eSpaceSeq_SequencerPreviewOverlay_Flag;
pub const SEQ_PREVIEW_SHOW_SAFE_CENTER: eSpaceSeq_SequencerPreviewOverlay_Flag = ((1 << 9)) as eSpaceSeq_SequencerPreviewOverlay_Flag;
pub const SEQ_PREVIEW_SHOW_METADATA: eSpaceSeq_SequencerPreviewOverlay_Flag = ((1 << 10)) as eSpaceSeq_SequencerPreviewOverlay_Flag;
pub const SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES: eSpaceSeq_SequencerPreviewOverlay_Flag = ((1 << 11)) as eSpaceSeq_SequencerPreviewOverlay_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eSpaceSeq_SequencerTimelineOverlay_Flag = i32;
pub const SEQ_TIMELINE_SHOW_STRIP_OFFSETS: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 1)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_STRIP_END_THUMBNAILS: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 2)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_SHOW_STRIP_COLOR_TAG: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 3)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_SHOW_STRIP_RETIMING: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 4)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_SHOW_FCURVES: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 5)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_ALL_WAVEFORMS: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 7)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_NO_WAVEFORMS: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 8)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_WAVEFORMS_HALF: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 9)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_SHOW_STRIP_NAME: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 14)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_SHOW_STRIP_SOURCE: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 15)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_SHOW_STRIP_DURATION: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 16)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_SHOW_GRID: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 18)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_CONTINUOUS_THUMBNAILS: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 19)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_MIDDLE_THUMBNAILS: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 20)) as eSpaceSeq_SequencerTimelineOverlay_Flag;
pub const SEQ_TIMELINE_SHOW_THUMBNAILS: eSpaceSeq_SequencerTimelineOverlay_Flag = ((1 << 21)) as eSpaceSeq_SequencerTimelineOverlay_Flag;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eSpaceText_Flags = i16;
pub const ST_SCROLL_SELECT: eSpaceText_Flags = ((1 << 0)) as eSpaceText_Flags;
pub const ST_FLAG_UNUSED_4: eSpaceText_Flags = ((1 << 4)) as eSpaceText_Flags;
pub const ST_FIND_WRAP: eSpaceText_Flags = ((1 << 5)) as eSpaceText_Flags;
pub const ST_FIND_ALL: eSpaceText_Flags = ((1 << 6)) as eSpaceText_Flags;
pub const ST_SHOW_MARGIN: eSpaceText_Flags = ((1 << 7)) as eSpaceText_Flags;
pub const ST_MATCH_CASE: eSpaceText_Flags = ((1 << 8)) as eSpaceText_Flags;
pub const ST_FLAG_UNUSED_9: eSpaceText_Flags = ((1 << 9)) as eSpaceText_Flags;

/// Neighbour enum duplicated from DNA_space_enums.h.
/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eSpace_Link_Flag = u8;
pub const SPACE_FLAG_TYPE_TEMPORARY: eSpace_Link_Flag = ((1 << 0)) as eSpace_Link_Flag;
pub const SPACE_FLAG_TYPE_WAS_ACTIVE: eSpace_Link_Flag = ((1 << 1)) as eSpace_Link_Flag;

/// Neighbour enum duplicated from DNA_view3d_types.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eView3D_Around = i32;
pub const V3D_AROUND_CENTER_BOUNDS: eView3D_Around = (0) as eView3D_Around;
pub const V3D_AROUND_CENTER_MEDIAN: eView3D_Around = (3) as eView3D_Around;
pub const V3D_AROUND_CURSOR: eView3D_Around = (1) as eView3D_Around;
pub const V3D_AROUND_LOCAL_ORIGINS: eView3D_Around = (2) as eView3D_Around;
pub const V3D_AROUND_ACTIVE: eView3D_Around = (4) as eView3D_Around;

/// Neighbour struct duplicated from DNA_tracking_types.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingMarker {
    pub pos: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub framenr: i32,
    pub flag: TrackingMarkerFlag,
}
impl MovieTrackingMarker {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        pos: [0.0f, 0.0f],
        pattern_corners: [[0.0; 2]; 4],
        search_min: [0.0; 2],
        search_max: [0.0; 2],
        framenr: 0,
        flag: 0,
    };
}
impl Default for MovieTrackingMarker {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Neighbour enum duplicated from DNA_color_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eHistogram_Flag = i16;
pub const HISTO_FLAG_LINE: eHistogram_Flag = ((1 << 0)) as eHistogram_Flag;
pub const HISTO_FLAG_SAMPLELINE: eHistogram_Flag = ((1 << 1)) as eHistogram_Flag;

/// Neighbour enum duplicated from DNA_color_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eHistogram_Mode = i16;
pub const HISTO_MODE_LUMA: eHistogram_Mode = (0) as eHistogram_Mode;
pub const HISTO_MODE_RGB: eHistogram_Mode = (1) as eHistogram_Mode;
pub const HISTO_MODE_R: eHistogram_Mode = (2) as eHistogram_Mode;
pub const HISTO_MODE_G: eHistogram_Mode = (3) as eHistogram_Mode;
pub const HISTO_MODE_B: eHistogram_Mode = (4) as eHistogram_Mode;
pub const HISTO_MODE_ALPHA: eHistogram_Mode = (5) as eHistogram_Mode;

/// Neighbour enum duplicated from DNA_image_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eImageUser_Flag = i16;
pub const IMA_ANIM_ALWAYS: eImageUser_Flag = (1 << 0) as eImageUser_Flag;
pub const IMA_SHOW_SEQUENCER_SCENE: eImageUser_Flag = (1 << 1) as eImageUser_Flag;
pub const IMA_NEED_FRAME_RECALC: eImageUser_Flag = (1 << 3) as eImageUser_Flag;
pub const IMA_SHOW_STEREO: eImageUser_Flag = (1 << 4) as eImageUser_Flag;
pub const IMA_USER_FRAME_IN_RANGE: eImageUser_Flag = ((1 << 10)) as eImageUser_Flag;

/// Neighbour enum duplicated from DNA_movieclip_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eMovieClipProxy_RenderFlag = i16;
pub const MCLIP_PROXY_RENDER_UNDISTORT: eMovieClipProxy_RenderFlag = (1) as eMovieClipProxy_RenderFlag;
pub const MCLIP_PROXY_RENDER_USE_FALLBACK_RENDER: eMovieClipProxy_RenderFlag = (2) as eMovieClipProxy_RenderFlag;

/// Neighbour enum duplicated from DNA_movieclip_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eMovieClipProxy_RenderSize = i16;
pub const MCLIP_PROXY_RENDER_SIZE_FULL: eMovieClipProxy_RenderSize = (0) as eMovieClipProxy_RenderSize;
pub const MCLIP_PROXY_RENDER_SIZE_25: eMovieClipProxy_RenderSize = (1) as eMovieClipProxy_RenderSize;
pub const MCLIP_PROXY_RENDER_SIZE_50: eMovieClipProxy_RenderSize = (2) as eMovieClipProxy_RenderSize;
pub const MCLIP_PROXY_RENDER_SIZE_75: eMovieClipProxy_RenderSize = (3) as eMovieClipProxy_RenderSize;
pub const MCLIP_PROXY_RENDER_SIZE_100: eMovieClipProxy_RenderSize = (4) as eMovieClipProxy_RenderSize;

/// Neighbour enum duplicated from DNA_color_types.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eScopes_VecscopeMode = i32;
pub const SCOPES_VECSCOPE_RGB: eScopes_VecscopeMode = (0) as eScopes_VecscopeMode;
pub const SCOPES_VECSCOPE_LUMA: eScopes_VecscopeMode = (1) as eScopes_VecscopeMode;

/// Neighbour enum duplicated from DNA_color_types.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eScopes_WaveformMode = i32;
pub const SCOPES_WAVEFRM_LUMA: eScopes_WaveformMode = (0) as eScopes_WaveformMode;
pub const SCOPES_WAVEFRM_RGB_PARADE: eScopes_WaveformMode = (1) as eScopes_WaveformMode;
pub const SCOPES_WAVEFRM_YCC_601: eScopes_WaveformMode = (2) as eScopes_WaveformMode;
pub const SCOPES_WAVEFRM_YCC_709: eScopes_WaveformMode = (3) as eScopes_WaveformMode;
pub const SCOPES_WAVEFRM_YCC_JPEG: eScopes_WaveformMode = (4) as eScopes_WaveformMode;
pub const SCOPES_WAVEFRM_RGB: eScopes_WaveformMode = (5) as eScopes_WaveformMode;

/// Neighbour enum duplicated from DNA_view2d_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_Align = i16;
pub const V2D_ALIGN_FREE: eView2D_Align = (0) as eView2D_Align;
pub const V2D_ALIGN_NO_POS_X: eView2D_Align = ((1 << 0)) as eView2D_Align;
pub const V2D_ALIGN_NO_NEG_X: eView2D_Align = ((1 << 1)) as eView2D_Align;
pub const V2D_ALIGN_NO_POS_Y: eView2D_Align = ((1 << 2)) as eView2D_Align;
pub const V2D_ALIGN_NO_NEG_Y: eView2D_Align = ((1 << 3)) as eView2D_Align;

/// Neighbour enum duplicated from DNA_view2d_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_Flag = i16;
pub const V2D_VIEWSYNC_SCREEN_TIME: eView2D_Flag = ((1 << 0)) as eView2D_Flag;
pub const V2D_VIEWSYNC_AREA_VERTICAL: eView2D_Flag = ((1 << 1)) as eView2D_Flag;
pub const V2D_PIXELOFS_X: eView2D_Flag = ((1 << 2)) as eView2D_Flag;
pub const V2D_PIXELOFS_Y: eView2D_Flag = ((1 << 3)) as eView2D_Flag;
pub const V2D_IS_NAVIGATING: eView2D_Flag = ((1 << 9)) as eView2D_Flag;
pub const V2D_IS_INIT: eView2D_Flag = ((1 << 10)) as eView2D_Flag;
pub const V2D_SNAP_TO_PAGESIZE_Y: eView2D_Flag = ((1 << 11)) as eView2D_Flag;
pub const V2D_ZOOM_IGNORE_KEEPOFS: eView2D_Flag = ((1 << 12)) as eView2D_Flag;

/// Neighbour enum duplicated from DNA_view2d_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_KeepOfs = i16;
pub const V2D_LOCKOFS_X: eView2D_KeepOfs = ((1 << 1)) as eView2D_KeepOfs;
pub const V2D_LOCKOFS_Y: eView2D_KeepOfs = ((1 << 2)) as eView2D_KeepOfs;
pub const V2D_KEEPOFS_X: eView2D_KeepOfs = ((1 << 3)) as eView2D_KeepOfs;
pub const V2D_KEEPOFS_Y: eView2D_KeepOfs = ((1 << 4)) as eView2D_KeepOfs;

/// Neighbour enum duplicated from DNA_view2d_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_KeepTot = i16;
pub const V2D_KEEPTOT_FREE: eView2D_KeepTot = (0) as eView2D_KeepTot;
pub const V2D_KEEPTOT_BOUNDS: eView2D_KeepTot = (1) as eView2D_KeepTot;
pub const V2D_KEEPTOT_STRICT: eView2D_KeepTot = (2) as eView2D_KeepTot;

/// Neighbour enum duplicated from DNA_view2d_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_KeepZoom = i16;
pub const V2D_LIMITZOOM: eView2D_KeepZoom = ((1 << 0)) as eView2D_KeepZoom;
pub const V2D_KEEPASPECT: eView2D_KeepZoom = ((1 << 1)) as eView2D_KeepZoom;
pub const V2D_KEEPZOOM: eView2D_KeepZoom = ((1 << 2)) as eView2D_KeepZoom;
pub const V2D_LOCKZOOM_X: eView2D_KeepZoom = ((1 << 8)) as eView2D_KeepZoom;
pub const V2D_LOCKZOOM_Y: eView2D_KeepZoom = ((1 << 9)) as eView2D_KeepZoom;

/// Neighbour enum duplicated from DNA_view2d_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_Scroll = i16;
pub const V2D_SCROLL_LEFT: eView2D_Scroll = ((1 << 0)) as eView2D_Scroll;
pub const V2D_SCROLL_RIGHT: eView2D_Scroll = ((1 << 1)) as eView2D_Scroll;
pub const V2D_SCROLL_VERTICAL: eView2D_Scroll = ((V2D_SCROLL_LEFT | V2D_SCROLL_RIGHT)) as eView2D_Scroll;
pub const V2D_SCROLL_TOP: eView2D_Scroll = ((1 << 2)) as eView2D_Scroll;
pub const V2D_SCROLL_BOTTOM: eView2D_Scroll = ((1 << 3)) as eView2D_Scroll;
pub const V2D_SCROLL_HORIZONTAL: eView2D_Scroll = ((V2D_SCROLL_TOP | V2D_SCROLL_BOTTOM)) as eView2D_Scroll;
pub const V2D_SCROLL_VERTICAL_HANDLES: eView2D_Scroll = ((1 << 5)) as eView2D_Scroll;
pub const V2D_SCROLL_HORIZONTAL_HANDLES: eView2D_Scroll = ((1 << 6)) as eView2D_Scroll;
pub const V2D_SCROLL_VERTICAL_HIDE: eView2D_Scroll = ((1 << 7)) as eView2D_Scroll;
pub const V2D_SCROLL_HORIZONTAL_HIDE: eView2D_Scroll = ((1 << 8)) as eView2D_Scroll;
pub const V2D_SCROLL_VERTICAL_FULLR: eView2D_Scroll = ((1 << 9)) as eView2D_Scroll;
pub const V2D_SCROLL_HORIZONTAL_FULLR: eView2D_Scroll = ((1 << 10)) as eView2D_Scroll;

/// Neighbour enum duplicated from DNA_view2d_types.h.
/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_ScrollUI = i16;
pub const V2D_SCROLL_H_ACTIVE: eView2D_ScrollUI = ((1 << 0)) as eView2D_ScrollUI;
pub const V2D_SCROLL_V_ACTIVE: eView2D_ScrollUI = ((1 << 1)) as eView2D_ScrollUI;

/// Neighbour enum duplicated from DNA_tracking_types.h.
/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingMarkerFlag = i32;
pub const MARKER_DISABLED: TrackingMarkerFlag = ((1 << 0)) as TrackingMarkerFlag;
pub const MARKER_TRACKED: TrackingMarkerFlag = ((1 << 1)) as TrackingMarkerFlag;
pub const MARKER_GRAPH_SEL_X: TrackingMarkerFlag = ((1 << 2)) as TrackingMarkerFlag;
pub const MARKER_GRAPH_SEL_Y: TrackingMarkerFlag = ((1 << 3)) as TrackingMarkerFlag;
pub const MARKER_GRAPH_SEL: TrackingMarkerFlag = ((MARKER_GRAPH_SEL_X | MARKER_GRAPH_SEL_Y)) as TrackingMarkerFlag;

/// Constant duplicated from DNA_space_enums.h.
pub const SC_SHOW_CURSOR: i32 = ((1 << 1)) as i32;
/// Constant duplicated from DNA_space_enums.h.
pub const SC_SHOW_OVERLAYS: i32 = ((1 << 0)) as i32;
/// Constant duplicated from DNA_space_enums.h.
pub const SPACE_CLIP: u8 = (20) as u8;
/// Clear a text space script callbacks and flags (original macro).
pub fn script_set_null(script: &mut SpaceText) {
    script.py_draw = core::ptr::null_mut();
    script.py_event = core::ptr::null_mut();
    script.py_button = core::ptr::null_mut();
    script.py_browsercallback = core::ptr::null_mut();
    script.py_globaldict = core::ptr::null_mut();
    script.flags = 0;
}


#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceLink {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
}
impl SpaceLink {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
    };
}
impl Default for SpaceLink {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceInfo {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub rpt_mask: u8,
    pub _pad: [u8; 7],
}
impl SpaceInfo {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        rpt_mask: 0,
        _pad: [0; 7],
    };
}
impl Default for SpaceInfo {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct SpaceProperties {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub v2d: View2D,
    pub space_subtype: i16,
    pub mainb: eSpaceButtons_Context,
    pub mainbo: eSpaceButtons_Context,
    pub mainbuser: eSpaceButtons_Context,
    pub visible_tabs: u32,
    pub preview: i16,
    pub flag: eSpaceButtons_Flag,
    pub outliner_sync: eSpaceButtons_OutlinerSync,
    pub path: *mut core::ffi::c_void,
    pub pathflag: i32,
    pub dataicon: i32,
    pub pinid: *mut ID,
    pub texuser: *mut core::ffi::c_void,
    pub runtime: *mut SpaceProperties_Runtime,
}
impl SpaceProperties {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        v2d: View2D::DEFAULT_CONST,
        space_subtype: 0,
        mainb: BCONTEXT_RENDER,
        mainbo: BCONTEXT_RENDER,
        mainbuser: BCONTEXT_RENDER,
        visible_tabs: 0,
        preview: 0,
        flag: 0,
        outliner_sync: PROPERTIES_SYNC_AUTO,
        path: core::ptr::null_mut(),
        pathflag: 0,
        dataicon: 0,
        pinid: core::ptr::null_mut(),
        texuser: core::ptr::null_mut(),
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceProperties {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceOutliner {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub v2d: View2D,
    pub treestore: *mut BLI_mempool,
    pub search_string: [u8; 64],
    pub flag: eSpaceOutliner_Flag,
    pub outlinevis: eSpaceOutliner_Mode,
    pub lib_override_view_mode: eSpaceOutliner_LibOverrideViewMode,
    pub storeflag: eSpaceOutliner_StoreFlag,
    pub search_flags: eSpaceOutliner_Search_Flags,
    pub _pad: [u8; 6],
    pub sync_select_dirty: u8,
    pub filter: eSpaceOutliner_Filter,
    pub filter_state: eSpaceOutliner_StateFilter,
    pub show_restrict_flags: eSpaceOutliner_ShowRestrictFlag,
    pub filter_id_type: i16,
    pub sort_method: eSpaceOutliner_SortMethod,
    pub _pad1: [u8; 6],
    pub runtime: *mut SpaceOutliner_Runtime,
}
impl SpaceOutliner {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        v2d: View2D::DEFAULT_CONST,
        treestore: core::ptr::null_mut(),
        search_string: dna_str(""),
        flag: 0,
        outlinevis: SO_SCENES,
        lib_override_view_mode: SO_LIB_OVERRIDE_VIEW_PROPERTIES,
        storeflag: 0,
        search_flags: 0,
        _pad: [0; 6],
        sync_select_dirty: 0,
        filter: 0,
        filter_state: SO_FILTER_OB_ALL,
        show_restrict_flags: 0,
        filter_id_type: 0,
        sort_method: SO_SORT_CUSTOM,
        _pad1: [0; 6],
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceOutliner {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceGraph {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub v2d: View2D,
    pub ads: *mut bDopeSheet,
    pub mode: eGraphEdit_Mode,
    pub autosnap: i16,
    pub flag: eGraphEdit_Flag,
    pub cursorTime: f32,
    pub cursorVal: f32,
    pub around: i32,
    pub local_view_bit: u16,
    pub _pad1: [u8; 2],
    pub local_view_visible_region_before: rctf,
    pub channel_ui_states: ListBase,
    pub active_channel_identifier: SpaceChannelDNAIdentifier,
    pub runtime: *mut SpaceGraph_Runtime,
}
impl SpaceGraph {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        v2d: View2D::DEFAULT_CONST,
        ads: core::ptr::null_mut(),
        mode: SIPO_MODE_ANIMATION,
        autosnap: 0,
        flag: 0,
        cursorTime: 0.0,
        cursorVal: 0.0,
        around: 0,
        local_view_bit: 0,
        _pad1: [0; 2],
        local_view_visible_region_before: rctf::DEFAULT_CONST,
        channel_ui_states: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        active_channel_identifier: SpaceChannelDNAIdentifier::DEFAULT_CONST,
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceGraph {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceNla {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub autosnap: i16,
    pub flag: eSpaceNla_Flag,
    pub _pad: [u8; 4],
    pub ads: *mut bDopeSheet,
    pub v2d: View2D,
}
impl SpaceNla {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        autosnap: 0,
        flag: 0,
        _pad: [0; 4],
        ads: core::ptr::null_mut(),
        v2d: View2D::DEFAULT_CONST,
    };
}
impl Default for SpaceNla {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SequencerPreviewOverlay {
    pub flag: eSpaceSeq_SequencerPreviewOverlay_Flag,
    pub composition_guide_flags: eCompositionGuideFlags,
    pub _pad: [u8; 2],
    pub composition_guide_color: [f32; 4],
}
impl SequencerPreviewOverlay {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: SEQ_PREVIEW_SHOW_GPENCIL |
                                                SEQ_PREVIEW_SHOW_OUTLINE_SELECTED |
                                                SEQ_PREVIEW_SHOW_METADATA |
                                                SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES,
        composition_guide_flags: 0,
        _pad: [0; 2],
        composition_guide_color: [0.5f, 0.5f, 0.5f, 1.0f],
    };
}
impl Default for SequencerPreviewOverlay {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SequencerTimelineOverlay {
    pub flag: eSpaceSeq_SequencerTimelineOverlay_Flag,
    pub _pad0: [u8; 4],
}
impl SequencerTimelineOverlay {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: SEQ_TIMELINE_SHOW_STRIP_NAME |
                                                 SEQ_TIMELINE_SHOW_STRIP_SOURCE |
                                                 SEQ_TIMELINE_SHOW_STRIP_DURATION |
                                                 SEQ_TIMELINE_SHOW_GRID |
                                                 SEQ_TIMELINE_SHOW_FCURVES |
                                                 SEQ_TIMELINE_SHOW_STRIP_COLOR_TAG |
                                                 SEQ_TIMELINE_SHOW_STRIP_RETIMING |
                                                 SEQ_TIMELINE_WAVEFORMS_HALF |
                                                 SEQ_TIMELINE_SHOW_THUMBNAILS |
                                                 SEQ_TIMELINE_STRIP_END_THUMBNAILS,
        _pad0: [0; 4],
    };
}
impl Default for SequencerTimelineOverlay {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SequencerCacheOverlay {
    pub flag: eSpaceSeq_SequencerCacheOverlay_Flag,
    pub _pad0: [u8; 4],
}
impl SequencerCacheOverlay {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: SEQ_CACHE_SHOW | SEQ_CACHE_SHOW_FINAL_OUT,
        _pad0: [0; 4],
    };
}
impl Default for SequencerCacheOverlay {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceSeq {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub v2d: View2D,
    pub xof: f32,
    pub yof: f32,
    pub mainb: eSpaceSeq_RegionType,
    pub render_size: eSpaceSeq_Proxy_RenderSize,
    pub chanshown: i16,
    pub zebra: i16,
    pub flag: eSpaceSeq_Flag,
    pub zoom: f32,
    pub view: eSpaceSeq_Displays,
    pub overlay_frame_type: eSpaceSeq_OverlayFrameType,
    pub draw_flag: eSpaceSeq_DrawFlag,
    pub gizmo_flag: eSpaceSeq_Gizmo_Flag,
    pub _pad: [u8; 4],
    pub cursor: [f32; 2],
    pub gpd: *mut bGPdata,
    pub preview_overlay: SequencerPreviewOverlay,
    pub timeline_overlay: SequencerTimelineOverlay,
    pub cache_overlay: SequencerCacheOverlay,
    pub multiview_eye: u8,
    pub _pad2: [u8; 7],
    pub runtime: *mut SpaceSeq_Runtime,
}
impl SpaceSeq {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        v2d: View2D::DEFAULT_CONST,
        xof: 0.0,
        yof: 0.0,
        mainb: SEQ_DRAW_IMG_IMBUF,
        render_size: SEQ_RENDER_SIZE_SCENE,
        chanshown: 0,
        zebra: 0,
        flag: SEQ_USE_ALPHA | SEQ_SHOW_MARKERS | SEQ_ZOOM_TO_FIT | SEQ_SHOW_OVERLAY,
        zoom: 0.0,
        view: SEQ_VIEW_SEQUENCE,
        overlay_frame_type: SEQ_OVERLAY_FRAME_TYPE_RECT,
        draw_flag: SEQ_DRAW_EDIT_POINT_PREVIEW,
        gizmo_flag: 0,
        _pad: [0; 4],
        cursor: [0.0; 2],
        gpd: core::ptr::null_mut(),
        preview_overlay: SequencerPreviewOverlay::DEFAULT_CONST,
        timeline_overlay: SequencerTimelineOverlay::DEFAULT_CONST,
        cache_overlay: SequencerCacheOverlay::DEFAULT_CONST,
        multiview_eye: 0,
        _pad2: [0; 7],
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceSeq {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaskSpaceInfo {
    pub mask: *mut Mask,
    pub draw_flag: MaskDrawFlag,
    pub draw_type: MaskDrawType,
    pub overlay_mode: MaskOverlayMode,
    pub _pad3: [u8; 1],
    pub blend_factor: f32,
}
impl MaskSpaceInfo {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        mask: core::ptr::null_mut(),
        draw_flag: MASK_DRAWFLAG_SPLINE,
        draw_type: MASK_DT_OUTLINE,
        overlay_mode: MASK_OVERLAY_ALPHACHANNEL,
        _pad3: [0; 1],
        blend_factor: 0.7,
    };
}
impl Default for MaskSpaceInfo {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct FileSelectParams {
    pub title: [u8; 96],
    pub dir: [u8; 1282],
    pub file: [u8; 256],
    pub renamefile: [u8; 256],
    pub rename_flag: eFileSel_Params_RenameFlag,
    pub _pad: [u8; 4],
    pub rename_id: *mut ID,
    pub _pad3: *mut core::ffi::c_void,
    pub filter_glob: [u8; 256],
    pub filter_search: [u8; 64],
    pub filter_id: u64,
    pub active_file: i32,
    pub highlight_file: i32,
    pub sel_first: i32,
    pub sel_last: i32,
    pub thumbnail_size: u16,
    pub list_thumbnail_size: u16,
    pub list_column_size: u16,
    pub type_: eFileSelectType,
    pub flag: eFileSel_Params_Flag,
    pub sort: eFileSortType,
    pub display: eFileDisplayType,
    pub details_flags: eFileDetails,
    pub _pad1: u8,
    pub filter: i32,
    pub recursion_level: i16,
    pub _pad2: [u8; 2],
}
impl FileSelectParams {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        title: dna_str(""),
        dir: dna_str(""),
        file: dna_str(""),
        renamefile: dna_str(""),
        rename_flag: 0,
        _pad: [0; 4],
        rename_id: core::ptr::null_mut(),
        _pad3: core::ptr::null_mut(),
        filter_glob: dna_str(""),
        filter_search: dna_str(""),
        filter_id: 0,
        active_file: 0,
        highlight_file: 0,
        sel_first: 0,
        sel_last: 0,
        thumbnail_size: 0,
        list_thumbnail_size: 0,
        list_column_size: 0,
        type_: 0,
        flag: 0,
        sort: FILE_SORT_DEFAULT,
        display: FILE_DEFAULTDISPLAY,
        details_flags: 0,
        _pad1: 0,
        filter: 0,
        recursion_level: 0,
        _pad2: [0; 2],
    };
}
impl Default for FileSelectParams {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileAssetSelectParams {
    pub base_params: FileSelectParams,
    pub asset_library_ref: AssetLibraryReference,
    pub _pad: [u8; 5],
    pub asset_access: AssetAccess,
    pub asset_catalog_visibility: eFileSel_Params_AssetCatalogVisibility,
    pub catalog_id: bUUID,
    pub import_method: eFileAssetImportMethod,
    pub import_flags: eFileAssetImportFlags,
    pub asset_flags: eFileSel_AssetParams_Flag,
}
impl FileAssetSelectParams {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base_params: FileSelectParams::DEFAULT_CONST,
        asset_library_ref: AssetLibraryReference::DEFAULT_CONST,
        _pad: [0; 5],
        asset_access: ASSET_ACCESS_ONLINE_AND_OFFLINE,
        asset_catalog_visibility: FILE_SHOW_ASSETS_ALL_CATALOGS,
        catalog_id: bUUID::DEFAULT_CONST,
        import_method: FILE_ASSET_IMPORT_LINK,
        import_flags: 0,
        asset_flags: 0,
    };
}
impl Default for FileAssetSelectParams {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileFolderHistory {
    pub next: *mut FileFolderLists,
    pub prev: *mut FileFolderLists,
    pub browse_mode: eFileBrowse_Mode,
    pub _pad: [u8; 7],
    pub folders_prev: ListBase,
    pub folders_next: ListBase,
}
impl FileFolderHistory {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        browse_mode: FILE_BROWSE_MODE_FILES,
        _pad: [0; 7],
        folders_prev: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        folders_next: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
    };
}
impl Default for FileFolderHistory {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct SpaceFile {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub browse_mode: eFileBrowse_Mode,
    pub _pad1: [u8; 1],
    pub tags: eFileTags,
    pub scroll_offset: i32,
    pub params: *mut FileSelectParams,
    pub asset_params: *mut FileAssetSelectParams,
    pub _pad2: *mut core::ffi::c_void,
    pub files: *mut FileList,
    pub folders_prev: *mut ListBase,
    pub folders_next: *mut ListBase,
    pub folder_histories: ListBase,
    pub op: *mut wmOperator,
    pub smoothscroll_timer: *mut wmTimer,
    pub previews_timer: *mut wmTimer,
    pub layout: *mut FileLayout,
    pub recentnr: i16,
    pub bookmarknr: i16,
    pub systemnr: i16,
    pub system_bookmarknr: i16,
    pub runtime: *mut SpaceFile_Runtime,
}
impl SpaceFile {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        browse_mode: FILE_BROWSE_MODE_FILES,
        _pad1: [0; 1],
        tags: 0,
        scroll_offset: 0,
        params: core::ptr::null_mut(),
        asset_params: core::ptr::null_mut(),
        _pad2: core::ptr::null_mut(),
        files: core::ptr::null_mut(),
        folders_prev: core::ptr::null_mut(),
        folders_next: core::ptr::null_mut(),
        folder_histories: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        op: core::ptr::null_mut(),
        smoothscroll_timer: core::ptr::null_mut(),
        previews_timer: core::ptr::null_mut(),
        layout: core::ptr::null_mut(),
        recentnr: 0,
        bookmarknr: 0,
        systemnr: 0,
        system_bookmarknr: 0,
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceFile {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileDirEntry_draw_data {
    pub size_str: [u8; 16],
    pub datetime_str: [u8; 40],
}
impl FileDirEntry_draw_data {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        size_str: dna_str(""),
        datetime_str: dna_str(""),
    };
}
impl Default for FileDirEntry_draw_data {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileDirEntry {
    pub next: *mut FileDirEntry,
    pub prev: *mut FileDirEntry,
    pub uid: u32,
    pub name: *mut u8,
    pub size: u64,
    pub time: i64,
    pub draw_data: FileDirEntry_draw_data,
    pub typeflag: i32,
    pub blentype: i32,
    pub relpath: *mut u8,
    pub redirection_path: *mut u8,
    pub id: *mut ID,
    pub asset: *mut AssetRepresentation,
    pub preview_icon_id: i32,
    pub flags: eFileEntry_Flag,
    pub attributes: i32,
}
impl FileDirEntry {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        uid: 0,
        name: core::ptr::null_mut(),
        size: 0,
        time: 0,
        draw_data: FileDirEntry_draw_data::DEFAULT_CONST,
        typeflag: 0,
        blentype: 0,
        relpath: core::ptr::null_mut(),
        redirection_path: core::ptr::null_mut(),
        id: core::ptr::null_mut(),
        asset: core::ptr::null_mut(),
        preview_icon_id: 0,
        flags: 0,
        attributes: 0,
    };
}
impl Default for FileDirEntry {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileDirEntryArr {
    pub entries: ListBase,
    pub entries_num: i32,
    pub entries_filtered_num: i32,
    pub root: [u8; 1024],
}
impl FileDirEntryArr {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        entries: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        entries_num: 0,
        entries_filtered_num: 0,
        root: dna_str(""),
    };
}
impl Default for FileDirEntryArr {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceImageOverlay {
    pub flag: eSpaceImageOverlay_Flag,
    pub passepartout_alpha: f32,
}
impl SpaceImageOverlay {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: 0,
        passepartout_alpha: 0.0,
    };
}
impl Default for SpaceImageOverlay {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceImage {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub image: *mut Image,
    pub iuser: ImageUser,
    pub scopes: Scopes,
    pub sample_line_hist: Histogram,
    pub gpd: *mut bGPdata,
    pub cursor: [f32; 2],
    pub xof: f32,
    pub yof: f32,
    pub zoom: f32,
    pub centx: f32,
    pub centy: f32,
    pub mode: eSpaceImage_Mode,
    pub mode_prev: eSpaceImage_Mode,
    pub pin: u8,
    pub pixel_round_mode: eSpaceImage_PixelRoundMode,
    pub lock: u8,
    pub dt_uv: eSpaceImage_UVDT,
    pub dt_uvstretch: eSpaceImage_UVDT_Stretch,
    pub around: u8,
    pub gizmo_flag: eSpaceImage_Gizmo_Flag,
    pub grid_shape_source: eSpaceImage_GridShapeSource,
    pub _pad1: [u8; 6],
    pub flag: eSpaceImage_Flag,
    pub uv_opacity: f32,
    pub uv_face_opacity: f32,
    pub uv_edge_opacity: f32,
    pub stretch_opacity: f32,
    pub tile_grid_shape: [i32; 2],
    pub custom_grid_subdiv: [i32; 2],
    pub mask_info: MaskSpaceInfo,
    pub overlay: SpaceImageOverlay,
}
impl SpaceImage {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        image: core::ptr::null_mut(),
        iuser: ImageUser::DEFAULT_CONST,
        scopes: Scopes::DEFAULT_CONST,
        sample_line_hist: Histogram::DEFAULT_CONST,
        gpd: core::ptr::null_mut(),
        cursor: [0.0; 2],
        xof: 0.0,
        yof: 0.0,
        zoom: 0.0,
        centx: 0.0,
        centy: 0.0,
        mode: SI_MODE_VIEW,
        mode_prev: SI_MODE_VIEW,
        pin: 0,
        pixel_round_mode: SI_PIXEL_ROUND_DISABLED,
        lock: 0,
        dt_uv: SI_UVDT_OUTLINE,
        dt_uvstretch: SI_UVDT_STRETCH_ANGLE,
        around: 0,
        gizmo_flag: 0,
        grid_shape_source: SI_GRID_SHAPE_DYNAMIC,
        _pad1: [0; 6],
        flag: 0,
        uv_opacity: 0.0,
        uv_face_opacity: 0.0,
        uv_edge_opacity: 0.0,
        stretch_opacity: 0.0,
        tile_grid_shape: [0; 2],
        custom_grid_subdiv: [0; 2],
        mask_info: MaskSpaceInfo::DEFAULT_CONST,
        overlay: SpaceImageOverlay::DEFAULT_CONST,
    };
}
impl Default for SpaceImage {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceText {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub text: *mut Text,
    pub top: i32,
    pub left: i32,
    pub _pad1: [u8; 4],
    pub flags: eSpaceText_Flags,
    pub line_height: i16,
    pub tabnumber: i32,
    pub wordwrap: u8,
    pub doplugins: u8,
    pub showlinenrs: u8,
    pub showsyntax: u8,
    pub line_hlight: u8,
    pub overwrite: u8,
    pub live_edit: u8,
    pub _pad2: [u8; 1],
    pub findstr: [u8; 256],
    pub replacestr: [u8; 256],
    pub margin_column: i16,
    pub _pad3: [u8; 2],
    pub runtime: *mut SpaceText_Runtime,
}
impl SpaceText {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        text: core::ptr::null_mut(),
        top: 0,
        left: 0,
        _pad1: [0; 4],
        flags: 0,
        line_height: 0,
        tabnumber: 0,
        wordwrap: 0,
        doplugins: 0,
        showlinenrs: 0,
        showsyntax: 0,
        line_hlight: 0,
        overwrite: 0,
        live_edit: 0,
        _pad2: [0; 1],
        findstr: dna_str(""),
        replacestr: dna_str(""),
        margin_column: 0,
        _pad3: [0; 2],
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceText {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct Script {
    pub id: ID,
    pub py_draw: *mut core::ffi::c_void,
    pub py_event: *mut core::ffi::c_void,
    pub py_button: *mut core::ffi::c_void,
    pub py_browsercallback: *mut core::ffi::c_void,
    pub py_globaldict: *mut core::ffi::c_void,
    pub flags: i32,
    pub lastspace: i32,
    pub scriptname: [u8; 1024],
    pub scriptarg: [u8; 256],
}
impl Script {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: ID::DEFAULT_CONST,
        py_draw: core::ptr::null_mut(),
        py_event: core::ptr::null_mut(),
        py_button: core::ptr::null_mut(),
        py_browsercallback: core::ptr::null_mut(),
        py_globaldict: core::ptr::null_mut(),
        flags: 0,
        lastspace: 0,
        scriptname: dna_str(""),
        scriptarg: dna_str(""),
    };
}
impl Default for Script {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct SpaceScript {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: u8,
    pub _pad0: [u8; 6],
    pub script: *mut Script,
    pub flags: i16,
    pub menunr: i16,
    pub _pad1: [u8; 4],
    pub but_refs: *mut core::ffi::c_void,
}
impl SpaceScript {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        script: core::ptr::null_mut(),
        flags: 0,
        menunr: 0,
        _pad1: [0; 4],
        but_refs: core::ptr::null_mut(),
    };
}
impl Default for SpaceScript {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct bNodeTreePath {
    pub next: *mut bNodeTreePath,
    pub prev: *mut bNodeTreePath,
    pub nodetree: *mut bNodeTree,
    pub parent_key: bNodeInstanceKey,
    pub view_center: [f32; 2],
    pub view_width: f32,
    pub node_name: [u8; 64],
    pub display_name: [u8; 64],
}
impl bNodeTreePath {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        nodetree: core::ptr::null_mut(),
        parent_key: bNodeInstanceKey::DEFAULT_CONST,
        view_center: [0.0; 2],
        view_width: 0.0,
        node_name: dna_str(""),
        display_name: dna_str(""),
    };
}
impl Default for bNodeTreePath {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceNodeOverlay {
    pub flag: eSpaceNodeOverlay_Flag,
    pub preview_shape: eSpaceNodeOverlay_preview_shape,
    pub passepartout_alpha: f32,
    pub _pad: [u8; 4],
}
impl SpaceNodeOverlay {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: 0,
        preview_shape: SN_OVERLAY_PREVIEW_FLAT,
        passepartout_alpha: 0.0,
        _pad: [0; 4],
    };
}
impl Default for SpaceNodeOverlay {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceNode {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub v2d: View2D,
    pub id: *mut ID,
    pub from: *mut ID,
    pub flag: eSpaceNode_Flag,
    pub insert_ofs_dir: eSpaceNode_InsertOffsetDir,
    pub _pad1: u8,
    pub xof: f32,
    pub yof: f32,
    pub zoom: f32,
    pub treepath: ListBase,
    pub edittree: *mut bNodeTree,
    pub nodetree: *mut bNodeTree,
    pub tree_idname: [u8; 64],
    pub treetype: i32,
    pub texfrom: eSpaceNode_TexFrom,
    pub shaderfrom: eSpaceNode_ShaderFrom,
    pub node_tree_sub_type: u8,
    pub selected_node_group: *mut bNodeTree,
    pub gpd: *mut bGPdata,
    pub gizmo_flag: eSpaceNode_Gizmo_Flag,
    pub _pad2: [u8; 7],
    pub overlay: SpaceNodeOverlay,
    pub runtime: *mut SpaceNode_Runtime,
}
impl SpaceNode {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        v2d: View2D::DEFAULT_CONST,
        id: core::ptr::null_mut(),
        from: core::ptr::null_mut(),
        flag: 0,
        insert_ofs_dir: SNODE_INSERTOFS_DIR_RIGHT,
        _pad1: 0,
        xof: 0.0,
        yof: 0.0,
        zoom: 0.0,
        treepath: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        edittree: core::ptr::null_mut(),
        nodetree: core::ptr::null_mut(),
        tree_idname: dna_str(""),
        treetype: 0,
        texfrom: SNODE_TEX_WORLD,
        shaderfrom: SNODE_SHADER_OBJECT,
        node_tree_sub_type: 0,
        selected_node_group: core::ptr::null_mut(),
        gpd: core::ptr::null_mut(),
        gizmo_flag: 0,
        _pad2: [0; 7],
        overlay: SpaceNodeOverlay::DEFAULT_CONST,
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceNode {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConsoleLine {
    pub next: *mut ConsoleLine,
    pub prev: *mut ConsoleLine,
    pub len_alloc: i32,
    pub len: i32,
    pub line: *mut u8,
    pub cursor: i32,
    pub type_: i32,
}
impl ConsoleLine {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        len_alloc: 0,
        len: 0,
        line: core::ptr::null_mut(),
        cursor: 0,
        type_: 0,
    };
}
impl Default for ConsoleLine {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceConsole {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: u8,
    pub _pad0: [u8; 6],
    pub scrollback: ListBase,
    pub history: ListBase,
    pub prompt: [u8; 256],
    pub language: [u8; 32],
    pub line_height: i32,
    pub history_index: i32,
    pub sel_start: i32,
    pub sel_end: i32,
    pub runtime: *mut SpaceConsole_Runtime,
}
impl SpaceConsole {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        scrollback: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        history: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        prompt: dna_str(""),
        language: dna_str(""),
        line_height: 0,
        history_index: 0,
        sel_start: 0,
        sel_end: 0,
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceConsole {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceUserPref {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: u8,
    pub _pad0: [u8; 6],
    pub _pad1: [u8; 7],
    pub filter_type: u8,
    pub filter: [u8; 64],
    pub runtime: *mut SpaceUserPref_Runtime,
}
impl SpaceUserPref {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        _pad1: [0; 7],
        filter_type: 0,
        filter: dna_str(""),
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceUserPref {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceClipOverlay {
    pub flag: i32,
    pub _pad0: [u8; 4],
}
impl SpaceClipOverlay {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: SC_SHOW_OVERLAYS | SC_SHOW_CURSOR,
        _pad0: [0; 4],
    };
}
impl Default for SpaceClipOverlay {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceClip {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub gizmo_flag: eSpaceClip_Gizmo_Flag,
    pub _pad1: [u8; 3],
    pub xof: f32,
    pub yof: f32,
    pub xlockof: f32,
    pub ylockof: f32,
    pub zoom: f32,
    pub user: MovieClipUser,
    pub clip: *mut MovieClip,
    pub scopes: MovieClipScopes,
    pub flag: eSpaceClip_Flag,
    pub mode: eSpaceClip_Mode,
    pub view: eSpaceClip_View,
    pub path_length: i32,
    pub loc: [f32; 2],
    pub scale: f32,
    pub angle: f32,
    pub _pad: [u8; 4],
    pub stabmat: [[f32; 4]; 4],
    pub unistabmat: [[f32; 4]; 4],
    pub postproc_flag: i32,
    pub gpencil_src: eSpaceClip_GPencil_Source,
    pub _pad2: [u8; 2],
    pub around: eView3D_Around,
    pub _pad4: [u8; 4],
    pub cursor: [f32; 2],
    pub mask_info: MaskSpaceInfo,
    pub overlay: SpaceClipOverlay,
}
impl SpaceClip {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: SPACE_CLIP,
        link_flag: 0,
        _pad0: [0; 6],
        gizmo_flag: 0,
        _pad1: [0; 3],
        xof: 0.0,
        yof: 0.0,
        xlockof: 0.0,
        ylockof: 0.0,
        zoom: 1.0,
        user: MovieClipUser::DEFAULT_CONST,
        clip: core::ptr::null_mut(),
        scopes: MovieClipScopes::DEFAULT_CONST,
        flag: SC_SHOW_MARKER_PATTERN | SC_SHOW_TRACK_PATH |
                         SC_SHOW_GRAPH_TRACKS_MOTION | SC_SHOW_GRAPH_FRAMES | SC_SHOW_ANNOTATION,
        mode: SC_MODE_TRACKING,
        view: SC_VIEW_CLIP,
        path_length: 20,
        loc: [0.0, 0.0],
        scale: 0.0,
        angle: 0.0,
        _pad: [0; 4],
        stabmat: _DNA_DEFAULT_UNIT_M4,
        unistabmat: _DNA_DEFAULT_UNIT_M4,
        postproc_flag: 0,
        gpencil_src: SC_GPENCIL_SRC_CLIP,
        _pad2: [0; 2],
        around: V3D_AROUND_CENTER_MEDIAN,
        _pad4: [0; 4],
        cursor: [0.0, 0.0],
        mask_info: MaskSpaceInfo::DEFAULT_CONST,
        overlay: SpaceClipOverlay::DEFAULT_CONST,
    };
}
impl Default for SpaceClip {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceTopBar {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: u8,
    pub _pad0: [u8; 6],
}
impl SpaceTopBar {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
    };
}
impl Default for SpaceTopBar {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceStatusBar {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: u8,
    pub _pad0: [u8; 6],
}
impl SpaceStatusBar {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
    };
}
impl Default for SpaceStatusBar {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `i8` in DNA; values below are the serialized discriminants.
pub type SpreadsheetClosureInputOutput = i8;
pub const SPREADSHEET_CLOSURE_NONE: SpreadsheetClosureInputOutput = (0) as SpreadsheetClosureInputOutput;
pub const SPREADSHEET_CLOSURE_INPUT: SpreadsheetClosureInputOutput = (1) as SpreadsheetClosureInputOutput;
pub const SPREADSHEET_CLOSURE_OUTPUT: SpreadsheetClosureInputOutput = (2) as SpreadsheetClosureInputOutput;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetColumnID {
    pub name: *mut u8,
}
impl SpreadsheetColumnID {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        name: core::ptr::null_mut(),
    };
}
impl Default for SpreadsheetColumnID {
    fn default() -> Self { Self::DEFAULT_CONST }
}

impl SpreadsheetColumn {
    /// Whether the column data is available (original inline method).
    pub fn is_available(&self) -> bool { (self.flag & SPREADSHEET_COLUMN_FLAG_UNAVAILABLE) == 0 }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetColumn {
    pub id: *mut SpreadsheetColumnID,
    pub data_type: u8,
    pub _pad0: [u8; 3],
    pub flag: u32,
    pub width: f32,
    pub last_used: u32,
    pub display_name: *mut u8,
    pub runtime: *mut SpreadsheetColumnRuntime,
}
impl SpreadsheetColumn {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: core::ptr::null_mut(),
        data_type: 0,
        _pad0: [0; 3],
        flag: 0,
        width: 0.0,
        last_used: 0,
        display_name: core::ptr::null_mut(),
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpreadsheetColumn {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetInstanceID {
    pub reference_index: i32,
}
impl SpreadsheetInstanceID {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        reference_index: 0,
    };
}
impl Default for SpreadsheetInstanceID {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetTableID {
    pub type_: i32,
}
impl SpreadsheetTableID {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        type_: 0,
    };
}
impl Default for SpreadsheetTableID {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetBundlePathElem {
    pub identifier: *mut u8,
}
impl SpreadsheetBundlePathElem {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        identifier: core::ptr::null_mut(),
    };
}
impl Default for SpreadsheetBundlePathElem {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetBundleTreeViewPath {
    pub bundle_path: *mut SpreadsheetBundlePathElem,
    pub bundle_path_num: i32,
    pub closure_input_output: SpreadsheetClosureInputOutput,
    pub _pad: [u8; 3],
}
impl SpreadsheetBundleTreeViewPath {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        bundle_path: core::ptr::null_mut(),
        bundle_path_num: 0,
        closure_input_output: SPREADSHEET_CLOSURE_NONE,
        _pad: [0; 3],
    };
}
impl Default for SpreadsheetBundleTreeViewPath {
    fn default() -> Self { Self::DEFAULT_CONST }
}

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type SpreadsheetGeometryItemType = u8;
pub const SPREADSHEET_GEOMETRY_ITEM_TYPE_DOMAIN: SpreadsheetGeometryItemType = (0) as SpreadsheetGeometryItemType;
pub const SPREADSHEET_GEOMETRY_ITEM_TYPE_BUNDLE: SpreadsheetGeometryItemType = (1) as SpreadsheetGeometryItemType;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetTableIDGeometry {
    pub base: SpreadsheetTableID,
    pub _pad0: [u8; 4],
    pub viewer_path: ViewerPath,
    pub viewer_item_identifier: i32,
    pub _pad3: [u8; 4],
    pub viewer_item_bundle_path: SpreadsheetBundleTreeViewPath,
    pub instance_ids: *mut SpreadsheetInstanceID,
    pub instance_ids_num: i32,
    pub geometry_component_type: u8,
    pub attribute_domain: u8,
    pub object_eval_state: u8,
    pub geometry_item_type: SpreadsheetGeometryItemType,
    pub geometry_bundle_path: SpreadsheetBundleTreeViewPath,
    pub _pad1: [u8; 4],
    pub layer_index: i32,
}
impl SpreadsheetTableIDGeometry {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        base: SpreadsheetTableID::DEFAULT_CONST,
        _pad0: [0; 4],
        viewer_path: ViewerPath::DEFAULT_CONST,
        viewer_item_identifier: 0,
        _pad3: [0; 4],
        viewer_item_bundle_path: SpreadsheetBundleTreeViewPath::DEFAULT_CONST,
        instance_ids: core::ptr::null_mut(),
        instance_ids_num: 0,
        geometry_component_type: 0,
        attribute_domain: 0,
        object_eval_state: 0,
        geometry_item_type: SPREADSHEET_GEOMETRY_ITEM_TYPE_DOMAIN,
        geometry_bundle_path: SpreadsheetBundleTreeViewPath::DEFAULT_CONST,
        _pad1: [0; 4],
        layer_index: 0,
    };
}
impl Default for SpreadsheetTableIDGeometry {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetTable {
    pub id: *mut SpreadsheetTableID,
    pub columns: *mut SpreadsheetColumn,
    pub num_columns: i32,
    pub flag: u32,
    pub last_used: u32,
    pub column_use_clock: u32,
}
impl SpreadsheetTable {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: core::ptr::null_mut(),
        columns: core::ptr::null_mut(),
        num_columns: 0,
        flag: 0,
        last_used: 0,
        column_use_clock: 0,
    };
}
impl Default for SpreadsheetTable {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceSpreadsheet {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: eSpace_Link_Flag,
    pub _pad0: [u8; 6],
    pub tables: *mut SpreadsheetTable,
    pub num_tables: i32,
    pub _pad1: [u8; 3],
    pub filter_flag: u8,
    pub row_filters: ListBase,
    pub geometry_id: SpreadsheetTableIDGeometry,
    pub flag: u32,
    pub table_use_clock: u32,
    pub active_viewer_path_index: i32,
    pub _pad2: [u8; 4],
    pub runtime: *mut SpaceSpreadsheet_Runtime,
}
impl SpaceSpreadsheet {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
        tables: core::ptr::null_mut(),
        num_tables: 0,
        _pad1: [0; 3],
        filter_flag: 0,
        row_filters: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        geometry_id: SpreadsheetTableIDGeometry::DEFAULT_CONST,
        flag: 0,
        table_use_clock: 0,
        active_viewer_path_index: 0,
        _pad2: [0; 4],
        runtime: core::ptr::null_mut(),
    };
}
impl Default for SpaceSpreadsheet {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetRowFilter {
    pub next: *mut SpreadsheetRowFilter,
    pub prev: *mut SpreadsheetRowFilter,
    pub column_name: [u8; 64],
    pub operation: u8,
    pub flag: u8,
    pub _pad0: [u8; 6],
    pub value_int: i32,
    pub value_int2: [i32; 2],
    pub value_int3: [i32; 3],
    pub value_string: *mut u8,
    pub value_float: f32,
    pub threshold: f32,
    pub value_float2: [f32; 2],
    pub value_float3: [f32; 3],
    pub value_float4: [f32; 4],
    pub value_color: [f32; 4],
    pub _pad1: [u8; 4],
}
impl SpreadsheetRowFilter {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        column_name: dna_str(""),
        operation: 0,
        flag: 0,
        _pad0: [0; 6],
        value_int: 0,
        value_int2: [0; 2],
        value_int3: [0; 3],
        value_string: core::ptr::null_mut(),
        value_float: 0.0,
        threshold: 0.0,
        value_float2: [0.0; 2],
        value_float3: [0.0; 3],
        value_float4: [0.0; 4],
        value_color: [0.0; 4],
        _pad1: [0; 4],
    };
}
impl Default for SpreadsheetRowFilter {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceProject {
    pub next: *mut SpaceLink,
    pub prev: *mut SpaceLink,
    pub regionbase: ListBase,
    pub spacetype: u8,
    pub link_flag: u8,
    pub _pad0: [u8; 6],
}
impl SpaceProject {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        regionbase: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        spacetype: 0,
        link_flag: 0,
        _pad0: [0; 6],
    };
}
impl Default for SpaceProject {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let v = SpaceLink::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceLink>() >= core::mem::align_of::<SpaceLink>());
        let v = SpaceInfo::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceInfo>() >= core::mem::align_of::<SpaceInfo>());
        let v = SpaceProperties::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceProperties>() >= core::mem::align_of::<SpaceProperties>());
        let v = SpaceOutliner::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceOutliner>() >= core::mem::align_of::<SpaceOutliner>());
        let v = SpaceGraph::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceGraph>() >= core::mem::align_of::<SpaceGraph>());
        let v = SpaceNla::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceNla>() >= core::mem::align_of::<SpaceNla>());
        let v = SequencerPreviewOverlay::default(); let _ = v.flag;
        assert!(core::mem::size_of::<SequencerPreviewOverlay>() >= core::mem::align_of::<SequencerPreviewOverlay>());
        let v = SequencerTimelineOverlay::default(); let _ = v.flag;
        assert!(core::mem::size_of::<SequencerTimelineOverlay>() >= core::mem::align_of::<SequencerTimelineOverlay>());
        let v = SequencerCacheOverlay::default(); let _ = v.flag;
        assert!(core::mem::size_of::<SequencerCacheOverlay>() >= core::mem::align_of::<SequencerCacheOverlay>());
        let v = SpaceSeq::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceSeq>() >= core::mem::align_of::<SpaceSeq>());
        let v = MaskSpaceInfo::default(); let _ = v.mask;
        assert!(core::mem::size_of::<MaskSpaceInfo>() >= core::mem::align_of::<MaskSpaceInfo>());
        let v = FileSelectParams::default(); let _ = v.title;
        assert!(core::mem::size_of::<FileSelectParams>() >= core::mem::align_of::<FileSelectParams>());
        let v = FileAssetSelectParams::default(); let _ = v.base_params;
        assert!(core::mem::size_of::<FileAssetSelectParams>() >= core::mem::align_of::<FileAssetSelectParams>());
        let v = FileFolderHistory::default(); let _ = v.next;
        assert!(core::mem::size_of::<FileFolderHistory>() >= core::mem::align_of::<FileFolderHistory>());
        let v = SpaceFile::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceFile>() >= core::mem::align_of::<SpaceFile>());
        let v = FileDirEntry_draw_data::default(); let _ = v.size_str;
        assert!(core::mem::size_of::<FileDirEntry_draw_data>() >= core::mem::align_of::<FileDirEntry_draw_data>());
        let v = FileDirEntry::default(); let _ = v.next;
        assert!(core::mem::size_of::<FileDirEntry>() >= core::mem::align_of::<FileDirEntry>());
        let v = FileDirEntryArr::default(); let _ = v.entries;
        assert!(core::mem::size_of::<FileDirEntryArr>() >= core::mem::align_of::<FileDirEntryArr>());
        let v = SpaceImageOverlay::default(); let _ = v.flag;
        assert!(core::mem::size_of::<SpaceImageOverlay>() >= core::mem::align_of::<SpaceImageOverlay>());
        let v = SpaceImage::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceImage>() >= core::mem::align_of::<SpaceImage>());
        let v = SpaceText::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceText>() >= core::mem::align_of::<SpaceText>());
        let v = Script::default(); let _ = v.id;
        assert!(core::mem::size_of::<Script>() >= core::mem::align_of::<Script>());
        let v = SpaceScript::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceScript>() >= core::mem::align_of::<SpaceScript>());
        let v = bNodeTreePath::default(); let _ = v.next;
        assert!(core::mem::size_of::<bNodeTreePath>() >= core::mem::align_of::<bNodeTreePath>());
        let v = SpaceNodeOverlay::default(); let _ = v.flag;
        assert!(core::mem::size_of::<SpaceNodeOverlay>() >= core::mem::align_of::<SpaceNodeOverlay>());
        let v = SpaceNode::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceNode>() >= core::mem::align_of::<SpaceNode>());
        let v = ConsoleLine::default(); let _ = v.next;
        assert!(core::mem::size_of::<ConsoleLine>() >= core::mem::align_of::<ConsoleLine>());
        let v = SpaceConsole::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceConsole>() >= core::mem::align_of::<SpaceConsole>());
        let v = SpaceUserPref::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceUserPref>() >= core::mem::align_of::<SpaceUserPref>());
        let v = SpaceClipOverlay::default(); let _ = v.flag;
        assert!(core::mem::size_of::<SpaceClipOverlay>() >= core::mem::align_of::<SpaceClipOverlay>());
        let v = SpaceClip::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceClip>() >= core::mem::align_of::<SpaceClip>());
        let v = SpaceTopBar::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceTopBar>() >= core::mem::align_of::<SpaceTopBar>());
        let v = SpaceStatusBar::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceStatusBar>() >= core::mem::align_of::<SpaceStatusBar>());
        assert_eq!(SPREADSHEET_CLOSURE_NONE, (0) as SpreadsheetClosureInputOutput);
        assert_eq!(SPREADSHEET_CLOSURE_INPUT, (1) as SpreadsheetClosureInputOutput);
        assert_eq!(SPREADSHEET_CLOSURE_OUTPUT, (2) as SpreadsheetClosureInputOutput);
        let _: SpreadsheetClosureInputOutput = Default::default();
        let v = SpreadsheetColumnID::default(); let _ = v.name;
        assert!(core::mem::size_of::<SpreadsheetColumnID>() >= core::mem::align_of::<SpreadsheetColumnID>());
        let v = SpreadsheetColumn::default(); let _ = v.id;
        assert!(core::mem::size_of::<SpreadsheetColumn>() >= core::mem::align_of::<SpreadsheetColumn>());
        let v = SpreadsheetInstanceID::default(); let _ = v.reference_index;
        assert!(core::mem::size_of::<SpreadsheetInstanceID>() >= core::mem::align_of::<SpreadsheetInstanceID>());
        let v = SpreadsheetTableID::default(); let _ = v.type_;
        assert!(core::mem::size_of::<SpreadsheetTableID>() >= core::mem::align_of::<SpreadsheetTableID>());
        let v = SpreadsheetBundlePathElem::default(); let _ = v.identifier;
        assert!(core::mem::size_of::<SpreadsheetBundlePathElem>() >= core::mem::align_of::<SpreadsheetBundlePathElem>());
        let v = SpreadsheetBundleTreeViewPath::default(); let _ = v.bundle_path;
        assert!(core::mem::size_of::<SpreadsheetBundleTreeViewPath>() >= core::mem::align_of::<SpreadsheetBundleTreeViewPath>());
        assert_eq!(SPREADSHEET_GEOMETRY_ITEM_TYPE_DOMAIN, (0) as SpreadsheetGeometryItemType);
        assert_eq!(SPREADSHEET_GEOMETRY_ITEM_TYPE_BUNDLE, (1) as SpreadsheetGeometryItemType);
        let _: SpreadsheetGeometryItemType = Default::default();
        let v = SpreadsheetTableIDGeometry::default(); let _ = v.base;
        assert!(core::mem::size_of::<SpreadsheetTableIDGeometry>() >= core::mem::align_of::<SpreadsheetTableIDGeometry>());
        let v = SpreadsheetTable::default(); let _ = v.id;
        assert!(core::mem::size_of::<SpreadsheetTable>() >= core::mem::align_of::<SpreadsheetTable>());
        let v = SpaceSpreadsheet::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceSpreadsheet>() >= core::mem::align_of::<SpaceSpreadsheet>());
        let v = SpreadsheetRowFilter::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpreadsheetRowFilter>() >= core::mem::align_of::<SpreadsheetRowFilter>());
        let v = SpaceProject::default(); let _ = v.next;
        assert!(core::mem::size_of::<SpaceProject>() >= core::mem::align_of::<SpaceProject>());
        let v = Histogram::default(); let _ = v.channels;
        assert!(core::mem::size_of::<Histogram>() >= core::mem::align_of::<Histogram>());
        let v = ImageUser::default(); let _ = v.layer;
        assert!(core::mem::size_of::<ImageUser>() >= core::mem::align_of::<ImageUser>());
        assert_eq!(MASK_DRAWFLAG_SMOOTH_DEPRECATED, (1 << 0) as MaskDrawFlag);
        assert_eq!(MASK_DRAWFLAG_OVERLAY, (1 << 1) as MaskDrawFlag);
        assert_eq!(MASK_DRAWFLAG_SPLINE, (1 << 2) as MaskDrawFlag);
        let _: MaskDrawFlag = Default::default();
        assert_eq!(MASK_DT_OUTLINE, (0) as MaskDrawType);
        assert_eq!(MASK_DT_DASH, (1) as MaskDrawType);
        assert_eq!(MASK_DT_BLACK, (2) as MaskDrawType);
        assert_eq!(MASK_DT_WHITE, (3) as MaskDrawType);
        let _: MaskDrawType = Default::default();
        assert_eq!(MASK_OVERLAY_ALPHACHANNEL, (0) as MaskOverlayMode);
        assert_eq!(MASK_OVERLAY_COMBINED, (1) as MaskOverlayMode);
        let _: MaskOverlayMode = Default::default();
        let v = MovieClipScopes::default(); let _ = v.ok;
        assert!(core::mem::size_of::<MovieClipScopes>() >= core::mem::align_of::<MovieClipScopes>());
        let v = MovieClipUser::default(); let _ = v.framenr;
        assert!(core::mem::size_of::<MovieClipUser>() >= core::mem::align_of::<MovieClipUser>());
        let v = Scopes::default(); let _ = v.ok;
        assert!(core::mem::size_of::<Scopes>() >= core::mem::align_of::<Scopes>());
        let v = SpaceChannelDNAIdentifier::default(); let _ = v.channel_owner_id;
        assert!(core::mem::size_of::<SpaceChannelDNAIdentifier>() >= core::mem::align_of::<SpaceChannelDNAIdentifier>());
        let v = View2D::default(); let _ = v.tot;
        assert!(core::mem::size_of::<View2D>() >= core::mem::align_of::<View2D>());
        let v = bNodeInstanceKey::default(); let _ = v.value;
        assert!(core::mem::size_of::<bNodeInstanceKey>() >= core::mem::align_of::<bNodeInstanceKey>());
        assert_eq!(COMPOSITION_GUIDES_CENTER, ((1 << 0)) as eCompositionGuideFlags);
        assert_eq!(COMPOSITION_GUIDES_CENTER_DIAG, ((1 << 1)) as eCompositionGuideFlags);
        assert_eq!(COMPOSITION_GUIDES_THIRDS, ((1 << 2)) as eCompositionGuideFlags);
        assert_eq!(COMPOSITION_GUIDES_GOLDEN, ((1 << 3)) as eCompositionGuideFlags);
        assert_eq!(COMPOSITION_GUIDES_GOLDEN_TRI_A, ((1 << 4)) as eCompositionGuideFlags);
        assert_eq!(COMPOSITION_GUIDES_GOLDEN_TRI_B, ((1 << 5)) as eCompositionGuideFlags);
        assert_eq!(COMPOSITION_GUIDES_HARMONY_TRI_A, ((1 << 6)) as eCompositionGuideFlags);
        assert_eq!(COMPOSITION_GUIDES_HARMONY_TRI_B, ((1 << 7)) as eCompositionGuideFlags);
        let _: eCompositionGuideFlags = Default::default();
        assert_eq!(FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_LINK, ((1 << 0)) as eFileAssetImportFlags);
        assert_eq!(FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_APPEND, ((1 << 1)) as eFileAssetImportFlags);
        let _: eFileAssetImportFlags = Default::default();
        assert_eq!(FILE_ASSET_IMPORT_LINK, (0) as eFileAssetImportMethod);
        assert_eq!(FILE_ASSET_IMPORT_APPEND, (1) as eFileAssetImportMethod);
        assert_eq!(FILE_ASSET_IMPORT_APPEND_REUSE, (2) as eFileAssetImportMethod);
        assert_eq!(FILE_ASSET_IMPORT_FOLLOW_PREFS, (3) as eFileAssetImportMethod);
        assert_eq!(FILE_ASSET_IMPORT_PACK, (4) as eFileAssetImportMethod);
        let _: eFileAssetImportMethod = Default::default();
        assert_eq!(FILE_BROWSE_MODE_FILES, (0) as eFileBrowse_Mode);
        assert_eq!(FILE_BROWSE_MODE_ASSETS, (1) as eFileBrowse_Mode);
        let _: eFileBrowse_Mode = Default::default();
        assert_eq!(FILE_DETAILS_SIZE, ((1 << 0)) as eFileDetails);
        assert_eq!(FILE_DETAILS_DATETIME, ((1 << 1)) as eFileDetails);
        let _: eFileDetails = Default::default();
        assert_eq!(FILE_DEFAULTDISPLAY, (0) as eFileDisplayType);
        assert_eq!(FILE_VERTICALDISPLAY, (1) as eFileDisplayType);
        assert_eq!(FILE_HORIZONTALDISPLAY, (2) as eFileDisplayType);
        assert_eq!(FILE_IMGDISPLAY, (3) as eFileDisplayType);
        let _: eFileDisplayType = Default::default();
        assert_eq!(FILE_ENTRY_INVALID_PREVIEW, (1 << 0) as eFileEntry_Flag);
        assert_eq!(FILE_ENTRY_NAME_FREE, (1 << 1) as eFileEntry_Flag);
        assert_eq!(FILE_ENTRY_PREVIEW_LOADING, (1 << 2) as eFileEntry_Flag);
        assert_eq!(FILE_ENTRY_BLENDERLIB_NO_PREVIEW, (1 << 3) as eFileEntry_Flag);
        let _: eFileEntry_Flag = Default::default();
        let _: eFileSel_AssetParams_Flag = Default::default();
        let _: eFileSel_Params_AssetCatalogVisibility = Default::default();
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
        assert_eq!(FILE_PARAMS_RENAME_PENDING, (1 << 0) as eFileSel_Params_RenameFlag);
        assert_eq!(FILE_PARAMS_RENAME_ACTIVE, (1 << 1) as eFileSel_Params_RenameFlag);
        assert_eq!(FILE_PARAMS_RENAME_POSTSCROLL_PENDING, (1 << 2) as eFileSel_Params_RenameFlag);
        assert_eq!(FILE_PARAMS_RENAME_POSTSCROLL_ACTIVE, (1 << 3) as eFileSel_Params_RenameFlag);
        let _: eFileSel_Params_RenameFlag = Default::default();
        assert_eq!(FILE_LOADLIB, (1) as eFileSelectType);
        assert_eq!(FILE_MAIN_ASSET, (3) as eFileSelectType);
        assert_eq!(FILE_ASSET_LIBRARY, (4) as eFileSelectType);
        assert_eq!(FILE_ASSET_LIBRARY_ALL, (5) as eFileSelectType);
        assert_eq!(FILE_ASSET_LIBRARY_REMOTE, (6) as eFileSelectType);
        assert_eq!(FILE_ASSET_LIBRARY_ESSENTIALS, (7) as eFileSelectType);
        assert_eq!(FILE_UNIX, (8) as eFileSelectType);
        assert_eq!(FILE_BLENDER, (8) as eFileSelectType);
        assert_eq!(FILE_SPECIAL, (9) as eFileSelectType);
        let _: eFileSelectType = Default::default();
        assert_eq!(FILE_SORT_DEFAULT, (0) as eFileSortType);
        assert_eq!(FILE_SORT_ALPHA, (1) as eFileSortType);
        assert_eq!(FILE_SORT_EXTENSION, (2) as eFileSortType);
        assert_eq!(FILE_SORT_TIME, (3) as eFileSortType);
        assert_eq!(FILE_SORT_SIZE, (4) as eFileSortType);
        assert_eq!(FILE_SORT_ASSET_CATALOG, (5) as eFileSortType);
        let _: eFileSortType = Default::default();
        assert_eq!(FILE_TAG_REBUILD_MAIN_FILES, ((1 << 0)) as eFileTags);
        let _: eFileTags = Default::default();
        assert_eq!(SIPO_NOTRANSKEYCULL, ((1 << 1)) as eGraphEdit_Flag);
        assert_eq!(SIPO_NOHANDLES, ((1 << 2)) as eGraphEdit_Flag);
        assert_eq!(SIPO_AUTOLOCK_AXIS, ((1 << 3)) as eGraphEdit_Flag);
        assert_eq!(SIPO_DRAWTIME, ((1 << 4)) as eGraphEdit_Flag);
        assert_eq!(SIPO_SLIDERS, ((1 << 7)) as eGraphEdit_Flag);
        assert_eq!(SIPO_NODRAWCURSOR, ((1 << 8)) as eGraphEdit_Flag);
        assert_eq!(SIPO_SELVHANDLESONLY, ((1 << 9)) as eGraphEdit_Flag);
        assert_eq!(SIPO_NOREALTIMEUPDATES, ((1 << 11)) as eGraphEdit_Flag);
        assert_eq!(SIPO_NORMALIZE, ((1 << 14)) as eGraphEdit_Flag);
        assert_eq!(SIPO_NORMALIZE_FREEZE, ((1 << 15)) as eGraphEdit_Flag);
        assert_eq!(SIPO_SHOW_MARKERS, ((1 << 16)) as eGraphEdit_Flag);
        assert_eq!(SIPO_NO_DRAW_EXTRAPOLATION, ((1 << 17)) as eGraphEdit_Flag);
        let _: eGraphEdit_Flag = Default::default();
        assert_eq!(SIPO_MODE_ANIMATION, (0) as eGraphEdit_Mode);
        assert_eq!(SIPO_MODE_DRIVERS, (1) as eGraphEdit_Mode);
        let _: eGraphEdit_Mode = Default::default();
        assert_eq!(BCONTEXT_SEPARATOR, (-1) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_RENDER, (0) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_SCENE, (1) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_WORLD, (2) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_OBJECT, (3) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_DATA, (4) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_MATERIAL, (5) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_TEXTURE, (6) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_PARTICLE, (7) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_PHYSICS, (8) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_BONE, (9) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_MODIFIER, (10) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_CONSTRAINT, (11) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_BONE_CONSTRAINT, (12) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_VIEW_LAYER, (13) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_TOOL, (14) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_SHADERFX, (15) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_OUTPUT, (16) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_COLLECTION, (17) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_STRIP, (18) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_STRIP_MODIFIER, (19) as eSpaceButtons_Context);
        assert_eq!(BCONTEXT_COMPOSITOR, (20) as eSpaceButtons_Context);
        let _: eSpaceButtons_Context = Default::default();
        assert_eq!(SB_PIN_CONTEXT, ((1 << 1)) as eSpaceButtons_Flag);
        assert_eq!(SB_FLAG_UNUSED_2, ((1 << 2)) as eSpaceButtons_Flag);
        assert_eq!(SB_FLAG_UNUSED_3, ((1 << 3)) as eSpaceButtons_Flag);
        assert_eq!(SB_TEX_USER_LIMITED, ((1 << 3)) as eSpaceButtons_Flag);
        assert_eq!(SB_SHADING_CONTEXT, ((1 << 4)) as eSpaceButtons_Flag);
        let _: eSpaceButtons_Flag = Default::default();
        assert_eq!(PROPERTIES_SYNC_AUTO, (0) as eSpaceButtons_OutlinerSync);
        assert_eq!(PROPERTIES_SYNC_NEVER, (1) as eSpaceButtons_OutlinerSync);
        assert_eq!(PROPERTIES_SYNC_ALWAYS, (2) as eSpaceButtons_OutlinerSync);
        let _: eSpaceButtons_OutlinerSync = Default::default();
        assert_eq!(SC_SHOW_MARKER_PATTERN, ((1 << 0)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_MARKER_SEARCH, ((1 << 1)) as eSpaceClip_Flag);
        assert_eq!(SC_LOCK_SELECTION, ((1 << 2)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_TINY_MARKER, ((1 << 3)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_TRACK_PATH, ((1 << 4)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_BUNDLES, ((1 << 5)) as eSpaceClip_Flag);
        assert_eq!(SC_MUTE_FOOTAGE, ((1 << 6)) as eSpaceClip_Flag);
        assert_eq!(SC_HIDE_DISABLED, ((1 << 7)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_NAMES, ((1 << 8)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_GRID, ((1 << 9)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_STABLE, ((1 << 10)) as eSpaceClip_Flag);
        assert_eq!(SC_MANUAL_CALIBRATION, ((1 << 11)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_ANNOTATION, ((1 << 12)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_FILTERS, ((1 << 13)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_GRAPH_FRAMES, ((1 << 14)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_GRAPH_TRACKS_MOTION, ((1 << 15)) as eSpaceClip_Flag);
        assert_eq!(SC_LOCK_TIMECURSOR, ((1 << 17)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_SECONDS, ((1 << 18)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_GRAPH_SEL_ONLY, ((1 << 19)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_GRAPH_HIDDEN, ((1 << 20)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_GRAPH_TRACKS_ERROR, ((1 << 21)) as eSpaceClip_Flag);
        assert_eq!(SC_SHOW_METADATA, ((1 << 22)) as eSpaceClip_Flag);
        let _: eSpaceClip_Flag = Default::default();
        assert_eq!(SC_GPENCIL_SRC_CLIP, (0) as eSpaceClip_GPencil_Source);
        assert_eq!(SC_GPENCIL_SRC_TRACK, (1) as eSpaceClip_GPencil_Source);
        let _: eSpaceClip_GPencil_Source = Default::default();
        assert_eq!(SCLIP_GIZMO_HIDE, ((1 << 0)) as eSpaceClip_Gizmo_Flag);
        assert_eq!(SCLIP_GIZMO_HIDE_NAVIGATE, ((1 << 1)) as eSpaceClip_Gizmo_Flag);
        let _: eSpaceClip_Gizmo_Flag = Default::default();
        assert_eq!(SC_MODE_TRACKING, (0) as eSpaceClip_Mode);
        assert_eq!(SC_MODE_MASKEDIT, (3) as eSpaceClip_Mode);
        let _: eSpaceClip_Mode = Default::default();
        assert_eq!(SC_VIEW_CLIP, (0) as eSpaceClip_View);
        assert_eq!(SC_VIEW_GRAPH, (1) as eSpaceClip_View);
        assert_eq!(SC_VIEW_DOPESHEET, (2) as eSpaceClip_View);
        let _: eSpaceClip_View = Default::default();
        assert_eq!(SI_OVERLAY_SHOW_OVERLAYS, ((1 << 0)) as eSpaceImageOverlay_Flag);
        assert_eq!(SI_OVERLAY_SHOW_GRID_BACKGROUND, ((1 << 1)) as eSpaceImageOverlay_Flag);
        assert_eq!(SI_OVERLAY_DRAW_RENDER_REGION, ((1 << 2)) as eSpaceImageOverlay_Flag);
        assert_eq!(SI_OVERLAY_DRAW_TEXT_INFO, ((1 << 3)) as eSpaceImageOverlay_Flag);
        let _: eSpaceImageOverlay_Flag = Default::default();
        assert_eq!(SI_FLAG_UNUSED_0, ((1 << 0)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_1, ((1 << 1)) as eSpaceImage_Flag);
        assert_eq!(SI_CLIP_UV, ((1 << 2)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_3, ((1 << 3)) as eSpaceImage_Flag);
        assert_eq!(SI_NO_DRAWFACES, ((1 << 4)) as eSpaceImage_Flag);
        assert_eq!(SI_DRAWSHADOW, ((1 << 5)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_6, ((1 << 6)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_7, ((1 << 7)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_8, ((1 << 8)) as eSpaceImage_Flag);
        assert_eq!(SI_COORDFLOATS, ((1 << 9)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_10, ((1 << 10)) as eSpaceImage_Flag);
        assert_eq!(SI_LIVE_UNWRAP, ((1 << 11)) as eSpaceImage_Flag);
        assert_eq!(SI_USE_ALPHA, ((1 << 12)) as eSpaceImage_Flag);
        assert_eq!(SI_SHOW_ALPHA, ((1 << 13)) as eSpaceImage_Flag);
        assert_eq!(SI_SHOW_ZBUF, ((1 << 14)) as eSpaceImage_Flag);
        assert_eq!(SI_PREVSPACE, ((1 << 15)) as eSpaceImage_Flag);
        assert_eq!(SI_FULLWINDOW, ((1 << 16)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_17, ((1 << 17)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_18, ((1 << 18)) as eSpaceImage_Flag);
        assert_eq!(SI_DRAW_TILE, ((1 << 19)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_20, ((1 << 20)) as eSpaceImage_Flag);
        assert_eq!(SI_DRAW_STRETCH, ((1 << 21)) as eSpaceImage_Flag);
        assert_eq!(SI_SHOW_GPENCIL, ((1 << 22)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_23, ((1 << 23)) as eSpaceImage_Flag);
        assert_eq!(SI_FLAG_UNUSED_24, ((1 << 24)) as eSpaceImage_Flag);
        assert_eq!(SI_NO_DRAW_TEXPAINT, ((1 << 25)) as eSpaceImage_Flag);
        assert_eq!(SI_DRAW_METADATA, ((1 << 26)) as eSpaceImage_Flag);
        assert_eq!(SI_SHOW_R, ((1 << 27)) as eSpaceImage_Flag);
        assert_eq!(SI_SHOW_G, ((1 << 28)) as eSpaceImage_Flag);
        assert_eq!(SI_SHOW_B, ((1 << 29)) as eSpaceImage_Flag);
        assert_eq!(SI_GRID_OVER_IMAGE, ((1 << 30)) as eSpaceImage_Flag);
        assert_eq!(SI_NO_DRAW_UV_GUIDE, (((1u64 << 31))) as eSpaceImage_Flag);
        let _: eSpaceImage_Flag = Default::default();
        assert_eq!(SI_GIZMO_HIDE, ((1 << 0)) as eSpaceImage_Gizmo_Flag);
        assert_eq!(SI_GIZMO_HIDE_NAVIGATE, ((1 << 1)) as eSpaceImage_Gizmo_Flag);
        assert_eq!(SI_GIZMO_HIDE_ACTIVE_NODE, ((1 << 2)) as eSpaceImage_Gizmo_Flag);
        let _: eSpaceImage_Gizmo_Flag = Default::default();
        assert_eq!(SI_GRID_SHAPE_DYNAMIC, (0) as eSpaceImage_GridShapeSource);
        assert_eq!(SI_GRID_SHAPE_FIXED, (1) as eSpaceImage_GridShapeSource);
        assert_eq!(SI_GRID_SHAPE_PIXEL, (2) as eSpaceImage_GridShapeSource);
        let _: eSpaceImage_GridShapeSource = Default::default();
        assert_eq!(SI_MODE_VIEW, (0) as eSpaceImage_Mode);
        assert_eq!(SI_MODE_PAINT, (1) as eSpaceImage_Mode);
        assert_eq!(SI_MODE_MASK, (2) as eSpaceImage_Mode);
        assert_eq!(SI_MODE_UV, (3) as eSpaceImage_Mode);
        let _: eSpaceImage_Mode = Default::default();
        assert_eq!(SI_PIXEL_ROUND_DISABLED, (0) as eSpaceImage_PixelRoundMode);
        assert_eq!(SI_PIXEL_ROUND_CENTER, (1) as eSpaceImage_PixelRoundMode);
        assert_eq!(SI_PIXEL_ROUND_CORNER, (2) as eSpaceImage_PixelRoundMode);
        let _: eSpaceImage_PixelRoundMode = Default::default();
        assert_eq!(SI_UVDT_OUTLINE, (0) as eSpaceImage_UVDT);
        assert_eq!(SI_UVDT_DASH, (1) as eSpaceImage_UVDT);
        assert_eq!(SI_UVDT_BLACK, (2) as eSpaceImage_UVDT);
        assert_eq!(SI_UVDT_WHITE, (3) as eSpaceImage_UVDT);
        let _: eSpaceImage_UVDT = Default::default();
        assert_eq!(SI_UVDT_STRETCH_ANGLE, (0) as eSpaceImage_UVDT_Stretch);
        assert_eq!(SI_UVDT_STRETCH_AREA, (1) as eSpaceImage_UVDT_Stretch);
        let _: eSpaceImage_UVDT_Stretch = Default::default();
        assert_eq!(SNLA_FLAG_UNUSED_0, ((1 << 0)) as eSpaceNla_Flag);
        assert_eq!(SNLA_FLAG_UNUSED_1, ((1 << 1)) as eSpaceNla_Flag);
        assert_eq!(SNLA_DRAWTIME, ((1 << 2)) as eSpaceNla_Flag);
        assert_eq!(SNLA_FLAG_UNUSED_3, ((1 << 3)) as eSpaceNla_Flag);
        assert_eq!(SNLA_NOSTRIPCURVES, ((1 << 5)) as eSpaceNla_Flag);
        assert_eq!(SNLA_NOREALTIMEUPDATES, ((1 << 6)) as eSpaceNla_Flag);
        assert_eq!(SNLA_NOLOCALMARKERS, ((1 << 7)) as eSpaceNla_Flag);
        assert_eq!(SNLA_SHOW_MARKERS, ((1 << 8)) as eSpaceNla_Flag);
        let _: eSpaceNla_Flag = Default::default();
        assert_eq!(SN_OVERLAY_SHOW_OVERLAYS, ((1 << 1)) as eSpaceNodeOverlay_Flag);
        assert_eq!(SN_OVERLAY_SHOW_WIRE_COLORS, ((1 << 2)) as eSpaceNodeOverlay_Flag);
        assert_eq!(SN_OVERLAY_SHOW_TIMINGS, ((1 << 3)) as eSpaceNodeOverlay_Flag);
        assert_eq!(SN_OVERLAY_SHOW_PATH, ((1 << 4)) as eSpaceNodeOverlay_Flag);
        assert_eq!(SN_OVERLAY_SHOW_NAMED_ATTRIBUTES, ((1 << 5)) as eSpaceNodeOverlay_Flag);
        assert_eq!(SN_OVERLAY_SHOW_PREVIEWS, ((1 << 6)) as eSpaceNodeOverlay_Flag);
        assert_eq!(SN_OVERLAY_SHOW_REROUTE_AUTO_LABELS, ((1 << 7)) as eSpaceNodeOverlay_Flag);
        assert_eq!(SN_OVERLAY_SHOW_RENDER_REGION, ((1 << 8)) as eSpaceNodeOverlay_Flag);
        assert_eq!(SN_OVERLAY_SHOW_TEXT_INFO, ((1 << 9)) as eSpaceNodeOverlay_Flag);
        let _: eSpaceNodeOverlay_Flag = Default::default();
        assert_eq!(SN_OVERLAY_PREVIEW_FLAT, (0) as eSpaceNodeOverlay_preview_shape);
        assert_eq!(SN_OVERLAY_PREVIEW_3D, (1) as eSpaceNodeOverlay_preview_shape);
        let _: eSpaceNodeOverlay_preview_shape = Default::default();
        assert_eq!(SNODE_BACKDRAW, ((1 << 1)) as eSpaceNode_Flag);
        assert_eq!(SNODE_SHOW_GPENCIL, ((1 << 2)) as eSpaceNode_Flag);
        assert_eq!(SNODE_USE_ALPHA, ((1 << 3)) as eSpaceNode_Flag);
        assert_eq!(SNODE_SHOW_ALPHA, ((1 << 4)) as eSpaceNode_Flag);
        assert_eq!(SNODE_SHOW_R, ((1 << 7)) as eSpaceNode_Flag);
        assert_eq!(SNODE_SHOW_G, ((1 << 8)) as eSpaceNode_Flag);
        assert_eq!(SNODE_SHOW_B, ((1 << 9)) as eSpaceNode_Flag);
        assert_eq!(SNODE_FLAG_UNUSED_5, ((1 << 5)) as eSpaceNode_Flag);
        assert_eq!(SNODE_FLAG_UNUSED_6, ((1 << 6)) as eSpaceNode_Flag);
        assert_eq!(SNODE_FLAG_UNUSED_10, ((1 << 10)) as eSpaceNode_Flag);
        assert_eq!(SNODE_FLAG_UNUSED_11, ((1 << 11)) as eSpaceNode_Flag);
        assert_eq!(SNODE_PIN, ((1 << 12)) as eSpaceNode_Flag);
        assert_eq!(SNODE_FLAG_UNUSED_12, ((1 << 13)) as eSpaceNode_Flag);
        let _: eSpaceNode_Flag = Default::default();
        assert_eq!(SNODE_GIZMO_HIDE, ((1 << 0)) as eSpaceNode_Gizmo_Flag);
        assert_eq!(SNODE_GIZMO_HIDE_ACTIVE_NODE, ((1 << 1)) as eSpaceNode_Gizmo_Flag);
        let _: eSpaceNode_Gizmo_Flag = Default::default();
        assert_eq!(SNODE_INSERTOFS_DIR_RIGHT, (0) as eSpaceNode_InsertOffsetDir);
        assert_eq!(SNODE_INSERTOFS_DIR_LEFT, (1) as eSpaceNode_InsertOffsetDir);
        let _: eSpaceNode_InsertOffsetDir = Default::default();
        assert_eq!(SNODE_SHADER_OBJECT, (0) as eSpaceNode_ShaderFrom);
        assert_eq!(SNODE_SHADER_WORLD, (1) as eSpaceNode_ShaderFrom);
        assert_eq!(SNODE_SHADER_LINESTYLE, (2) as eSpaceNode_ShaderFrom);
        let _: eSpaceNode_ShaderFrom = Default::default();
        assert_eq!(SNODE_TEX_WORLD, (1) as eSpaceNode_TexFrom);
        assert_eq!(SNODE_TEX_BRUSH, (2) as eSpaceNode_TexFrom);
        assert_eq!(SNODE_TEX_LINESTYLE, (3) as eSpaceNode_TexFrom);
        let _: eSpaceNode_TexFrom = Default::default();
        assert_eq!(SO_FILTER_SEARCH, ((1 << 0)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_CLEARED_1, ((1 << 1)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OBJECT, ((1 << 2)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_CONTENT, ((1 << 3)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_CHILDREN, ((1 << 4)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_UNUSED_5, ((1 << 5)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_SHOW_SYSTEM_OVERRIDES, (SO_FILTER_UNUSED_5) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_MESH, ((1 << 6)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_ARMATURE, ((1 << 7)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_EMPTY, ((1 << 8)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_LAMP, ((1 << 9)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_CAMERA, ((1 << 10)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_OTHERS, ((1 << 11)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_OB_STATE_SELECTABLE, ((1 << 12)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_OB_STATE_VISIBLE, ((1 << 13)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_OB_STATE_INVERSE, ((1 << 14)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_OB_STATE_SELECTED, ((1 << 15)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_OB_STATE_ACTIVE, ((1 << 16)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_COLLECTION, ((1 << 17)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_VIEW_LAYERS, ((1 << 18)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_ID_TYPE, ((1 << 19)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_GREASE_PENCIL, ((1 << 20)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_DATA, ((1 << 21)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_ANIMATION, ((1 << 22)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_CONSTRAINTS, ((1 << 23)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_SHAPE_KEYS, ((1 << 24)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_MATERIAL, ((1 << 25)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_DEFGROUP, ((1 << 26)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_OB_MODIFIERS, ((1 << 27)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_ARMATURE_BONE_COLLECTION, ((1 << 28)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_GREASE_PENCIL_EFFECTS, ((1 << 29)) as eSpaceOutliner_Filter);
        assert_eq!(SO_FILTER_NO_POSE_BONES, ((1 << 30)) as eSpaceOutliner_Filter);
        let _: eSpaceOutliner_Filter = Default::default();
        assert_eq!(SO_FLAG_UNUSED_1, ((1 << 2)) as eSpaceOutliner_Flag);
        assert_eq!(SO_FLAG_UNUSED_4, ((1 << 4)) as eSpaceOutliner_Flag);
        assert_eq!(SO_SYNC_SELECT, ((1 << 5)) as eSpaceOutliner_Flag);
        assert_eq!(SO_MODE_COLUMN, ((1 << 6)) as eSpaceOutliner_Flag);
        assert_eq!(SO_SCROLL_TO_ACTIVE, ((1 << 7)) as eSpaceOutliner_Flag);
        assert_eq!(SO_EXPAND_ON_FOCUS, ((1 << 8)) as eSpaceOutliner_Flag);
        assert_eq!(SO_USERS_COLUMN, ((1 << 9)) as eSpaceOutliner_Flag);
        let _: eSpaceOutliner_Flag = Default::default();
        assert_eq!(SO_LIB_OVERRIDE_VIEW_PROPERTIES, (0) as eSpaceOutliner_LibOverrideViewMode);
        assert_eq!(SO_LIB_OVERRIDE_VIEW_HIERARCHIES, (1) as eSpaceOutliner_LibOverrideViewMode);
        let _: eSpaceOutliner_LibOverrideViewMode = Default::default();
        assert_eq!(SO_SCENES, (0) as eSpaceOutliner_Mode);
        assert_eq!(SO_LIBRARIES, (7) as eSpaceOutliner_Mode);
        assert_eq!(SO_SEQUENCE, (10) as eSpaceOutliner_Mode);
        assert_eq!(SO_DATA_API, (11) as eSpaceOutliner_Mode);
        assert_eq!(SO_ID_ORPHANS, (14) as eSpaceOutliner_Mode);
        assert_eq!(SO_VIEW_LAYER, (15) as eSpaceOutliner_Mode);
        assert_eq!(SO_OVERRIDES_LIBRARY, (16) as eSpaceOutliner_Mode);
        let _: eSpaceOutliner_Mode = Default::default();
        assert_eq!(SO_FIND_CASE_SENSITIVE, ((1 << 0)) as eSpaceOutliner_Search_Flags);
        assert_eq!(SO_FIND_COMPLETE, ((1 << 1)) as eSpaceOutliner_Search_Flags);
        assert_eq!(SO_SEARCH_RECURSIVE, ((1 << 2)) as eSpaceOutliner_Search_Flags);
        let _: eSpaceOutliner_Search_Flags = Default::default();
        assert_eq!(SO_RESTRICT_ENABLE, ((1 << 0)) as eSpaceOutliner_ShowRestrictFlag);
        assert_eq!(SO_RESTRICT_SELECT, ((1 << 1)) as eSpaceOutliner_ShowRestrictFlag);
        assert_eq!(SO_RESTRICT_HIDE, ((1 << 2)) as eSpaceOutliner_ShowRestrictFlag);
        assert_eq!(SO_RESTRICT_VIEWPORT, ((1 << 3)) as eSpaceOutliner_ShowRestrictFlag);
        assert_eq!(SO_RESTRICT_RENDER, ((1 << 4)) as eSpaceOutliner_ShowRestrictFlag);
        assert_eq!(SO_RESTRICT_HOLDOUT, ((1 << 5)) as eSpaceOutliner_ShowRestrictFlag);
        assert_eq!(SO_RESTRICT_INDIRECT_ONLY, ((1 << 6)) as eSpaceOutliner_ShowRestrictFlag);
        let _: eSpaceOutliner_ShowRestrictFlag = Default::default();
        assert_eq!(SO_SORT_NONE, (0) as eSpaceOutliner_SortMethod);
        assert_eq!(SO_SORT_ALPHA, (1) as eSpaceOutliner_SortMethod);
        assert_eq!(SO_SORT_CUSTOM, (2) as eSpaceOutliner_SortMethod);
        let _: eSpaceOutliner_SortMethod = Default::default();
        assert_eq!(SO_FILTER_OB_ALL, (0) as eSpaceOutliner_StateFilter);
        assert_eq!(SO_FILTER_OB_VISIBLE, (1) as eSpaceOutliner_StateFilter);
        assert_eq!(SO_FILTER_OB_HIDDEN, (2) as eSpaceOutliner_StateFilter);
        assert_eq!(SO_FILTER_OB_SELECTED, (3) as eSpaceOutliner_StateFilter);
        assert_eq!(SO_FILTER_OB_ACTIVE, (4) as eSpaceOutliner_StateFilter);
        assert_eq!(SO_FILTER_OB_SELECTABLE, (5) as eSpaceOutliner_StateFilter);
        let _: eSpaceOutliner_StateFilter = Default::default();
        assert_eq!(SO_TREESTORE_CLEANUP, ((1 << 0)) as eSpaceOutliner_StoreFlag);
        assert_eq!(SO_TREESTORE_UNUSED_1, ((1 << 1)) as eSpaceOutliner_StoreFlag);
        assert_eq!(SO_TREESTORE_REBUILD, ((1 << 2)) as eSpaceOutliner_StoreFlag);
        let _: eSpaceOutliner_StoreFlag = Default::default();
        assert_eq!(SEQ_VIEW_SEQUENCE, (1) as eSpaceSeq_Displays);
        assert_eq!(SEQ_VIEW_PREVIEW, (2) as eSpaceSeq_Displays);
        assert_eq!(SEQ_VIEW_SEQUENCE_PREVIEW, (3) as eSpaceSeq_Displays);
        let _: eSpaceSeq_Displays = Default::default();
        assert_eq!(SEQ_DRAW_UNUSED_0, ((1 << 0)) as eSpaceSeq_DrawFlag);
        assert_eq!(SEQ_DRAW_UNUSED_1, ((1 << 1)) as eSpaceSeq_DrawFlag);
        assert_eq!(SEQ_DRAW_EDIT_POINT_PREVIEW, ((1 << 2)) as eSpaceSeq_DrawFlag);
        let _: eSpaceSeq_DrawFlag = Default::default();
        assert_eq!(SEQ_DRAWFRAMES, ((1 << 0)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_MARKER_TRANS, ((1 << 1)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_DRAW_COLOR_SEPARATED_UNUSED_2, ((1 << 2)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_CLAMP_VIEW, ((1 << 3)) as eSpaceSeq_Flag);
        assert_eq!(SPACE_SEQ_DESELECT_STRIP_HANDLE, ((1 << 4)) as eSpaceSeq_Flag);
        assert_eq!(SPACE_SEQ_FLAG_UNUSED_5, ((1 << 5)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_USE_ALPHA, ((1 << 6)) as eSpaceSeq_Flag);
        assert_eq!(SPACE_SEQ_FLAG_UNUSED_10, ((1 << 10)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_SHOW_MARKERS, ((1 << 11)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_ZOOM_TO_FIT, ((1 << 12)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_SHOW_OVERLAY, ((1 << 13)) as eSpaceSeq_Flag);
        assert_eq!(SPACE_SEQ_FLAG_UNUSED_14, ((1 << 14)) as eSpaceSeq_Flag);
        assert_eq!(SPACE_SEQ_FLAG_UNUSED_15, ((1 << 15)) as eSpaceSeq_Flag);
        assert_eq!(SPACE_SEQ_FLAG_UNUSED_16, ((1 << 16)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_USE_PROXIES, ((1 << 17)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_SHOW_GRID, ((1 << 18)) as eSpaceSeq_Flag);
        assert_eq!(SEQ_SHOW_SCRUBBING_REGION, ((1 << 19)) as eSpaceSeq_Flag);
        let _: eSpaceSeq_Flag = Default::default();
        assert_eq!(SEQ_GIZMO_HIDE, ((1 << 0)) as eSpaceSeq_Gizmo_Flag);
        assert_eq!(SEQ_GIZMO_HIDE_NAVIGATE, ((1 << 1)) as eSpaceSeq_Gizmo_Flag);
        assert_eq!(SEQ_GIZMO_HIDE_CONTEXT, ((1 << 2)) as eSpaceSeq_Gizmo_Flag);
        assert_eq!(SEQ_GIZMO_HIDE_TOOL, ((1 << 3)) as eSpaceSeq_Gizmo_Flag);
        let _: eSpaceSeq_Gizmo_Flag = Default::default();
        assert_eq!(SEQ_OVERLAY_FRAME_TYPE_RECT, (0) as eSpaceSeq_OverlayFrameType);
        assert_eq!(SEQ_OVERLAY_FRAME_TYPE_REFERENCE, (1) as eSpaceSeq_OverlayFrameType);
        assert_eq!(SEQ_OVERLAY_FRAME_TYPE_CURRENT, (2) as eSpaceSeq_OverlayFrameType);
        let _: eSpaceSeq_OverlayFrameType = Default::default();
        assert_eq!(SEQ_RENDER_SIZE_NONE, (-1) as eSpaceSeq_Proxy_RenderSize);
        assert_eq!(SEQ_RENDER_SIZE_SCENE, (0) as eSpaceSeq_Proxy_RenderSize);
        assert_eq!(SEQ_RENDER_SIZE_PROXY_25, (25) as eSpaceSeq_Proxy_RenderSize);
        assert_eq!(SEQ_RENDER_SIZE_PROXY_50, (50) as eSpaceSeq_Proxy_RenderSize);
        assert_eq!(SEQ_RENDER_SIZE_PROXY_75, (75) as eSpaceSeq_Proxy_RenderSize);
        assert_eq!(SEQ_RENDER_SIZE_PROXY_100, (99) as eSpaceSeq_Proxy_RenderSize);
        assert_eq!(SEQ_RENDER_SIZE_FULL_DEPRECATED, (100) as eSpaceSeq_Proxy_RenderSize);
        let _: eSpaceSeq_Proxy_RenderSize = Default::default();
        assert_eq!(SEQ_DRAW_IMG_IMBUF, (1) as eSpaceSeq_RegionType);
        assert_eq!(SEQ_DRAW_IMG_WAVEFORM, (2) as eSpaceSeq_RegionType);
        assert_eq!(SEQ_DRAW_IMG_VECTORSCOPE, (3) as eSpaceSeq_RegionType);
        assert_eq!(SEQ_DRAW_IMG_HISTOGRAM, (4) as eSpaceSeq_RegionType);
        assert_eq!(SEQ_DRAW_IMG_RGBPARADE, (5) as eSpaceSeq_RegionType);
        let _: eSpaceSeq_RegionType = Default::default();
        assert_eq!(SEQ_CACHE_SHOW, ((1 << 1)) as eSpaceSeq_SequencerCacheOverlay_Flag);
        assert_eq!(SEQ_CACHE_SHOW_RAW, ((1 << 2)) as eSpaceSeq_SequencerCacheOverlay_Flag);
        assert_eq!(SEQ_CACHE_SHOW_FINAL_OUT, ((1 << 5)) as eSpaceSeq_SequencerCacheOverlay_Flag);
        let _: eSpaceSeq_SequencerCacheOverlay_Flag = Default::default();
        assert_eq!(SEQ_PREVIEW_SHOW_2D_CURSOR, ((1 << 1)) as eSpaceSeq_SequencerPreviewOverlay_Flag);
        assert_eq!(SEQ_PREVIEW_SHOW_OUTLINE_SELECTED, ((1 << 2)) as eSpaceSeq_SequencerPreviewOverlay_Flag);
        assert_eq!(SEQ_PREVIEW_SHOW_SAFE_MARGINS, ((1 << 3)) as eSpaceSeq_SequencerPreviewOverlay_Flag);
        assert_eq!(SEQ_PREVIEW_SHOW_GPENCIL, ((1 << 4)) as eSpaceSeq_SequencerPreviewOverlay_Flag);
        assert_eq!(SEQ_PREVIEW_SHOW_SAFE_CENTER, ((1 << 9)) as eSpaceSeq_SequencerPreviewOverlay_Flag);
        assert_eq!(SEQ_PREVIEW_SHOW_METADATA, ((1 << 10)) as eSpaceSeq_SequencerPreviewOverlay_Flag);
        assert_eq!(SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES, ((1 << 11)) as eSpaceSeq_SequencerPreviewOverlay_Flag);
        let _: eSpaceSeq_SequencerPreviewOverlay_Flag = Default::default();
        assert_eq!(SEQ_TIMELINE_SHOW_STRIP_OFFSETS, ((1 << 1)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_STRIP_END_THUMBNAILS, ((1 << 2)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_SHOW_STRIP_COLOR_TAG, ((1 << 3)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_SHOW_STRIP_RETIMING, ((1 << 4)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_SHOW_FCURVES, ((1 << 5)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_ALL_WAVEFORMS, ((1 << 7)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_NO_WAVEFORMS, ((1 << 8)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_WAVEFORMS_HALF, ((1 << 9)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_SHOW_STRIP_NAME, ((1 << 14)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_SHOW_STRIP_SOURCE, ((1 << 15)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_SHOW_STRIP_DURATION, ((1 << 16)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_SHOW_GRID, ((1 << 18)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_CONTINUOUS_THUMBNAILS, ((1 << 19)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_MIDDLE_THUMBNAILS, ((1 << 20)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        assert_eq!(SEQ_TIMELINE_SHOW_THUMBNAILS, ((1 << 21)) as eSpaceSeq_SequencerTimelineOverlay_Flag);
        let _: eSpaceSeq_SequencerTimelineOverlay_Flag = Default::default();
        assert_eq!(ST_SCROLL_SELECT, ((1 << 0)) as eSpaceText_Flags);
        assert_eq!(ST_FLAG_UNUSED_4, ((1 << 4)) as eSpaceText_Flags);
        assert_eq!(ST_FIND_WRAP, ((1 << 5)) as eSpaceText_Flags);
        assert_eq!(ST_FIND_ALL, ((1 << 6)) as eSpaceText_Flags);
        assert_eq!(ST_SHOW_MARGIN, ((1 << 7)) as eSpaceText_Flags);
        assert_eq!(ST_MATCH_CASE, ((1 << 8)) as eSpaceText_Flags);
        assert_eq!(ST_FLAG_UNUSED_9, ((1 << 9)) as eSpaceText_Flags);
        let _: eSpaceText_Flags = Default::default();
        assert_eq!(SPACE_FLAG_TYPE_TEMPORARY, ((1 << 0)) as eSpace_Link_Flag);
        assert_eq!(SPACE_FLAG_TYPE_WAS_ACTIVE, ((1 << 1)) as eSpace_Link_Flag);
        let _: eSpace_Link_Flag = Default::default();
        assert_eq!(V3D_AROUND_CENTER_BOUNDS, (0) as eView3D_Around);
        assert_eq!(V3D_AROUND_CENTER_MEDIAN, (3) as eView3D_Around);
        assert_eq!(V3D_AROUND_CURSOR, (1) as eView3D_Around);
        assert_eq!(V3D_AROUND_LOCAL_ORIGINS, (2) as eView3D_Around);
        assert_eq!(V3D_AROUND_ACTIVE, (4) as eView3D_Around);
        let _: eView3D_Around = Default::default();
        let v = MovieTrackingMarker::default(); let _ = v.pos;
        assert!(core::mem::size_of::<MovieTrackingMarker>() >= core::mem::align_of::<MovieTrackingMarker>());
        assert_eq!(HISTO_FLAG_LINE, ((1 << 0)) as eHistogram_Flag);
        assert_eq!(HISTO_FLAG_SAMPLELINE, ((1 << 1)) as eHistogram_Flag);
        let _: eHistogram_Flag = Default::default();
        assert_eq!(HISTO_MODE_LUMA, (0) as eHistogram_Mode);
        assert_eq!(HISTO_MODE_RGB, (1) as eHistogram_Mode);
        assert_eq!(HISTO_MODE_R, (2) as eHistogram_Mode);
        assert_eq!(HISTO_MODE_G, (3) as eHistogram_Mode);
        assert_eq!(HISTO_MODE_B, (4) as eHistogram_Mode);
        assert_eq!(HISTO_MODE_ALPHA, (5) as eHistogram_Mode);
        let _: eHistogram_Mode = Default::default();
        assert_eq!(IMA_ANIM_ALWAYS, (1 << 0) as eImageUser_Flag);
        assert_eq!(IMA_SHOW_SEQUENCER_SCENE, (1 << 1) as eImageUser_Flag);
        assert_eq!(IMA_NEED_FRAME_RECALC, (1 << 3) as eImageUser_Flag);
        assert_eq!(IMA_SHOW_STEREO, (1 << 4) as eImageUser_Flag);
        assert_eq!(IMA_USER_FRAME_IN_RANGE, ((1 << 10)) as eImageUser_Flag);
        let _: eImageUser_Flag = Default::default();
        assert_eq!(MCLIP_PROXY_RENDER_UNDISTORT, (1) as eMovieClipProxy_RenderFlag);
        assert_eq!(MCLIP_PROXY_RENDER_USE_FALLBACK_RENDER, (2) as eMovieClipProxy_RenderFlag);
        let _: eMovieClipProxy_RenderFlag = Default::default();
        assert_eq!(MCLIP_PROXY_RENDER_SIZE_FULL, (0) as eMovieClipProxy_RenderSize);
        assert_eq!(MCLIP_PROXY_RENDER_SIZE_25, (1) as eMovieClipProxy_RenderSize);
        assert_eq!(MCLIP_PROXY_RENDER_SIZE_50, (2) as eMovieClipProxy_RenderSize);
        assert_eq!(MCLIP_PROXY_RENDER_SIZE_75, (3) as eMovieClipProxy_RenderSize);
        assert_eq!(MCLIP_PROXY_RENDER_SIZE_100, (4) as eMovieClipProxy_RenderSize);
        let _: eMovieClipProxy_RenderSize = Default::default();
        assert_eq!(SCOPES_VECSCOPE_RGB, (0) as eScopes_VecscopeMode);
        assert_eq!(SCOPES_VECSCOPE_LUMA, (1) as eScopes_VecscopeMode);
        let _: eScopes_VecscopeMode = Default::default();
        assert_eq!(SCOPES_WAVEFRM_LUMA, (0) as eScopes_WaveformMode);
        assert_eq!(SCOPES_WAVEFRM_RGB_PARADE, (1) as eScopes_WaveformMode);
        assert_eq!(SCOPES_WAVEFRM_YCC_601, (2) as eScopes_WaveformMode);
        assert_eq!(SCOPES_WAVEFRM_YCC_709, (3) as eScopes_WaveformMode);
        assert_eq!(SCOPES_WAVEFRM_YCC_JPEG, (4) as eScopes_WaveformMode);
        assert_eq!(SCOPES_WAVEFRM_RGB, (5) as eScopes_WaveformMode);
        let _: eScopes_WaveformMode = Default::default();
        assert_eq!(V2D_ALIGN_FREE, (0) as eView2D_Align);
        assert_eq!(V2D_ALIGN_NO_POS_X, ((1 << 0)) as eView2D_Align);
        assert_eq!(V2D_ALIGN_NO_NEG_X, ((1 << 1)) as eView2D_Align);
        assert_eq!(V2D_ALIGN_NO_POS_Y, ((1 << 2)) as eView2D_Align);
        assert_eq!(V2D_ALIGN_NO_NEG_Y, ((1 << 3)) as eView2D_Align);
        let _: eView2D_Align = Default::default();
        assert_eq!(V2D_VIEWSYNC_SCREEN_TIME, ((1 << 0)) as eView2D_Flag);
        assert_eq!(V2D_VIEWSYNC_AREA_VERTICAL, ((1 << 1)) as eView2D_Flag);
        assert_eq!(V2D_PIXELOFS_X, ((1 << 2)) as eView2D_Flag);
        assert_eq!(V2D_PIXELOFS_Y, ((1 << 3)) as eView2D_Flag);
        assert_eq!(V2D_IS_NAVIGATING, ((1 << 9)) as eView2D_Flag);
        assert_eq!(V2D_IS_INIT, ((1 << 10)) as eView2D_Flag);
        assert_eq!(V2D_SNAP_TO_PAGESIZE_Y, ((1 << 11)) as eView2D_Flag);
        assert_eq!(V2D_ZOOM_IGNORE_KEEPOFS, ((1 << 12)) as eView2D_Flag);
        let _: eView2D_Flag = Default::default();
        assert_eq!(V2D_LOCKOFS_X, ((1 << 1)) as eView2D_KeepOfs);
        assert_eq!(V2D_LOCKOFS_Y, ((1 << 2)) as eView2D_KeepOfs);
        assert_eq!(V2D_KEEPOFS_X, ((1 << 3)) as eView2D_KeepOfs);
        assert_eq!(V2D_KEEPOFS_Y, ((1 << 4)) as eView2D_KeepOfs);
        let _: eView2D_KeepOfs = Default::default();
        assert_eq!(V2D_KEEPTOT_FREE, (0) as eView2D_KeepTot);
        assert_eq!(V2D_KEEPTOT_BOUNDS, (1) as eView2D_KeepTot);
        assert_eq!(V2D_KEEPTOT_STRICT, (2) as eView2D_KeepTot);
        let _: eView2D_KeepTot = Default::default();
        assert_eq!(V2D_LIMITZOOM, ((1 << 0)) as eView2D_KeepZoom);
        assert_eq!(V2D_KEEPASPECT, ((1 << 1)) as eView2D_KeepZoom);
        assert_eq!(V2D_KEEPZOOM, ((1 << 2)) as eView2D_KeepZoom);
        assert_eq!(V2D_LOCKZOOM_X, ((1 << 8)) as eView2D_KeepZoom);
        assert_eq!(V2D_LOCKZOOM_Y, ((1 << 9)) as eView2D_KeepZoom);
        let _: eView2D_KeepZoom = Default::default();
        assert_eq!(V2D_SCROLL_LEFT, ((1 << 0)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_RIGHT, ((1 << 1)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_VERTICAL, ((V2D_SCROLL_LEFT | V2D_SCROLL_RIGHT)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_TOP, ((1 << 2)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_BOTTOM, ((1 << 3)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_HORIZONTAL, ((V2D_SCROLL_TOP | V2D_SCROLL_BOTTOM)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_VERTICAL_HANDLES, ((1 << 5)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_HORIZONTAL_HANDLES, ((1 << 6)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_VERTICAL_HIDE, ((1 << 7)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_HORIZONTAL_HIDE, ((1 << 8)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_VERTICAL_FULLR, ((1 << 9)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_HORIZONTAL_FULLR, ((1 << 10)) as eView2D_Scroll);
        let _: eView2D_Scroll = Default::default();
        assert_eq!(V2D_SCROLL_H_ACTIVE, ((1 << 0)) as eView2D_ScrollUI);
        assert_eq!(V2D_SCROLL_V_ACTIVE, ((1 << 1)) as eView2D_ScrollUI);
        let _: eView2D_ScrollUI = Default::default();
        assert_eq!(MARKER_DISABLED, ((1 << 0)) as TrackingMarkerFlag);
        assert_eq!(MARKER_TRACKED, ((1 << 1)) as TrackingMarkerFlag);
        assert_eq!(MARKER_GRAPH_SEL_X, ((1 << 2)) as TrackingMarkerFlag);
        assert_eq!(MARKER_GRAPH_SEL_Y, ((1 << 3)) as TrackingMarkerFlag);
        assert_eq!(MARKER_GRAPH_SEL, ((MARKER_GRAPH_SEL_X | MARKER_GRAPH_SEL_Y)) as TrackingMarkerFlag);
        let _: TrackingMarkerFlag = Default::default();
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone() }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference
    }
}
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
impl Clone for SpaceProperties {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), regionbase: self.regionbase.clone(), spacetype: self.spacetype.clone(), link_flag: self.link_flag.clone(), _pad0: self._pad0.clone(), v2d: self.v2d.clone(), space_subtype: self.space_subtype.clone(), mainb: self.mainb.clone(), mainbo: self.mainbo.clone(), mainbuser: self.mainbuser.clone(), visible_tabs: self.visible_tabs.clone(), preview: self.preview.clone(), flag: self.flag.clone(), outliner_sync: self.outliner_sync.clone(), path: self.path, pathflag: self.pathflag.clone(), dataicon: self.dataicon.clone(), pinid: self.pinid.clone(), texuser: self.texuser, runtime: self.runtime.clone() }
    }
}
impl PartialEq for SpaceProperties {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.regionbase == other.regionbase && self.spacetype == other.spacetype && self.link_flag == other.link_flag && self._pad0 == other._pad0 && self.v2d == other.v2d && self.space_subtype == other.space_subtype && self.mainb == other.mainb && self.mainbo == other.mainbo && self.mainbuser == other.mainbuser && self.visible_tabs == other.visible_tabs && self.preview == other.preview && self.flag == other.flag && self.outliner_sync == other.outliner_sync && self.path == other.path && self.pathflag == other.pathflag && self.dataicon == other.dataicon && self.pinid == other.pinid && self.texuser == other.texuser && self.runtime == other.runtime
    }
}
impl Clone for FileSelectParams {
    fn clone(&self) -> Self {
        Self { title: self.title.clone(), dir: self.dir.clone(), file: self.file.clone(), renamefile: self.renamefile.clone(), rename_flag: self.rename_flag.clone(), _pad: self._pad.clone(), rename_id: self.rename_id.clone(), _pad3: self._pad3, filter_glob: self.filter_glob.clone(), filter_search: self.filter_search.clone(), filter_id: self.filter_id.clone(), active_file: self.active_file.clone(), highlight_file: self.highlight_file.clone(), sel_first: self.sel_first.clone(), sel_last: self.sel_last.clone(), thumbnail_size: self.thumbnail_size.clone(), list_thumbnail_size: self.list_thumbnail_size.clone(), list_column_size: self.list_column_size.clone(), type_: self.type_.clone(), flag: self.flag.clone(), sort: self.sort.clone(), display: self.display.clone(), details_flags: self.details_flags.clone(), _pad1: self._pad1.clone(), filter: self.filter.clone(), recursion_level: self.recursion_level.clone(), _pad2: self._pad2.clone() }
    }
}
impl PartialEq for FileSelectParams {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title && self.dir == other.dir && self.file == other.file && self.renamefile == other.renamefile && self.rename_flag == other.rename_flag && self._pad == other._pad && self.rename_id == other.rename_id && self._pad3 == other._pad3 && self.filter_glob == other.filter_glob && self.filter_search == other.filter_search && self.filter_id == other.filter_id && self.active_file == other.active_file && self.highlight_file == other.highlight_file && self.sel_first == other.sel_first && self.sel_last == other.sel_last && self.thumbnail_size == other.thumbnail_size && self.list_thumbnail_size == other.list_thumbnail_size && self.list_column_size == other.list_column_size && self.type_ == other.type_ && self.flag == other.flag && self.sort == other.sort && self.display == other.display && self.details_flags == other.details_flags && self._pad1 == other._pad1 && self.filter == other.filter && self.recursion_level == other.recursion_level && self._pad2 == other._pad2
    }
}
impl Clone for SpaceFile {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), regionbase: self.regionbase.clone(), spacetype: self.spacetype.clone(), link_flag: self.link_flag.clone(), _pad0: self._pad0.clone(), browse_mode: self.browse_mode.clone(), _pad1: self._pad1.clone(), tags: self.tags.clone(), scroll_offset: self.scroll_offset.clone(), params: self.params.clone(), asset_params: self.asset_params.clone(), _pad2: self._pad2, files: self.files.clone(), folders_prev: self.folders_prev.clone(), folders_next: self.folders_next.clone(), folder_histories: self.folder_histories.clone(), op: self.op.clone(), smoothscroll_timer: self.smoothscroll_timer.clone(), previews_timer: self.previews_timer.clone(), layout: self.layout.clone(), recentnr: self.recentnr.clone(), bookmarknr: self.bookmarknr.clone(), systemnr: self.systemnr.clone(), system_bookmarknr: self.system_bookmarknr.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for SpaceFile {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.regionbase == other.regionbase && self.spacetype == other.spacetype && self.link_flag == other.link_flag && self._pad0 == other._pad0 && self.browse_mode == other.browse_mode && self._pad1 == other._pad1 && self.tags == other.tags && self.scroll_offset == other.scroll_offset && self.params == other.params && self.asset_params == other.asset_params && self._pad2 == other._pad2 && self.files == other.files && self.folders_prev == other.folders_prev && self.folders_next == other.folders_next && self.folder_histories == other.folder_histories && self.op == other.op && self.smoothscroll_timer == other.smoothscroll_timer && self.previews_timer == other.previews_timer && self.layout == other.layout && self.recentnr == other.recentnr && self.bookmarknr == other.bookmarknr && self.systemnr == other.systemnr && self.system_bookmarknr == other.system_bookmarknr && self.runtime == other.runtime
    }
}
impl Clone for Script {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), py_draw: self.py_draw, py_event: self.py_event, py_button: self.py_button, py_browsercallback: self.py_browsercallback, py_globaldict: self.py_globaldict, flags: self.flags.clone(), lastspace: self.lastspace.clone(), scriptname: self.scriptname.clone(), scriptarg: self.scriptarg.clone() }
    }
}
impl PartialEq for Script {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.py_draw == other.py_draw && self.py_event == other.py_event && self.py_button == other.py_button && self.py_browsercallback == other.py_browsercallback && self.py_globaldict == other.py_globaldict && self.flags == other.flags && self.lastspace == other.lastspace && self.scriptname == other.scriptname && self.scriptarg == other.scriptarg
    }
}
impl Clone for SpaceScript {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), regionbase: self.regionbase.clone(), spacetype: self.spacetype.clone(), link_flag: self.link_flag.clone(), _pad0: self._pad0.clone(), script: self.script.clone(), flags: self.flags.clone(), menunr: self.menunr.clone(), _pad1: self._pad1.clone(), but_refs: self.but_refs }
    }
}
impl PartialEq for SpaceScript {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.regionbase == other.regionbase && self.spacetype == other.spacetype && self.link_flag == other.link_flag && self._pad0 == other._pad0 && self.script == other.script && self.flags == other.flags && self.menunr == other.menunr && self._pad1 == other._pad1 && self.but_refs == other.but_refs
    }
}
