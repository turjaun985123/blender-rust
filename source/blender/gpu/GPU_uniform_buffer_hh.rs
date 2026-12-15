//! Rust port of upstream Blender file `source/blender/gpu/GPU_uniform_buffer.hh`.
//! Upstream commit: 7d892b4e. Uniform buffer descriptor, input sorting and bind state.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_uniform_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 72;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend UBO allocation/binding omitted";

pub const UBO_BLOCK_NAME: &str = "node_tree";
pub const ATTRIBUTE_UBO_BLOCK_NAME: &str = "unf_attrs";
pub const LAYER_ATTRIBUTE_UBO_BLOCK_NAME: &str = "drw_layer_attrs";
pub const NODE_TREE_UBO_SLOT: i32 = 0;

/// One material input feeding a uniform buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniformInput {
    pub name: String,
    /// Scalar element count (1..=16).
    pub element_count: usize,
    pub is_int: bool,
}
impl UniformInput {
    pub fn byte_size(&self) -> usize { self.element_count * 4 }
    /// std140-style alignment class: scalars 4, vec2 8, vec3/4 and
    /// matrices 16.
    pub fn alignment(&self) -> usize {
        match self.element_count {
            0 | 1 => 4,
            2 => 8,
            _ => 16,
        }
    }
}

/// Sort inputs so larger alignments come first, minimizing padding
/// (upstream sorts the input list before packing).
pub fn inputs_sort(inputs: &mut [UniformInput]) {
    inputs.sort_by(|a, b| {
        b.alignment().cmp(&a.alignment())
            .then_with(|| b.element_count.cmp(&a.element_count))
            .then_with(|| a.name.cmp(&b.name))
    });
}
/// Packed offsets for sorted inputs under std140-ish rules.
pub fn packed_offsets(inputs: &[UniformInput]) -> (Vec<usize>, usize) {
    let mut offsets = Vec::with_capacity(inputs.len());
    let mut cursor = 0usize;
    for input in inputs {
        let align = input.alignment();
        cursor = cursor.div_ceil(align) * align;
        offsets.push(cursor);
        cursor += input.byte_size();
    }
    let total = cursor.div_ceil(16) * 16;
    (offsets, total)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UniformBufAction {
    Create { size: usize, name: String },
    CreateFromList { input_count: usize, name: String },
    Free,
    Update { bytes: usize },
    Bind { slot: i32 },
    BindAsSsbo { slot: i32 },
    Unbind,
    DebugUnbindAll,
    ClearToZero,
}

#[derive(Clone, Debug)]
pub struct UniformBuf {
    pub name: String,
    pub data: Vec<u8>,
    pub bound_slot: Option<i32>,
    pub bound_as_ssbo: bool,
    pub freed: bool,
    pub actions: Vec<UniformBufAction>,
}
impl UniformBuf {
    pub fn create_ex(size: usize, data: Option<&[u8]>, name: &str) -> Self {
        let mut bytes = vec![0u8; size];
        if let Some(src) = data {
            let n = src.len().min(size);
            bytes[..n].copy_from_slice(&src[..n]);
        }
        Self { name: name.to_string(), data: bytes, bound_slot: None,
               bound_as_ssbo: false, freed: false,
               actions: vec![UniformBufAction::Create {
                   size, name: name.to_string() }] }
    }
    pub fn create(size: usize, name: &str) -> Self {
        Self::create_ex(size, None, name)
    }
    pub fn create_from_list(inputs: &mut [UniformInput], name: &str) -> Self {
        inputs_sort(inputs);
        let (_, total) = packed_offsets(inputs);
        let mut buf = Self::create_ex(total, None, name);
        buf.actions.push(UniformBufAction::CreateFromList {
            input_count: inputs.len(), name: name.to_string() });
        buf
    }
    pub fn free(&mut self) {
        self.freed = true;
        self.bound_slot = None;
        self.actions.push(UniformBufAction::Free);
    }
    pub fn free_safe(slot: &mut Option<UniformBuf>) {
        if let Some(mut buf) = slot.take() { buf.free(); }
    }
    pub fn update(&mut self, data: &[u8]) {
        let n = data.len().min(self.data.len());
        self.data[..n].copy_from_slice(&data[..n]);
        self.actions.push(UniformBufAction::Update { bytes: n });
    }
    pub fn bind(&mut self, slot: i32) {
        self.bound_slot = Some(slot);
        self.bound_as_ssbo = false;
        self.actions.push(UniformBufAction::Bind { slot });
    }
    pub fn bind_as_ssbo(&mut self, slot: i32) {
        self.bound_slot = Some(slot);
        self.bound_as_ssbo = true;
        self.actions.push(UniformBufAction::BindAsSsbo { slot });
    }
    pub fn unbind(&mut self) {
        self.bound_slot = None;
        self.actions.push(UniformBufAction::Unbind);
    }
    pub fn debug_unbind_all(&mut self) {
        self.bound_slot = None;
        self.actions.push(UniformBufAction::DebugUnbindAll);
    }
    pub fn clear_to_zero(&mut self) {
        self.data.iter_mut().for_each(|b| *b = 0);
        self.actions.push(UniformBufAction::ClearToZero);
    }
    pub fn size(&self) -> usize { self.data.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packing() {
        let mut inputs = vec![
            UniformInput { name: "a".into(), element_count: 1, is_int: false },
            UniformInput { name: "b".into(), element_count: 4, is_int: false },
            UniformInput { name: "c".into(), element_count: 2, is_int: false },
        ];
        let buf = UniformBuf::create_from_list(&mut inputs, UBO_BLOCK_NAME);
        assert_eq!(inputs[0].name, "b");
        let (offsets, total) = packed_offsets(&inputs);
        assert_eq!(offsets, vec![0, 16, 24]);
        assert_eq!(total, 32);
        assert_eq!(buf.size(), 32);
    }
}
