//! Sculpt undo step types and push/restore entry points (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_undo.hh";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum Type { #[default] None = 0, Position = 1, HideVert = 2, HideFace = 3,
    Mask = 4, DyntopoBegin = 5, DyntopoEnd = 6, Geometry = 7, FaceSet = 8,
    Color = 9 }
impl Type {
    pub fn from_i8(v: i8) -> Option<Self> {
        Some(match v { 0 => Self::None, 1 => Self::Position, 2 => Self::HideVert,
            3 => Self::HideFace, 4 => Self::Mask, 5 => Self::DyntopoBegin,
            6 => Self::DyntopoEnd, 7 => Self::Geometry, 8 => Self::FaceSet,
            9 => Self::Color, _ => return None })
    }
    pub fn is_dyntopo(self) -> bool {
        matches!(self, Self::DyntopoBegin | Self::DyntopoEnd)
    }
}
/// Opaque step data; the full layout lives in `sculpt_undo_cc`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepData { pub step_type: Type, pub object_name: String,
    pub applied: bool, pub undo_size: usize }
impl StepData {
    pub fn needs_undo(&self) -> bool { self.applied }
    pub fn tag_needs_undo(&mut self) { self.applied = true; }
    pub fn tag_needs_redo(&mut self) { self.applied = false; }
}
/// Building-step state between push_begin and push_end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndoBuilder { pub step: Option<StepData>, pub pushed_nodes: Vec<(usize, Type)>,
    pub nested: bool }
impl UndoBuilder {
    /// Store undo data for a PBVH node. Only valid while building a step;
    /// concurrent calls must not pass the same node.
    pub fn push_node(&mut self, node: usize, step_type: Type) -> bool {
        let Some(step) = &mut self.step else { return false };
        if step.step_type == Type::None { step.step_type = step_type; }
        if step.step_type != step_type { return false; }
        if self.pushed_nodes.iter().any(|(n, _)| *n == node) { return false; }
        self.pushed_nodes.push((node, step_type));
        true
    }
    pub fn push_nodes(&mut self, nodes: &[usize], step_type: Type) -> usize {
        nodes.iter().filter(|&&n| self.push_node(n, step_type)).count()
    }
    /// Push a step using the operator name (needed for redo panels).
    pub fn push_begin(&mut self, object_name: &str, operator_name: &str) {
        self.push_begin_ex(object_name, operator_name);
    }
    pub fn push_enter_sculpt_mode(&mut self, object_name: &str, operator_name: &str) {
        self.push_begin(object_name, operator_name);
        if let Some(step) = &mut self.step { step.step_type = Type::None; }
    }
    pub fn push_begin_ex(&mut self, object_name: &str, _name: &str) {
        self.step = Some(StepData { step_type: Type::None,
            object_name: object_name.to_string(), applied: true, undo_size: 0 });
        self.pushed_nodes.clear();
    }
    pub fn push_end(&mut self) -> Option<StepData> { self.push_end_ex(false) }
    pub fn push_end_ex(&mut self, use_nested_undo: bool) -> Option<StepData> {
        self.nested = use_nested_undo;
        self.step.take()
    }
    pub fn has_bmesh_log_entry(&self) -> bool {
        self.step.as_ref().map(|s| s.step_type.is_dyntopo()).unwrap_or(false)
    }
}
pub fn restore_from_bmesh_enter_geometry<T: Clone>(stored: &[T], mesh_data: &mut [T]) {
    for (dst, src) in mesh_data.iter_mut().zip(stored.iter()) { *dst = src.clone(); }
}
/// Swap stored positions with current ones (undo becomes redo and back).
/// Callers must update normals and bounds afterwards.
pub fn restore_position_from_undo_step(stored: &mut [[f32;3]], current: &mut [[f32;3]]) {
    for (s, c) in stored.iter_mut().zip(current.iter_mut()) {
        std::mem::swap(s, c);
    }
}
pub mod compression {
    /// ZSTD level used upstream for position compression.
    pub const ZSTD_LEVEL: i32 = 3;

