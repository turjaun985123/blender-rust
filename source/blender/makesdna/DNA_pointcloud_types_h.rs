// Rust port of Blender's `source/blender/makesdna/DNA_pointcloud_types.h` (DNA data definitions).
//
// Field order and the explicit `_pad*` members mirror the C++ structs
// exactly: DNA layout is part of the .blend file format, so these types
// are `#[repr(C)]` and padding is preserved rather than recomputed.
// Pointer fields stay raw pointers (non-owning, as in DNA; null by
// default), char buffers stay fixed-size `[i8; N]` arrays, and C++
// flag/plain enums become transparent newtypes over their DNA integer
// type so flag combinations and values read from older files remain
// representable. Neighbour types used by value are duplicated locally
// (marked as such) until module wiring dedupes them; pointer-only
// neighbours are opaque. Deprecated DNA members kept under
// `DNA_DEPRECATED_ALLOW` in C++ are included so old files can be read.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_pointcloud_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: PointCloud methods positions, positions_for_write, radius, radius_for_write, attributes, attributes_for_write, tag_positions_changed, tag_radii_changed, bounds_min_max, bounds_set_eager, material_index_max, bvh_tree, count_memory (declared in header, bodies live outside it; zero-initialisation is covered by Default)";


// ---------------------------------------------------------------------
// Neighbour types (duplicated/opaque for self-containment)

/// Neighbour type duplicated from `DNA_ID_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ID_Type(pub u16);
#[allow(non_upper_case_globals)]
impl ID_Type {
    pub const ID_SCE: Self = Self(17235);
    pub const ID_LI: Self = Self(18764);
    pub const ID_OB: Self = Self(16975);
    pub const ID_ME: Self = Self(17741);
    pub const ID_CU_LEGACY: Self = Self(21827);
    pub const ID_MB: Self = Self(16973);
    pub const ID_MA: Self = Self(16717);
    pub const ID_TE: Self = Self(17748);
    pub const ID_IM: Self = Self(19785);
    pub const ID_LT: Self = Self(21580);
    pub const ID_LA: Self = Self(16716);
    pub const ID_CA: Self = Self(16707);
    pub const ID_KE: Self = Self(17739);
    pub const ID_WO: Self = Self(20311);
    pub const ID_SCR: Self = Self(21075);
    pub const ID_VF: Self = Self(18006);
    pub const ID_TXT: Self = Self(22612);
    pub const ID_SPK: Self = Self(19283);
    pub const ID_SO: Self = Self(20307);
    pub const ID_GR: Self = Self(21063);
    pub const ID_AR: Self = Self(21057);
    pub const ID_AC: Self = Self(17217);
    pub const ID_NT: Self = Self(21582);
    pub const ID_BR: Self = Self(21058);
    pub const ID_PA: Self = Self(16720);
    pub const ID_GD_LEGACY: Self = Self(17479);
    pub const ID_WM: Self = Self(19799);
    pub const ID_MC: Self = Self(17229);
    pub const ID_MSK: Self = Self(21325);
    pub const ID_LS: Self = Self(21324);
    pub const ID_PAL: Self = Self(19536);
    pub const ID_PC: Self = Self(17232);
    pub const ID_CF: Self = Self(17987);
    pub const ID_WS: Self = Self(21335);
    pub const ID_LP: Self = Self(20556);
    pub const ID_CV: Self = Self(22083);
    pub const ID_PT: Self = Self(21584);
    pub const ID_VO: Self = Self(20310);
    pub const ID_GP: Self = Self(20551);
    pub const ID_OV: Self = Self(22095);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn from_bits(bits: u16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ID_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ID_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ID_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ID_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ID_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ID_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ID_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u16> for ID_Type {
    fn from(bits: u16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_attribute_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct AttributeStorage {
    pub dna_attributes: *mut Attribute,
    pub dna_attributes_num: i32,
    pub _pad: [i8; 4],
    pub runtime: *mut AttributeStorageRuntime,
}
impl Default for AttributeStorage {
    fn default() -> Self {
        Self {
            dna_attributes: core::ptr::null_mut(),
            dna_attributes_num: 0,
            _pad: Default::default(),
            runtime: core::ptr::null_mut(),
        }
    }
}

/// Neighbour type duplicated from `DNA_customdata_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CustomData {
    pub layers: *mut CustomDataLayer,
    pub typemap: [i32; 53],
    pub totlayer: i32,
    pub maxlayer: i32,
    pub totsize: i32,
    pub pool: *mut BLI_mempool,
    pub external: *mut CustomDataExternal,
}
impl Default for CustomData {
    fn default() -> Self {
        Self {
            layers: core::ptr::null_mut(),
            typemap: core::array::from_fn(|_| Default::default()),
            totlayer: 0,
            maxlayer: 0,
            totsize: 0,
            pool: core::ptr::null_mut(),
            external: core::ptr::null_mut(),
        }
    }
}

/// Neighbour type duplicated from `DNA_ID.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct IDHash {
    pub data: [i8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: [0; 16],
        }
    }
}

/// Neighbour type duplicated from `DNA_ID.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: *mut ID,
    pub lib: *mut Library,
    pub asset_data: *mut AssetMetaData,
    pub name: [i8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: *mut IDProperty,
    pub system_properties: *mut IDProperty,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: *mut IDOverrideLibrary,
    pub orig_id: *mut ID,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: *mut LibraryWeakReference,
    pub runtime: *mut ID_Runtime,
}
impl ID {

