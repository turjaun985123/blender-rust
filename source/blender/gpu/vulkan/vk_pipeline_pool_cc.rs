//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_pipeline_pool.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_pipeline_pool.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 781;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pipeline-cache disk format header modelled; no vkCreate*Pipelines calls";

/// Pipeline cache header fields (VkPipelineCacheHeaderVersionOne).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PipelineCacheHeader {
    pub header_size: u32,
    pub header_version: u32,
    pub vendor_id: u32,
    pub device_id: u32,
    pub pipeline_cache_uuid: [u8; 16],
}
pub const PIPELINE_CACHE_HEADER_SIZE: u32 = 32;
pub const PIPELINE_CACHE_HEADER_VERSION_ONE: u32 = 1;

impl PipelineCacheHeader {
    pub fn new(vendor_id: u32, device_id: u32, uuid: [u8; 16]) -> Self {
        Self {
            header_size: PIPELINE_CACHE_HEADER_SIZE,
            header_version: PIPELINE_CACHE_HEADER_VERSION_ONE,
            vendor_id, device_id, pipeline_cache_uuid: uuid,
        }
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(32);
        out.extend_from_slice(&self.header_size.to_le_bytes());
        out.extend_from_slice(&self.header_version.to_le_bytes());
        out.extend_from_slice(&self.vendor_id.to_le_bytes());
        out.extend_from_slice(&self.device_id.to_le_bytes());
        out.extend_from_slice(&self.pipeline_cache_uuid);
        out
    }
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 32 { return None; }
        let u32_at = |i: usize| u32::from_le_bytes([bytes[i], bytes[i+1], bytes[i+2], bytes[i+3]]);
        let mut uuid = [0u8; 16];
        uuid.copy_from_slice(&bytes[16..32]);
        Some(Self {
            header_size: u32_at(0), header_version: u32_at(4),
            vendor_id: u32_at(8), device_id: u32_at(12), pipeline_cache_uuid: uuid,
        })
    }
    /// A cache file is only reusable for the same vendor/device/UUID.
    pub fn is_compatible(&self, vendor_id: u32, device_id: u32, uuid: &[u8; 16]) -> bool {
        self.header_version == PIPELINE_CACHE_HEADER_VERSION_ONE
            && self.vendor_id == vendor_id
            && self.device_id == device_id
            && &self.pipeline_cache_uuid == uuid
    }
}

/// Specialization map entries derived from (constant_id, size) pairs.
pub fn specialization_map_entries(constants: &[(u32, usize)]) -> Vec<(u32, u32, usize)> {
    let mut offset = 0u32;
    constants.iter().map(|(id, size)| {
        let entry = (*id, offset, *size);
        offset += *size as u32;
        entry
    }).collect()
}

/// Cache file naming: vendor/device qualified so stale caches are ignored.
pub fn pipeline_cache_filepath(cache_dir: &str, vendor_id: u32, device_id: u32) -> String {
    format!("{cache_dir}/vk_pipeline_cache_{vendor_id:04x}_{device_id:04x}.bin")
}

/// Read/write bookkeeping for the on-disk cache.
#[derive(Debug, Default)]
pub struct PipelineCacheDisk {
    pub data: Vec<u8>,
    pub reads: u64,
    pub writes: u64,
}
impl PipelineCacheDisk {
    pub fn read_from_disk(&mut self, bytes: Vec<u8>, vendor_id: u32, device_id: u32, uuid: &[u8; 16]) -> bool {
        self.reads += 1;
        match PipelineCacheHeader::from_bytes(&bytes) {
            Some(header) if header.is_compatible(vendor_id, device_id, uuid) => {
                self.data = bytes;
                true
            }
            _ => false,
        }
    }
    pub fn write_to_disk(&mut self, header: &PipelineCacheHeader, payload: &[u8]) -> Vec<u8> {
        self.writes += 1;
        let mut out = header.to_bytes();
        out.extend_from_slice(payload);
        self.data = out.clone();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_round_trip() {
        let header = PipelineCacheHeader::new(0x1002, 0x1234, [7u8; 16]);
        let bytes = header.to_bytes();
        assert_eq!(bytes.len(), 32);
        assert_eq!(PipelineCacheHeader::from_bytes(&bytes), Some(header));
        assert!(header.is_compatible(0x1002, 0x1234, &[7u8; 16]));
        assert!(!header.is_compatible(0x10de, 0x1234, &[7u8; 16]));
        let entries = specialization_map_entries(&[(0, 4), (1, 8)]);
        assert_eq!(entries, vec![(0, 0, 4), (1, 4, 8)]);
    }
}
