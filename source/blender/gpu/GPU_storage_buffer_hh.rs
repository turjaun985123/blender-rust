//! Rust port of upstream Blender file `source/blender/gpu/GPU_storage_buffer.hh`.
//! Upstream commit: 7d892b4e. Storage buffer descriptor with CPU data mirror and bind state.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_storage_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 104;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend SSBO allocation, binding and host sync omitted";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum UsageType {
    Stream = 0, #[default] Static = 1, Dynamic = 2, DeviceOnly = 3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertBufId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageBufAction {
    Create { size: usize, usage: UsageType, name: String },
    Free,
    UsageSizeSet(usize),
    Update { bytes: usize },
    Bind { slot: i32 },
    Unbind,
    DebugUnbindAll,
    Clear { value: u32 },
    SyncToHost,
    Read,
    CopySubFromVertBuf { src: VertBufId, dst_offset: u32,
                         src_offset: u32, copy_size: u32 },
    SyncAsIndirectBuffer,
}

/// Storage buffer with a CPU byte mirror.
#[derive(Clone, Debug)]
pub struct StorageBuf {
    pub name: String,
    pub usage: UsageType,
    pub data: Vec<u8>,
    pub usage_size: usize,
    pub bound_slot: Option<i32>,
    pub freed: bool,
    pub actions: Vec<StorageBufAction>,
}
impl StorageBuf {
    pub fn create_ex(size: usize, data: Option<&[u8]>, usage: UsageType,
                     name: &str) -> Self {
        let mut bytes = vec![0u8; size];
        if let Some(src) = data {
            let n = src.len().min(size);
            bytes[..n].copy_from_slice(&src[..n]);
        }
        Self {
            name: name.to_string(), usage, data: bytes, usage_size: size,
            bound_slot: None, freed: false,
            actions: vec![StorageBufAction::Create {
                size, usage, name: name.to_string() }],
        }
    }
    /// Convenience constructor: dynamic usage, caller-named.
    pub fn create(size: usize, name: &str) -> Self {
        Self::create_ex(size, None, UsageType::Dynamic, name)
    }
    pub fn free(&mut self) {
        self.freed = true;
        self.bound_slot = None;
        self.actions.push(StorageBufAction::Free);
    }
    pub fn usage_size_set(&mut self, size: usize) {
        self.usage_size = size.min(self.data.len());
        self.actions.push(StorageBufAction::UsageSizeSet(size));
    }
    pub fn usage_size_get(&self) -> usize { self.usage_size }
    pub fn update(&mut self, data: &[u8]) {
        let n = data.len().min(self.data.len());
        self.data[..n].copy_from_slice(&data[..n]);
        self.actions.push(StorageBufAction::Update { bytes: n });
    }
    pub fn bind(&mut self, slot: i32) {
        self.bound_slot = Some(slot);
        self.actions.push(StorageBufAction::Bind { slot });
    }
    pub fn unbind(&mut self) {
        self.bound_slot = None;
        self.actions.push(StorageBufAction::Unbind);
    }
    pub fn debug_unbind_all(&mut self) {
        self.bound_slot = None;
        self.actions.push(StorageBufAction::DebugUnbindAll);
    }
    pub fn clear_to_zero(&mut self) { self.clear(0); }
    /// Fill with a repeating 32-bit clear value.
    pub fn clear(&mut self, clear_value: u32) {
        let bytes = clear_value.to_le_bytes();
        for (i, b) in self.data.iter_mut().enumerate() {
            *b = bytes[i % 4];
        }
        self.actions.push(StorageBufAction::Clear { value: clear_value });
    }
    pub fn sync_to_host(&mut self) {
        self.actions.push(StorageBufAction::SyncToHost);
    }
    pub fn read(&mut self) -> Vec<u8> {
        self.actions.push(StorageBufAction::Read);
        self.data[..self.usage_size].to_vec()
    }
    pub fn copy_sub_from_vertbuf(&mut self, src: VertBufId, src_data: &[u8],
                                 dst_offset: u32, src_offset: u32,
                                 copy_size: u32) {
        let (dst, src_off, len) = (dst_offset as usize, src_offset as usize,
                                   copy_size as usize);
        for i in 0..len {
            if let (Some(v), Some(slot)) = (src_data.get(src_off + i),
                                            self.data.get_mut(dst + i)) {
                *slot = *v;
            }
        }
        self.actions.push(StorageBufAction::CopySubFromVertBuf {
            src, dst_offset, src_offset, copy_size });
    }
    pub fn sync_as_indirect_buffer(&mut self) {
        self.actions.push(StorageBufAction::SyncAsIndirectBuffer);
    }
    /// Indirect dispatch arguments stored at the buffer start.
    pub fn indirect_groups(&self) -> Option<[u32; 3]> {
        if self.data.len() < 12 { return None; }
        let mut groups = [0u32; 3];
        for (i, g) in groups.iter_mut().enumerate() {
            *g = u32::from_le_bytes(
                self.data[i * 4..i * 4 + 4].try_into().ok()?);
        }
        Some(groups)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storage_ops() {
        let mut buf = StorageBuf::create(16, "test");
        buf.update(&[1, 2, 3, 4]);
        assert_eq!(&buf.read()[..4], &[1, 2, 3, 4]);
        buf.clear(0xAABB_CCDD);
        assert_eq!(&buf.data[..4], &[0xDD, 0xCC, 0xBB, 0xAA]);
        buf.clear_to_zero();
        assert!(buf.data.iter().all(|b| *b == 0));
        buf.usage_size_set(8);
        assert_eq!(buf.read().len(), 8);
        buf.bind(2);
        assert_eq!(buf.bound_slot, Some(2));
        buf.unbind();
        assert_eq!(buf.bound_slot, None);
    }
}
