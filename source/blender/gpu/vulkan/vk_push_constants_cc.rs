//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_push_constants.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_push_constants.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 187;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: value packing incl. mat3 row padding modelled; no buffer allocation";

/// Pack a value into a section, honouring inner row padding for mat3:
/// every row of `row_len` components is padded to 4 components.
pub fn pack_with_row_padding(
    dst: &mut [u8], offset: usize, components: &[f32], inner_row_padding: u32,
) -> usize {
    let mut written = 0usize;
    if inner_row_padding == 0 {
        for (i, c) in components.iter().enumerate() {
            let at = offset + i * 4;
            if at + 4 > dst.len() { break; }
            dst[at..at + 4].copy_from_slice(&c.to_le_bytes());
            written += 4;
        }
        return written;
    }
    let row_len = inner_row_padding as usize;
    let mut src = 0usize;
    let mut row = 0usize;
    while src < components.len() {
        for col in 0..row_len {
            if src >= components.len() { break; }
            let at = offset + (row * 4 + col) * 4;
            if at + 4 <= dst.len() {
                dst[at..at + 4].copy_from_slice(&components[src].to_le_bytes());
            }
            src += 1;
        }
        row += 1;
        written = row * 16;
    }
    written
}

/// Uniform-buffer section upload state.
#[derive(Debug, Default)]
pub struct PushConstantsImpl {
    pub data_push_constants: Vec<u8>,
    pub data_buffer: Vec<u8>,
    pub uniform_buffer_handle: u64,
    pub uniform_buffer_offset: u64,
    pub upload_count: u64,
}
impl PushConstantsImpl {
    pub fn new(pc_size: usize, buffer_size: usize) -> Self {
        Self {
            data_push_constants: vec![0; pc_size],
            data_buffer: vec![0; buffer_size],
            ..Self::default()
        }
    }
    pub fn set_in_push_constants(&mut self, offset: usize, components: &[f32], padding: u32) {
        pack_with_row_padding(&mut self.data_push_constants, offset, components, padding);
    }
    pub fn set_in_buffer(&mut self, offset: usize, components: &[f32], padding: u32) {
        pack_with_row_padding(&mut self.data_buffer, offset, components, padding);
    }
    /// Returns (buffer handle, offset, bytes) for the descriptor update.
    pub fn update_uniform_buffer(&mut self, handle: u64, offset: u64) -> (u64, u64, Vec<u8>) {
        self.uniform_buffer_handle = handle;
        self.uniform_buffer_offset = offset;
        self.upload_count += 1;
        (handle, offset, self.data_buffer.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mat3_padding() {
        let mut dst = vec![0u8; 48];
        let m: Vec<f32> = (1..=9).map(|i| i as f32).collect();
        let written = pack_with_row_padding(&mut dst, 0, &m, 3);
        assert_eq!(written, 48);
        // Row 1 starts at byte 16 with value 4.
        assert_eq!(&dst[16..20], &4.0f32.to_le_bytes());
        assert_eq!(&dst[12..16], &[0, 0, 0, 0]);
    }
}
