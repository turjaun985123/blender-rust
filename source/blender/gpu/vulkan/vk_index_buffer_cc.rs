//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_index_buffer.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_index_buffer.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 227;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: upload/copy modelled on host mirror; no staging-buffer transfer";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexBufCopyRange { pub src_start: usize, pub dst_start: usize, pub len: usize }

/// Implementation-side index buffer with host mirror.
#[derive(Debug, Default)]
pub struct IndexBufferImpl {
    pub handle: u64,
    pub data: Vec<u32>,
    pub uploaded: bool,
    pub upload_count: u64,
    pub ssbo_binding: Option<u32>,
}
impl IndexBufferImpl {
    pub fn upload_data(&mut self) {
        self.uploaded = true;
        self.upload_count += 1;
    }
    pub fn bind_as_ssbo(&mut self, binding: u32) { self.ssbo_binding = Some(binding); }
    pub fn update_sub(&mut self, start: usize, data: &[u32]) {
        if self.data.len() < start + data.len() {
            self.data.resize(start + data.len(), 0);
        }
        self.data[start..start + data.len()].copy_from_slice(data);
        self.uploaded = false;
    }
    pub fn copy_sub(&mut self, source: &[u32], ranges: &[IndexBufCopyRange]) {
        for range in ranges {
            let src_end = (range.src_start + range.len).min(source.len());
            if range.src_start >= src_end { continue; }
            let slice = &source[range.src_start..src_end];
            self.update_sub(range.dst_start, slice);
        }
    }
    /// Pack indices to the wire format (16- or 32-bit little endian).
    pub fn pack(&self, wide: bool) -> Vec<u8> {
        let mut out = Vec::new();
        for index in &self.data {
            if wide {
                out.extend_from_slice(&index.to_le_bytes());
            } else {
                out.extend_from_slice(&(*index as u16).to_le_bytes());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_and_pack() {
        let mut buf = IndexBufferImpl::default();
        buf.copy_sub(&[10, 11, 12, 13], &[IndexBufCopyRange { src_start: 1, dst_start: 0, len: 2 }]);
        assert_eq!(buf.data, vec![11, 12]);
        assert_eq!(buf.pack(false), vec![11, 0, 12, 0]);
        buf.upload_data();
        assert!(buf.uploaded);
    }
}
