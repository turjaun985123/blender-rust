//! Push-constant layout/data tests: std430 placement with std140 buffer
//! spill, GLSL declaration and padded data writes over local stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/tests/vk_push_constants_test.cc";
pub const ORIGINAL_LINES: u32 = 232;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderType {
    Float, Float2, Float3, Float4,
    Int, Int2, Int3, Int4,
    Uint, Uint2, Uint3, Uint4,
    Bool, Float3x3, Float4x4,
}
impl ShaderType {
    pub fn glsl_name(self) -> &'static str {
        match self {
            Self::Float => "float",
            Self::Float2 => "vec2",
            Self::Float3 => "vec3",
            Self::Float4 => "vec4",
            Self::Int => "int",
            Self::Int2 => "ivec2",
            Self::Int3 => "ivec3",
            Self::Int4 => "ivec4",
            Self::Uint => "uint",
            Self::Uint2 => "uvec2",
            Self::Uint3 => "uvec3",
            Self::Uint4 => "uvec4",
            Self::Bool => "bool",
            Self::Float3x3 => "mat3",
            Self::Float4x4 => "mat4",
        }
    }
    fn components(self) -> u32 {
        match self {
            Self::Float | Self::Int | Self::Uint | Self::Bool => 1,
            Self::Float2 | Self::Int2 | Self::Uint2 => 2,
            Self::Float3 | Self::Int3 | Self::Uint3 => 3,
            Self::Float4 | Self::Int4 | Self::Uint4 => 4,
            Self::Float3x3 => 12,
            Self::Float4x4 => 16,
        }
    }
    fn is_scalar(self) -> bool { self.components() == 1 }
    fn is_vec2(self) -> bool { self.components() == 2 }
    fn is_matrix(self) -> bool { matches!(self, Self::Float3x3 | Self::Float4x4) }
}

pub trait MemoryLayout {
    /// Bytes per component; always 4 for the supported types.
    fn component_mem_size(_shader_type: ShaderType) -> u32 { 4 }
    fn element_alignment(shader_type: ShaderType, is_array: bool) -> u32;
    fn element_components_len(shader_type: ShaderType) -> u32 {
        shader_type.components()
    }
    fn array_components_len(shader_type: ShaderType) -> u32;
    fn inner_row_padding(shader_type: ShaderType) -> u32 {
        if shader_type == ShaderType::Float3x3 { 3 } else { 0 }
    }
    fn element_stride(shader_type: ShaderType) -> u32 {
        Self::element_components_len(shader_type) * Self::component_mem_size(shader_type)
    }
    fn array_stride(shader_type: ShaderType) -> u32 {
        Self::array_components_len(shader_type) * Self::component_mem_size(shader_type)
    }
    fn align(offset: u32, shader_type: ShaderType, is_array: bool) -> u32 {
        let alignment = Self::element_alignment(shader_type, is_array);
        offset.div_ceil(alignment) * alignment
    }
    fn reserve(offset: u32, shader_type: ShaderType, array_size: u32) -> u32 {
        if array_size == 0 {
            offset + Self::element_stride(shader_type)
        } else {
            offset + Self::array_stride(shader_type) * array_size
        }
    }
    fn align_end_of_struct(offset: u32) -> u32 {
        Self::align(offset, ShaderType::Float4, false)
    }
}

pub struct Std430;
impl MemoryLayout for Std430 {
    fn element_alignment(shader_type: ShaderType, _is_array: bool) -> u32 {
        if shader_type.is_scalar() {
            4
        } else if shader_type.is_vec2() {
            8
        } else {
            16
        }
    }
    fn array_components_len(shader_type: ShaderType) -> u32 {
        match shader_type {
            ShaderType::Float3 | ShaderType::Int3 | ShaderType::Uint3 => 4,
            other => other.components(),
        }
    }
}

pub struct Std140;
impl MemoryLayout for Std140 {
    fn element_alignment(shader_type: ShaderType, is_array: bool) -> u32 {
        if is_array {
            16
        } else {
            Std430::element_alignment(shader_type, false)
        }
    }
    fn array_components_len(shader_type: ShaderType) -> u32 {
        if shader_type.is_matrix() {
            shader_type.components()
        } else {
            4
        }
    }
}

