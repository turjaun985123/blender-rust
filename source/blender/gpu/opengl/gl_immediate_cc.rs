// Rust mirror of `source/blender/gpu/opengl/gl_immediate.cc`.
// Old-style immediate-mode drawing over a mapped streaming VBO; GL calls
// recorded as actions, buffer management logic is upstream's.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_immediate.cc";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str =
    "written-partial: real GL buffer mapping/draw/driver state replaced by recorded actions over stand-in buffers";

pub type GlUint = u32;
pub type GlEnum = u32;
pub const DEFAULT_INTERNAL_BUFFER_SIZE: usize = 4 * 1024 * 1024;
pub const GL_ARRAY_BUFFER: GlEnum = 0x8892;
pub const GL_DYNAMIC_DRAW: GlEnum = 0x88E8;
pub const GL_SHADER_STORAGE_BUFFER: GlEnum = 0x90D2;
pub const GL_MAP_WRITE_BIT: u32 = 0x0002;
pub const GL_MAP_UNSYNCHRONIZED_BIT: u32 = 0x0020;
pub const GL_MAP_FLUSH_EXPLICIT_BIT: u32 = 0x0010;
pub const GL_VERTEX_ARRAY: GlEnum = 0x8074;
pub const GL_BUFFER: GlEnum = 0x82E0;
/// SSBO slots used by the polyline workaround (gpu_shader_create_info.hh).
pub const SSBO_POLYLINE_POS_SLOT: u32 = 0;
pub const SSBO_POLYLINE_COL_SLOT: u32 = 1;
pub const SSBO_INDEX_BUF_SLOT: u32 = 7;

