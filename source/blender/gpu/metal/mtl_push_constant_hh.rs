//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_push_constant.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_push_constant.hh";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";

//! Push-constant block: a small CPU byte buffer laid out from the shader
//! create-info, uploaded when dirty. Metal has no native push constants,
//! so this rides in a buffer slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushConstType { Bool, Int, Uint, Float, Vec2, Vec3, Vec4,
    IVec2, IVec3, IVec4, UVec2, UVec3, UVec4, Mat3, Mat4 }
impl PushConstType {
    pub fn component_count(self) -> usize {
        use PushConstType as T;
        match self { T::Bool | T::Int | T::Uint | T::Float => 1,
            T::Vec2 | T::IVec2 | T::UVec2 => 2, T::Vec3 | T::IVec3 | T::UVec3 => 3,
            T::Vec4 | T::IVec4 | T::UVec4 => 4, T::Mat3 => 9, T::Mat4 => 16 }
    }
    /// Byte size before alignment padding (4-byte scalar components).
    pub fn byte_size(self) -> usize { self.component_count() * 4 }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushConst { pub ty: PushConstType, pub name: String }

#[derive(Clone, Debug)]
pub struct MtlPushConstantBuf {
    pub data: Vec<u8>,
    pub offset: usize, // append cursor while building
    pub is_dirty: bool,
    pub entries: Vec<(String, usize, PushConstType)>, // name, offset, type
}
impl MtlPushConstantBuf {
    pub fn new() -> Self { Self { data: Vec::new(), offset: 0,
        is_dirty: true, entries: Vec::new() } }
    pub fn from_create_info(constants: &[PushConst]) -> Self {
        let mut buf = Self::new();
        for c in constants { buf.append(c); }
        buf
    }
    pub fn data(&self) -> &[u8] { &self.data }
    pub fn data_mut(&mut self) -> &mut [u8] { self.is_dirty = true; &mut self.data }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn is_dirty(&self) -> bool { self.is_dirty }
    pub fn tag_dirty(&mut self) { self.is_dirty = true; }
    pub fn tag_updated(&mut self) { self.is_dirty = false; }
    pub fn offset_of(&self, name: &str) -> Option<usize> {
        self.entries.iter().find(|(n, _, _)| n == name).map(|(_, o, _)| *o)
    }
    /// Defined in the .cc counterpart; declared here for the header surface.
    pub fn append(&mut self, c: &PushConst) -> i32 {
        push_constant_append(self, c)
    }
}
impl Default for MtlPushConstantBuf { fn default() -> Self { Self::new() } }

// The .cc logic is mirrored here so this header file stays self-contained.
pub fn push_constant_append(buf: &mut MtlPushConstantBuf, c: &PushConst) -> i32 {
    let align = if c.ty.component_count() >= 3 { 16 } else { 4 };
    let start = buf.offset.div_ceil(align) * align;
    let end = start + c.ty.byte_size();
    if buf.data.len() < end { buf.data.resize(end, 0); }
    buf.entries.push((c.name.clone(), start, c.ty));
    buf.offset = end; buf.is_dirty = true;
    start as i32
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn layout_and_dirty() {
        let mut b = MtlPushConstantBuf::from_create_info(&[
            PushConst { ty: PushConstType::Float, name: "a".into() },
            PushConst { ty: PushConstType::Vec4, name: "b".into() }]);
        assert_eq!(b.offset_of("a"), Some(0));
        assert_eq!(b.offset_of("b"), Some(16)); // vec4 aligns to 16
        assert_eq!(b.size(), 32); assert!(b.is_dirty());
        b.tag_updated(); assert!(!b.is_dirty());
        b.data_mut()[0] = 1; assert!(b.is_dirty());
    }
}