/// Running struct layout builder (offset cursor).
#[derive(Clone, Copy, Debug, Default)]
pub struct LayoutCursor {
    pub offset: u32,
}
impl LayoutCursor {
    pub fn def_attr<L: MemoryLayout>(
        &mut self,
        shader_type: ShaderType,
        array_size: u32,
    ) -> (u32, u32) {
        self.offset = L::align(self.offset, shader_type, array_size != 0);
        let aligned = self.offset;
        self.offset = L::reserve(self.offset, shader_type, array_size);
        (aligned, self.offset)
    }
    pub fn end_of_struct<L: MemoryLayout>(&self) -> u32 {
        L::align_end_of_struct(self.offset)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushConstantStorage {
    PushConstants,
    Buffer,
}

#[derive(Clone, Debug)]
pub struct PushConstantMember {
    pub name: String,
    pub shader_type: ShaderType,
    pub array_size: u32,
}
impl PushConstantMember {
    pub fn new(name: &str, shader_type: ShaderType, array_size: u32) -> Self {
        Self { name: name.to_string(), shader_type, array_size }
    }
}

#[derive(Clone, Debug)]
pub struct PushConstantEntry {
    pub location: i32,
    pub offset: u32,
    pub name: String,
    pub shader_type: ShaderType,
    pub array_size: u32,
    pub inner_row_padding: u32,
    pub storage_type: PushConstantStorage,
}

/// Members are placed in real push constants (std430) while they fit the
/// device budget; the rest spill into a std140 uniform buffer.
#[derive(Clone, Debug, Default)]
pub struct PushConstantLayout {
    pub entries: Vec<PushConstantEntry>,
    pub push_constants_size: u32,
    pub buffer_size: u32,
    pub descriptor_set_location: i32,
}

impl PushConstantLayout {
    pub fn init(members: &[PushConstantMember], max_push_constants_size: u32) -> Self {
        let mut layout = Self::default();
        let mut pc_offset = 0u32;
        let mut buffer_offset = 0u32;
        for (index, member) in members.iter().enumerate() {
            let is_array = member.array_size != 0;
            let trial = Std430::align(pc_offset, member.shader_type, is_array);
            let trial_end = Std430::align_end_of_struct(Std430::reserve(
                trial,
                member.shader_type,
                member.array_size,
            ));
            let (offset, storage_type, padding) = if trial_end <= max_push_constants_size {
                pc_offset = Std430::reserve(trial, member.shader_type, member.array_size);
                (trial, PushConstantStorage::PushConstants, Std430::inner_row_padding(member.shader_type))
            } else {
                let aligned = Std140::align(buffer_offset, member.shader_type, is_array);
                buffer_offset = Std140::reserve(aligned, member.shader_type, member.array_size);
                (aligned, PushConstantStorage::Buffer, Std140::inner_row_padding(member.shader_type))
            };
            layout.entries.push(PushConstantEntry {
                location: 1024 + index as i32,
                offset,
                name: member.name.clone(),
                shader_type: member.shader_type,
                array_size: member.array_size,
                inner_row_padding: padding,
                storage_type,
            });
        }
        layout.push_constants_size = if pc_offset == 0 {
            0
        } else {
            Std430::align_end_of_struct(pc_offset)
        };
        layout.buffer_size = if buffer_offset == 0 {
            0
        } else {
            Std140::align_end_of_struct(buffer_offset)
        };
        layout
    }
    pub fn has_regular_push_constants(&self) -> bool {
        self.push_constants_size > 0
    }
    pub fn has_buffer(&self) -> bool {
        self.buffer_size > 0
    }
    pub fn find(&self, location: i32) -> Option<&PushConstantEntry> {
        self.entries.iter().find(|entry| entry.location == location)
    }
    fn declare_block(
        &self,
        header: String,
        storage: PushConstantStorage,
        out: &mut String,
    ) {
        let members: Vec<&PushConstantEntry> = self
            .entries
            .iter()
            .filter(|entry| entry.storage_type == storage)
            .collect();
        if members.is_empty() {
            return;
        }
        out.push_str(&header);
        out.push_str("\n{\n");
        for entry in members {
            out.push_str("  ");
            out.push_str(entry.shader_type.glsl_name());
            out.push(' ');
            out.push_str(&entry.name);
            if entry.array_size != 0 {
                out.push_str(&format!("[{}]", entry.array_size));
            }
            out.push_str(";\n");
        }
        out.push_str("};\n");
    }
    pub fn glsl_declare(&self) -> String {
        let mut out = String::new();
        if self.has_regular_push_constants() {
            self.declare_block(
                "layout(push_constant, std430) uniform constants".to_string(),
                PushConstantStorage::PushConstants,
                &mut out,
            );
        }
        if self.has_buffer() {
            self.declare_block(
                format!(
                    "layout(binding = {}, std140) uniform constants_buffer",
                    self.descriptor_set_location
                ),
                PushConstantStorage::Buffer,
                &mut out,
            );
        }
        out
    }
}

/// CPU-side values for both storage sections, as 32-bit words.
#[derive(Clone, Debug, Default)]
pub struct PushConstantData {
    pub layout: PushConstantLayout,
    pub push_constants: Option<Vec<u32>>,
    pub buffer: Option<Vec<u32>>,
}
impl PushConstantData {
    pub fn new(layout: PushConstantLayout) -> Self {
        let push_constants = if layout.has_regular_push_constants() {
            Some(vec![0; layout.push_constants_size as usize / 4])
        } else {
            None
        };
        let buffer = if layout.has_buffer() {
            Some(vec![0; layout.buffer_size as usize / 4])
        } else {
            None
        };
        Self { layout, push_constants, buffer }
    }

    /// Write `data` (packed words) for the member at `location`.
    /// `component_len` is words per element, `array_size` elements written.
    pub fn push_constant_set(
        &mut self,
        location: i32,
        component_len: u32,
        array_size: u32,
        data: &[u32],
    ) {
        let Some(entry) = self.layout.find(location).cloned() else {
            return;
        };
        let section = match entry.storage_type {
            PushConstantStorage::PushConstants => &mut self.push_constants,
            PushConstantStorage::Buffer => &mut self.buffer,
        };
        let Some(section) = section.as_mut() else { return };
        let base = entry.offset as usize / 4;
        let tight = entry.inner_row_padding == 0
            && (entry.storage_type == PushConstantStorage::PushConstants
                && !(entry.shader_type == ShaderType::Float3 && entry.array_size != 0)
                || array_size == 0
                || entry.array_size == 0
                || component_len % 4 == 0);
        if tight {
            let count = (component_len * array_size.max(1)) as usize;
            section[base..base + count].copy_from_slice(&data[..count]);
            return;
        }
        if entry.inner_row_padding != 0 {
            // mat3: three packed columns of 3, stored as columns of 4.
            debug_assert_eq!(array_size, 1);
            for column in 0..3usize {
                for row in 0..3usize {
                    section[base + column * 4 + row] = data[column * 3 + row];
                }
            }
            return;
        }
        // std140 array elements are padded to vec4 stride.
        for element in 0..array_size as usize {
            for component in 0..component_len as usize {
                section[base + element * 4 + component] =
                    data[element * component_len as usize + component];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ShaderType::*;

    fn members(spec: &[(&str, ShaderType, u32)]) -> Vec<PushConstantMember> {
        spec.iter().map(|&(n, t, a)| PushConstantMember::new(n, t, a)).collect()
    }
    fn base_members() -> Vec<PushConstantMember> {
        members(&[
            ("first", Float, 0),
            ("second", Float2, 0),
            ("third", Float3, 0),
            ("fourth", Float4, 0),
            ("filler", Float, 20),
        ])
    }

    #[test]
    fn all_push_constants() {
        let layout = PushConstantLayout::init(&base_members(), 4096);
        assert!(layout.has_regular_push_constants());
        assert!(!layout.has_buffer());
        assert_eq!(layout.push_constants_size, 128);
        assert_eq!(layout.buffer_size, 0);
        let offsets: Vec<u32> = layout.entries.iter().map(|e| e.offset).collect();
        assert_eq!(offsets, [0, 8, 16, 32, 48]);
        for (index, entry) in layout.entries.iter().enumerate() {
            assert_eq!(entry.location, 1024 + index as i32);
            assert_eq!(entry.storage_type, PushConstantStorage::PushConstants);
            assert_eq!(entry.inner_row_padding, 0);
        }
        assert_eq!(layout.entries.first().unwrap().name, "first");
        assert_eq!(layout.entries.last().unwrap().name, "filler");
    }

    #[test]
    fn split_at_128() {
        let mut spec = base_members();
        spec.push(PushConstantMember::new("filler2", Float, 32));
        let layout = PushConstantLayout::init(&spec, 128);
        assert_eq!(layout.push_constants_size, 128);
        assert_eq!(layout.buffer_size, 512);
        let last = layout.entries.last().unwrap();
        assert_eq!(last.storage_type, PushConstantStorage::Buffer);
        assert_eq!(last.location, 1029);
        assert_eq!(last.offset, 0);
    }

    #[test]
    fn buffer_only() {
        let layout = PushConstantLayout::init(&members(&[("filler", Float, 32)]), 64);
        assert!(!layout.has_regular_push_constants());
        assert!(layout.has_buffer());
        assert_eq!(layout.buffer_size, 512);
        assert_eq!(layout.entries[0].offset, 0);
    }

    #[test]
    fn mat3_per_entry_padding() {
        let layout = PushConstantLayout::init(
            &members(&[("a", Float3x3, 0), ("b", Float3x3, 0)]),
            64,
        );
        assert_eq!(layout.entries[0].storage_type, PushConstantStorage::PushConstants);
        assert_eq!(layout.entries[0].inner_row_padding, 3);
        assert_eq!(layout.entries[1].storage_type, PushConstantStorage::Buffer);
        assert_eq!(layout.entries[1].inner_row_padding, 3);
        assert_eq!(layout.push_constants_size, 48);
        assert_eq!(layout.buffer_size, 48);
    }

    #[test]
    fn glsl_declare_split() {
        let mut spec = base_members();
        spec.push(PushConstantMember::new("filler2", Float, 32));
        let mut layout = PushConstantLayout::init(&spec, 128);
        layout.descriptor_set_location = 7;
        let expected = concat!(
            "layout(push_constant, std430) uniform constants\n",
            "{\n",
            "  float first;\n",
            "  vec2 second;\n",
            "  vec3 third;\n",
            "  vec4 fourth;\n",
            "  float filler[20];\n",
            "};\n",
            "layout(binding = 7, std140) uniform constants_buffer\n",
            "{\n",
            "  float filler2[32];\n",
            "};\n",
        );
        assert_eq!(layout.glsl_declare(), expected);
    }

    #[test]
    fn data_split() {
        let layout = PushConstantLayout::init(
            &members(&[("small", Float, 0), ("big", Float3, 20)]),
            128,
        );
        assert_eq!(layout.push_constants_size, 16);
        assert_eq!(layout.buffer_size, 320);
        let mut data = PushConstantData::new(layout);
        data.push_constant_set(1024, 1, 1, &[3.5f32.to_bits()]);
        assert_eq!(data.push_constants.as_ref().unwrap()[0], 3.5f32.to_bits());
        let mut big = Vec::new();
        for element in 0..20u32 {
            big.extend([element, element + 1, element + 2]);
        }
        data.push_constant_set(1025, 3, 20, &big);
        let buffer = data.buffer.as_ref().unwrap();
        for element in 0..20usize {
            assert_eq!(buffer[element * 4], element as u32);
            assert_eq!(buffer[element * 4 + 1], element as u32 + 1);
            assert_eq!(buffer[element * 4 + 2], element as u32 + 2);
        }
    }

    #[test]
    fn data_mat3_buffer() {
        let layout = PushConstantLayout::init(
            &members(&[("a", Float3x3, 0), ("b", Float3x3, 0)]),
            64,
        );
        let mut data = PushConstantData::new(layout);
        let packed: Vec<u32> = (1..=9).collect();
        data.push_constant_set(1024, 9, 1, &packed);
        data.push_constant_set(1025, 9, 1, &packed);
        for section in [
            data.push_constants.as_ref().unwrap(),
            data.buffer.as_ref().unwrap(),
        ] {
            for column in 0..3usize {
                for row in 0..3usize {
                    assert_eq!(section[column * 4 + row], packed[column * 3 + row]);
                }
            }
        }
    }
}
