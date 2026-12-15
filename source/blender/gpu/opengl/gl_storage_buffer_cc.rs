//! Rust mirror of `source/blender/gpu/opengl/gl_storage_buffer.cc`.
//! GL calls recorded as actions; lazy init, clear/copy and the
//! persistent-mapped async readback logic are upstream's.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_storage_buffer.cc";
pub const ORIGINAL_LINES: u32 = 265;
pub const STATUS: &str =
    "written-partial: real GL SSBO/persistent mapping/fence sync replaced by recorded actions and supplied host memory";

pub type GlEnum = u32;
pub type GlUint = u32;
pub type GlSync = u64;
pub const GL_SHADER_STORAGE_BUFFER: GlEnum = 0x90D2;
pub const GL_ARRAY_BUFFER: GlEnum = 0x8892;
pub const GL_COPY_READ_BUFFER: GlEnum = 0x8F36;
pub const GL_COPY_WRITE_BUFFER: GlEnum = 0x8F37;
pub const GL_DRAW_INDIRECT_BUFFER: GlEnum = 0x8F3F;
pub const GL_STREAM_DRAW: GlEnum = 0x88E0;
pub const GL_DYNAMIC_DRAW: GlEnum = 0x88E8;
pub const GL_STATIC_DRAW: GlEnum = 0x88E4;
pub const GL_R32UI: GlEnum = 0x8236;
pub const GL_RED_INTEGER: GlEnum = 0x8D94;
pub const GL_UNSIGNED_INT: GlEnum = 0x1405;
pub const GL_MAP_READ_BIT: u32 = 0x0001;
pub const GL_MAP_PERSISTENT_BIT: u32 = 0x0040;
pub const GL_CLIENT_MAPPED_BUFFER_BARRIER_BIT: u32 = 0x0000_4000;
pub const GL_COMMAND_BARRIER_BIT: u32 = 0x0000_0040;
pub const GL_SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
pub const GL_SYNC_FLUSH_COMMANDS_BIT: u32 = 0x0000_0001;
pub const GL_TIMEOUT_EXPIRED: u32 = 0x911B;
pub const SSBO_TRACKING_MAX: i32 = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuUsageType { #[default] Invalid, Stream, Dynamic, Static, DeviceOnly }
pub fn usage_to_gl(u: GpuUsageType) -> GlEnum {
    match u {
        GpuUsageType::Stream => GL_STREAM_DRAW,
        GpuUsageType::Dynamic => GL_DYNAMIC_DRAW,
        GpuUsageType::Static | GpuUsageType::DeviceOnly | GpuUsageType::Invalid => GL_STATIC_DRAW,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    GenBuffers { id: GlUint },
    BufferFree { id: GlUint },
    BindBuffer { target: GlEnum, id: GlUint },
    BufferData { target: GlEnum, size: usize, usage: GlEnum },
    BufferStorage { target: GlEnum, size: usize, flags: u32 },
    BufferSubData { target: GlEnum, offset: usize, size: usize },
    GetBufferSubData { target: GlEnum, offset: usize, size: usize },
    GetNamedBufferSubData { id: GlUint, offset: usize, size: usize },
    BindBufferBase { target: GlEnum, slot: i32, id: GlUint },
    ClearNamedBufferData { id: GlUint, value: u32 },
    ClearBufferData { target: GlEnum, value: u32 },
    CopyNamedBufferSubData { src: GlUint, dst: GlUint, src_off: usize, dst_off: usize, size: usize },
    CopyBufferSubData { read: GlEnum, write: GlEnum, src_off: usize, dst_off: usize, size: usize },
    MapBufferRange { target: GlEnum, offset: usize, len: usize, access: u32 },
    UnmapBuffer { target: GlEnum },
    UnmapNamedBuffer { id: GlUint },
    MemoryBarrier { bits: u32 },
    FenceSync { fence: GlSync },
    DeleteSync { fence: GlSync },
    ClientWaitSync { fence: GlSync, flags: u32, timeout_ns: u64 },
    ObjectLabel { target: GlEnum, id: GlUint, name: String },
}

/// `GLStorageBuf` with async readback through a persistent-mapped twin.
#[derive(Clone, Debug)]
pub struct GlStorageBuf {
    slot: i32,
    ssbo_id: GlUint,
    usage: GpuUsageType,
    read_ssbo_id: GlUint,
    read_fence: GlSync,
    /// Host-visible persistent mapping contents (stand-in pointer).
    persistent: Option<Vec<u8>>,
    alloc_size_in_bytes: usize,
    pub size_in_bytes: usize,
    pub name: String,
    pub cpu_data: Option<Vec<u8>>,
    pub actions: Vec<GlAction>,
    pub bound_ssbo_slots: u32,
    next_fence: GlSync,
}
impl GlStorageBuf {
    pub fn new(size: usize, usage: GpuUsageType, name: &str,
               max_storage_buffer_size: usize) -> Self {
        debug_assert!(size <= max_storage_buffer_size);
        Self { slot: -1, ssbo_id: 0, usage, read_ssbo_id: 0, read_fence: 0,
               persistent: None, alloc_size_in_bytes: 0, size_in_bytes: size,
               name: name.into(), cpu_data: None, actions: Vec::new(),
               bound_ssbo_slots: 0, next_fence: 1 }
    }
    /// Destructor order: fence, unmap, read buffer, main buffer.
    pub fn destroy(&mut self, direct_state_access: bool) {
        if self.read_fence != 0 {
            self.actions.push(GlAction::DeleteSync { fence: self.read_fence });
            self.read_fence = 0;
        }
        if self.persistent.is_some() {
            if direct_state_access {
                self.actions.push(GlAction::UnmapNamedBuffer { id: self.read_ssbo_id });
            } else {
                self.actions.push(GlAction::BindBuffer {
                    target: GL_SHADER_STORAGE_BUFFER, id: self.read_ssbo_id });
                self.actions.push(GlAction::UnmapBuffer { target: GL_SHADER_STORAGE_BUFFER });
                self.actions.push(GlAction::BindBuffer { target: GL_SHADER_STORAGE_BUFFER, id: 0 });
            }
            self.persistent = None;
        }
        if self.read_ssbo_id != 0 {
            self.actions.push(GlAction::BufferFree { id: self.read_ssbo_id });
        }
        self.actions.push(GlAction::BufferFree { id: self.ssbo_id });
    }
    fn init(&mut self, next_id: &mut dyn FnMut() -> GlUint) {
        self.alloc_size_in_bytes = self.size_in_bytes.div_ceil(16) * 16;
        self.ssbo_id = next_id();
        self.actions.push(GlAction::GenBuffers { id: self.ssbo_id });
        self.actions.push(GlAction::BindBuffer { target: GL_SHADER_STORAGE_BUFFER, id: self.ssbo_id });
        self.actions.push(GlAction::BufferData { target: GL_SHADER_STORAGE_BUFFER,
            size: self.alloc_size_in_bytes, usage: usage_to_gl(self.usage) });
        self.actions.push(GlAction::ObjectLabel { target: GL_SHADER_STORAGE_BUFFER,
            id: self.ssbo_id, name: self.name.clone() });
    }
    fn ensure_init(&mut self, next_id: &mut dyn FnMut() -> GlUint) {
        if self.ssbo_id == 0 { self.init(next_id); }
    }
    pub fn update(&mut self, data_len: usize, next_id: &mut dyn FnMut() -> GlUint) {
        debug_assert_eq!(data_len, self.size_in_bytes);
        self.ensure_init(next_id);
        self.actions.push(GlAction::BindBuffer { target: GL_SHADER_STORAGE_BUFFER, id: self.ssbo_id });
        self.actions.push(GlAction::BufferSubData { target: GL_SHADER_STORAGE_BUFFER,
            offset: 0, size: self.size_in_bytes });
        self.actions.push(GlAction::BindBuffer { target: GL_SHADER_STORAGE_BUFFER, id: 0 });
    }
    pub fn bind(&mut self, slot: i32, max_ssbo_binds: i32,
                next_id: &mut dyn FnMut() -> GlUint) -> Result<(), String> {
        if slot >= max_ssbo_binds {
            return Err(format!(
                "Error: Trying to bind \"{}\" ssbo to slot {} which is above the reported limit of {}.",
                self.name, slot, max_ssbo_binds));
        }
        self.ensure_init(next_id);
        if let Some(data) = self.cpu_data.take() { self.update(data.len(), next_id); }
        self.slot = slot;
        self.actions.push(GlAction::BindBufferBase {
            target: GL_SHADER_STORAGE_BUFFER, slot, id: self.ssbo_id });
        debug_assert!(slot < SSBO_TRACKING_MAX);
        if slot < SSBO_TRACKING_MAX { self.bound_ssbo_slots |= 1 << slot; }
        Ok(())
    }
    /// Bind to an arbitrary target (indirect arguments); must be filled.
    pub fn bind_as(&mut self, target: GlEnum) {
        debug_assert!(self.ssbo_id != 0,
            "storage buffer used as indirect buffer but never filled");
        self.actions.push(GlAction::BindBuffer { target, id: self.ssbo_id });
    }
    pub fn unbind(&mut self, debug_build: bool) {
        if debug_build {
            self.actions.push(GlAction::BindBufferBase {
                target: GL_SHADER_STORAGE_BUFFER, slot: self.slot, id: 0 });
        }
        if self.slot >= 0 && self.slot < SSBO_TRACKING_MAX {
            self.bound_ssbo_slots &= !(1 << self.slot);
        }
        self.slot = 0;
    }
    pub fn clear(&mut self, clear_value: u32, direct_state_access: bool,
                 next_id: &mut dyn FnMut() -> GlUint) {
        self.ensure_init(next_id);
        if direct_state_access {
            self.actions.push(GlAction::ClearNamedBufferData { id: self.ssbo_id, value: clear_value });
        } else {
            self.actions.push(GlAction::BindBuffer { target: GL_SHADER_STORAGE_BUFFER, id: self.ssbo_id });
            self.actions.push(GlAction::ClearBufferData {
                target: GL_SHADER_STORAGE_BUFFER, value: clear_value });
            self.actions.push(GlAction::BindBuffer { target: GL_SHADER_STORAGE_BUFFER, id: 0 });
        }
    }
    /// `copy_sub` from a vertex buffer (`src_vbo`, 0 = bind/upload first).
    pub fn copy_sub(&mut self, src_vbo: GlUint, dst_offset: u32, src_offset: u32,
                    copy_size: u32, direct_state_access: bool,
                    next_id: &mut dyn FnMut() -> GlUint) {
        self.ensure_init(next_id);
        let src = if src_vbo == 0 { next_id() } else { src_vbo };
        if direct_state_access {
            self.actions.push(GlAction::CopyNamedBufferSubData { src, dst: self.ssbo_id,
                src_off: src_offset as usize, dst_off: dst_offset as usize,
                size: copy_size as usize });
        } else {
            self.actions.push(GlAction::BindBuffer { target: GL_ARRAY_BUFFER, id: src });
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_WRITE_BUFFER, id: self.ssbo_id });
            self.actions.push(GlAction::CopyBufferSubData { read: GL_ARRAY_BUFFER,
                write: GL_COPY_WRITE_BUFFER, src_off: src_offset as usize,
                dst_off: dst_offset as usize, size: copy_size as usize });
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_WRITE_BUFFER, id: 0 });
        }
    }
    /// `async_flush_to_host`: copy into the persistent twin + fence.
    pub fn async_flush_to_host(&mut self, direct_state_access: bool,
                               next_id: &mut dyn FnMut() -> GlUint) {
        self.ensure_init(next_id);
        if self.read_ssbo_id == 0 {
            self.read_ssbo_id = next_id();
            self.actions.push(GlAction::GenBuffers { id: self.read_ssbo_id });
            self.actions.push(GlAction::BindBuffer {
                target: GL_SHADER_STORAGE_BUFFER, id: self.read_ssbo_id });
            let flags = GL_MAP_PERSISTENT_BIT | GL_MAP_READ_BIT;
            self.actions.push(GlAction::BufferStorage { target: GL_SHADER_STORAGE_BUFFER,
                size: self.alloc_size_in_bytes, flags });
            self.actions.push(GlAction::MapBufferRange { target: GL_SHADER_STORAGE_BUFFER,
                offset: 0, len: self.alloc_size_in_bytes, access: flags });
            self.persistent = Some(vec![0; self.alloc_size_in_bytes]);
            self.actions.push(GlAction::ObjectLabel { target: GL_SHADER_STORAGE_BUFFER,
                id: self.read_ssbo_id, name: self.name.clone() });
            self.actions.push(GlAction::BindBuffer { target: GL_SHADER_STORAGE_BUFFER, id: 0 });
        }
        if direct_state_access {
            self.actions.push(GlAction::CopyNamedBufferSubData { src: self.ssbo_id,
                dst: self.read_ssbo_id, src_off: 0, dst_off: 0, size: self.alloc_size_in_bytes });
        } else {
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_READ_BUFFER, id: self.ssbo_id });
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_WRITE_BUFFER, id: self.read_ssbo_id });
            self.actions.push(GlAction::CopyBufferSubData { read: GL_COPY_READ_BUFFER,
                write: GL_COPY_WRITE_BUFFER, src_off: 0, dst_off: 0, size: self.alloc_size_in_bytes });
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_READ_BUFFER, id: 0 });
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_WRITE_BUFFER, id: 0 });
        }
        self.actions.push(GlAction::MemoryBarrier { bits: GL_CLIENT_MAPPED_BUFFER_BARRIER_BIT });
        if self.read_fence != 0 {
            self.actions.push(GlAction::DeleteSync { fence: self.read_fence });
        }
        self.read_fence = self.next_fence;
        self.next_fence += 1;
        self.actions.push(GlAction::FenceSync { fence: self.read_fence });
    }
    /// `read`: synchronous get, or wait on the async fence then memcpy
    /// from the persistent mapping. `sync_data` stands in for the driver
    /// copy on the synchronous path.
    pub fn read(&mut self, direct_state_access: bool, sync_data: &[u8],
                wait_outcomes: &mut dyn Iterator<Item = u32>, out: &mut [u8]) {
        if self.read_fence == 0 {
            if direct_state_access {
                self.actions.push(GlAction::GetNamedBufferSubData {
                    id: self.ssbo_id, offset: 0, size: self.size_in_bytes });
            } else {
                self.actions.push(GlAction::BindBuffer { target: GL_COPY_READ_BUFFER, id: self.ssbo_id });
                self.actions.push(GlAction::GetBufferSubData {
                    target: GL_COPY_READ_BUFFER, offset: 0, size: self.size_in_bytes });
                self.actions.push(GlAction::BindBuffer { target: GL_COPY_READ_BUFFER, id: 0 });
            }
            let n = self.size_in_bytes.min(out.len()).min(sync_data.len());
            out[..n].copy_from_slice(&sync_data[..n]);
            return;
        }
        loop {
            self.actions.push(GlAction::ClientWaitSync { fence: self.read_fence,
                flags: GL_SYNC_FLUSH_COMMANDS_BIT, timeout_ns: 1000 });
            if wait_outcomes.next().unwrap_or(0) != GL_TIMEOUT_EXPIRED { break; }
        }
        self.actions.push(GlAction::DeleteSync { fence: self.read_fence });
        self.read_fence = 0;
        if let Some(p) = &self.persistent {
            let n = self.size_in_bytes.min(out.len()).min(p.len());
            out[..n].copy_from_slice(&p[..n]);
        }
    }
    /// Test/host hook: what the GPU wrote into the persistent mapping.
    pub fn persistent_write(&mut self, data: &[u8]) {
        if let Some(p) = &mut self.persistent {
            let n = data.len().min(p.len());
            p[..n].copy_from_slice(&data[..n]);
        }
    }
    pub fn sync_as_indirect_buffer(&mut self) {
        self.bind_as(GL_DRAW_INDIRECT_BUFFER);
        self.actions.push(GlAction::MemoryBarrier { bits: GL_COMMAND_BARRIER_BIT });
        self.actions.push(GlAction::BindBuffer { target: GL_DRAW_INDIRECT_BUFFER, id: 0 });
    }
    pub fn ssbo_id(&self) -> GlUint { self.ssbo_id }
    pub fn alloc_size(&self) -> usize { self.alloc_size_in_bytes }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alloc_padded_and_async_readback() {
        let mut b = GlStorageBuf::new(20, GpuUsageType::Dynamic, "s", 1 << 20);
        let mut id = 0;
        let mut next = || { id += 1; id };
        b.bind(2, 16, &mut next).unwrap();
        assert_eq!(b.alloc_size(), 32);
        assert_eq!(b.bound_ssbo_slots, 1 << 2);
        b.async_flush_to_host(true, &mut next);
        b.persistent_write(&[9u8; 20]);
        let mut out = [0u8; 20];
        let mut waits = [GL_TIMEOUT_EXPIRED, 0].into_iter();
        b.read(true, &[], &mut waits, &mut out);
        assert_eq!(out, [9u8; 20]);
        // Fence consumed: next read is synchronous.
        let mut out2 = [0u8; 20];
        b.read(true, &[3u8; 20], &mut std::iter::empty(), &mut out2);
        assert_eq!(out2, [3u8; 20]);
    }
    #[test]
    fn bind_limit_error() {
        let mut b = GlStorageBuf::new(16, GpuUsageType::Static, "x", 1 << 20);
        assert!(b.bind(8, 8, &mut || 1).is_err());
    }
}