    pub trait ByteRepr: Copy + Default {
        const SIZE: usize;
        fn write_bytes(&self, out: &mut Vec<u8>);
        fn read_bytes(bytes: &[u8]) -> Self;
    }
    impl ByteRepr for [f32; 3] {
        const SIZE: usize = 12;
        fn write_bytes(&self, out: &mut Vec<u8>) {
            for v in self { out.extend_from_slice(&v.to_le_bytes()); }
        }
        fn read_bytes(bytes: &[u8]) -> Self {
            [f32::from_le_bytes(bytes[0..4].try_into().unwrap()),
             f32::from_le_bytes(bytes[4..8].try_into().unwrap()),
             f32::from_le_bytes(bytes[8..12].try_into().unwrap())]
        }
    }
    impl ByteRepr for i32 {
        const SIZE: usize = 4;
        fn write_bytes(&self, out: &mut Vec<u8>) {
            out.extend_from_slice(&self.to_le_bytes());
        }
        fn read_bytes(bytes: &[u8]) -> Self {
            i32::from_le_bytes(bytes[0..4].try_into().unwrap())
        }
    }
    /// Byte-transpose + delta prefilter improving compression of float data:
    /// output groups byte lane `k` of every item, delta-coded along items.
    pub fn filter_transpose_delta(src: &[u8], item_size: usize) -> Vec<u8> {
        if item_size == 0 { return src.to_vec(); }
        let items = src.len() / item_size;
        let mut out = vec![0u8; items * item_size];
        for lane in 0..item_size {
            let mut prev = 0u8;
            for i in 0..items {
                let byte = src[i * item_size + lane];
                out[lane * items + i] = byte.wrapping_sub(prev);
                prev = byte;
            }
        }
        out
    }
    pub fn unfilter_transpose_delta(src: &[u8], item_size: usize) -> Vec<u8> {
        if item_size == 0 { return src.to_vec(); }
        let items = src.len() / item_size;
        let mut out = vec![0u8; items * item_size];
        for lane in 0..item_size {
            let mut prev = 0u8;
            for i in 0..items {
                let byte = src[lane * items + i].wrapping_add(prev);
                out[i * item_size + lane] = byte;
                prev = byte;
            }
        }
        out
    }
    /// Filter-compress: prefilter, then a run-length packing standing in for
    /// the ZSTD frame (level 3 upstream).
    pub fn filter_compress<T: ByteRepr>(src: &[T], filter_buffer: &mut Vec<u8>,
                                        compress_buffer: &mut Vec<u8>) {
        let mut bytes = Vec::with_capacity(src.len() * T::SIZE);
        for v in src { v.write_bytes(&mut bytes); }
        *filter_buffer = filter_transpose_delta(&bytes, T::SIZE);
        compress_buffer.clear();
        compress_buffer.extend_from_slice(&(src.len() as u64).to_le_bytes());
        let mut i = 0;
        while i < filter_buffer.len() {
            let byte = filter_buffer[i];
            let mut run = 1usize;
            while i + run < filter_buffer.len() && filter_buffer[i + run] == byte
                && run < 255 { run += 1; }
            compress_buffer.push(run as u8);
            compress_buffer.push(byte);
            i += run;
        }
    }
    pub fn filter_decompress<T: ByteRepr>(src: &[u8], buffer: &mut Vec<u8>,
                                          dst: &mut Vec<T>) {
        dst.clear();
        if src.len() < 8 { return; }
        let count = u64::from_le_bytes(src[..8].try_into().unwrap()) as usize;
        buffer.clear();
        let mut i = 8;
        while i + 1 < src.len() {
            buffer.extend(std::iter::repeat_n(src[i + 1], src[i] as usize));
            i += 2;
        }
        let bytes = unfilter_transpose_delta(buffer, T::SIZE);
        if bytes.len() < count * T::SIZE { return; }
        *dst = (0..count).map(|idx| T::read_bytes(
            &bytes[idx * T::SIZE..(idx + 1) * T::SIZE])).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::compression::*;
    use super::*;
    #[test] fn types_and_builder() {
        assert_eq!(Type::from_i8(9), Some(Type::Color));
        assert_eq!(Type::from_i8(10), None);
        let mut b = UndoBuilder::default();
        assert!(!b.push_node(0, Type::Position));
        b.push_begin("Cube", "Sculpt");
        assert!(b.push_node(0, Type::Position));
        assert!(!b.push_node(0, Type::Position));
        assert!(!b.push_node(1, Type::Mask));
        assert_eq!(b.push_end().unwrap().step_type, Type::Position);
    }
    #[test] fn compression_round_trip() {
        let src: Vec<[f32;3]> = (0..50).map(|i| [i as f32, 1.0, -2.0]).collect();
        let (mut filter, mut compressed) = (Vec::new(), Vec::new());
        filter_compress(&src, &mut filter, &mut compressed);
        let mut out: Vec<[f32;3]> = Vec::new();
        filter_decompress(&compressed, &mut filter, &mut out);
        assert_eq!(out, src);
        assert_eq!(ZSTD_LEVEL, 3);
    }
}
