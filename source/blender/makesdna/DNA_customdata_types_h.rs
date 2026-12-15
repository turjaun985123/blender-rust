// Rust port of the DNA definitions in `source/blender/makesdna/DNA_customdata_types.h`.
//
// Field order, field names, fixed array sizes, explicit padding
// members and enumeration values follow the original header, since
// DNA layout is part of the .blend file format. Pointers stay raw
// pointers (null by default) so member sizes match the C layout;
// ownership/lifetime rules live in the code that uses these types,
// exactly as in the original. Types defined in other headers are
// duplicated locally where they are enumerations, and represented
// by opaque stand-ins where they are structs (see STATUS).

// #![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_customdata_types.h";
pub const ORIGINAL_LINES: usize = 279;
pub const STATUS: &str = "written";

// Constants from preprocessor definitions in the original header.
pub const CD_MASK_MDEFORMVERT: i64 = ((1 << CD_MDEFORMVERT.0)) as i64;
pub const CD_MASK_MFACE: i64 = ((1 << CD_MFACE.0)) as i64;
pub const CD_MASK_MTFACE: i64 = ((1 << CD_MTFACE.0)) as i64;
pub const CD_MASK_MCOL: i64 = ((1 << CD_MCOL.0)) as i64;
pub const CD_MASK_ORIGINDEX: i64 = ((1 << CD_ORIGINDEX.0)) as i64;
pub const CD_MASK_NORMAL: i64 = ((1 << CD_NORMAL.0)) as i64;
pub const CD_MASK_PROP_FLOAT: i64 = ((1 << CD_PROP_FLOAT.0)) as i64;
pub const CD_MASK_PROP_INT32: i64 = ((1 << CD_PROP_INT32.0)) as i64;
pub const CD_MASK_PROP_STRING: i64 = ((1 << CD_PROP_STRING.0)) as i64;
pub const CD_MASK_ORIGSPACE: i64 = ((1 << CD_ORIGSPACE.0)) as i64;
pub const CD_MASK_ORCO: i64 = ((1 << CD_ORCO.0)) as i64;
pub const CD_MASK_PROP_BYTE_COLOR: i64 = ((1 << CD_PROP_BYTE_COLOR.0)) as i64;
pub const CD_MASK_MDISPS: i64 = ((1 << CD_MDISPS.0)) as i64;
pub const CD_MASK_CLOTH_ORCO: i64 = ((1 << CD_CLOTH_ORCO.0)) as i64;
pub const CD_MASK_SHAPE_KEYINDEX: i64 = ((1 << CD_SHAPE_KEYINDEX.0)) as i64;
pub const CD_MASK_SHAPEKEY: i64 = ((1 << CD_SHAPEKEY.0)) as i64;
pub const CD_MASK_ORIGSPACE_MLOOP: i64 = ((1i64 << CD_ORIGSPACE_MLOOP.0)) as i64;
pub const CD_MASK_BM_ELEM_PYPTR: i64 = ((1i64 << CD_BM_ELEM_PYPTR.0)) as i64;
pub const CD_MASK_GRID_PAINT_MASK: i64 = ((1i64 << CD_GRID_PAINT_MASK.0)) as i64;
pub const CD_MASK_MLOOPTANGENT: i64 = ((1i64 << CD_MLOOPTANGENT.0)) as i64;
pub const CD_MASK_TESSLOOPNORMAL: i64 = ((1i64 << CD_TESSLOOPNORMAL.0)) as i64;
pub const CD_MASK_PROP_COLOR: i64 = ((1u64 << CD_PROP_COLOR.0)) as i64;
pub const CD_MASK_PROP_FLOAT4: i64 = ((1u64 << CD_PROP_FLOAT4.0)) as i64;
pub const CD_MASK_PROP_FLOAT3: i64 = ((1u64 << CD_PROP_FLOAT3.0)) as i64;
pub const CD_MASK_PROP_FLOAT2: i64 = ((1u64 << CD_PROP_FLOAT2.0)) as i64;
pub const CD_MASK_PROP_BOOL: i64 = ((1u64 << CD_PROP_BOOL.0)) as i64;
pub const CD_MASK_PROP_INT8: i64 = ((1u64 << CD_PROP_INT8.0)) as i64;
pub const CD_MASK_PROP_INT16_2D: i64 = ((1u64 << CD_PROP_INT16_2D.0)) as i64;
pub const CD_MASK_PROP_INT32_2D: i64 = ((1u64 << CD_PROP_INT32_2D.0)) as i64;
pub const CD_MASK_PROP_QUATERNION: i64 = ((1u64 << CD_PROP_QUATERNION.0)) as i64;
pub const CD_MASK_PROP_FLOAT4X4: i64 = ((1u64 << CD_PROP_FLOAT4X4.0)) as i64;
pub const CD_MASK_MULTIRES_GRIDS: i64 = CD_MASK_MDISPS | (CD_GRID_PAINT_MASK.0 as i64);
pub const CD_MASK_ALL: i64 = ((!0i64)) as i64;
pub const CD_MASK_PROP_ALL: i64 = ((CD_MASK_PROP_FLOAT | CD_MASK_PROP_FLOAT2 | CD_MASK_PROP_FLOAT3 | CD_MASK_PROP_FLOAT4 | CD_MASK_PROP_INT32 | CD_MASK_PROP_COLOR | CD_MASK_PROP_STRING | CD_MASK_PROP_BYTE_COLOR | CD_MASK_PROP_BOOL | CD_MASK_PROP_INT8 | CD_MASK_PROP_INT16_2D | CD_MASK_PROP_INT32_2D | CD_MASK_PROP_QUATERNION | CD_MASK_PROP_FLOAT4X4)) as i64;
pub const CD_MASK_COLOR_ALL: i64 = ((CD_MASK_PROP_COLOR | CD_MASK_PROP_BYTE_COLOR)) as i64;
pub const MAX_MTFACE: i64 = (8) as i64;
pub const MAX_CUSTOMDATA_LAYER_NAME: i64 = (68) as i64;
pub const MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX: i64 = (64) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BLI_mempool { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ImplicitSharingInfoHandle { pub _opaque: [usize; 0] }

/// DNA enumeration `eCustomDataType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCustomDataType(pub i32);
impl eCustomDataType {
    pub const CD_AUTO_FROM_NAME: Self = Self((-1) as i32);
    pub const CD_MVERT: Self = Self((0) as i32);
    pub const CD_MSTICKY: Self = Self((1) as i32);
    pub const CD_MDEFORMVERT: Self = Self((2) as i32);
    pub const CD_MEDGE: Self = Self((3) as i32);
    pub const CD_MFACE: Self = Self((4) as i32);
    pub const CD_MTFACE: Self = Self((5) as i32);
    pub const CD_MCOL: Self = Self((6) as i32);
    pub const CD_ORIGINDEX: Self = Self((7) as i32);
    pub const CD_NORMAL: Self = Self((8) as i32);
    pub const CD_FACEMAP: Self = Self((9) as i32);
    pub const CD_PROP_FLOAT: Self = Self((10) as i32);
    pub const CD_PROP_INT32: Self = Self((11) as i32);
    pub const CD_PROP_STRING: Self = Self((12) as i32);
    pub const CD_ORIGSPACE: Self = Self((13) as i32);
    pub const CD_ORCO: Self = Self((14) as i32);
    pub const CD_MTEXPOLY: Self = Self((15) as i32);
    pub const CD_MLOOPUV: Self = Self((16) as i32);
    pub const CD_PROP_BYTE_COLOR: Self = Self((17) as i32);
    pub const CD_TANGENT: Self = Self((18) as i32);
    pub const CD_MDISPS: Self = Self((19) as i32);
    pub const CD_PROP_FLOAT4X4: Self = Self((20) as i32);
    pub const CD_PROP_INT16_2D: Self = Self((22) as i32);
    pub const CD_CLOTH_ORCO: Self = Self((23) as i32);
    pub const CD_PROP_FLOAT4: Self = Self((24) as i32);
    pub const CD_MPOLY: Self = Self((25) as i32);
    pub const CD_MLOOP: Self = Self((26) as i32);
    pub const CD_SHAPE_KEYINDEX: Self = Self((27) as i32);
    pub const CD_SHAPEKEY: Self = Self((28) as i32);
    pub const CD_BWEIGHT: Self = Self((29) as i32);
    pub const CD_CREASE: Self = Self((30) as i32);
    pub const CD_ORIGSPACE_MLOOP: Self = Self((31) as i32);
    pub const CD_BM_ELEM_PYPTR: Self = Self((33) as i32);
    pub const CD_PAINT_MASK: Self = Self((34) as i32);
    pub const CD_GRID_PAINT_MASK: Self = Self((35) as i32);
    pub const CD_MVERT_SKIN: Self = Self((36) as i32);
    pub const CD_FREESTYLE_EDGE: Self = Self((37) as i32);
    pub const CD_FREESTYLE_FACE: Self = Self((38) as i32);
    pub const CD_MLOOPTANGENT: Self = Self((39) as i32);
    pub const CD_TESSLOOPNORMAL: Self = Self((40) as i32);
    pub const CD_CUSTOMLOOPNORMAL: Self = Self((41) as i32);
    pub const CD_SCULPT_FACE_SETS: Self = Self((42) as i32);
    pub const CD_PROP_INT8: Self = Self((45) as i32);
    pub const CD_PROP_INT32_2D: Self = Self((46) as i32);
    pub const CD_PROP_COLOR: Self = Self((47) as i32);
    pub const CD_PROP_FLOAT3: Self = Self((48) as i32);
    pub const CD_PROP_FLOAT2: Self = Self((49) as i32);
    pub const CD_PROP_BOOL: Self = Self((50) as i32);
    pub const CD_PROP_QUATERNION: Self = Self((52) as i32);
    pub const CD_NUMTYPES: Self = Self((53) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCustomDataType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCustomDataType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCustomDataType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCustomDataType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CD_AUTO_FROM_NAME: eCustomDataType = eCustomDataType::CD_AUTO_FROM_NAME;
pub const CD_MVERT: eCustomDataType = eCustomDataType::CD_MVERT;
pub const CD_MSTICKY: eCustomDataType = eCustomDataType::CD_MSTICKY;
pub const CD_MDEFORMVERT: eCustomDataType = eCustomDataType::CD_MDEFORMVERT;
pub const CD_MEDGE: eCustomDataType = eCustomDataType::CD_MEDGE;
pub const CD_MFACE: eCustomDataType = eCustomDataType::CD_MFACE;
pub const CD_MTFACE: eCustomDataType = eCustomDataType::CD_MTFACE;
pub const CD_MCOL: eCustomDataType = eCustomDataType::CD_MCOL;
pub const CD_ORIGINDEX: eCustomDataType = eCustomDataType::CD_ORIGINDEX;
pub const CD_NORMAL: eCustomDataType = eCustomDataType::CD_NORMAL;
pub const CD_FACEMAP: eCustomDataType = eCustomDataType::CD_FACEMAP;
pub const CD_PROP_FLOAT: eCustomDataType = eCustomDataType::CD_PROP_FLOAT;
pub const CD_PROP_INT32: eCustomDataType = eCustomDataType::CD_PROP_INT32;
pub const CD_PROP_STRING: eCustomDataType = eCustomDataType::CD_PROP_STRING;
pub const CD_ORIGSPACE: eCustomDataType = eCustomDataType::CD_ORIGSPACE;
pub const CD_ORCO: eCustomDataType = eCustomDataType::CD_ORCO;
pub const CD_MTEXPOLY: eCustomDataType = eCustomDataType::CD_MTEXPOLY;
pub const CD_MLOOPUV: eCustomDataType = eCustomDataType::CD_MLOOPUV;
pub const CD_PROP_BYTE_COLOR: eCustomDataType = eCustomDataType::CD_PROP_BYTE_COLOR;
pub const CD_TANGENT: eCustomDataType = eCustomDataType::CD_TANGENT;
pub const CD_MDISPS: eCustomDataType = eCustomDataType::CD_MDISPS;
pub const CD_PROP_FLOAT4X4: eCustomDataType = eCustomDataType::CD_PROP_FLOAT4X4;
pub const CD_PROP_INT16_2D: eCustomDataType = eCustomDataType::CD_PROP_INT16_2D;
pub const CD_CLOTH_ORCO: eCustomDataType = eCustomDataType::CD_CLOTH_ORCO;
pub const CD_PROP_FLOAT4: eCustomDataType = eCustomDataType::CD_PROP_FLOAT4;
pub const CD_MPOLY: eCustomDataType = eCustomDataType::CD_MPOLY;
pub const CD_MLOOP: eCustomDataType = eCustomDataType::CD_MLOOP;
pub const CD_SHAPE_KEYINDEX: eCustomDataType = eCustomDataType::CD_SHAPE_KEYINDEX;
pub const CD_SHAPEKEY: eCustomDataType = eCustomDataType::CD_SHAPEKEY;
pub const CD_BWEIGHT: eCustomDataType = eCustomDataType::CD_BWEIGHT;
pub const CD_CREASE: eCustomDataType = eCustomDataType::CD_CREASE;
pub const CD_ORIGSPACE_MLOOP: eCustomDataType = eCustomDataType::CD_ORIGSPACE_MLOOP;
pub const CD_BM_ELEM_PYPTR: eCustomDataType = eCustomDataType::CD_BM_ELEM_PYPTR;
pub const CD_PAINT_MASK: eCustomDataType = eCustomDataType::CD_PAINT_MASK;
pub const CD_GRID_PAINT_MASK: eCustomDataType = eCustomDataType::CD_GRID_PAINT_MASK;
pub const CD_MVERT_SKIN: eCustomDataType = eCustomDataType::CD_MVERT_SKIN;
pub const CD_FREESTYLE_EDGE: eCustomDataType = eCustomDataType::CD_FREESTYLE_EDGE;
pub const CD_FREESTYLE_FACE: eCustomDataType = eCustomDataType::CD_FREESTYLE_FACE;
pub const CD_MLOOPTANGENT: eCustomDataType = eCustomDataType::CD_MLOOPTANGENT;
pub const CD_TESSLOOPNORMAL: eCustomDataType = eCustomDataType::CD_TESSLOOPNORMAL;
pub const CD_CUSTOMLOOPNORMAL: eCustomDataType = eCustomDataType::CD_CUSTOMLOOPNORMAL;
pub const CD_SCULPT_FACE_SETS: eCustomDataType = eCustomDataType::CD_SCULPT_FACE_SETS;
pub const CD_PROP_INT8: eCustomDataType = eCustomDataType::CD_PROP_INT8;
pub const CD_PROP_INT32_2D: eCustomDataType = eCustomDataType::CD_PROP_INT32_2D;
pub const CD_PROP_COLOR: eCustomDataType = eCustomDataType::CD_PROP_COLOR;
pub const CD_PROP_FLOAT3: eCustomDataType = eCustomDataType::CD_PROP_FLOAT3;
pub const CD_PROP_FLOAT2: eCustomDataType = eCustomDataType::CD_PROP_FLOAT2;
pub const CD_PROP_BOOL: eCustomDataType = eCustomDataType::CD_PROP_BOOL;
pub const CD_PROP_QUATERNION: eCustomDataType = eCustomDataType::CD_PROP_QUATERNION;
pub const CD_NUMTYPES: eCustomDataType = eCustomDataType::CD_NUMTYPES;

/// DNA enumeration `eCustomDataLayer_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eCustomDataLayer_Flag(pub i32);
impl eCustomDataLayer_Flag {
    pub const CD_FLAG_NOCOPY: Self = Self(((1 << 0)) as i32);
    pub const CD_FLAG_UNUSED: Self = Self(((1 << 1)) as i32);
    pub const CD_FLAG_TEMPORARY: Self = Self((((1 << 2) | Self::CD_FLAG_NOCOPY.0)) as i32);
    pub const CD_FLAG_EXTERNAL: Self = Self(((1 << 3)) as i32);
    pub const CD_FLAG_IN_MEMORY: Self = Self(((1 << 4)) as i32);
    pub const CD_FLAG_COLOR_ACTIVE: Self = Self(((1 << 5)) as i32);
    pub const CD_FLAG_COLOR_RENDER: Self = Self(((1 << 6)) as i32);
    pub const CD_FLAG_RUNTIME_NOINTERP: Self = Self(((1 << 7)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCustomDataLayer_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCustomDataLayer_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCustomDataLayer_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eCustomDataLayer_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const CD_FLAG_NOCOPY: eCustomDataLayer_Flag = eCustomDataLayer_Flag::CD_FLAG_NOCOPY;
pub const CD_FLAG_UNUSED: eCustomDataLayer_Flag = eCustomDataLayer_Flag::CD_FLAG_UNUSED;
pub const CD_FLAG_TEMPORARY: eCustomDataLayer_Flag = eCustomDataLayer_Flag::CD_FLAG_TEMPORARY;
pub const CD_FLAG_EXTERNAL: eCustomDataLayer_Flag = eCustomDataLayer_Flag::CD_FLAG_EXTERNAL;
pub const CD_FLAG_IN_MEMORY: eCustomDataLayer_Flag = eCustomDataLayer_Flag::CD_FLAG_IN_MEMORY;
pub const CD_FLAG_COLOR_ACTIVE: eCustomDataLayer_Flag = eCustomDataLayer_Flag::CD_FLAG_COLOR_ACTIVE;
pub const CD_FLAG_COLOR_RENDER: eCustomDataLayer_Flag = eCustomDataLayer_Flag::CD_FLAG_COLOR_RENDER;
pub const CD_FLAG_RUNTIME_NOINTERP: eCustomDataLayer_Flag = eCustomDataLayer_Flag::CD_FLAG_RUNTIME_NOINTERP;

/// DNA struct `CustomDataLayer`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct CustomDataLayer {
    pub r#type: eCustomDataType,
    pub offset: i32,
    pub flag: eCustomDataLayer_Flag,
    pub active: i32,
    pub active_rnd: i32,
    pub uid: i32,
    pub name: [i8; 68],
    pub _pad1: [i8; 4],
    pub data: *mut core::ffi::c_void,
    pub sharing_info: *mut ImplicitSharingInfoHandle,
}
impl Default for CustomDataLayer {
    fn default() -> Self {
        Self {
            r#type: Default::default(),
            offset: 0,
            flag: Default::default(),
            active: 0,
            active_rnd: 0,
            uid: 0,
            name: [0; 68],
            _pad1: [0; 4],
            data: core::ptr::null_mut(),
            sharing_info: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `CustomDataExternal`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CustomDataExternal {
    pub filepath: [i8; 1024],
}
impl Default for CustomDataExternal {
    fn default() -> Self {
        Self {
            filepath: [0; 1024],
        }
    }
}

/// DNA struct `CustomData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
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
            typemap: [0; 53],
            totlayer: 0,
            maxlayer: 0,
            totsize: 0,
            pool: core::ptr::null_mut(),
            external: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `CustomData_MeshMasks`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CustomData_MeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub fmask: u64,
    pub pmask: u64,
    pub lmask: u64,
}
impl Default for CustomData_MeshMasks {
    fn default() -> Self {
        Self {
            vmask: 0,
            emask: 0,
            fmask: 0,
            pmask: 0,
            lmask: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = CustomDataLayer::default();
        let _ = CustomDataExternal::default();
        let _ = CustomData::default();
        let _ = CustomData_MeshMasks::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eCustomDataLayer_Flag::CD_FLAG_NOCOPY.to_raw() as i64, 1);
        assert_eq!(eCustomDataLayer_Flag::CD_FLAG_UNUSED.to_raw() as i64, 2);
        assert_eq!(eCustomDataLayer_Flag::CD_FLAG_TEMPORARY.to_raw() as i64, 5);
        assert_eq!(eCustomDataLayer_Flag::CD_FLAG_EXTERNAL.to_raw() as i64, 8);
        assert_eq!(eCustomDataLayer_Flag::CD_FLAG_IN_MEMORY.to_raw() as i64, 16);
        assert_eq!(eCustomDataLayer_Flag::CD_FLAG_COLOR_ACTIVE.to_raw() as i64, 32);
        assert_eq!(eCustomDataLayer_Flag::CD_FLAG_COLOR_RENDER.to_raw() as i64, 64);
        assert_eq!(eCustomDataLayer_Flag::CD_FLAG_RUNTIME_NOINTERP.to_raw() as i64, 128);
        assert_eq!(eCustomDataType::CD_AUTO_FROM_NAME.to_raw() as i64, -1);
        assert_eq!(eCustomDataType::CD_MVERT.to_raw() as i64, 0);
        assert_eq!(eCustomDataType::CD_MSTICKY.to_raw() as i64, 1);
        assert_eq!(eCustomDataType::CD_MDEFORMVERT.to_raw() as i64, 2);
        assert_eq!(eCustomDataType::CD_MEDGE.to_raw() as i64, 3);
        assert_eq!(eCustomDataType::CD_MFACE.to_raw() as i64, 4);
        assert_eq!(eCustomDataType::CD_MTFACE.to_raw() as i64, 5);
        assert_eq!(eCustomDataType::CD_MCOL.to_raw() as i64, 6);
        assert_eq!(eCustomDataType::CD_ORIGINDEX.to_raw() as i64, 7);
        assert_eq!(eCustomDataType::CD_NORMAL.to_raw() as i64, 8);
        assert_eq!(eCustomDataType::CD_FACEMAP.to_raw() as i64, 9);
        assert_eq!(eCustomDataType::CD_PROP_FLOAT.to_raw() as i64, 10);
        assert_eq!(eCustomDataType::CD_PROP_INT32.to_raw() as i64, 11);
        assert_eq!(eCustomDataType::CD_PROP_STRING.to_raw() as i64, 12);
        assert_eq!(eCustomDataType::CD_ORIGSPACE.to_raw() as i64, 13);
        assert_eq!(eCustomDataType::CD_ORCO.to_raw() as i64, 14);
        assert_eq!(eCustomDataType::CD_MTEXPOLY.to_raw() as i64, 15);
        assert_eq!(eCustomDataType::CD_MLOOPUV.to_raw() as i64, 16);
        assert_eq!(eCustomDataType::CD_PROP_BYTE_COLOR.to_raw() as i64, 17);
        assert_eq!(eCustomDataType::CD_TANGENT.to_raw() as i64, 18);
        assert_eq!(eCustomDataType::CD_MDISPS.to_raw() as i64, 19);
        assert_eq!(eCustomDataType::CD_PROP_FLOAT4X4.to_raw() as i64, 20);
        assert_eq!(eCustomDataType::CD_PROP_INT16_2D.to_raw() as i64, 22);
        assert_eq!(eCustomDataType::CD_CLOTH_ORCO.to_raw() as i64, 23);
        assert_eq!(eCustomDataType::CD_PROP_FLOAT4.to_raw() as i64, 24);
        assert_eq!(eCustomDataType::CD_MPOLY.to_raw() as i64, 25);
        assert_eq!(eCustomDataType::CD_MLOOP.to_raw() as i64, 26);
        assert_eq!(eCustomDataType::CD_SHAPE_KEYINDEX.to_raw() as i64, 27);
        assert_eq!(eCustomDataType::CD_SHAPEKEY.to_raw() as i64, 28);
        assert_eq!(eCustomDataType::CD_BWEIGHT.to_raw() as i64, 29);
        assert_eq!(eCustomDataType::CD_CREASE.to_raw() as i64, 30);
        assert_eq!(eCustomDataType::CD_ORIGSPACE_MLOOP.to_raw() as i64, 31);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for CustomDataLayer {
    fn clone(&self) -> Self {
        Self { r#type: self.r#type.clone(), offset: self.offset.clone(), flag: self.flag.clone(), active: self.active.clone(), active_rnd: self.active_rnd.clone(), uid: self.uid.clone(), name: self.name.clone(), _pad1: self._pad1.clone(), data: self.data, sharing_info: self.sharing_info.clone() }
    }
}
impl PartialEq for CustomDataLayer {
    fn eq(&self, other: &Self) -> bool {
        self.r#type == other.r#type && self.offset == other.offset && self.flag == other.flag && self.active == other.active && self.active_rnd == other.active_rnd && self.uid == other.uid && self.name == other.name && self._pad1 == other._pad1 && self.data == other.data && self.sharing_info == other.sharing_info
    }
}
