// Rust port of upstream Blender file `source/blender/makesdna/DNA_tracking_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_tracking_types.h";
pub const ORIGINAL_LINES: u32 = 616;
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
pub struct bGPdata { pub _opaque: [u8; 0] }
impl bGPdata { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }


/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type TrackingDistortionModel = i16;
pub const TRACKING_DISTORTION_MODEL_POLYNOMIAL: TrackingDistortionModel = (0) as TrackingDistortionModel;
pub const TRACKING_DISTORTION_MODEL_DIVISION: TrackingDistortionModel = (1) as TrackingDistortionModel;
pub const TRACKING_DISTORTION_MODEL_NUKE: TrackingDistortionModel = (2) as TrackingDistortionModel;
pub const TRACKING_DISTORTION_MODEL_BROWN: TrackingDistortionModel = (3) as TrackingDistortionModel;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type TrackingCameraUnits = i16;
pub const CAMERA_UNITS_PX: TrackingCameraUnits = (0) as TrackingCameraUnits;
pub const CAMERA_UNITS_MM: TrackingCameraUnits = (1) as TrackingCameraUnits;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingMarkerFlag = i32;
pub const MARKER_DISABLED: TrackingMarkerFlag = ((1 << 0)) as TrackingMarkerFlag;
pub const MARKER_TRACKED: TrackingMarkerFlag = ((1 << 1)) as TrackingMarkerFlag;
pub const MARKER_GRAPH_SEL_X: TrackingMarkerFlag = ((1 << 2)) as TrackingMarkerFlag;
pub const MARKER_GRAPH_SEL_Y: TrackingMarkerFlag = ((1 << 3)) as TrackingMarkerFlag;
pub const MARKER_GRAPH_SEL: TrackingMarkerFlag = ((MARKER_GRAPH_SEL_X | MARKER_GRAPH_SEL_Y)) as TrackingMarkerFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingTrackFlag = i32;
pub const TRACK_SELECT: TrackingTrackFlag = ((1 << 0)) as TrackingTrackFlag;
pub const TRACK_HAS_BUNDLE: TrackingTrackFlag = ((1 << 1)) as TrackingTrackFlag;
pub const TRACK_DISABLE_RED: TrackingTrackFlag = ((1 << 2)) as TrackingTrackFlag;
pub const TRACK_DISABLE_GREEN: TrackingTrackFlag = ((1 << 3)) as TrackingTrackFlag;
pub const TRACK_DISABLE_BLUE: TrackingTrackFlag = ((1 << 4)) as TrackingTrackFlag;
pub const TRACK_HIDDEN: TrackingTrackFlag = ((1 << 5)) as TrackingTrackFlag;
pub const TRACK_LOCKED: TrackingTrackFlag = ((1 << 6)) as TrackingTrackFlag;
pub const TRACK_CUSTOMCOLOR: TrackingTrackFlag = ((1 << 7)) as TrackingTrackFlag;
pub const TRACK_USE_2D_STAB: TrackingTrackFlag = ((1 << 8)) as TrackingTrackFlag;
pub const TRACK_PREVIEW_GRAYSCALE: TrackingTrackFlag = ((1 << 9)) as TrackingTrackFlag;
pub const TRACK_DOPE_SEL: TrackingTrackFlag = ((1 << 10)) as TrackingTrackFlag;
pub const TRACK_PREVIEW_ALPHA: TrackingTrackFlag = ((1 << 11)) as TrackingTrackFlag;
pub const TRACK_USE_2D_STAB_ROT: TrackingTrackFlag = ((1 << 12)) as TrackingTrackFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type TrackingMotionModel = i16;
pub const TRACK_MOTION_MODEL_TRANSLATION: TrackingMotionModel = (0) as TrackingMotionModel;
pub const TRACK_MOTION_MODEL_TRANSLATION_ROTATION: TrackingMotionModel = (1) as TrackingMotionModel;
pub const TRACK_MOTION_MODEL_TRANSLATION_SCALE: TrackingMotionModel = (2) as TrackingMotionModel;
pub const TRACK_MOTION_MODEL_TRANSLATION_ROTATION_SCALE: TrackingMotionModel = (3) as TrackingMotionModel;
pub const TRACK_MOTION_MODEL_AFFINE: TrackingMotionModel = (4) as TrackingMotionModel;
pub const TRACK_MOTION_MODEL_HOMOGRAPHY: TrackingMotionModel = (5) as TrackingMotionModel;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingAlgorithmFlag = i32;
pub const TRACK_ALGORITHM_FLAG_USE_BRUTE: TrackingAlgorithmFlag = ((1 << 0)) as TrackingAlgorithmFlag;
pub const TRACK_ALGORITHM_FLAG_USE_NORMALIZATION: TrackingAlgorithmFlag = ((1 << 2)) as TrackingAlgorithmFlag;
pub const TRACK_ALGORITHM_FLAG_USE_MASK: TrackingAlgorithmFlag = ((1 << 3)) as TrackingAlgorithmFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eTrackFrameMatch = i16;
pub const TRACK_MATCH_KEYFRAME: eTrackFrameMatch = (0) as eTrackFrameMatch;
pub const TRACK_MATCH_PREVIOUS_FRAME: eTrackFrameMatch = (1) as eTrackFrameMatch;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type TrackingMotionFlag = i16;
pub const TRACKING_MOTION_TRIPOD: TrackingMotionFlag = ((1 << 0)) as TrackingMotionFlag;
pub const TRACKING_MOTION_MODAL: TrackingMotionFlag = ((TRACKING_MOTION_TRIPOD)) as TrackingMotionFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type TrackingSpeed = i16;
pub const TRACKING_SPEED_FASTEST: TrackingSpeed = (0) as TrackingSpeed;
pub const TRACKING_SPEED_REALTIME: TrackingSpeed = (1) as TrackingSpeed;
pub const TRACKING_SPEED_HALF: TrackingSpeed = (2) as TrackingSpeed;
pub const TRACKING_SPEED_QUARTER: TrackingSpeed = (4) as TrackingSpeed;
pub const TRACKING_SPEED_DOUBLE: TrackingSpeed = (5) as TrackingSpeed;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingSettingsReconstructionFlag = i32;
pub const TRACKING_USE_KEYFRAME_SELECTION: TrackingSettingsReconstructionFlag = ((1 << 1)) as TrackingSettingsReconstructionFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingRefineCameraFlag = i32;
pub const REFINE_NO_INTRINSICS: TrackingRefineCameraFlag = ((0)) as TrackingRefineCameraFlag;
pub const REFINE_FOCAL_LENGTH: TrackingRefineCameraFlag = ((1 << 0)) as TrackingRefineCameraFlag;
pub const REFINE_PRINCIPAL_POINT: TrackingRefineCameraFlag = ((1 << 1)) as TrackingRefineCameraFlag;
pub const REFINE_RADIAL_DISTORTION: TrackingRefineCameraFlag = ((1 << 2)) as TrackingRefineCameraFlag;
pub const REFINE_TANGENTIAL_DISTORTION: TrackingRefineCameraFlag = ((1 << 3)) as TrackingRefineCameraFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingStabilizationFlag = i32;
pub const TRACKING_2D_STABILIZATION: TrackingStabilizationFlag = ((1 << 0)) as TrackingStabilizationFlag;
pub const TRACKING_AUTOSCALE: TrackingStabilizationFlag = ((1 << 1)) as TrackingStabilizationFlag;
pub const TRACKING_STABILIZE_ROTATION: TrackingStabilizationFlag = ((1 << 2)) as TrackingStabilizationFlag;
pub const TRACKING_STABILIZE_SCALE: TrackingStabilizationFlag = ((1 << 3)) as TrackingStabilizationFlag;
pub const TRACKING_SHOW_STAB_TRACKS: TrackingStabilizationFlag = ((1 << 5)) as TrackingStabilizationFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingStabilizationFilter = i32;
pub const TRACKING_FILTER_NEAREST: TrackingStabilizationFilter = (0) as TrackingStabilizationFilter;
pub const TRACKING_FILTER_BILINEAR: TrackingStabilizationFilter = (1) as TrackingStabilizationFilter;
pub const TRACKING_FILTER_BICUBIC: TrackingStabilizationFilter = (2) as TrackingStabilizationFilter;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingReconstructionFlag = i32;
pub const TRACKING_RECONSTRUCTED: TrackingReconstructionFlag = ((1 << 0)) as TrackingReconstructionFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingObjectFlag = i32;
pub const TRACKING_OBJECT_CAMERA: TrackingObjectFlag = ((1 << 0)) as TrackingObjectFlag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type TrackingDopesheetSort = i16;
pub const TRACKING_DOPE_SORT_NAME: TrackingDopesheetSort = (0) as TrackingDopesheetSort;
pub const TRACKING_DOPE_SORT_LONGEST: TrackingDopesheetSort = (1) as TrackingDopesheetSort;
pub const TRACKING_DOPE_SORT_TOTAL: TrackingDopesheetSort = (2) as TrackingDopesheetSort;
pub const TRACKING_DOPE_SORT_AVERAGE_ERROR: TrackingDopesheetSort = (3) as TrackingDopesheetSort;
pub const TRACKING_DOPE_SORT_START: TrackingDopesheetSort = (4) as TrackingDopesheetSort;
pub const TRACKING_DOPE_SORT_END: TrackingDopesheetSort = (5) as TrackingDopesheetSort;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type TrackingDopesheetFlag = i16;
pub const TRACKING_DOPE_SORT_INVERSE: TrackingDopesheetFlag = ((1 << 0)) as TrackingDopesheetFlag;
pub const TRACKING_DOPE_SELECTED_ONLY: TrackingDopesheetFlag = ((1 << 1)) as TrackingDopesheetFlag;
pub const TRACKING_DOPE_SHOW_HIDDEN: TrackingDopesheetFlag = ((1 << 2)) as TrackingDopesheetFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingCoverage = i32;
pub const TRACKING_COVERAGE_BAD: TrackingCoverage = (0) as TrackingCoverage;
pub const TRACKING_COVERAGE_ACCEPTABLE: TrackingCoverage = (1) as TrackingCoverage;
pub const TRACKING_COVERAGE_OK: TrackingCoverage = (2) as TrackingCoverage;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingPlaneMarkerFlag = i32;
pub const PLANE_MARKER_DISABLED: TrackingPlaneMarkerFlag = ((1 << 0)) as TrackingPlaneMarkerFlag;
pub const PLANE_MARKER_TRACKED: TrackingPlaneMarkerFlag = ((1 << 1)) as TrackingPlaneMarkerFlag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type TrackingPlaneTrackFlag = i32;
pub const PLANE_TRACK_SELECT: TrackingPlaneTrackFlag = ((1 << 0)) as TrackingPlaneTrackFlag;
pub const PLANE_TRACK_HIDDEN: TrackingPlaneTrackFlag = ((1 << 1)) as TrackingPlaneTrackFlag;
pub const PLANE_TRACK_LOCKED: TrackingPlaneTrackFlag = ((1 << 2)) as TrackingPlaneTrackFlag;
pub const PLANE_TRACK_AUTOKEY: TrackingPlaneTrackFlag = ((1 << 3)) as TrackingPlaneTrackFlag;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieReconstructedCamera {
    pub framenr: i32,
    pub error: f32,
    pub mat: [[f32; 4]; 4],
}
impl MovieReconstructedCamera {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        framenr: 0,
        error: 0.0,
        mat: [[0.0; 4]; 4],
    };
}
impl Default for MovieReconstructedCamera {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Copy, Debug)]
pub struct MovieTrackingCamera {
    pub intrinsics: *mut core::ffi::c_void,
    pub distortion_model: TrackingDistortionModel,
    pub _pad: [u8; 2],
    pub sensor_width: f32,
    pub pixel_aspect: f32,
    pub focal: f32,
    pub units: TrackingCameraUnits,
    pub _pad1: [u8; 2],
    pub principal_point: [f32; 2],
    pub principal_legacy: [f32; 2],
    pub k1: f32,
    pub k2: f32,
    pub k3: f32,
    pub division_k1: f32,
    pub division_k2: f32,
    pub nuke_k1: f32,
    pub nuke_k2: f32,
    pub nuke_p1: f32,
    pub nuke_p2: f32,
    pub brown_k1: f32,
    pub brown_k2: f32,
    pub brown_k3: f32,
    pub brown_k4: f32,
    pub brown_p1: f32,
    pub brown_p2: f32,
}
impl MovieTrackingCamera {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        intrinsics: core::ptr::null_mut(),
        distortion_model: TRACKING_DISTORTION_MODEL_POLYNOMIAL,
        _pad: [0; 2],
        sensor_width: 0.0,
        pixel_aspect: 0.0,
        focal: 0.0,
        units: CAMERA_UNITS_PX,
        _pad1: [0; 2],
        principal_point: [0.0; 2],
        principal_legacy: [0.0; 2],
        k1: 0.0,
        k2: 0.0,
        k3: 0.0,
        division_k1: 0.0,
        division_k2: 0.0,
        nuke_k1: 0.0,
        nuke_k2: 0.0,
        nuke_p1: 0.0,
        nuke_p2: 0.0,
        brown_k1: 0.0,
        brown_k2: 0.0,
        brown_k3: 0.0,
        brown_k4: 0.0,
        brown_p1: 0.0,
        brown_p2: 0.0,
    };
}
impl Default for MovieTrackingCamera {
    fn default() -> Self { Self::DEFAULT_CONST }
}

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
        pos: [0.0, 0.0],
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

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingTrack {
    pub next: *mut MovieTrackingTrack,
    pub prev: *mut MovieTrackingTrack,
    pub name: [u8; 64],
    pub pat_min_legacy: [f32; 2],
    pub pat_max_legacy: [f32; 2],
    pub search_min_legacy: [f32; 2],
    pub search_max_legacy: [f32; 2],
    pub offset: [f32; 2],
    pub markersnr: i32,
    pub _pad: i32,
    pub markers: *mut MovieTrackingMarker,
    pub bundle_pos: [f32; 3],
    pub error: f32,
    pub flag: TrackingTrackFlag,
    pub pat_flag: TrackingTrackFlag,
    pub search_flag: TrackingTrackFlag,
    pub color: [f32; 3],
    pub frames_limit: i16,
    pub margin: i16,
    pub pattern_match: eTrackFrameMatch,
    pub motion_model: TrackingMotionModel,
    pub algorithm_flag: TrackingAlgorithmFlag,
    pub minimum_correlation: f32,
    pub gpd: *mut bGPdata,
    pub weight: f32,
    pub weight_stab: f32,
}
impl MovieTrackingTrack {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        pat_min_legacy: [0.0; 2],
        pat_max_legacy: [0.0; 2],
        search_min_legacy: [0.0; 2],
        search_max_legacy: [0.0; 2],
        offset: [0.0; 2],
        markersnr: 0,
        _pad: 0,
        markers: core::ptr::null_mut(),
        bundle_pos: [0.0; 3],
        error: 0.0,
        flag: 0,
        pat_flag: 0,
        search_flag: 0,
        color: [0.0; 3],
        frames_limit: 0,
        margin: 0,
        pattern_match: TRACK_MATCH_KEYFRAME,
        motion_model: TRACK_MOTION_MODEL_TRANSLATION,
        algorithm_flag: 0,
        minimum_correlation: 0.0,
        gpd: core::ptr::null_mut(),
        weight: 0.0,
        weight_stab: 0.0,
    };
}
impl Default for MovieTrackingTrack {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingPlaneMarker {
    pub corners: [[f32; 2]; 4],
    pub framenr: i32,
    pub flag: TrackingPlaneMarkerFlag,
}
impl MovieTrackingPlaneMarker {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        corners: [[0.0; 2]; 4],
        framenr: 0,
        flag: 0,
    };
}
impl Default for MovieTrackingPlaneMarker {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingPlaneTrack {
    pub next: *mut MovieTrackingPlaneTrack,
    pub prev: *mut MovieTrackingPlaneTrack,
    pub name: [u8; 64],
    pub point_tracks: *mut MovieTrackingTrack,
    pub point_tracksnr: i32,
    pub _pad: [u8; 4],
    pub markers: *mut MovieTrackingPlaneMarker,
    pub markersnr: i32,
    pub flag: TrackingPlaneTrackFlag,
    pub image: *mut Image,
    pub image_opacity: f32,
    pub last_marker: i32,
}
impl MovieTrackingPlaneTrack {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        point_tracks: core::ptr::null_mut(),
        point_tracksnr: 0,
        _pad: [0; 4],
        markers: core::ptr::null_mut(),
        markersnr: 0,
        flag: 0,
        image: core::ptr::null_mut(),
        image_opacity: 0.0,
        last_marker: 0,
    };
}
impl Default for MovieTrackingPlaneTrack {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingSettings {
    pub default_motion_model: TrackingMotionModel,
    pub _pad: i16,
    pub default_algorithm_flag: TrackingAlgorithmFlag,
    pub default_minimum_correlation: f32,
    pub default_pattern_size: i16,
    pub default_search_size: i16,
    pub default_frames_limit: i16,
    pub default_margin: i16,
    pub default_pattern_match: eTrackFrameMatch,
    pub _pad1: i16,
    pub default_flag: TrackingTrackFlag,
    pub default_weight: f32,
    pub motion_flag: TrackingMotionFlag,
    pub speed: TrackingSpeed,
    pub keyframe1_legacy: i32,
    pub keyframe2_legacy: i32,
    pub reconstruction_flag: TrackingSettingsReconstructionFlag,
    pub refine_camera_intrinsics: TrackingRefineCameraFlag,
    pub dist: f32,
    pub clean_frames: i32,
    pub clean_action: i32,
    pub clean_error: f32,
    pub object_distance: f32,
}
impl MovieTrackingSettings {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        default_motion_model: TRACK_MOTION_MODEL_TRANSLATION,
        _pad: 0,
        default_algorithm_flag: 0,
        default_minimum_correlation: 0.0,
        default_pattern_size: 0,
        default_search_size: 0,
        default_frames_limit: 0,
        default_margin: 0,
        default_pattern_match: TRACK_MATCH_KEYFRAME,
        _pad1: 0,
        default_flag: 0,
        default_weight: 0.0,
        motion_flag: 0,
        speed: TRACKING_SPEED_FASTEST,
        keyframe1_legacy: 0,
        keyframe2_legacy: 0,
        reconstruction_flag: 0,
        refine_camera_intrinsics: REFINE_NO_INTRINSICS,
        dist: 0.0,
        clean_frames: 0,
        clean_action: 0,
        clean_error: 0.0,
        object_distance: 0.0,
    };
}
impl Default for MovieTrackingSettings {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingStabilization {
    pub flag: TrackingStabilizationFlag,
    pub tot_track: i32,
    pub act_track: i32,
    pub tot_rot_track: i32,
    pub act_rot_track: i32,
    pub maxscale: f32,
    pub rot_track_legacy: *mut MovieTrackingTrack,
    pub anchor_frame: i32,
    pub target_pos: [f32; 2],
    pub target_rot: f32,
    pub scale: f32,
    pub locinf: f32,
    pub scaleinf: f32,
    pub rotinf: f32,
    pub filter: TrackingStabilizationFilter,
    pub _pad: i32,
}
impl MovieTrackingStabilization {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: 0,
        tot_track: 0,
        act_track: 0,
        tot_rot_track: 0,
        act_rot_track: 0,
        maxscale: 0.0,
        rot_track_legacy: core::ptr::null_mut(),
        anchor_frame: 0,
        target_pos: [0.0; 2],
        target_rot: 0.0,
        scale: 0.0,
        locinf: 0.0,
        scaleinf: 0.0,
        rotinf: 0.0,
        filter: TRACKING_FILTER_NEAREST,
        _pad: 0,
    };
}
impl Default for MovieTrackingStabilization {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingReconstruction {
    pub flag: TrackingReconstructionFlag,
    pub error: f32,
    pub last_camera: i32,
    pub camnr: i32,
    pub cameras: *mut MovieReconstructedCamera,
}
impl MovieTrackingReconstruction {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        flag: 0,
        error: 0.0,
        last_camera: 0,
        camnr: 0,
        cameras: core::ptr::null_mut(),
    };
}
impl Default for MovieTrackingReconstruction {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingObject {
    pub next: *mut MovieTrackingObject,
    pub prev: *mut MovieTrackingObject,
    pub name: [u8; 64],
    pub flag: TrackingObjectFlag,
    pub scale: f32,
    pub tracks: ListBase,
    pub plane_tracks: ListBase,
    pub active_track: *mut MovieTrackingTrack,
    pub active_plane_track: *mut MovieTrackingPlaneTrack,
    pub reconstruction: MovieTrackingReconstruction,
    pub keyframe1: i32,
    pub keyframe2: i32,
}
impl MovieTrackingObject {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        name: dna_str(""),
        flag: 0,
        scale: 0.0,
        tracks: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        plane_tracks: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        active_track: core::ptr::null_mut(),
        active_plane_track: core::ptr::null_mut(),
        reconstruction: MovieTrackingReconstruction::DEFAULT_CONST,
        keyframe1: 0,
        keyframe2: 0,
    };
}
impl Default for MovieTrackingObject {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingStats {
    pub message: [u8; 256],
}
impl MovieTrackingStats {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        message: dna_str(""),
    };
}
impl Default for MovieTrackingStats {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingDopesheetChannel {
    pub next: *mut MovieTrackingDopesheetChannel,
    pub prev: *mut MovieTrackingDopesheetChannel,
    pub track: *mut MovieTrackingTrack,
    pub _pad: [u8; 4],
    pub name: [u8; 64],
    pub tot_segment: i32,
    pub segments: *mut i32,
    pub max_segment: i32,
    pub total_frames: i32,
    pub first_not_disabled_marker_framenr: i32,
    pub last_not_disabled_marker_framenr: i32,
}
impl MovieTrackingDopesheetChannel {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        track: core::ptr::null_mut(),
        _pad: [0; 4],
        name: dna_str(""),
        tot_segment: 0,
        segments: core::ptr::null_mut(),
        max_segment: 0,
        total_frames: 0,
        first_not_disabled_marker_framenr: 0,
        last_not_disabled_marker_framenr: 0,
    };
}
impl Default for MovieTrackingDopesheetChannel {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingDopesheetCoverageSegment {
    pub next: *mut MovieTrackingDopesheetCoverageSegment,
    pub prev: *mut MovieTrackingDopesheetCoverageSegment,
    pub coverage: TrackingCoverage,
    pub start_frame: i32,
    pub end_frame: i32,
    pub _pad: [u8; 4],
}
impl MovieTrackingDopesheetCoverageSegment {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
        coverage: TRACKING_COVERAGE_BAD,
        start_frame: 0,
        end_frame: 0,
        _pad: [0; 4],
    };
}
impl Default for MovieTrackingDopesheetCoverageSegment {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTrackingDopesheet {
    pub ok: i32,
    pub sort_method: TrackingDopesheetSort,
    pub flag: TrackingDopesheetFlag,
    pub coverage_segments: ListBase,
    pub channels: ListBase,
    pub tot_channel: i32,
    pub _pad: [u8; 4],
}
impl MovieTrackingDopesheet {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        ok: 0,
        sort_method: TRACKING_DOPE_SORT_NAME,
        flag: 0,
        coverage_segments: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        channels: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        tot_channel: 0,
        _pad: [0; 4],
    };
}
impl Default for MovieTrackingDopesheet {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovieTracking {
    pub settings: MovieTrackingSettings,
    pub camera: MovieTrackingCamera,
    pub tracks_legacy: ListBase,
    pub plane_tracks_legacy: ListBase,
    pub reconstruction_legacy: MovieTrackingReconstruction,
    pub stabilization: MovieTrackingStabilization,
    pub act_track_legacy: *mut MovieTrackingTrack,
    pub act_plane_track_legacy: *mut MovieTrackingPlaneTrack,
    pub objects: ListBase,
    pub objectnr: i32,
    pub tot_object: i32,
    pub stats: *mut MovieTrackingStats,
    pub dopesheet: MovieTrackingDopesheet,
}
impl MovieTracking {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        settings: MovieTrackingSettings::DEFAULT_CONST,
        camera: MovieTrackingCamera::DEFAULT_CONST,
        tracks_legacy: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        plane_tracks_legacy: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        reconstruction_legacy: MovieTrackingReconstruction::DEFAULT_CONST,
        stabilization: MovieTrackingStabilization::DEFAULT_CONST,
        act_track_legacy: core::ptr::null_mut(),
        act_plane_track_legacy: core::ptr::null_mut(),
        objects: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        objectnr: 0,
        tot_object: 0,
        stats: core::ptr::null_mut(),
        dopesheet: MovieTrackingDopesheet::DEFAULT_CONST,
    };
}
impl Default for MovieTracking {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        assert_eq!(TRACKING_DISTORTION_MODEL_POLYNOMIAL, (0) as TrackingDistortionModel);
        assert_eq!(TRACKING_DISTORTION_MODEL_DIVISION, (1) as TrackingDistortionModel);
        assert_eq!(TRACKING_DISTORTION_MODEL_NUKE, (2) as TrackingDistortionModel);
        assert_eq!(TRACKING_DISTORTION_MODEL_BROWN, (3) as TrackingDistortionModel);
        let _: TrackingDistortionModel = Default::default();
        assert_eq!(CAMERA_UNITS_PX, (0) as TrackingCameraUnits);
        assert_eq!(CAMERA_UNITS_MM, (1) as TrackingCameraUnits);
        let _: TrackingCameraUnits = Default::default();
        assert_eq!(MARKER_DISABLED, ((1 << 0)) as TrackingMarkerFlag);
        assert_eq!(MARKER_TRACKED, ((1 << 1)) as TrackingMarkerFlag);
        assert_eq!(MARKER_GRAPH_SEL_X, ((1 << 2)) as TrackingMarkerFlag);
        assert_eq!(MARKER_GRAPH_SEL_Y, ((1 << 3)) as TrackingMarkerFlag);
        assert_eq!(MARKER_GRAPH_SEL, ((MARKER_GRAPH_SEL_X | MARKER_GRAPH_SEL_Y)) as TrackingMarkerFlag);
        let _: TrackingMarkerFlag = Default::default();
        assert_eq!(TRACK_SELECT, ((1 << 0)) as TrackingTrackFlag);
        assert_eq!(TRACK_HAS_BUNDLE, ((1 << 1)) as TrackingTrackFlag);
        assert_eq!(TRACK_DISABLE_RED, ((1 << 2)) as TrackingTrackFlag);
        assert_eq!(TRACK_DISABLE_GREEN, ((1 << 3)) as TrackingTrackFlag);
        assert_eq!(TRACK_DISABLE_BLUE, ((1 << 4)) as TrackingTrackFlag);
        assert_eq!(TRACK_HIDDEN, ((1 << 5)) as TrackingTrackFlag);
        assert_eq!(TRACK_LOCKED, ((1 << 6)) as TrackingTrackFlag);
        assert_eq!(TRACK_CUSTOMCOLOR, ((1 << 7)) as TrackingTrackFlag);
        assert_eq!(TRACK_USE_2D_STAB, ((1 << 8)) as TrackingTrackFlag);
        assert_eq!(TRACK_PREVIEW_GRAYSCALE, ((1 << 9)) as TrackingTrackFlag);
        assert_eq!(TRACK_DOPE_SEL, ((1 << 10)) as TrackingTrackFlag);
        assert_eq!(TRACK_PREVIEW_ALPHA, ((1 << 11)) as TrackingTrackFlag);
        assert_eq!(TRACK_USE_2D_STAB_ROT, ((1 << 12)) as TrackingTrackFlag);
        let _: TrackingTrackFlag = Default::default();
        assert_eq!(TRACK_MOTION_MODEL_TRANSLATION, (0) as TrackingMotionModel);
        assert_eq!(TRACK_MOTION_MODEL_TRANSLATION_ROTATION, (1) as TrackingMotionModel);
        assert_eq!(TRACK_MOTION_MODEL_TRANSLATION_SCALE, (2) as TrackingMotionModel);
        assert_eq!(TRACK_MOTION_MODEL_TRANSLATION_ROTATION_SCALE, (3) as TrackingMotionModel);
        assert_eq!(TRACK_MOTION_MODEL_AFFINE, (4) as TrackingMotionModel);
        assert_eq!(TRACK_MOTION_MODEL_HOMOGRAPHY, (5) as TrackingMotionModel);
        let _: TrackingMotionModel = Default::default();
        assert_eq!(TRACK_ALGORITHM_FLAG_USE_BRUTE, ((1 << 0)) as TrackingAlgorithmFlag);
        assert_eq!(TRACK_ALGORITHM_FLAG_USE_NORMALIZATION, ((1 << 2)) as TrackingAlgorithmFlag);
        assert_eq!(TRACK_ALGORITHM_FLAG_USE_MASK, ((1 << 3)) as TrackingAlgorithmFlag);
        let _: TrackingAlgorithmFlag = Default::default();
        assert_eq!(TRACK_MATCH_KEYFRAME, (0) as eTrackFrameMatch);
        assert_eq!(TRACK_MATCH_PREVIOUS_FRAME, (1) as eTrackFrameMatch);
        let _: eTrackFrameMatch = Default::default();
        assert_eq!(TRACKING_MOTION_TRIPOD, ((1 << 0)) as TrackingMotionFlag);
        assert_eq!(TRACKING_MOTION_MODAL, ((TRACKING_MOTION_TRIPOD)) as TrackingMotionFlag);
        let _: TrackingMotionFlag = Default::default();
        assert_eq!(TRACKING_SPEED_FASTEST, (0) as TrackingSpeed);
        assert_eq!(TRACKING_SPEED_REALTIME, (1) as TrackingSpeed);
        assert_eq!(TRACKING_SPEED_HALF, (2) as TrackingSpeed);
        assert_eq!(TRACKING_SPEED_QUARTER, (4) as TrackingSpeed);
        assert_eq!(TRACKING_SPEED_DOUBLE, (5) as TrackingSpeed);
        let _: TrackingSpeed = Default::default();
        assert_eq!(TRACKING_USE_KEYFRAME_SELECTION, ((1 << 1)) as TrackingSettingsReconstructionFlag);
        let _: TrackingSettingsReconstructionFlag = Default::default();
        assert_eq!(REFINE_NO_INTRINSICS, ((0)) as TrackingRefineCameraFlag);
        assert_eq!(REFINE_FOCAL_LENGTH, ((1 << 0)) as TrackingRefineCameraFlag);
        assert_eq!(REFINE_PRINCIPAL_POINT, ((1 << 1)) as TrackingRefineCameraFlag);
        assert_eq!(REFINE_RADIAL_DISTORTION, ((1 << 2)) as TrackingRefineCameraFlag);
        assert_eq!(REFINE_TANGENTIAL_DISTORTION, ((1 << 3)) as TrackingRefineCameraFlag);
        let _: TrackingRefineCameraFlag = Default::default();
        assert_eq!(TRACKING_2D_STABILIZATION, ((1 << 0)) as TrackingStabilizationFlag);
        assert_eq!(TRACKING_AUTOSCALE, ((1 << 1)) as TrackingStabilizationFlag);
        assert_eq!(TRACKING_STABILIZE_ROTATION, ((1 << 2)) as TrackingStabilizationFlag);
        assert_eq!(TRACKING_STABILIZE_SCALE, ((1 << 3)) as TrackingStabilizationFlag);
        assert_eq!(TRACKING_SHOW_STAB_TRACKS, ((1 << 5)) as TrackingStabilizationFlag);
        let _: TrackingStabilizationFlag = Default::default();
        assert_eq!(TRACKING_FILTER_NEAREST, (0) as TrackingStabilizationFilter);
        assert_eq!(TRACKING_FILTER_BILINEAR, (1) as TrackingStabilizationFilter);
        assert_eq!(TRACKING_FILTER_BICUBIC, (2) as TrackingStabilizationFilter);
        let _: TrackingStabilizationFilter = Default::default();
        assert_eq!(TRACKING_RECONSTRUCTED, ((1 << 0)) as TrackingReconstructionFlag);
        let _: TrackingReconstructionFlag = Default::default();
        assert_eq!(TRACKING_OBJECT_CAMERA, ((1 << 0)) as TrackingObjectFlag);
        let _: TrackingObjectFlag = Default::default();
        assert_eq!(TRACKING_DOPE_SORT_NAME, (0) as TrackingDopesheetSort);
        assert_eq!(TRACKING_DOPE_SORT_LONGEST, (1) as TrackingDopesheetSort);
        assert_eq!(TRACKING_DOPE_SORT_TOTAL, (2) as TrackingDopesheetSort);
        assert_eq!(TRACKING_DOPE_SORT_AVERAGE_ERROR, (3) as TrackingDopesheetSort);
        assert_eq!(TRACKING_DOPE_SORT_START, (4) as TrackingDopesheetSort);
        assert_eq!(TRACKING_DOPE_SORT_END, (5) as TrackingDopesheetSort);
        let _: TrackingDopesheetSort = Default::default();
        assert_eq!(TRACKING_DOPE_SORT_INVERSE, ((1 << 0)) as TrackingDopesheetFlag);
        assert_eq!(TRACKING_DOPE_SELECTED_ONLY, ((1 << 1)) as TrackingDopesheetFlag);
        assert_eq!(TRACKING_DOPE_SHOW_HIDDEN, ((1 << 2)) as TrackingDopesheetFlag);
        let _: TrackingDopesheetFlag = Default::default();
        assert_eq!(TRACKING_COVERAGE_BAD, (0) as TrackingCoverage);
        assert_eq!(TRACKING_COVERAGE_ACCEPTABLE, (1) as TrackingCoverage);
        assert_eq!(TRACKING_COVERAGE_OK, (2) as TrackingCoverage);
        let _: TrackingCoverage = Default::default();
        assert_eq!(PLANE_MARKER_DISABLED, ((1 << 0)) as TrackingPlaneMarkerFlag);
        assert_eq!(PLANE_MARKER_TRACKED, ((1 << 1)) as TrackingPlaneMarkerFlag);
        let _: TrackingPlaneMarkerFlag = Default::default();
        assert_eq!(PLANE_TRACK_SELECT, ((1 << 0)) as TrackingPlaneTrackFlag);
        assert_eq!(PLANE_TRACK_HIDDEN, ((1 << 1)) as TrackingPlaneTrackFlag);
        assert_eq!(PLANE_TRACK_LOCKED, ((1 << 2)) as TrackingPlaneTrackFlag);
        assert_eq!(PLANE_TRACK_AUTOKEY, ((1 << 3)) as TrackingPlaneTrackFlag);
        let _: TrackingPlaneTrackFlag = Default::default();
        let v = MovieReconstructedCamera::default(); let _ = v.framenr;
        assert!(core::mem::size_of::<MovieReconstructedCamera>() >= core::mem::align_of::<MovieReconstructedCamera>());
        let v = MovieTrackingCamera::default(); let _ = v.intrinsics;
        assert!(core::mem::size_of::<MovieTrackingCamera>() >= core::mem::align_of::<MovieTrackingCamera>());
        let v = MovieTrackingMarker::default(); let _ = v.pos;
        assert!(core::mem::size_of::<MovieTrackingMarker>() >= core::mem::align_of::<MovieTrackingMarker>());
        let v = MovieTrackingTrack::default(); let _ = v.next;
        assert!(core::mem::size_of::<MovieTrackingTrack>() >= core::mem::align_of::<MovieTrackingTrack>());
        let v = MovieTrackingPlaneMarker::default(); let _ = v.corners;
        assert!(core::mem::size_of::<MovieTrackingPlaneMarker>() >= core::mem::align_of::<MovieTrackingPlaneMarker>());
        let v = MovieTrackingPlaneTrack::default(); let _ = v.next;
        assert!(core::mem::size_of::<MovieTrackingPlaneTrack>() >= core::mem::align_of::<MovieTrackingPlaneTrack>());
        let v = MovieTrackingSettings::default(); let _ = v.default_motion_model;
        assert!(core::mem::size_of::<MovieTrackingSettings>() >= core::mem::align_of::<MovieTrackingSettings>());
        let v = MovieTrackingStabilization::default(); let _ = v.flag;
        assert!(core::mem::size_of::<MovieTrackingStabilization>() >= core::mem::align_of::<MovieTrackingStabilization>());
        let v = MovieTrackingReconstruction::default(); let _ = v.flag;
        assert!(core::mem::size_of::<MovieTrackingReconstruction>() >= core::mem::align_of::<MovieTrackingReconstruction>());
        let v = MovieTrackingObject::default(); let _ = v.next;
        assert!(core::mem::size_of::<MovieTrackingObject>() >= core::mem::align_of::<MovieTrackingObject>());
        let v = MovieTrackingStats::default(); let _ = v.message;
        assert!(core::mem::size_of::<MovieTrackingStats>() >= core::mem::align_of::<MovieTrackingStats>());
        let v = MovieTrackingDopesheetChannel::default(); let _ = v.next;
        assert!(core::mem::size_of::<MovieTrackingDopesheetChannel>() >= core::mem::align_of::<MovieTrackingDopesheetChannel>());
        let v = MovieTrackingDopesheetCoverageSegment::default(); let _ = v.next;
        assert!(core::mem::size_of::<MovieTrackingDopesheetCoverageSegment>() >= core::mem::align_of::<MovieTrackingDopesheetCoverageSegment>());
        let v = MovieTrackingDopesheet::default(); let _ = v.ok;
        assert!(core::mem::size_of::<MovieTrackingDopesheet>() >= core::mem::align_of::<MovieTrackingDopesheet>());
        let v = MovieTracking::default(); let _ = v.settings;
        assert!(core::mem::size_of::<MovieTracking>() >= core::mem::align_of::<MovieTracking>());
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
impl Clone for MovieTrackingCamera {
    fn clone(&self) -> Self {
        Self { intrinsics: self.intrinsics, distortion_model: self.distortion_model.clone(), _pad: self._pad.clone(), sensor_width: self.sensor_width.clone(), pixel_aspect: self.pixel_aspect.clone(), focal: self.focal.clone(), units: self.units.clone(), _pad1: self._pad1.clone(), principal_point: self.principal_point.clone(), principal_legacy: self.principal_legacy.clone(), k1: self.k1.clone(), k2: self.k2.clone(), k3: self.k3.clone(), division_k1: self.division_k1.clone(), division_k2: self.division_k2.clone(), nuke_k1: self.nuke_k1.clone(), nuke_k2: self.nuke_k2.clone(), nuke_p1: self.nuke_p1.clone(), nuke_p2: self.nuke_p2.clone(), brown_k1: self.brown_k1.clone(), brown_k2: self.brown_k2.clone(), brown_k3: self.brown_k3.clone(), brown_k4: self.brown_k4.clone(), brown_p1: self.brown_p1.clone(), brown_p2: self.brown_p2.clone() }
    }
}
impl PartialEq for MovieTrackingCamera {
    fn eq(&self, other: &Self) -> bool {
        self.intrinsics == other.intrinsics && self.distortion_model == other.distortion_model && self._pad == other._pad && self.sensor_width == other.sensor_width && self.pixel_aspect == other.pixel_aspect && self.focal == other.focal && self.units == other.units && self._pad1 == other._pad1 && self.principal_point == other.principal_point && self.principal_legacy == other.principal_legacy && self.k1 == other.k1 && self.k2 == other.k2 && self.k3 == other.k3 && self.division_k1 == other.division_k1 && self.division_k2 == other.division_k2 && self.nuke_k1 == other.nuke_k1 && self.nuke_k2 == other.nuke_k2 && self.nuke_p1 == other.nuke_p1 && self.nuke_p2 == other.nuke_p2 && self.brown_k1 == other.brown_k1 && self.brown_k2 == other.brown_k2 && self.brown_k3 == other.brown_k3 && self.brown_k4 == other.brown_k4 && self.brown_p1 == other.brown_p1 && self.brown_p2 == other.brown_p2
    }
}
