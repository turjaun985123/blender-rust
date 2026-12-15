//! Rust mirror of `source/blender/gpu/opengl/gl_vertex_buffer.cc`.
//! GL calls recorded as actions; dirty-flag upload, wrapper and copy
//! logic are upstream's.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_vertex_buffer.cc";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str =
    "written-partial: real GL VBO/mapping/buffer-texture replaced by recorded actions and supplied readback";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_ARRAY_BUFFER: GlEnum = 0x8892;
pub const GL_SHADER_STORAGE_BUFFER: GlEnum = 0x90D2;
pub const GL_COPY_READ_BUFFER: GlEnum = 0x8F36;
pub const GL_COPY_WRITE_BUFFER: GlEnum = 0x8F37;
pub const GL_STREAM_DRAW: GlEnum = 0x88E0;
pub const GL_DYNAMIC_DRAW: GlEnum = 0x88E8;
pub const GL_STATIC_DRAW: GlEnum = 0x88E4;
pub const GL_READ_ONLY: GlEnum = 0x88B8;
pub const SSBO_TRACKING_MAX: u32 = 16;
/// `GPU_VERTBUF_DATA_DIRTY` / `GPU_VERTBUF_DATA_UPLOADED` flag bits.
pub const FLAG_DATA_DIRTY: u32 = 1 << 0;
pub const FLAG_DATA_UPLOADED: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuUsageType { #[default] Stream, Dynamic, Static, DeviceOnly }
pub fn usage_to_gl(u: GpuUsageType) -> GlEnum {
    match u { GpuUsageType::Stream => GL_STREAM_DRAW, GpuUsageType::Dynamic => GL_DYNAMIC_DRAW,
              GpuUsageType::Static | GpuUsageType::DeviceOnly => GL_STATIC_DRAW }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertBufCopyRange { pub source_first_vertex: u32, pub dest_first_vertex: u32, pub vertex_len: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    GenBuffers { vbo: GlUint },
    BufferFree { vbo: GlUint },
    TextureFree { tex: GlUint },
    BindBuffer { target: GlEnum, vbo: GlUint },
    BufferData { target: GlEnum, size: usize, usage: GlEnum },
    BufferSubData { target: GlEnum, offset: usize, size: usize },
    BindBufferBase { target: GlEnum, binding: u32, vbo: GlUint },
    CreateBufferTexture { name: &'static str },
    TextureBind { tex: GlUint, binding: u32 },
    MapBuffer { target: GlEnum, access: GlEnum },
    UnmapBuffer { target: GlEnum, result: bool },
    CopyNamedBufferSubData { src: GlUint, dst: GlUint, src_off: usize, dst_off: usize, size: usize },
    CopyBufferSubData { src_off: usize, dst_off: usize, size: usize },
}

/// `GLVertBuf`.
#[derive(Clone, Debug, Default)]
pub struct GlVertBuf {
    pub vbo_id: GlUint,
    pub buffer_texture: Option<GlUint>,
    pub is_wrapper: bool,
    pub vbo_size: usize,
    pub usage: GpuUsageType,
    pub vertex_len: u32,
    pub stride: u32,
    pub flag: u32,
    pub cpu_data: Option<Vec<u8>>,
    /// Global GPU memory accounting (`memory_usage` upstream).
    pub memory_usage: i64,
    pub actions: Vec<GlAction>,
    pub bound_ssbo_slots: u32,
}
impl GlVertBuf {
    pub fn size_used(&self) -> usize { self.vertex_len as usize * self.stride as usize }
    pub fn size_alloc(&self) -> usize { self.size_used() }

    /// `acquire_data`: fresh CPU storage, except device-only buffers.
    pub fn acquire_data(&mut self) {
        if self.usage == GpuUsageType::DeviceOnly { return; }
        self.cpu_data = Some(vec![0; self.size_alloc()]);
    }
    /// `release_data`: wrappers own nothing; otherwise free GPU + CPU.
    pub fn release_data(&mut self) {
        if self.is_wrapper { return; }
        if self.vbo_id != 0 {
            if let Some(tex) = self.buffer_texture.take() {
                self.actions.push(GlAction::TextureFree { tex });
            }
            self.actions.push(GlAction::BufferFree { vbo: self.vbo_id });
            self.vbo_id = 0;
            self.memory_usage -= self.vbo_size as i64;
        }
        self.cpu_data = None;
    }
    /// `upload_data`: success judged from the last upload size, not a
    /// driver query (which could synchronize).
    pub fn upload_data(&mut self, next_id: &mut dyn FnMut() -> GlUint) -> bool {
        self.bind(next_id);
        if self.vbo_id == 0 { return false; }
        self.is_wrapper || self.vbo_size >= self.size_used()
    }
    /// `bind`: create on first use; orphan + upload when dirty. Static
    /// buffers drop their CPU copy after upload; device-only buffers
    /// allocate without transferring.
    pub fn bind(&mut self, next_id: &mut dyn FnMut() -> GlUint) {
        if self.vbo_id == 0 {
            self.vbo_id = next_id();
            self.actions.push(GlAction::GenBuffers { vbo: self.vbo_id });
        }
        self.actions.push(GlAction::BindBuffer { target: GL_ARRAY_BUFFER, vbo: self.vbo_id });
        if self.flag & FLAG_DATA_DIRTY != 0 {
            self.vbo_size = self.size_used();
            debug_assert!(self.vbo_size != 0);
            self.actions.push(GlAction::BufferData { target: GL_ARRAY_BUFFER,
                size: self.vbo_size.div_ceil(16) * 16, usage: usage_to_gl(self.usage) });
            if self.usage != GpuUsageType::DeviceOnly {
                self.actions.push(GlAction::BufferSubData { target: GL_ARRAY_BUFFER,
                    offset: 0, size: self.vbo_size });
            }
            self.memory_usage += self.vbo_size as i64;
            if self.usage == GpuUsageType::Static { self.cpu_data = None; }
            self.flag &= !FLAG_DATA_DIRTY;
            self.flag |= FLAG_DATA_UPLOADED;
        }
    }
    pub fn bind_as_ssbo(&mut self, binding: u32, next_id: &mut dyn FnMut() -> GlUint) {
        self.bind(next_id);
        debug_assert!(self.vbo_id != 0);
        self.actions.push(GlAction::BindBufferBase {
            target: GL_SHADER_STORAGE_BUFFER, binding, vbo: self.vbo_id });
        debug_assert!(binding < SSBO_TRACKING_MAX);
        if binding < SSBO_TRACKING_MAX { self.bound_ssbo_slots |= 1 << binding; }
    }
    pub fn bind_as_texture(&mut self, binding: u32, next_id: &mut dyn FnMut() -> GlUint) {
        self.bind(next_id);
        debug_assert!(self.vbo_id != 0);
        if self.buffer_texture.is_none() {
            self.actions.push(GlAction::CreateBufferTexture { name: "vertbuf_as_texture" });
            self.buffer_texture = Some(next_id());
        }
        self.actions.push(GlAction::TextureBind {
            tex: self.buffer_texture.unwrap(), binding });
    }
    /// `read`: map + copy; false when inactive, null, or unmap fails.
    pub fn read(&mut self, active_vbo: GlUint, mapped: Option<&[u8]>,
                unmap_ok: bool, out: &mut [u8]) -> bool {
        if !self.is_active(active_vbo) { return false; }
        self.actions.push(GlAction::MapBuffer { target: GL_ARRAY_BUFFER, access: GL_READ_ONLY });
        let Some(mapped) = mapped else { return false };
        let n = self.size_used().min(out.len()).min(mapped.len());
        out[..n].copy_from_slice(&mapped[..n]);
        self.actions.push(GlAction::UnmapBuffer { target: GL_ARRAY_BUFFER, result: unmap_ok });
        unmap_ok
    }
    /// `wrap_handle`: adopt an external buffer; data assumed on device.
    pub fn wrap_handle(&mut self, handle: u64, is_buffer: bool) {
        debug_assert_eq!(self.vbo_id, 0);
        debug_assert!(is_buffer);
        self.is_wrapper = true;
        self.vbo_id = handle as GlUint;
        self.flag = FLAG_DATA_UPLOADED;
    }
    pub fn is_active(&self, active_vbo: GlUint) -> bool {
        self.vbo_id != 0 && self.vbo_id == active_vbo
    }
    /// `update_sub`: bounds-checked against the last upload (wrapped
    /// buffers have unknown size and skip the check).
    pub fn update_sub(&mut self, start: u32, len: u32, has_data: bool) -> bool {
        debug_assert!(has_data || len == 0);
        if self.vbo_id == 0 || (!has_data && len != 0) { return false; }
        if !self.is_wrapper
            && (start as usize > self.vbo_size || len as usize > self.vbo_size - start as usize) {
            return false;
        }
        self.actions.push(GlAction::BindBuffer { target: GL_ARRAY_BUFFER, vbo: self.vbo_id });
        self.actions.push(GlAction::BufferSubData { target: GL_ARRAY_BUFFER,
            offset: start as usize, size: len as usize });
        true
    }
    /// `copy_sub` with debug validation; DSA or copy-buffer path.
    pub fn copy_sub(&mut self, src: &GlVertBuf, ranges: &[VertBufCopyRange],
                    direct_state_access: bool) -> Result<(), &'static str> {
        for r in ranges {
            if self.stride != src.stride { return Err("stride mismatch"); }
            if r.source_first_vertex as usize + r.vertex_len as usize > src.vertex_len as usize {
                return Err("source range out of bounds");
            }
            if r.dest_first_vertex as usize + r.vertex_len as usize > self.vertex_len as usize {
                return Err("dest range out of bounds");
            }
        }
        if self.vbo_id == 0 || src.vbo_id == 0 { return Err("buffer not used yet"); }
        let stride = self.stride as usize;
        if direct_state_access {
            for r in ranges {
                let size = r.vertex_len as usize * stride;
                if size == 0 { continue; }
                self.actions.push(GlAction::CopyNamedBufferSubData { src: src.vbo_id,
                    dst: self.vbo_id, src_off: r.source_first_vertex as usize * stride,
                    dst_off: r.dest_first_vertex as usize * stride, size });
            }
            return Ok(());
        }
        let mut bound = false;
        for r in ranges {
            let size = r.vertex_len as usize * stride;
            if size == 0 { continue; }
            if !bound {
                self.actions.push(GlAction::BindBuffer { target: GL_COPY_READ_BUFFER, vbo: src.vbo_id });
                self.actions.push(GlAction::BindBuffer { target: GL_COPY_WRITE_BUFFER, vbo: self.vbo_id });
                bound = true;
            }
            self.actions.push(GlAction::CopyBufferSubData {
                src_off: r.source_first_vertex as usize * stride,
                dst_off: r.dest_first_vertex as usize * stride, size });
        }
        if bound {
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_READ_BUFFER, vbo: 0 });
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_WRITE_BUFFER, vbo: 0 });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dirty_upload_static_drops_cpu() {
        let mut b = GlVertBuf { vertex_len: 4, stride: 12, usage: GpuUsageType::Static,
                                flag: FLAG_DATA_DIRTY, cpu_data: Some(vec![0; 48]),
                                ..Default::default() };
        assert!(b.upload_data(&mut || 5));
        assert!(b.cpu_data.is_none());
        assert_eq!(b.flag & FLAG_DATA_DIRTY, 0);
        assert_eq!(b.memory_usage, 48);
        assert!(b.update_sub(0, 48, true));
        assert!(!b.update_sub(40, 16, true)); // out of bounds
        b.release_data();
        assert_eq!(b.memory_usage, 0);
        assert_eq!(b.vbo_id, 0);
    }
    #[test]
    fn device_only_and_wrapper() {
        let mut b = GlVertBuf { vertex_len: 2, stride: 8,
                                usage: GpuUsageType::DeviceOnly,
                                flag: FLAG_DATA_DIRTY, ..Default::default() };
        b.acquire_data();
        assert!(b.cpu_data.is_none());
        b.bind(&mut || 9);
        assert!(!b.actions.iter().any(|a| matches!(a, GlAction::BufferSubData { .. })));
        let mut w = GlVertBuf::default();
        w.wrap_handle(77, true);
        w.release_data(); // no-op for wrappers
        assert_eq!(w.vbo_id, 77);
        assert!(w.actions.is_empty());
    }
}
