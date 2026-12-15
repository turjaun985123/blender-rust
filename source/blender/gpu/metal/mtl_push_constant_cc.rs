//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_push_constant.cc` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_push_constant.cc";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

//! Push-constant layout: each constant is appended at an offset padded to
//! its alignment; the returned offset is what uniform setters write through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushConstType { Bool, Int, Uint, Float, Vec2, Vec3, Vec4,
    IVec2, IVec3, IVec4, UVec2, UVec3, UVec4, Mat3, Mat4 }
impl PushConstType {
    pub fn components(self) -> usize {
        use PushConstType as T;
        match self { T::Bool | T::Int | T::Uint | T::Float => 1,
            T::Vec2 | T::IVec2 | T::UVec2 => 2, T::Vec3 | T::IVec3 | T::UVec3 => 3,
            T::Vec4 | T::IVec4 | T::UVec4 => 4, T::Mat3 => 9, T::Mat4 => 16 }
    }
    pub fn is_matrix(self) -> bool { matches!(self, Self::Mat3 | Self::Mat4) }
}
/// Padded size: vec3/vec4 and matrices occupy 16-byte slots per column,
/// scalars and vec2 pack at their natural size.
pub fn padded_size(ty: PushConstType) -> usize {
    use PushConstType as T;
    match ty {
        T::Bool | T::Int | T::Uint | T::Float => 4,
        T::Vec2 | T::IVec2 | T::UVec2 => 8,
        T::Vec3 | T::IVec3 | T::UVec3 | T::Vec4 | T::IVec4 | T::UVec4 => 16,
        T::Mat3 => 48, T::Mat4 => 64,
    }
}
pub fn alignment(ty: PushConstType) -> usize {
    if padded_size(ty) >= 16 { 16 } else { padded_size(ty) }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushConst { pub ty: PushConstType, pub name: String }

#[derive(Clone, Debug)]
pub struct MtlPushConstantBuf {
    pub data: Vec<u8>, pub offset: usize, pub is_dirty: bool,
    pub entries: Vec<(String, usize, PushConstType)>,
}
impl MtlPushConstantBuf {
    pub fn new(constants: &[PushConst]) -> Self {
        let mut b = Self { data: Vec::new(), offset: 0, is_dirty: true, entries: Vec::new() };
        for c in constants { b.append(c); }
        b
    }
    /// Append one constant; returns its byte offset in the block.
    pub fn append(&mut self, c: &PushConst) -> i32 {
        let align = alignment(c.ty);
        let start = self.offset.div_ceil(align) * align;
        let end = start + padded_size(c.ty);
        if self.data.len() < end { self.data.resize(end, 0); }
        self.entries.push((c.name.clone(), start, c.ty));
        self.offset = end; self.is_dirty = true;
        start as i32
    }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn write_f32s(&mut self, name: &str, values: &[f32]) -> bool {
        let Some((_, off, ty)) = self.entries.iter().find(|(n, _, _)| n == name).cloned()
            else { return false };
        if values.len() > ty.components() { return false; }
        for (i, v) in values.iter().enumerate() {
            // Matrix columns stride 16 bytes; vectors are contiguous.
            let pos = if ty.is_matrix() {
                let rows = if ty == PushConstType::Mat3 { 3 } else { 4 };
                off + (i / rows) * 16 + (i % rows) * 4
            } else { off + i * 4 };
            self.data[pos..pos + 4].copy_from_slice(&v.to_ne_bytes());
        }
        self.is_dirty = true; true
    }
    pub fn read_f32(&self, name: &str) -> Option<f32> {
        let (_, off, _) = self.entries.iter().find(|(n, _, _)| n == name)?;
        Some(f32::from_ne_bytes(self.data[*off..*off + 4].try_into().ok()?))
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn padding_rules() {
        assert_eq!(padded_size(PushConstType::Vec3), 16);
        assert_eq!(padded_size(PushConstType::Mat3), 48);
        assert_eq!(padded_size(PushConstType::Vec2), 8);
    }
    #[test] fn append_offsets_and_write() {
        let mut b = MtlPushConstantBuf::new(&[
            PushConst { ty: PushConstType::Float, name: "s".into() },
            PushConst { ty: PushConstType::Vec3, name: "v".into() },
            PushConst { ty: PushConstType::Int, name: "i".into() }]);
        assert_eq!(b.entries[0].1, 0); assert_eq!(b.entries[1].1, 16);
        assert_eq!(b.entries[2].1, 32); assert_eq!(b.size(), 36);
        assert!(b.write_f32s("s", &[2.5])); assert_eq!(b.read_f32("s"), Some(2.5));
        assert!(!b.write_f32s("missing", &[1.0]));
    }
}
