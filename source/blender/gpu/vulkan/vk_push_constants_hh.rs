//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_push_constants.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_push_constants.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 290;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: layout/fit logic modelled; uniform-buffer upload modelled as byte copy";

/// Where a push constant lives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StorageType {
    /// Regular Vulkan push constants (std430).
    #[default]
    PushConstants,
    /// Uniform buffer fallback (std140) when over budget.
    Buffer,
}

/// One push constant member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushConstant {
    pub name: String,
    pub location: i32,
    pub offset: u32,
    pub array_size: i32,
    pub inner_row_padding: u32,
    pub storage: StorageType,
    pub size_in_bytes: u32,
}

/// Layout of all push constants of one shader.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub push_constants: Vec<PushConstant>,
    pub size_in_bytes_push_constants: u32,
    pub size_in_bytes_buffer: u32,
    pub descriptor_set_binding: Option<u32>,
}
pub const PUSH_CONSTANT_LOCATION_START: i32 = 1024;

impl Layout {
    /// Assign members to push-constant space while they fit the device
    /// budget; the remainder spill into the uniform-buffer section.
    pub fn fit(members: Vec<(String, u32, i32, u32)>, max_push_constants_size: u32) -> Self {
        let mut layout = Layout::default();
        let mut pc_offset = 0u32;
        let mut buf_offset = 0u32;
        for (i, (name, size, array_size, padding)) in members.into_iter().enumerate() {
            let aligned_size = size.div_ceil(4) * 4;
            let storage = if pc_offset + aligned_size <= max_push_constants_size {
                StorageType::PushConstants
            } else {
                StorageType::Buffer
            };
            let offset = match storage {
                StorageType::PushConstants => {
                    let at = pc_offset;
                    pc_offset += aligned_size;
                    at
                }
                StorageType::Buffer => {
                    let at = buf_offset;
                    buf_offset += aligned_size;
                    at
                }
            };
            layout.push_constants.push(PushConstant {
                name,
                location: PUSH_CONSTANT_LOCATION_START + i as i32,
                offset, array_size, inner_row_padding: padding,
                storage, size_in_bytes: aligned_size,
            });
        }
        layout.size_in_bytes_push_constants = pc_offset;
        layout.size_in_bytes_buffer = buf_offset;
        layout
    }
    pub fn has_regular_push_constants(&self) -> bool {
        self.size_in_bytes_push_constants > 0
    }
    pub fn has_buffer(&self) -> bool { self.size_in_bytes_buffer > 0 }
    pub fn descriptor_set_location_set(&mut self, binding: u32) {
        self.descriptor_set_binding = Some(binding);
    }
    pub fn find(&self, location: i32) -> Option<&PushConstant> {
        self.push_constants.iter().find(|p| p.location == location)
    }
    /// GLSL declaration block for the push-constant section.
    pub fn glsl_declare(&self) -> String {
        let mut out = String::from("layout(push_constant) uniform PushConstants {\n");
        for pc in self.push_constants.iter().filter(|p| p.storage == StorageType::PushConstants) {
            out.push_str(&format!("  // {} at offset {}\n", pc.name, pc.offset));
        }
        out.push_str("} push_constants;\n");
        out
    }
}

/// Runtime values for both sections.
#[derive(Debug, Default)]
pub struct VkPushConstants {
    pub layout: Layout,
    pub data_push_constants: Vec<u8>,
    pub data_buffer: Vec<u8>,
    pub dirty: bool,
}
impl VkPushConstants {
    pub fn new(layout: Layout) -> Self {
        let pc = vec![0; layout.size_in_bytes_push_constants as usize];
        let buf = vec![0; layout.size_in_bytes_buffer as usize];
        Self { layout, data_push_constants: pc, data_buffer: buf, dirty: true }
    }
    pub fn push_constant_set(&mut self, location: i32, bytes: &[u8]) -> bool {
        let Some(pc) = self.layout.find(location).cloned() else { return false };
        let section = match pc.storage {
            StorageType::PushConstants => &mut self.data_push_constants,
            StorageType::Buffer => &mut self.data_buffer,
        };
        let start = pc.offset as usize;
        let end = (start + bytes.len()).min(section.len());
        if start >= end { return false; }
        section[start..end].copy_from_slice(&bytes[..end - start]);
        self.dirty = true;
        true
    }
    pub fn section(&self, storage: StorageType) -> &[u8] {
        match storage {
            StorageType::PushConstants => &self.data_push_constants,
            StorageType::Buffer => &self.data_buffer,
        }
    }
    /// Copy the buffer section out for uniform-buffer upload.
    pub fn update_uniform_buffer(&mut self) -> Vec<u8> {
        self.dirty = false;
        self.data_buffer.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fit_and_set() {
        let layout = Layout::fit(
            vec![("a".into(), 16, 0, 0), ("b".into(), 16, 0, 0), ("c".into(), 16, 0, 0)],
            32,
        );
        assert!(layout.has_regular_push_constants());
        assert!(layout.has_buffer());
        assert_eq!(layout.size_in_bytes_buffer, 16);
        let mut pc = VkPushConstants::new(layout);
        assert!(pc.push_constant_set(PUSH_CONSTANT_LOCATION_START, &1.0f32.to_le_bytes()));
        assert!(pc.push_constant_set(PUSH_CONSTANT_LOCATION_START + 2, &2.0f32.to_le_bytes()));
        assert_eq!(&pc.data_buffer[0..4], &2.0f32.to_le_bytes());
        assert!(!pc.push_constant_set(5, &[0]));
    }
}
