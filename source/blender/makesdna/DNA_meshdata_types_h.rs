//! Rust port of upstream Blender DNA header `DNA_meshdata_types.h` (makesdna).
//!
//! DNA structs are the on-disk `.blend` data definitions: field order and the
//! explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
//! intent (alignment/padding) matches the C++ definition. C++ pointers become
//! `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
//! stored as remapped addresses, not inline data. Enums are transparent
//! newtypes over their C++ underlying type so flag combinations and values
//! without a named variant stay representable, exactly as in C++.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_meshdata_types.h";
pub const ORIGINAL_LINES: usize = 466;
pub const STATUS: &str = "written";

/// DNA enum `eMSelect_Type` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMSelect_Type(pub i32);
impl eMSelect_Type {
    pub const ME_VSEL: Self = Self((0) as i32);
    pub const ME_ESEL: Self = Self((1) as i32);
    pub const ME_FSEL: Self = Self((2) as i32);
}
impl core::ops::BitOr for eMSelect_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMSelect_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMSelect_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMSelect_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMSelect_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMSelect_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMVertSkinFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMVertSkinFlag(pub i32);
impl eMVertSkinFlag {
    pub const MVERT_SKIN_ROOT: Self = Self((1) as i32);
    pub const MVERT_SKIN_LOOSE: Self = Self((2) as i32);
}
impl core::ops::BitOr for eMVertSkinFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMVertSkinFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMVertSkinFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMVertSkinFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMVertSkinFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMVertSkinFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMFace_EdgeCode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMFace_EdgeCode(pub i8);
impl eMFace_EdgeCode {
    pub const ME_V1V2: Self = Self(((1 << 0)) as i8);
    pub const ME_V2V3: Self = Self(((1 << 1)) as i8);
    pub const ME_V3V1: Self = Self(((1 << 2)) as i8);
    pub const ME_V3V4: Self = Self((eMFace_EdgeCode::ME_V3V1.0) as i8);
    pub const ME_V4V1: Self = Self(((1 << 3)) as i8);
}
impl core::ops::BitOr for eMFace_EdgeCode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMFace_EdgeCode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMFace_EdgeCode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMFace_EdgeCode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMFace_EdgeCode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMFace_EdgeCode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MSelect`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MSelect {
    pub index: i32,
    pub r#type: eMSelect_Type,
}
impl Default for MSelect {
    fn default() -> Self {
        Self {
            index: 0,
            r#type: eMSelect_Type(0),
        }
    }
}

/// DNA struct `MFloatProperty`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MFloatProperty {
    pub f: f32,
}
impl Default for MFloatProperty {
    fn default() -> Self {
        Self {
            f: 0.0,
        }
    }
}

/// DNA struct `MIntProperty`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MIntProperty {
    pub i: i32,
}
impl Default for MIntProperty {
    fn default() -> Self {
        Self {
            i: 0,
        }
    }
}

/// DNA struct `MStringProperty`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MStringProperty {
    pub s: [u8; 255],
    pub s_len: i8,
}
impl Default for MStringProperty {
    fn default() -> Self {
        Self {
            s: [0; 255],
            s_len: 0,
        }
    }
}

/// DNA struct `MBoolProperty`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MBoolProperty {
    pub b: u8,
}
impl Default for MBoolProperty {
    fn default() -> Self {
        Self {
            b: 0,
        }
    }
}

/// DNA struct `MInt8Property`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MInt8Property {
    pub i: i8,
}
impl Default for MInt8Property {
    fn default() -> Self {
        Self {
            i: 0,
        }
    }
}

/// DNA struct `MDeformWeight`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MDeformWeight {
    pub def_nr: u32,
    pub weight: f32,
}
impl Default for MDeformWeight {
    fn default() -> Self {
        Self {
            def_nr: 0,
            weight: 0.0,
        }
    }
}

/// DNA struct `MDeformVert`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MDeformVert {
    pub dw: Option<Box<MDeformWeight>>,
    pub totweight: i32,
    pub flag: i32,
}
impl Default for MDeformVert {
    fn default() -> Self {
        Self {
            dw: None,
            totweight: 0,
            flag: 0,
        }
    }
}

/// DNA struct `MVertSkin`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MVertSkin {
    pub radius: [f32; 3],
    pub flag: eMVertSkinFlag,
}
impl Default for MVertSkin {
    fn default() -> Self {
        Self {
            radius: [0.0; 3],
            flag: eMVertSkinFlag(0),
        }
    }
}

/// DNA struct `MLoopCol`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MLoopCol {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
impl Default for MLoopCol {
    fn default() -> Self {
        Self {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        }
    }
}

/// DNA struct `MPropCol`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MPropCol {
    pub color: [f32; 4],
}
impl Default for MPropCol {
    fn default() -> Self {
        Self {
            color: [0.0; 4],
        }
    }
}

/// DNA struct `MDisps`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MDisps {
    pub totdisp: i32,
    pub _pad: i32,
    pub disps: Option<Box<[f32; 3]>>,
    pub hidden: Option<Box<u32>>,
}
impl Default for MDisps {
    fn default() -> Self {
        Self {
            totdisp: 0,
            _pad: 0,
            disps: None,
            hidden: None,
        }
    }
}

/// DNA struct `GridPaintMask`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GridPaintMask {
    pub data: Option<Box<f32>>,
    pub level: u32,
    pub _pad: [u8; 4],
}
impl Default for GridPaintMask {
    fn default() -> Self {
        Self {
            data: None,
            level: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `OrigSpaceFace`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct OrigSpaceFace {
    pub uv: [[f32; 2]; 4],
}
impl Default for OrigSpaceFace {
    fn default() -> Self {
        Self {
            uv: [[0.0; 2]; 4],
        }
    }
}

/// DNA struct `OrigSpaceLoop`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct OrigSpaceLoop {
    pub uv: [f32; 2],
}
impl Default for OrigSpaceLoop {
    fn default() -> Self {
        Self {
            uv: [0.0; 2],
        }
    }
}

/// DNA enum `eFreestyleEdge_Flag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eFreestyleEdge_Flag(pub i8);
impl eFreestyleEdge_Flag {
    pub const FREESTYLE_EDGE_MARK: Self = Self((1) as i8);
}
impl core::ops::BitOr for eFreestyleEdge_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleEdge_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleEdge_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleEdge_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eFreestyleEdge_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFreestyleEdge_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `FreestyleEdge`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct FreestyleEdge {
    pub flag: eFreestyleEdge_Flag,
}
impl Default for FreestyleEdge {
    fn default() -> Self {
        Self {
            flag: eFreestyleEdge_Flag(0),
        }
    }
}

