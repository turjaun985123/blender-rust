//! Rust mirror of `source/blender/gpu/opengl/gl_index_buffer.cc`.
//! GL calls recorded as actions; upload/copy logic is upstream's.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_index_buffer.cc";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str =
    "written-partial: real GL buffer objects/mapping replaced by recorded actions and supplied readback";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_ELEMENT_ARRAY_BUFFER: GlEnum = 0x8893;
pub const GL_SHADER_STORAGE_BUFFER: GlEnum = 0x90D2;
pub const GL_COPY_READ_BUFFER: GlEnum = 0x8F36;
pub const GL_COPY_WRITE_BUFFER: GlEnum = 0x8F37;
pub const GL_STATIC_DRAW: GlEnum = 0x88E4;
pub const GL_READ_ONLY: GlEnum = 0x88B8;
pub const GL_ELEMENT_ARRAY_BUFFER_BINDING: GlEnum = 0x8895;
/// SSBO slots tracked for validation (`GPU_SSBO_TRACKING_MAX`).
pub const SSBO_TRACKING_MAX: u32 = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuIndexBufType { #[default] U16, U32 }
impl GpuIndexBufType { pub fn byte_size(self) -> usize { match self { Self::U16 => 2, Self::U32 => 4 } } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexBufCopyRange { pub source_first_index: u32, pub dest_first_index: u32, pub index_len: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    GenBuffers { ibo: GlUint },
    BufferFree { ibo: GlUint },
    BindBuffer { target: GlEnum, ibo: GlUint },
    BindVertexArray { vao: GlUint },
    BufferData { target: GlEnum, size: usize, usage: GlEnum },
    BufferSubData { target: GlEnum, offset: usize, size: usize },
    BindBufferBase { target: GlEnum, binding: u32, ibo: GlUint },
    MapBuffer { target: GlEnum, access: GlEnum },
    UnmapBuffer { target: GlEnum },
    CopyNamedBufferSubData { src: GlUint, dst: GlUint, src_off: usize, dst_off: usize, size: usize },
    CopyBufferSubData { src_off: usize, dst_off: usize, size: usize },
}

fn ceil16(v: usize) -> usize { v.div_ceil(16) * 16 }

/// `GLIndexBuf`.
#[derive(Clone, Debug, Default)]
pub struct GlIndexBuf {
    pub ibo_id: GlUint,
    pub index_type: GpuIndexBufType,
    pub index_len: u32,
    pub is_subrange: bool,
    /// CPU-side copy not yet uploaded (`data_`).
    pub cpu_data: Option<Vec<u8>>,
    pub actions: Vec<GlAction>,
    pub bound_ssbo_slots: u32,
}
impl GlIndexBuf {
    pub fn size_get(&self) -> usize { self.index_len as usize * self.index_type.byte_size() }
    /// Destructor: deferred free through the context.
    pub fn destroy(&mut self) {
        self.actions.push(GlAction::BufferFree { ibo: self.ibo_id });
    }

    /// `bind`: allocate on first use; (re)upload when CPU data is present
    /// or the buffer was just created. Storage is padded to 16 bytes so
    /// vertex-pulling reads stay in bounds. Subranges bind their source
    /// (modelled by the caller passing `src`).
    pub fn bind(&mut self, src: Option<&mut GlIndexBuf>, next_id: &mut dyn FnMut() -> GlUint) {
        if self.is_subrange {
            if let Some(src) = src { src.bind(None, next_id); }
            return;
        }
        let allocate = self.ibo_id == 0;
        if allocate {
            self.ibo_id = next_id();
            self.actions.push(GlAction::GenBuffers { ibo: self.ibo_id });
        }
        self.actions.push(GlAction::BindBuffer { target: GL_ELEMENT_ARRAY_BUFFER, ibo: self.ibo_id });
        if self.cpu_data.is_some() || allocate {
            let size = self.size_get();
            self.actions.push(GlAction::BufferData { target: GL_ELEMENT_ARRAY_BUFFER,
                size: ceil16(size), usage: GL_STATIC_DRAW });
            if self.cpu_data.is_some() {
                self.actions.push(GlAction::BufferSubData { target: GL_ELEMENT_ARRAY_BUFFER,
                    offset: 0, size });
                self.cpu_data = None; // no need to keep the CPU copy
            }
        }
    }

    /// `bind_as_ssbo`. Unbinds the VAO first when an upload is pending,
    /// so the element-buffer binding of the current VAO is not clobbered.
    pub fn bind_as_ssbo(&mut self, binding: u32, src: Option<&mut GlIndexBuf>,
                        next_id: &mut dyn FnMut() -> GlUint) {
        if self.is_subrange {
            if let Some(src) = src { src.bind_as_ssbo(binding, None, next_id); }
            return;
        }
        if self.ibo_id == 0 || self.cpu_data.is_some() {
            self.actions.push(GlAction::BindVertexArray { vao: 0 });
            self.bind(None, next_id);
        }
        debug_assert!(self.ibo_id != 0);
        self.actions.push(GlAction::BindBufferBase {
            target: GL_SHADER_STORAGE_BUFFER, binding, ibo: self.ibo_id });
        debug_assert!(binding < SSBO_TRACKING_MAX);
        if binding < SSBO_TRACKING_MAX { self.bound_ssbo_slots |= 1 << binding; }
    }

    /// `read`: map + copy out. `mapped` stands in for driver memory.
    pub fn read(&mut self, active_ibo: GlUint, mapped: &[u8], out: &mut [u8]) {
        debug_assert!(self.is_active(active_ibo));
        self.actions.push(GlAction::MapBuffer { target: GL_ELEMENT_ARRAY_BUFFER, access: GL_READ_ONLY });
        let n = self.size_get().min(out.len()).min(mapped.len());
        out[..n].copy_from_slice(&mapped[..n]);
        self.actions.push(GlAction::UnmapBuffer { target: GL_ELEMENT_ARRAY_BUFFER });
    }
    pub fn is_active(&self, active_ibo: GlUint) -> bool {
        self.ibo_id != 0 && self.ibo_id == active_ibo
    }
    pub fn upload_data(&mut self, next_id: &mut dyn FnMut() -> GlUint) {
        self.bind(None, next_id);
    }
    /// `update_sub`: byte range, assumed already bound (upstream).
    pub fn update_sub(&mut self, start: u32, len: u32) {
        self.actions.push(GlAction::BufferSubData { target: GL_ELEMENT_ARRAY_BUFFER,
            offset: start as usize, size: len as usize });
    }

    /// `copy_sub` with debug validation of every range.
    pub fn copy_sub(&mut self, src: &GlIndexBuf, ranges: &[IndexBufCopyRange],
                    direct_state_access: bool) -> Result<(), &'static str> {
        for r in ranges {
            if self.is_subrange || src.is_subrange { return Err("subrange copy"); }
            if src.index_type != self.index_type { return Err("index type mismatch"); }
            if r.source_first_index as usize + r.index_len as usize > src.index_len as usize {
                return Err("source range out of bounds");
            }
            if r.dest_first_index as usize + r.index_len as usize > self.index_len as usize {
                return Err("dest range out of bounds");
            }
        }
        if self.ibo_id == 0 || src.ibo_id == 0 { return Err("buffer not used yet"); }
        let bs = self.index_type.byte_size();
        if direct_state_access {
            for r in ranges {
                let size = r.index_len as usize * bs;
                if size == 0 { continue; }
                self.actions.push(GlAction::CopyNamedBufferSubData { src: src.ibo_id,
                    dst: self.ibo_id, src_off: r.source_first_index as usize * bs,
                    dst_off: r.dest_first_index as usize * bs, size });
            }
            return Ok(());
        }
        let mut bound = false;
        for r in ranges {
            let size = r.index_len as usize * bs;
            if size == 0 { continue; }
            if !bound {
                self.actions.push(GlAction::BindBuffer { target: GL_COPY_READ_BUFFER, ibo: src.ibo_id });
                self.actions.push(GlAction::BindBuffer { target: GL_COPY_WRITE_BUFFER, ibo: self.ibo_id });
                bound = true;
            }
            self.actions.push(GlAction::CopyBufferSubData {
                src_off: r.source_first_index as usize * bs,
                dst_off: r.dest_first_index as usize * bs, size });
        }
        if bound {
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_READ_BUFFER, ibo: 0 });
            self.actions.push(GlAction::BindBuffer { target: GL_COPY_WRITE_BUFFER, ibo: 0 });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upload_pads_to_16_and_drops_cpu_copy() {
        let mut b = GlIndexBuf { index_len: 3, cpu_data: Some(vec![0; 6]), ..Default::default() };
        let mut id = 41;
        b.bind(None, &mut || { id += 1; id });
        assert!(b.cpu_data.is_none());
        assert!(b.actions.contains(&GlAction::BufferData {
            target: GL_ELEMENT_ARRAY_BUFFER, size: 16, usage: GL_STATIC_DRAW }));
        // Second bind: no re-upload.
        let n = b.actions.len();
        b.bind(None, &mut || 99);
        assert_eq!(b.actions.len(), n + 1);
    }
    #[test]
    fn copy_validation_and_dsa_path() {
        let src = GlIndexBuf { ibo_id: 1, index_len: 10, ..Default::default() };
        let mut dst = GlIndexBuf { ibo_id: 2, index_len: 10, ..Default::default() };
        let ranges = [IndexBufCopyRange { source_first_index: 2, dest_first_index: 0, index_len: 4 },
                      IndexBufCopyRange { source_first_index: 0, dest_first_index: 0, index_len: 0 }];
        dst.copy_sub(&src, &ranges, true).unwrap();
        assert_eq!(dst.actions.len(), 1); // zero-size range skipped
        let bad = [IndexBufCopyRange { source_first_index: 9, dest_first_index: 0, index_len: 4 }];
        assert!(dst.copy_sub(&src, &bad, true).is_err());
    }
}
