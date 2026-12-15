//! Staging buffer pool over local stand-ins (see STATUS).

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_buffer_pool.cc";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written-partial: buffer creation/labelling substituted by local records; append/finalize/discard logic ported";

pub type ResourceHandle = u64;

#[derive(Clone, Debug, Default)]
pub struct PoolBuffer {
    pub resource: ResourceHandle,
    pub size: u64,
    pub mapped: Option<Vec<u8>>,
    pub label: String,
    /// Recorded graph upload for unmapped buffers.
    pub graph_upload: Option<Vec<u8>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkBufferWithOffset {
    pub buffer: ResourceHandle,
    pub offset: u64,
}

pub fn ceil_to_multiple(value: u64, multiple: u64) -> u64 {
    if multiple == 0 {
        return value;
    }
    value.div_ceil(multiple) * multiple
}

/// Bump allocator over a chain of staging buffers: appended data is staged
/// on the CPU and uploaded when a buffer fills or on ensure_uploaded.
pub struct VkBufferPool {
    pub buffers: Vec<PoolBuffer>,
    pub name: String,
    pub buffer_offset: u64,
    pub default_buffer_size: u64,
    pub alignment: u64,
    pub staging_data: Vec<u8>,
    pub usage: u32,
    pub allocation_flags: u32,
    pub priority: f32,
    next_resource: ResourceHandle,
    /// Whether created buffers come back host-mapped.
    pub buffers_mapped: bool,
}

impl VkBufferPool {
    pub fn new(
        name: &str,
        default_buffer_size: u64,
        alignment: u64,
        usage: u32,
        allocation_flags: u32,
    ) -> Self {
        Self {
            buffers: Vec::new(),
            name: name.to_string(),
            buffer_offset: 0,
            default_buffer_size,
            alignment,
            staging_data: vec![0; default_buffer_size as usize],
            usage,
            allocation_flags,
            priority: 1.0,
            next_resource: 1,
            buffers_mapped: true,
        }
    }

    pub fn append(&mut self, data: &[u8]) -> VkBufferWithOffset {
        let data_size = data.len() as u64;
        let needs_new = self.buffers.is_empty()
            || self.buffers.last().unwrap().size - self.buffer_offset < data_size;
        if needs_new {
            if self.buffer_offset != 0 {
                self.finalize_active_buffer();
            }
            let allocation_size = data_size.max(self.default_buffer_size);
            let resource = self.next_resource;
            self.next_resource += 1;
            self.buffers.push(PoolBuffer {
                resource,
                size: allocation_size,
                mapped: if self.buffers_mapped {
                    Some(vec![0; allocation_size as usize])
                } else {
                    None
                },
                label: self.name.clone(),
                graph_upload: None,
            });
            self.buffer_offset = 0;
        }
        let result = VkBufferWithOffset {
            buffer: self.buffers.last().unwrap().resource,
            offset: self.buffer_offset,
        };
        if self.staging_data.len() < (self.buffer_offset + data_size) as usize {
            self.staging_data.resize((self.buffer_offset + data_size) as usize, 0);
        }
        let start = self.buffer_offset as usize;
        self.staging_data[start..start + data.len()].copy_from_slice(data);
        self.buffer_offset += data_size;
        self.buffer_offset = ceil_to_multiple(self.buffer_offset, self.alignment);
        result
    }

    pub fn ensure_uploaded(&mut self) {
        if !self.buffers.is_empty() && self.buffer_offset != 0 {
            self.finalize_active_buffer();
        }
    }

    pub fn discard(&mut self) {
        self.buffers.clear();
        self.buffer_offset = 0;
    }

    fn finalize_active_buffer(&mut self) {
        debug_assert!(!self.buffers.is_empty());
        let offset = self.buffer_offset as usize;
        let staging = self.staging_data.clone();
        let buffer = self.buffers.last_mut().unwrap();
        if let Some(mapped) = &mut buffer.mapped {
            mapped[..offset].copy_from_slice(&staging[..offset]);
        } else {
            let count = staging.len().min(offset);
            buffer.graph_upload = Some(staging[..count].to_vec());
        }
    }
}
impl Drop for VkBufferPool {
    fn drop(&mut self) {
        debug_assert!(self.buffers.is_empty(), "pool dropped with live buffers");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_aligns_and_grows() {
        let mut pool = VkBufferPool::new("staging", 16, 4, 0, 0);
        let first = pool.append(&[1, 2, 3]);
        assert_eq!(first.offset, 0);
        assert_eq!(pool.buffer_offset, 4);
        let second = pool.append(&[4; 12]);
        assert_eq!(second.offset, 4);
        assert_eq!(second.buffer, first.buffer);
        // Next append does not fit: previous buffer finalized, new allocated.
        let third = pool.append(&[5; 8]);
        assert_ne!(third.buffer, first.buffer);
        assert_eq!(third.offset, 0);
        let first_mapped = pool.buffers[0].mapped.as_ref().unwrap();
        assert_eq!(&first_mapped[..3], &[1, 2, 3]);
        pool.ensure_uploaded();
        let second_mapped = pool.buffers[1].mapped.as_ref().unwrap();
        assert_eq!(&second_mapped[..8], &[5; 8]);
        pool.discard();
        assert!(pool.buffers.is_empty());
    }

    #[test]
    fn unmapped_uses_graph_upload() {
        let mut pool = VkBufferPool::new("staging", 16, 1, 0, 0);
        pool.buffers_mapped = false;
        pool.append(&[7, 8, 9, 10]);
        pool.ensure_uploaded();
        assert_eq!(pool.buffers[0].graph_upload.as_deref(), Some(&[7, 8, 9, 10][..]));
        pool.discard();
    }

    #[test]
    fn oversize_append_allocates_exact() {
        let mut pool = VkBufferPool::new("staging", 16, 8, 0, 0);
        pool.append(&[0; 100]);
        assert_eq!(pool.buffers[0].size, 100);
        pool.discard();
    }
}