/// DNA enum `eFreestyleFace_Flag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eFreestyleFace_Flag(pub i8);
impl eFreestyleFace_Flag {
    pub const FREESTYLE_FACE_MARK: Self = Self((1) as i8);
}
impl core::ops::BitOr for eFreestyleFace_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFreestyleFace_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFreestyleFace_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFreestyleFace_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eFreestyleFace_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFreestyleFace_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `FreestyleFace`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct FreestyleFace {
    pub flag: eFreestyleFace_Flag,
}
impl Default for FreestyleFace {
    fn default() -> Self {
        Self {
            flag: eFreestyleFace_Flag(0),
        }
    }
}

/// DNA enum `eMEdge_Flag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMEdge_Flag(pub i16);
impl eMEdge_Flag {
    pub const ME_SEAM: Self = Self(((1 << 2)) as i16);
    pub const ME_LOOSEEDGE: Self = Self(((1 << 7)) as i16);
    pub const ME_SHARP: Self = Self(((1 << 9)) as i16);
}
impl core::ops::BitOr for eMEdge_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMEdge_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMEdge_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMEdge_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMEdge_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMEdge_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MEdge`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MEdge {
    pub v1: u32,
    pub v2: u32,
    pub crease_legacy: i8,
    pub bweight_legacy: i8,
    pub flag_legacy: eMEdge_Flag,
}
impl Default for MEdge {
    fn default() -> Self {
        Self {
            v1: 0,
            v2: 0,
            crease_legacy: 0,
            bweight_legacy: 0,
            flag_legacy: eMEdge_Flag(0),
        }
    }
}

/// DNA enum `eMPoly_Flag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMPoly_Flag(pub i8);
impl eMPoly_Flag {
    pub const ME_SMOOTH: Self = Self(((1 << 0)) as i8);
    pub const ME_FACE_SEL: Self = Self(((1 << 1)) as i8);
}
impl core::ops::BitOr for eMPoly_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMPoly_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMPoly_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMPoly_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMPoly_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMPoly_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MPoly`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MPoly {
    pub loopstart: i32,
    pub totloop: i32,
    pub mat_nr_legacy: i16,
    pub flag_legacy: eMPoly_Flag,
    pub _pad: i8,
}
impl Default for MPoly {
    fn default() -> Self {
        Self {
            loopstart: 0,
            totloop: 0,
            mat_nr_legacy: 0,
            flag_legacy: eMPoly_Flag(0),
            _pad: 0,
        }
    }
}

/// DNA enum `eMLoopUV_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMLoopUV_Flag(pub i32);
impl eMLoopUV_Flag {
    pub const MLOOPUV_EDGESEL: Self = Self(((1 << 0)) as i32);
    pub const MLOOPUV_VERTSEL: Self = Self(((1 << 1)) as i32);
    pub const MLOOPUV_PINNED: Self = Self(((1 << 2)) as i32);
}
impl core::ops::BitOr for eMLoopUV_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMLoopUV_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMLoopUV_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMLoopUV_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMLoopUV_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMLoopUV_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MLoopUV`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MLoopUV {
    pub uv: [f32; 2],
    pub flag: eMLoopUV_Flag,
}
impl Default for MLoopUV {
    fn default() -> Self {
        Self {
            uv: [0.0; 2],
            flag: eMLoopUV_Flag(0),
        }
    }
}

/// DNA enum `eMVert_Flag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMVert_Flag(pub i8);
impl eMVert_Flag {
    pub const ME_HIDE: Self = Self(((1 << 4)) as i8);
}
impl core::ops::BitOr for eMVert_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMVert_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMVert_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMVert_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMVert_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMVert_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MVert`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MVert {
    pub co_legacy: [f32; 3],
    pub flag_legacy: eMVert_Flag,
    pub bweight_legacy: i8,
    pub _pad: [u8; 2],
}
impl Default for MVert {
    fn default() -> Self {
        Self {
            co_legacy: [0.0; 3],
            flag_legacy: eMVert_Flag(0),
            bweight_legacy: 0,
            _pad: [0; 2],
        }
    }
}

/// DNA struct `MLoop`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MLoop {
    pub v: u32,
    pub e: u32,
}
impl Default for MLoop {
    fn default() -> Self {
        Self {
            v: 0,
            e: 0,
        }
    }
}

/// DNA struct `MFace`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MFace {
    pub v1: u32,
    pub v2: u32,
    pub v3: u32,
    pub v4: u32,
    pub mat_nr: i16,
    pub edcode: eMFace_EdgeCode,
    pub flag: i8,
}
impl Default for MFace {
    fn default() -> Self {
        Self {
            v1: 0,
            v2: 0,
            v3: 0,
            v4: 0,
            mat_nr: 0,
            edcode: eMFace_EdgeCode(0),
            flag: 0,
        }
    }
}

/// DNA struct `MTFace`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MTFace {
    pub uv: [[f32; 2]; 4],
}
impl Default for MTFace {
    fn default() -> Self {
        Self {
            uv: [[0.0; 2]; 4],
        }
    }
}

/// DNA struct `MCol`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MCol {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
impl Default for MCol {
    fn default() -> Self {
        Self {
            a: 0,
            r: 0,
            g: 0,
            b: 0,
        }
    }
}

/// DNA struct `MRecast`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MRecast {
    pub i: i32,
}
impl Default for MRecast {
    fn default() -> Self {
        Self {
            i: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = MSelect::default();
        let _ = MFloatProperty::default();
        let _ = MIntProperty::default();
        let _ = MStringProperty::default();
        let _ = MBoolProperty::default();
        let _ = MInt8Property::default();
        let _ = MDeformWeight::default();
        let _ = MDeformVert::default();
        let _ = MVertSkin::default();
        let _ = MLoopCol::default();
        let _ = MPropCol::default();
        let _ = MDisps::default();
        let _ = GridPaintMask::default();
        let _ = OrigSpaceFace::default();
        let _ = OrigSpaceLoop::default();
        let _ = FreestyleEdge::default();
        let _ = FreestyleFace::default();
        let _ = MEdge::default();
        let _ = MPoly::default();
        let _ = MLoopUV::default();
        let _ = MVert::default();
        let _ = MLoop::default();
        let _ = MFace::default();
        let _ = MTFace::default();
        let _ = MCol::default();
        let _ = MRecast::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eMSelect_Type::ME_VSEL.0, 0 as i32);
        assert_eq!(eMSelect_Type::ME_ESEL.0, 1 as i32);
        assert_eq!(eMSelect_Type::ME_FSEL.0, 2 as i32);
        assert_eq!(eMVertSkinFlag::MVERT_SKIN_ROOT.0, 1 as i32);
        assert_eq!(eMVertSkinFlag::MVERT_SKIN_LOOSE.0, 2 as i32);
        assert_eq!(eMFace_EdgeCode::ME_V1V2.0, 1 as i8);
        assert_eq!(eMFace_EdgeCode::ME_V2V3.0, 2 as i8);
        assert_eq!(eMFace_EdgeCode::ME_V3V1.0, 4 as i8);
        assert_eq!(eFreestyleEdge_Flag::FREESTYLE_EDGE_MARK.0, 1 as i8);
        assert_eq!(eFreestyleFace_Flag::FREESTYLE_FACE_MARK.0, 1 as i8);
        assert_eq!(eMEdge_Flag::ME_SEAM.0, 4 as i16);
        assert_eq!(eMEdge_Flag::ME_LOOSEEDGE.0, 128 as i16);
        assert_eq!(eMEdge_Flag::ME_SHARP.0, 512 as i16);
        assert_eq!(eMPoly_Flag::ME_SMOOTH.0, 1 as i8);
        assert_eq!(eMPoly_Flag::ME_FACE_SEL.0, 2 as i8);
        assert_eq!(eMLoopUV_Flag::MLOOPUV_EDGESEL.0, 1 as i32);
        assert_eq!(eMLoopUV_Flag::MLOOPUV_VERTSEL.0, 2 as i32);
        assert_eq!(eMLoopUV_Flag::MLOOPUV_PINNED.0, 4 as i32);
        assert_eq!(eMVert_Flag::ME_HIDE.0, 16 as i8);
    }
}
