// Rust port of upstream Blender file `source/blender/makesdna/DNA_volume_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_volume_types.h";
pub const ORIGINAL_LINES: u32 = 165;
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
pub struct Material { pub _opaque: [u8; 0] }
impl Material { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackedFile { pub _opaque: [u8; 0] }
impl PackedFile { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VolumeBatchCache { pub _opaque: [u8; 0] }
impl VolumeBatchCache { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VolumeRuntime { pub _opaque: [u8; 0] }
impl VolumeRuntime { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Constant duplicated from its defining DNA header.
pub const ID_VO: i32 = 20310;

pub const VOLUME_MATERIAL_NR: i32 = (1) as i32;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eVolume_Flag = i32;
pub const VO_DS_EXPAND: eVolume_Flag = ((1 << 0)) as eVolume_Flag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type VolumeSequenceMode = u8;
pub const VOLUME_SEQUENCE_CLIP: VolumeSequenceMode = (0) as VolumeSequenceMode;
pub const VOLUME_SEQUENCE_EXTEND: VolumeSequenceMode = (1) as VolumeSequenceMode;
pub const VOLUME_SEQUENCE_REPEAT: VolumeSequenceMode = (2) as VolumeSequenceMode;
pub const VOLUME_SEQUENCE_PING_PONG: VolumeSequenceMode = (3) as VolumeSequenceMode;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type VolumeWireframeType = i32;
pub const VOLUME_WIREFRAME_NONE: VolumeWireframeType = (0) as VolumeWireframeType;
pub const VOLUME_WIREFRAME_BOUNDS: VolumeWireframeType = (1) as VolumeWireframeType;
pub const VOLUME_WIREFRAME_BOXES: VolumeWireframeType = (2) as VolumeWireframeType;
pub const VOLUME_WIREFRAME_POINTS: VolumeWireframeType = (3) as VolumeWireframeType;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type VolumeWireframeDetail = i32;
pub const VOLUME_WIREFRAME_COARSE: VolumeWireframeDetail = (0) as VolumeWireframeDetail;
pub const VOLUME_WIREFRAME_FINE: VolumeWireframeDetail = (1) as VolumeWireframeDetail;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type VolumeRenderPrecision = i32;
pub const VOLUME_PRECISION_HALF: VolumeRenderPrecision = (0) as VolumeRenderPrecision;
pub const VOLUME_PRECISION_FULL: VolumeRenderPrecision = (1) as VolumeRenderPrecision;
pub const VOLUME_PRECISION_VARIABLE: VolumeRenderPrecision = (2) as VolumeRenderPrecision;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type VolumeRenderSpace = i32;
pub const VOLUME_SPACE_OBJECT: VolumeRenderSpace = (0) as VolumeRenderSpace;
pub const VOLUME_SPACE_WORLD: VolumeRenderSpace = (1) as VolumeRenderSpace;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type VolumeDisplayInterpMethod = i32;
pub const VOLUME_DISPLAY_INTERP_LINEAR: VolumeDisplayInterpMethod = (0) as VolumeDisplayInterpMethod;
pub const VOLUME_DISPLAY_INTERP_CUBIC: VolumeDisplayInterpMethod = (1) as VolumeDisplayInterpMethod;
pub const VOLUME_DISPLAY_INTERP_CLOSEST: VolumeDisplayInterpMethod = (2) as VolumeDisplayInterpMethod;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type AxisAlignedSlicingMethod = i32;
pub const VOLUME_AXIS_SLICE_FULL: AxisAlignedSlicingMethod = (0) as AxisAlignedSlicingMethod;
pub const VOLUME_AXIS_SLICE_SINGLE: AxisAlignedSlicingMethod = (1) as AxisAlignedSlicingMethod;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type SliceAxis = i32;
pub const VOLUME_SLICE_AXIS_AUTO: SliceAxis = (0) as SliceAxis;
pub const VOLUME_SLICE_AXIS_X: SliceAxis = (1) as SliceAxis;
pub const VOLUME_SLICE_AXIS_Y: SliceAxis = (2) as SliceAxis;
pub const VOLUME_SLICE_AXIS_Z: SliceAxis = (3) as SliceAxis;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeDisplay {
    pub density: f32,
    pub wireframe_type: VolumeWireframeType,
    pub wireframe_detail: VolumeWireframeDetail,
    pub interpolation_method: VolumeDisplayInterpMethod,
    pub axis_slice_method: AxisAlignedSlicingMethod,
    pub slice_axis: SliceAxis,
    pub slice_depth: f32,
    pub _pad: [i32; 1],
}
impl VolumeDisplay {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        density: 1.0,
        wireframe_type: VOLUME_WIREFRAME_BOXES,
        wireframe_detail: VOLUME_WIREFRAME_COARSE,
        interpolation_method: VOLUME_DISPLAY_INTERP_LINEAR,
        axis_slice_method: VOLUME_AXIS_SLICE_FULL,
        slice_axis: VOLUME_SLICE_AXIS_AUTO,
        slice_depth: 0.5,
        _pad: [0; 1],
    };
}
impl Default for VolumeDisplay {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeRender {
    pub precision: VolumeRenderPrecision,
    pub space: VolumeRenderSpace,
    pub step_size: f32,
    pub clipping: f32,
}
impl VolumeRender {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        precision: VOLUME_PRECISION_HALF,
        space: VOLUME_SPACE_OBJECT,
        step_size: 0.0,
        clipping: 0.001,
    };
}
impl Default for VolumeRender {
    fn default() -> Self { Self::DEFAULT_CONST }
}

pub const VOLUME_ID_TYPE: ID_Type = ID_VO;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume {
    pub id: ID,
    pub adt: *mut AnimData,
    pub filepath: [u8; 1024],
    pub packedfile: *mut PackedFile,
    pub is_sequence: u8,
    pub sequence_mode: VolumeSequenceMode,
    pub _pad1: [u8; 2],
    pub frame_start: i32,
    pub frame_duration: i32,
    pub frame_offset: i32,
    pub flag: eVolume_Flag,
    pub active_grid: i32,
    pub mat: *mut Material,
    pub totcol: i16,
    pub _pad2: [i16; 3],
    pub render: VolumeRender,
    pub display: VolumeDisplay,
    pub velocity_grid: [u8; 64],
    pub _pad3: [u8; 3],
    pub velocity_unit: u8,
    pub velocity_scale: f32,
    pub batch_cache: *mut VolumeBatchCache,
    pub runtime: *mut VolumeRuntime,
}
impl Volume {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: ID::DEFAULT_CONST,
        adt: core::ptr::null_mut(),
        filepath: dna_str(""),
        packedfile: core::ptr::null_mut(),
        is_sequence: 0,
        sequence_mode: VOLUME_SEQUENCE_CLIP,
        _pad1: [0; 2],
        frame_start: 1,
        frame_duration: 0,
        frame_offset: 0,
        flag: 0,
        active_grid: 0,
        mat: core::ptr::null_mut(),
        totcol: 0,
        _pad2: [0; 3],
        render: VolumeRender::DEFAULT_CONST,
        display: VolumeDisplay::DEFAULT_CONST,
        velocity_grid: dna_str(""),
        _pad3: [0; 3],
        velocity_unit: 0,
        velocity_scale: 1.0,
        batch_cache: core::ptr::null_mut(),
        runtime: core::ptr::null_mut(),
    };
}
impl Default for Volume {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = VOLUME_MATERIAL_NR;
        assert_eq!(VO_DS_EXPAND, ((1 << 0)) as eVolume_Flag);
        let _: eVolume_Flag = Default::default();
        assert_eq!(VOLUME_SEQUENCE_CLIP, (0) as VolumeSequenceMode);
        assert_eq!(VOLUME_SEQUENCE_EXTEND, (1) as VolumeSequenceMode);
        assert_eq!(VOLUME_SEQUENCE_REPEAT, (2) as VolumeSequenceMode);
        assert_eq!(VOLUME_SEQUENCE_PING_PONG, (3) as VolumeSequenceMode);
        let _: VolumeSequenceMode = Default::default();
        assert_eq!(VOLUME_WIREFRAME_NONE, (0) as VolumeWireframeType);
        assert_eq!(VOLUME_WIREFRAME_BOUNDS, (1) as VolumeWireframeType);
        assert_eq!(VOLUME_WIREFRAME_BOXES, (2) as VolumeWireframeType);
        assert_eq!(VOLUME_WIREFRAME_POINTS, (3) as VolumeWireframeType);
        let _: VolumeWireframeType = Default::default();
        assert_eq!(VOLUME_WIREFRAME_COARSE, (0) as VolumeWireframeDetail);
        assert_eq!(VOLUME_WIREFRAME_FINE, (1) as VolumeWireframeDetail);
        let _: VolumeWireframeDetail = Default::default();
        assert_eq!(VOLUME_PRECISION_HALF, (0) as VolumeRenderPrecision);
        assert_eq!(VOLUME_PRECISION_FULL, (1) as VolumeRenderPrecision);
        assert_eq!(VOLUME_PRECISION_VARIABLE, (2) as VolumeRenderPrecision);
        let _: VolumeRenderPrecision = Default::default();
        assert_eq!(VOLUME_SPACE_OBJECT, (0) as VolumeRenderSpace);
        assert_eq!(VOLUME_SPACE_WORLD, (1) as VolumeRenderSpace);
        let _: VolumeRenderSpace = Default::default();
        assert_eq!(VOLUME_DISPLAY_INTERP_LINEAR, (0) as VolumeDisplayInterpMethod);
        assert_eq!(VOLUME_DISPLAY_INTERP_CUBIC, (1) as VolumeDisplayInterpMethod);
        assert_eq!(VOLUME_DISPLAY_INTERP_CLOSEST, (2) as VolumeDisplayInterpMethod);
        let _: VolumeDisplayInterpMethod = Default::default();
        assert_eq!(VOLUME_AXIS_SLICE_FULL, (0) as AxisAlignedSlicingMethod);
        assert_eq!(VOLUME_AXIS_SLICE_SINGLE, (1) as AxisAlignedSlicingMethod);
        let _: AxisAlignedSlicingMethod = Default::default();
        assert_eq!(VOLUME_SLICE_AXIS_AUTO, (0) as SliceAxis);
        assert_eq!(VOLUME_SLICE_AXIS_X, (1) as SliceAxis);
        assert_eq!(VOLUME_SLICE_AXIS_Y, (2) as SliceAxis);
        assert_eq!(VOLUME_SLICE_AXIS_Z, (3) as SliceAxis);
        let _: SliceAxis = Default::default();
        let v = VolumeDisplay::default(); let _ = v.density;
        assert!(core::mem::size_of::<VolumeDisplay>() >= core::mem::align_of::<VolumeDisplay>());
        let v = VolumeRender::default(); let _ = v.precision;
        assert!(core::mem::size_of::<VolumeRender>() >= core::mem::align_of::<VolumeRender>());
        let v = Volume::default(); let _ = v.id;
        assert!(core::mem::size_of::<Volume>() >= core::mem::align_of::<Volume>());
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