#[derive(Clone, Debug, PartialEq)]
pub enum GlAction {
    GenVertexArrays { vao: GlUint },
    BindVertexArray { vao: GlUint },
    DeleteVertexArrays { vao: GlUint },
    GenBuffers { vbo: GlUint },
    DeleteBuffers { vbo: GlUint },
    BindBuffer { target: GlEnum, vbo: GlUint },
    BufferData { target: GlEnum, size: usize, usage: GlEnum },
    MapBufferRange { target: GlEnum, offset: usize, len: usize, access: u32 },
    FlushMappedBufferRange { target: GlEnum, offset: usize, len: usize },
    UnmapBuffer { target: GlEnum },
    BindBufferRange { target: GlEnum, slot: u32, vbo: GlUint, offset: usize, size: usize },
    ObjectLabel { kind: GlEnum, id: GlUint, label: &'static str },
    ApplyState,
    UpdateBindings { vao: GlUint, v_first: u32 },
    ShaderBind,
    Uniform1f { name: &'static str, value: f32 },
    DrawArrays { prim_gl: GlEnum, first: i32, count: i32 },
    PolylineDrawWorkaround { first: u32 },
}

#[derive(Clone, Copy, Debug, Default)]
struct Buf { vbo_id: GlUint, offset: usize, size: usize }

fn ceil_to_multiple(v: u32, m: u32) -> u32 { v.div_ceil(m.max(1)) * m.max(1) }
fn padding(offset: usize, alignment: u32) -> usize {
    let a = alignment.max(1) as usize;
    (a - offset % a) % a
}

/// `GLImmediate`. The mapped region is exposed as a byte slice the caller
/// fills between `begin` and `end`, exactly like the C++ `uchar *`.
#[derive(Debug)]
pub struct GlImmediate {
    buffer: Buf,
    buffer_strict: Buf,
    bytes_mapped: usize,
    vao_id: GlUint,
    mapped: Vec<u8>,
    pub actions: Vec<GlAction>,
    /// SSBO slot mask the debug validation reads (polyline path).
    pub bound_ssbo_slots: u32,
}
impl GlImmediate {
    /// Constructor: VAO + both 4 MiB dynamic buffers, labelled.
    pub fn new(mut next_id: impl FnMut() -> GlUint) -> Self {
        let mut actions = Vec::new();
        let vao_id = next_id();
        actions.push(GlAction::GenVertexArrays { vao: vao_id });
        actions.push(GlAction::BindVertexArray { vao: vao_id }); // for the label
        let mut make = |actions: &mut Vec<GlAction>| {
            let vbo = next_id();
            actions.push(GlAction::GenBuffers { vbo });
            actions.push(GlAction::BindBuffer { target: GL_ARRAY_BUFFER, vbo });
            actions.push(GlAction::BufferData { target: GL_ARRAY_BUFFER,
                size: DEFAULT_INTERNAL_BUFFER_SIZE, usage: GL_DYNAMIC_DRAW });
            Buf { vbo_id: vbo, offset: 0, size: DEFAULT_INTERNAL_BUFFER_SIZE }
        };
        let buffer = make(&mut actions);
        let buffer_strict = make(&mut actions);
        actions.push(GlAction::BindBuffer { target: GL_ARRAY_BUFFER, vbo: 0 });
        actions.push(GlAction::BindVertexArray { vao: 0 });
        actions.push(GlAction::ObjectLabel { kind: GL_VERTEX_ARRAY, id: vao_id, label: "Immediate" });
        actions.push(GlAction::ObjectLabel { kind: GL_BUFFER, id: buffer.vbo_id, label: "ImmediateVbo" });
        actions.push(GlAction::ObjectLabel { kind: GL_BUFFER, id: buffer_strict.vbo_id, label: "ImmediateVboStrict" });
        Self { buffer, buffer_strict, bytes_mapped: 0, vao_id,
               mapped: Vec::new(), actions, bound_ssbo_slots: 0 }
    }
    pub fn destroy(&mut self) {
        self.actions.push(GlAction::DeleteVertexArrays { vao: self.vao_id });
        self.actions.push(GlAction::DeleteBuffers { vbo: self.buffer.vbo_id });
        self.actions.push(GlAction::DeleteBuffers { vbo: self.buffer_strict.vbo_id });
    }
    fn active(&mut self, strict: bool) -> &mut Buf {
        if strict { &mut self.buffer_strict } else { &mut self.buffer }
    }

    /// `begin`: size/align/orphan the streaming buffer, map the range.
    /// Returns the writable slice. `stride` is the vertex stride,
    /// `ssbo_alignment` the storage-buffer alignment for polylines.
    pub fn begin(&mut self, vertex_len: u32, stride: u32, strict: bool,
                 is_polyline: bool, debug_gpu: bool, ssbo_alignment: u32) -> &mut [u8] {
        let bytes_needed = stride as usize * vertex_len as usize;
        if debug_gpu && is_polyline {
            // Silence the resource check; bound inside `end`.
            self.bound_ssbo_slots |= 1 << SSBO_POLYLINE_POS_SLOT;
            self.bound_ssbo_slots |= 1 << SSBO_POLYLINE_COL_SLOT;
            self.bound_ssbo_slots |= 1 << SSBO_INDEX_BUF_SLOT;
        }
        let (vbo, size, offset) = { let b = self.active(strict);
            (b.vbo_id, b.size, b.offset) };
        self.actions.push(GlAction::BindBuffer { target: GL_ARRAY_BUFFER, vbo });
        let available = size - offset;
        let mut recreate = false;
        let mut new_size = size;
        if bytes_needed > size {
            new_size = bytes_needed; // expand
            recreate = true;
        } else if bytes_needed < DEFAULT_INTERNAL_BUFFER_SIZE
            && size > DEFAULT_INTERNAL_BUFFER_SIZE {
            new_size = DEFAULT_INTERNAL_BUFFER_SIZE; // shrink back
            recreate = true;
        }
        let vert_alignment = if is_polyline {
            ceil_to_multiple(stride, ssbo_alignment)
        } else { stride };
        let pre_padding = padding(offset, vert_alignment);
        let new_offset = if !recreate && bytes_needed + pre_padding <= available {
            offset + pre_padding
        } else {
            // Orphan and start fresh.
            self.actions.push(GlAction::BufferData { target: GL_ARRAY_BUFFER,
                size: new_size, usage: GL_DYNAMIC_DRAW });
            0
        };
        debug_assert!(new_offset + bytes_needed <= new_size.max(bytes_needed));
        let mut access = GL_MAP_WRITE_BIT | GL_MAP_UNSYNCHRONIZED_BIT;
        if !strict { access |= GL_MAP_FLUSH_EXPLICIT_BIT; }
        self.actions.push(GlAction::MapBufferRange { target: GL_ARRAY_BUFFER,
            offset: new_offset, len: bytes_needed, access });
        { let b = self.active(strict); b.size = new_size; b.offset = new_offset; }
        self.bytes_mapped = bytes_needed;
        self.mapped.clear();
        self.mapped.resize(bytes_needed, 0);
        &mut self.mapped
    }

    /// `end`: flush (non-strict), unmap, draw or run the polyline path.
    /// `vertex_idx` is how many vertices were actually written.
    #[allow(clippy::too_many_arguments)]
    pub fn end(&mut self, prim_gl: GlEnum, vertex_len: &mut u32, vertex_idx: u32,
               stride: u32, strict: bool, is_polyline: bool, debug_gpu: bool,
               point_size: f32, prim_is_points: bool) {
        let mut buffer_bytes_used = self.bytes_mapped;
        if !strict {
            if vertex_idx != *vertex_len {
                *vertex_len = vertex_idx;
                buffer_bytes_used = stride as usize * vertex_idx as usize;
            }
            self.actions.push(GlAction::FlushMappedBufferRange {
                target: GL_ARRAY_BUFFER, offset: 0, len: buffer_bytes_used });
        }
        self.actions.push(GlAction::UnmapBuffer { target: GL_ARRAY_BUFFER });
        let (vbo, offset) = { let b = self.active(strict); (b.vbo_id, b.offset) };
        if *vertex_len == 0 {
            // Nothing to draw.
        } else if is_polyline {
            for slot in [SSBO_POLYLINE_POS_SLOT, SSBO_POLYLINE_COL_SLOT, SSBO_INDEX_BUF_SLOT] {
                self.actions.push(GlAction::BindBufferRange { target: GL_SHADER_STORAGE_BUFFER,
                    slot, vbo, offset, size: buffer_bytes_used });
            }
            self.actions.push(GlAction::PolylineDrawWorkaround { first: 0 });
            if debug_gpu {
                self.bound_ssbo_slots &= !(1 << SSBO_POLYLINE_POS_SLOT);
                self.bound_ssbo_slots &= !(1 << SSBO_POLYLINE_COL_SLOT);
                self.bound_ssbo_slots &= !(1 << SSBO_INDEX_BUF_SLOT);
            }
        } else {
            self.actions.push(GlAction::ApplyState);
            let v_first = (offset / stride.max(1) as usize) as u32;
            self.actions.push(GlAction::UpdateBindings { vao: self.vao_id, v_first });
            self.actions.push(GlAction::ShaderBind);
            if prim_is_points && point_size < 0.0 {
                self.actions.push(GlAction::Uniform1f { name: "size", value: -point_size });
            }
            self.actions.push(GlAction::DrawArrays {
                prim_gl, first: 0, count: *vertex_len as i32 });
            // Deliberately no unbind: crashes some old drivers (#55722).
        }
        self.active(strict).offset += buffer_bytes_used;
    }
    pub fn offset(&self, strict: bool) -> usize {
        if strict { self.buffer_strict.offset } else { self.buffer.offset }
    }
    pub fn size(&self, strict: bool) -> usize {
        if strict { self.buffer_strict.size } else { self.buffer.size }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming_offsets_advance_and_orphan() {
        let mut n = 0;
        let mut imm = GlImmediate::new(|| { n += 1; n });
        let slice = imm.begin(10, 16, false, false, false, 256);
        assert_eq!(slice.len(), 160);
        let mut len = 10;
        imm.end(0x0004, &mut len, 7, 16, false, false, false, 1.0, false);
        assert_eq!(len, 7); // non-strict truncation
        assert_eq!(imm.offset(false), 112);
        // Oversize request expands the buffer.
        let big = imm.begin(1_000_000, 16, true, false, false, 256);
        assert_eq!(big.len(), 16_000_000);
        assert_eq!(imm.size(true), 16_000_000);
        let mut len = 1_000_000;
        let requested = len;
        imm.end(0x0004, &mut len, requested, 16, true, false, false, 1.0, false);
        // Small strict draw shrinks it back to 4 MiB.
        imm.begin(3, 16, true, false, false, 256);
        assert_eq!(imm.size(true), DEFAULT_INTERNAL_BUFFER_SIZE);
    }
    #[test]
    fn polyline_binds_three_ssbo_ranges() {
        let mut n = 0;
        let mut imm = GlImmediate::new(|| { n += 1; n });
        imm.begin(4, 16, false, true, true, 256);
        let mut len = 4;
        imm.end(0x0001, &mut len, 4, 16, false, true, true, 1.0, false);
        let ranges = imm.actions.iter()
            .filter(|a| matches!(a, GlAction::BindBufferRange { .. })).count();
        assert_eq!(ranges, 3);
        assert_eq!(imm.bound_ssbo_slots, 0);
    }
}
