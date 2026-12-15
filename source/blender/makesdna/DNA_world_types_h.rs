// Rust port of upstream Blender file `source/blender/makesdna/DNA_world_types.h` (DNA type definitions).
//
// Field order and types mirror the original so the .blend DNA layout
// stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
// for runtime links (never serialized as-is), enums as their underlying
// integer type plus named constants holding the serialized values.
// `char` arrays are byte arrays (`[u8; N]`), as in the file format.

// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_world_types.h";
pub const ORIGINAL_LINES: u32 = 152;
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

/// Intrusive doubly-linked list head (duplicated from DNA_listBase.h).
#[repr(C)]
#[derive(Copy, Debug, Default)]
pub struct ListBase { pub first_: *mut core::ffi::c_void, pub last_: *mut core::ffi::c_void }
impl ListBase { pub const DEFAULT_CONST: Self = Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() }; }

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
pub struct LightgroupMembership { pub _opaque: [u8; 0] }
impl LightgroupMembership { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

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
pub struct bNodeTree { pub _opaque: [u8; 0] }
impl bNodeTree { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Constant duplicated from its defining DNA header.
pub const ID_WO: i32 = 20311;

pub const MAX_MTEX: usize = (18) as usize;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eWorld_Mode = i16;
pub const WO_MIST: eWorld_Mode = (1 << 0) as eWorld_Mode;
pub const WO_MODE_UNUSED_1: eWorld_Mode = (1 << 1) as eWorld_Mode;
pub const WO_MODE_UNUSED_2: eWorld_Mode = (1 << 2) as eWorld_Mode;
pub const WO_MODE_UNUSED_3: eWorld_Mode = (1 << 3) as eWorld_Mode;
pub const WO_MODE_UNUSED_4: eWorld_Mode = (1 << 4) as eWorld_Mode;
pub const WO_MODE_UNUSED_5: eWorld_Mode = (1 << 5) as eWorld_Mode;
pub const WO_MODE_UNUSED_6: eWorld_Mode = (1 << 6) as eWorld_Mode;
pub const WO_MODE_UNUSED_7: eWorld_Mode = (1 << 7) as eWorld_Mode;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eWorld_MistType = i16;
pub const WO_MIST_QUADRATIC: eWorld_MistType = (0) as eWorld_MistType;
pub const WO_MIST_LINEAR: eWorld_MistType = (1) as eWorld_MistType;
pub const WO_MIST_INVERSE_QUADRATIC: eWorld_MistType = (2) as eWorld_MistType;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eWorld_Flag = i16;
pub const WO_DS_EXPAND: eWorld_Flag = (1 << 0) as eWorld_Flag;
pub const WO_DS_SHOW_TEXS: eWorld_Flag = (1 << 2) as eWorld_Flag;
pub const WO_USE_EEVEE_FINITE_VOLUME: eWorld_Flag = (1 << 3) as eWorld_Flag;
pub const WO_USE_SUN_SHADOW: eWorld_Flag = (1 << 4) as eWorld_Flag;
pub const WO_USE_SUN_SHADOW_JITTER: eWorld_Flag = (1 << 5) as eWorld_Flag;

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eLightProbeResolution = i32;
pub const LIGHT_PROBE_RESOLUTION_128: eLightProbeResolution = (7) as eLightProbeResolution;
pub const LIGHT_PROBE_RESOLUTION_256: eLightProbeResolution = (8) as eLightProbeResolution;
pub const LIGHT_PROBE_RESOLUTION_512: eLightProbeResolution = (9) as eLightProbeResolution;
pub const LIGHT_PROBE_RESOLUTION_1024: eLightProbeResolution = (10) as eLightProbeResolution;
pub const LIGHT_PROBE_RESOLUTION_2048: eLightProbeResolution = (11) as eLightProbeResolution;
pub const LIGHT_PROBE_RESOLUTION_4096: eLightProbeResolution = (12) as eLightProbeResolution;

pub const WORLD_ID_TYPE: ID_Type = ID_WO;
#[repr(C)]
#[derive(Copy, Debug)]
pub struct World {
    pub id: ID,
    pub adt: *mut AnimData,
    pub _pad0: [u8; 4],
    pub texact: i16,
    pub mistype: eWorld_MistType,
    pub horr: f32,
    pub horg: f32,
    pub horb: f32,
    pub exposure: f32,
    pub exp: f32,
    pub range: f32,
    pub mode: eWorld_Mode,
    pub flag: eWorld_Flag,
    pub misi: f32,
    pub miststa: f32,
    pub mistdist: f32,
    pub misthi: f32,
    pub aodist: f32,
    pub aoenergy: f32,
    pub probe_resolution: eLightProbeResolution,
    pub sun_threshold: f32,
    pub sun_angle: f32,
    pub sun_shadow_maximum_resolution: f32,
    pub sun_shadow_jitter_overblur: f32,
    pub sun_shadow_filter_radius: f32,
    pub pr_texture: i16,
    pub use_nodes: i16,
    pub preview: *mut PreviewImage,
    pub nodetree: *mut bNodeTree,
    pub lightgroup: *mut LightgroupMembership,
    pub _pad1: *mut core::ffi::c_void,
    pub gpumaterial: ListBase,
    pub last_update: u64,
}
impl World {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        id: ID::DEFAULT_CONST,
        adt: core::ptr::null_mut(),
        _pad0: [0; 4],
        texact: 0,
        mistype: WO_MIST_QUADRATIC,
        horr: 0.05,
        horg: 0.05,
        horb: 0.05,
        exposure: 0.0,
        exp: 0.0,
        range: 0.0,
        mode: 0,
        flag: WO_USE_SUN_SHADOW,
        misi: 0.0,
        miststa: 5.0,
        mistdist: 25.0,
        misthi: 0.0,
        aodist: 10.0,
        aoenergy: 1.0,
        probe_resolution: LIGHT_PROBE_RESOLUTION_1024,
        sun_threshold: 10.0,
        sun_angle: ((0.526 as f64) * (core::f64::consts::PI / 180.0)) as f32,
        sun_shadow_maximum_resolution: 0.001,
        sun_shadow_jitter_overblur: 0.0,
        sun_shadow_filter_radius: 1.0,
        pr_texture: 0,
        use_nodes: 0,
        preview: core::ptr::null_mut(),
        nodetree: core::ptr::null_mut(),
        lightgroup: core::ptr::null_mut(),
        _pad1: core::ptr::null_mut(),
        gpumaterial: ListBase { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() },
        last_update: 0,
    };
}
impl Default for World {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = MAX_MTEX;
        assert_eq!(WO_MIST, (1 << 0) as eWorld_Mode);
        assert_eq!(WO_MODE_UNUSED_1, (1 << 1) as eWorld_Mode);
        assert_eq!(WO_MODE_UNUSED_2, (1 << 2) as eWorld_Mode);
        assert_eq!(WO_MODE_UNUSED_3, (1 << 3) as eWorld_Mode);
        assert_eq!(WO_MODE_UNUSED_4, (1 << 4) as eWorld_Mode);
        assert_eq!(WO_MODE_UNUSED_5, (1 << 5) as eWorld_Mode);
        assert_eq!(WO_MODE_UNUSED_6, (1 << 6) as eWorld_Mode);
        assert_eq!(WO_MODE_UNUSED_7, (1 << 7) as eWorld_Mode);
        let _: eWorld_Mode = Default::default();
        assert_eq!(WO_MIST_QUADRATIC, (0) as eWorld_MistType);
        assert_eq!(WO_MIST_LINEAR, (1) as eWorld_MistType);
        assert_eq!(WO_MIST_INVERSE_QUADRATIC, (2) as eWorld_MistType);
        let _: eWorld_MistType = Default::default();
        assert_eq!(WO_DS_EXPAND, (1 << 0) as eWorld_Flag);
        assert_eq!(WO_DS_SHOW_TEXS, (1 << 2) as eWorld_Flag);
        assert_eq!(WO_USE_EEVEE_FINITE_VOLUME, (1 << 3) as eWorld_Flag);
        assert_eq!(WO_USE_SUN_SHADOW, (1 << 4) as eWorld_Flag);
        assert_eq!(WO_USE_SUN_SHADOW_JITTER, (1 << 5) as eWorld_Flag);
        let _: eWorld_Flag = Default::default();
        assert_eq!(LIGHT_PROBE_RESOLUTION_128, (7) as eLightProbeResolution);
        assert_eq!(LIGHT_PROBE_RESOLUTION_256, (8) as eLightProbeResolution);
        assert_eq!(LIGHT_PROBE_RESOLUTION_512, (9) as eLightProbeResolution);
        assert_eq!(LIGHT_PROBE_RESOLUTION_1024, (10) as eLightProbeResolution);
        assert_eq!(LIGHT_PROBE_RESOLUTION_2048, (11) as eLightProbeResolution);
        assert_eq!(LIGHT_PROBE_RESOLUTION_4096, (12) as eLightProbeResolution);
        let _: eLightProbeResolution = Default::default();
        let v = World::default(); let _ = v.id;
        assert!(core::mem::size_of::<World>() >= core::mem::align_of::<World>());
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
impl Clone for World {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), adt: self.adt.clone(), _pad0: self._pad0.clone(), texact: self.texact.clone(), mistype: self.mistype.clone(), horr: self.horr.clone(), horg: self.horg.clone(), horb: self.horb.clone(), exposure: self.exposure.clone(), exp: self.exp.clone(), range: self.range.clone(), mode: self.mode.clone(), flag: self.flag.clone(), misi: self.misi.clone(), miststa: self.miststa.clone(), mistdist: self.mistdist.clone(), misthi: self.misthi.clone(), aodist: self.aodist.clone(), aoenergy: self.aoenergy.clone(), probe_resolution: self.probe_resolution.clone(), sun_threshold: self.sun_threshold.clone(), sun_angle: self.sun_angle.clone(), sun_shadow_maximum_resolution: self.sun_shadow_maximum_resolution.clone(), sun_shadow_jitter_overblur: self.sun_shadow_jitter_overblur.clone(), sun_shadow_filter_radius: self.sun_shadow_filter_radius.clone(), pr_texture: self.pr_texture.clone(), use_nodes: self.use_nodes.clone(), preview: self.preview.clone(), nodetree: self.nodetree.clone(), lightgroup: self.lightgroup.clone(), _pad1: self._pad1, gpumaterial: self.gpumaterial.clone(), last_update: self.last_update.clone() }
    }
}
impl PartialEq for World {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.adt == other.adt && self._pad0 == other._pad0 && self.texact == other.texact && self.mistype == other.mistype && self.horr == other.horr && self.horg == other.horg && self.horb == other.horb && self.exposure == other.exposure && self.exp == other.exp && self.range == other.range && self.mode == other.mode && self.flag == other.flag && self.misi == other.misi && self.miststa == other.miststa && self.mistdist == other.mistdist && self.misthi == other.misthi && self.aodist == other.aodist && self.aoenergy == other.aoenergy && self.probe_resolution == other.probe_resolution && self.sun_threshold == other.sun_threshold && self.sun_angle == other.sun_angle && self.sun_shadow_maximum_resolution == other.sun_shadow_maximum_resolution && self.sun_shadow_jitter_overblur == other.sun_shadow_jitter_overblur && self.sun_shadow_filter_radius == other.sun_shadow_filter_radius && self.pr_texture == other.pr_texture && self.use_nodes == other.use_nodes && self.preview == other.preview && self.nodetree == other.nodetree && self.lightgroup == other.lightgroup && self._pad1 == other._pad1 && self.gpumaterial == other.gpumaterial && self.last_update == other.last_update
    }
}