    /// Two-letter data-block type code stored in the first bytes of `name`.
    pub fn id_type(&self) -> ID_Type {
        ID_Type(u16::from(self.name[0] as u8) | (u16::from(self.name[1] as u8) << 8))
    }
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: core::ptr::null_mut(),
            lib: core::ptr::null_mut(),
            asset_data: core::ptr::null_mut(),
            name: [0; 258],
            flag: 0,
            tag: 0,
            us: 0,
            icon_id: 0,
            recalc: 0,
            recalc_up_to_undo_push: 0,
            recalc_after_undo_push: 0,
            session_uid: 0,
            deep_hash: Default::default(),
            properties: core::ptr::null_mut(),
            system_properties: core::ptr::null_mut(),
            _pad1: core::ptr::null_mut(),
            override_library: core::ptr::null_mut(),
            orig_id: core::ptr::null_mut(),
            py_instance: core::ptr::null_mut(),
            library_weak_reference: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

/// Opaque neighbour type (defined in DNA_anim_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AnimData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_asset_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AssetMetaData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_attribute_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Attribute {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AttributeStorageRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct BLI_mempool {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_customdata_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct CustomDataExternal {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_customdata_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct CustomDataLayer {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct GSplatBatchCache {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct IDOverrideLibrary {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct IDProperty {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ID_Runtime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Library {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct LibraryWeakReference {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_material_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Material {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PointCloudBatchCache {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PointCloudRuntime {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_pointcloud_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePointCloud_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl ePointCloud_Flag {
    pub const PT_DS_EXPAND: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePointCloud_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePointCloud_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePointCloud_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePointCloud_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePointCloud_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePointCloud_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePointCloud_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ePointCloud_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct PointCloudType(pub i16);
#[allow(non_upper_case_globals)]
impl PointCloudType {
    pub const Points: Self = Self(0);
    pub const GSplat: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for PointCloudType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for PointCloudType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for PointCloudType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for PointCloudType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for PointCloudType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for PointCloudType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for PointCloudType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for PointCloudType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PointCloud {
    pub id: ID,
    pub adt: *mut AnimData,
    pub r#type: PointCloudType,
    pub _pad1: [i16; 3],
    pub flag: ePointCloud_Flag,
    pub totpoint: i32,
    pub attribute_storage: AttributeStorage,
    pub pdata_legacy: CustomData,
    pub attributes_active_index: i32,
    pub _pad4: i32,
    pub mat: *mut *mut Material,
    pub totcol: i16,
    pub _pad3: [i16; 3],
    pub runtime: *mut PointCloudRuntime,
    pub pointcloud_batch_cache: *mut PointCloudBatchCache,
    pub gsplat_batch_cache: *mut GSplatBatchCache,
}
impl PointCloud {
    pub const id_type: ID_Type = ID_Type::ID_PT;
}
impl Default for PointCloud {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            r#type: PointCloudType(0),
            _pad1: Default::default(),
            flag: Default::default(),
            totpoint: 0,
            attribute_storage: Default::default(),
            pdata_legacy: Default::default(),
            attributes_active_index: -1,
            _pad4: Default::default(),
            mat: core::ptr::null_mut(),
            totcol: 0,
            _pad3: Default::default(),
            runtime: core::ptr::null_mut(),
            pointcloud_batch_cache: core::ptr::null_mut(),
            gsplat_batch_cache: core::ptr::null_mut(),
        }
    }
}

pub const POINTCLOUD_MATERIAL_NR: i32 = 1;


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(ePointCloud_Flag::PT_DS_EXPAND.0, 1);
        assert_eq!(core::mem::size_of::<ePointCloud_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(PointCloudType::Points.0, 0);
        assert_eq!(PointCloudType::GSplat.0, 1);
        assert_eq!(core::mem::size_of::<PointCloudType>(), core::mem::size_of::<i16>());
        let _ = PointCloud::default();
        assert_eq!(PointCloud::default().r#type, PointCloudType(0));
        assert_eq!(PointCloud::default().attributes_active_index, -1);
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
