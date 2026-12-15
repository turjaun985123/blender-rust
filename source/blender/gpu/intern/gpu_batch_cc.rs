//! Rust port of upstream Blender file `source/blender/gpu/intern/gpu_batch.cc`.
//! Upstream commit: 7d892b4e. Batch lifecycle, ownership flags, draw-parameter computation and draw recording.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_batch.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 551;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend draw submission, SSBO attribute binding execution and polyline shader workaround omitted (parameters computed)";

pub const BATCH_VBO_MAX_LEN: usize = 16;
pub const SSBO_INDEX_BUF_SLOT: i32 = 0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum PrimType {
    #[default]
    Points = 0, Lines, Tris, LineStrip, LineLoop, TriStrip, TriFan,
    LinesAdj, TrisAdj, LineStripAdj, None,
}
pub fn indices_per_primitive(prim: PrimType) -> i32 {
    match prim {
        PrimType::Points => 1,
        PrimType::Lines => 2,
        PrimType::Tris => 3,
        PrimType::LinesAdj => 4,
        PrimType::TrisAdj => 6,
        PrimType::LineStrip | PrimType::LineLoop => 1,
        _ => -1,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BatchFlag(pub u32);
impl BatchFlag {
    pub const INVALID: Self = Self(0);
    pub const OWNS_VBO: Self = Self(1 << 0);
    pub const OWNS_VBO_MAX: Self = Self(1 << (BATCH_VBO_MAX_LEN - 1));
    pub const OWNS_VBO_ANY: Self = Self((1 << BATCH_VBO_MAX_LEN) - 1);
    pub const OWNS_INDEX: Self = Self(1 << BATCH_VBO_MAX_LEN);
    pub const INIT: Self = Self(1 << 26);
    pub const BUILDING: Self = Self(1 << 26);
    pub const DIRTY: Self = Self(1 << 27);
    pub const OWNS_NONE: Self = Self::INVALID;
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn owns_vbo_at(self, slot: usize) -> bool {
        slot < BATCH_VBO_MAX_LEN && self.0 & (1 << slot) != 0
    }
}
impl std::ops::BitOr for BatchFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for BatchFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertBufId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IndexBufId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StorageBufId(pub u32);

/// Index-buffer facts needed for draw parameters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexInfo {
    pub index_len: u32,
    pub index_start: u32,
    pub index_base: u32,
    pub is_32bit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchAction {
    Zero,
    Init { prim_type: PrimType },
    Clear { discarded_vbos: Vec<usize>, discarded_index: bool },
    Discard,
    ElemBufSet { own_ibo: bool },
    VertBufAdd { slot: i32, own_vbo: bool },
    SetShader { shader: ShaderId },
    BindAsResources { ssbo_attr_mask: u16 },
    BindAttributeAsSsbo { slot: i32, stride_words: i32, offset_words: i32,
                          component_len: i32 },
    Draw { vertex_first: i32, vertex_count: i32,
           instance_first: i32, instance_count: i32 },
    DrawIndirect { indirect_buf: StorageBufId, offset: i64 },
    MultiDrawIndirect { indirect_buf: StorageBufId, count: i32,
                        offset: i64, stride: i64 },
    ProgramSetBuiltin { shader_id: u32, config: u32 },
    ProgramSetImmShader,
    PolylineWorkaround { vertex_first: i32, vertex_count: i32 },
}

#[derive(Clone, Debug)]
pub struct Batch {
    pub verts: [Option<VertBufId>; BATCH_VBO_MAX_LEN],
    pub vert_lens: [u32; BATCH_VBO_MAX_LEN],
    pub elem: Option<IndexBufId>,
    pub elem_info: Option<IndexInfo>,
    pub flag: BatchFlag,
    pub prim_type: PrimType,
    pub shader: Option<ShaderId>,
    pub shader_is_polyline: bool,
    pub procedural_vertices: i32,
    pub actions: Vec<BatchAction>,
}
impl Default for Batch {
    fn default() -> Self {
        Self {
            verts: [None; BATCH_VBO_MAX_LEN],
            vert_lens: [0; BATCH_VBO_MAX_LEN],
            elem: None, elem_info: None, flag: BatchFlag::INVALID,
            prim_type: PrimType::Points, shader: None,
            shader_is_polyline: false, procedural_vertices: -1,
            actions: Vec::new(),
        }
    }
}
impl Batch {
    pub fn zero(&mut self) {
        self.verts = [None; BATCH_VBO_MAX_LEN];
        self.vert_lens = [0; BATCH_VBO_MAX_LEN];
        self.elem = None;
        self.elem_info = None;
        self.flag = BatchFlag::INVALID;
        self.prim_type = PrimType::Points;
        self.shader = None;
        self.procedural_vertices = -1;
        self.actions.push(BatchAction::Zero);
    }
    pub fn calloc() -> Self {
        let mut batch = Self::default();
        batch.zero();
        batch
    }
    pub fn create_ex(prim_type: PrimType, vertex_buf: Option<VertBufId>,
                     vertex_len: u32, index_buf: Option<IndexBufId>,
                     elem_info: Option<IndexInfo>,
                     owns_flag: BatchFlag) -> Self {
        let mut batch = Self::calloc();
        batch.init_ex(prim_type, vertex_buf, vertex_len, index_buf,
                      elem_info, owns_flag);
        batch
    }
    pub fn init_ex(&mut self, prim_type: PrimType,
                   vertex_buf: Option<VertBufId>, vertex_len: u32,
                   index_buf: Option<IndexBufId>,
                   elem_info: Option<IndexInfo>, owns_flag: BatchFlag) {
        debug_assert_eq!(
            owns_flag.0 & !(BatchFlag::OWNS_VBO_ANY.0 | BatchFlag::OWNS_INDEX.0),
            0);
        debug_assert!(!self.flag.contains(BatchFlag::INIT));
        self.verts[0] = vertex_buf;
        self.vert_lens[0] = vertex_len;
        for slot in 1..BATCH_VBO_MAX_LEN {
            self.verts[slot] = None;
            self.vert_lens[slot] = 0;
        }
        self.elem = index_buf;
        self.elem_info = elem_info;
        self.prim_type = prim_type;
        self.flag = owns_flag | BatchFlag::INIT | BatchFlag::DIRTY;
        self.shader = None;
        self.procedural_vertices = -1;
        self.actions.push(BatchAction::Init { prim_type });
    }
    pub fn create_procedural(prim_type: PrimType, vertex_count: i32) -> Self {
        debug_assert!(vertex_count >= 0);
        let mut batch = Self::calloc();
        batch.prim_type = prim_type;
        batch.flag = BatchFlag::INIT | BatchFlag::DIRTY;
        batch.procedural_vertices = vertex_count;
        batch
    }
    pub fn copy_from(&mut self, src: &Batch) {
        self.clear();
        self.init_ex(PrimType::Points, src.verts[0], src.vert_lens[0],
                     src.elem, src.elem_info, BatchFlag::INVALID);
        self.prim_type = src.prim_type;
        for slot in 1..BATCH_VBO_MAX_LEN {
            self.verts[slot] = src.verts[slot];
            self.vert_lens[slot] = src.vert_lens[slot];
        }
        self.procedural_vertices = src.procedural_vertices;
    }
    pub fn clear(&mut self) {
        let discarded_index = self.flag.contains(BatchFlag::OWNS_INDEX);
        let mut discarded_vbos = Vec::new();
        if self.flag.contains(BatchFlag::OWNS_VBO_ANY) {
            for slot in 0..BATCH_VBO_MAX_LEN {
                if self.verts[slot].is_none() { break; }
                if self.flag.owns_vbo_at(slot) {
                    discarded_vbos.push(slot);
                }
            }
        }
        self.flag = BatchFlag::INVALID;
        self.procedural_vertices = -1;
        self.actions.push(BatchAction::Clear { discarded_vbos, discarded_index });
    }
    pub fn discard(&mut self) {
        self.clear();
        self.actions.push(BatchAction::Discard);
    }
    pub fn clear_safe(slot: &mut Option<Batch>) {
        if let Some(batch) = slot.as_mut() { batch.clear(); }
        *slot = None;
    }
    pub fn discard_safe(slot: &mut Option<Batch>) {
        if let Some(batch) = slot.as_mut() { batch.discard(); }
        *slot = None;
    }
    pub fn elembuf_set(&mut self, index_buf: IndexBufId,
                       elem_info: IndexInfo, own_ibo: bool) {
        self.flag = self.flag | BatchFlag::DIRTY;
        self.elem = Some(index_buf);
        self.elem_info = Some(elem_info);
        if own_ibo {
            self.flag = self.flag | BatchFlag::OWNS_INDEX;
        } else {
            self.flag = BatchFlag(self.flag.0 & !BatchFlag::OWNS_INDEX.0);
        }
        self.actions.push(BatchAction::ElemBufSet { own_ibo });
    }
    /// Add a vertex buffer in the first free slot; -1 when full.
    /// Slot 0 is only reused when it is already occupied upstream
    /// (the first buffer comes through init), mirrored here.
    pub fn vertbuf_add(&mut self, vertex_buf: VertBufId, vertex_len: u32,
                       own_vbo: bool) -> i32 {
        self.flag = self.flag | BatchFlag::DIRTY;
        for slot in 0..BATCH_VBO_MAX_LEN {
            if self.verts[slot].is_none() && self.verts[0].is_some() {
                self.verts[slot] = Some(vertex_buf);
                self.vert_lens[slot] = vertex_len;
                if own_vbo {
                    self.flag = BatchFlag(self.flag.0 | (1 << slot));
                } else {
                    self.flag = BatchFlag(self.flag.0 & !(1 << slot));
                }
                self.actions.push(BatchAction::VertBufAdd {
                    slot: slot as i32, own_vbo });
                return slot as i32;
            }
        }
        self.actions.push(BatchAction::VertBufAdd { slot: -1, own_vbo });
        -1
    }
    pub fn vertbuf_has(&self, vertex_buf: VertBufId) -> bool {
        self.verts.iter().any(|v| *v == Some(vertex_buf))
    }
    pub fn set_shader(&mut self, shader: ShaderId, is_polyline: bool) {
        self.shader = Some(shader);
        self.shader_is_polyline = is_polyline;
        self.actions.push(BatchAction::SetShader { shader });
    }
    pub fn vertex_count_get(&self) -> i32 {
        if self.procedural_vertices >= 0 {
            self.procedural_vertices
        } else if let Some(info) = self.elem_info {
            info.index_len as i32
        } else {
            self.vert_lens[0] as i32
        }
    }
    /// (vertex_count, vertex_first, base_index, instance_count).
    pub fn draw_parameter_get(&self) -> (i32, i32, i32, i32) {
        if self.procedural_vertices >= 0 {
            (self.procedural_vertices, 0, -1, 1)
        } else if let Some(info) = self.elem_info {
            (info.index_len as i32, info.index_start as i32,
             info.index_base as i32, 1)
        } else {
            (self.vert_lens[0] as i32, 0, -1, 1)
        }
    }
    /// Record SSBO attribute bindings for a shader interface mask.
    /// `attrs` describes (slot, stride, offset, component_len) tuples
    /// already resolved against the interface.
    pub fn bind_as_resources(&mut self, ssbo_attr_mask: u16,
                             attrs: &[(i32, u32, u32, i32)]) {
        if ssbo_attr_mask == 0 { return; }
        self.actions.push(BatchAction::BindAsResources { ssbo_attr_mask });
        for (slot, stride, offset, component_len) in attrs {
            debug_assert_eq!(stride % 4, 0);
            debug_assert_eq!(offset % 4, 0);
            self.actions.push(BatchAction::BindAttributeAsSsbo {
                slot: *slot,
                stride_words: (stride / 4) as i32,
                offset_words: (offset / 4) as i32,
                component_len: *component_len,
            });
        }
    }
    fn polyline_draw_workaround(&mut self, vertex_first: i32,
                                vertex_count: i32, instance_first: i32,
                                instance_count: i32) {
        if vertex_count == 0 { return; }
        debug_assert!(matches!(self.prim_type, PrimType::Lines
                               | PrimType::LineStrip | PrimType::LineLoop));
        self.actions.push(BatchAction::PolylineWorkaround {
            vertex_first, vertex_count });
        let range = draw_expanded_parameter_get(
            self.prim_type, PrimType::Tris, vertex_count, vertex_first, 2);
        self.actions.push(BatchAction::Draw {
            vertex_first: range.0, vertex_count: range.1,
            instance_first, instance_count });
    }
    pub fn draw(&mut self) {
        if self.shader_is_polyline {
            let count = self.vertex_count_get();
            self.polyline_draw_workaround(0, count, 0, 0);
        } else {
            self.draw_advanced(0, 0, 0, 0);
        }
    }
    pub fn draw_range(&mut self, vertex_first: i32, vertex_count: i32) {
        if self.shader_is_polyline {
            self.polyline_draw_workaround(vertex_first, vertex_count, 0, 0);
        } else {
            self.draw_advanced(vertex_first, vertex_count, 0, 0);
        }
    }
    pub fn draw_instance_range(&mut self, instance_first: i32,
                               instance_count: i32) {
        debug_assert!(!self.shader_is_polyline);
        self.draw_advanced(0, 0, instance_first, instance_count);
    }
    pub fn draw_advanced(&mut self, vertex_first: i32, mut vertex_count: i32,
                         instance_first: i32, mut instance_count: i32) {
        if vertex_count == 0 {
            vertex_count = self.vertex_count_get();
        }
        if instance_count == 0 { instance_count = 1; }
        if vertex_count == 0 || instance_count == 0 { return; }
        self.flag = BatchFlag(self.flag.0 & !BatchFlag::DIRTY.0);
        self.actions.push(BatchAction::Draw {
            vertex_first, vertex_count, instance_first, instance_count });
    }
    pub fn draw_indirect(&mut self, indirect_buf: StorageBufId, offset: i64) {
        self.actions.push(BatchAction::DrawIndirect { indirect_buf, offset });
    }
    pub fn multi_draw_indirect(&mut self, indirect_buf: StorageBufId,
                               count: i32, offset: i64, stride: i64) {
        self.actions.push(BatchAction::MultiDrawIndirect {
            indirect_buf, count, offset, stride });
    }
    pub fn program_set_builtin_with_config(&mut self, shader_id: u32,
                                           config: u32) {
        self.actions.push(BatchAction::ProgramSetBuiltin { shader_id, config });
    }
    pub fn program_set_builtin(&mut self, shader_id: u32) {
        self.program_set_builtin_with_config(shader_id, 0);
    }
    pub fn program_set_imm_shader(&mut self) {
        self.actions.push(BatchAction::ProgramSetImmShader);
    }
}

/// Expanded draw range (start, count) when each input primitive is
/// re-emitted as `output_primitive_count` output primitives.
pub fn draw_expanded_parameter_get(input_prim_type: PrimType,
                                   output_prim_type: PrimType,
                                   vertex_count: i32, vertex_first: i32,
                                   output_primitive_count: i32) -> (i32, i32) {
    let per_input = indices_per_primitive(input_prim_type);
    let per_output = indices_per_primitive(output_prim_type);
    debug_assert!(per_input != -1 && per_output != -1);
    if per_input <= 0 || per_output <= 0 { return (0, 0); }
    let prim_first = vertex_first / per_input;
    let prim_len = if input_prim_type == PrimType::LineStrip {
        vertex_count - 1
    } else {
        vertex_count / per_input
    };
    (
        prim_first * per_output * output_primitive_count,
        prim_len * per_output * output_primitive_count,
    )
}

/// Procedural batches the context hands out, by primitive kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProceduralBatchKind { Points, Lines, Triangles, TriangleStrips }
pub fn procedural_batch(kind: ProceduralBatchKind) -> Batch {
    let prim = match kind {
        ProceduralBatchKind::Points => PrimType::Points,
        ProceduralBatchKind::Lines => PrimType::Lines,
        ProceduralBatchKind::Triangles => PrimType::Tris,
        ProceduralBatchKind::TriangleStrips => PrimType::TriStrip,
    };
    Batch::create_procedural(prim, 0)
}

#[derive(Clone, Debug, Default)]
pub struct BatchModule {
    pub presets_initialized: bool,
}
impl BatchModule {
    pub fn init(&mut self) { self.presets_initialized = true; }
    pub fn exit(&mut self) { self.presets_initialized = false; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn batch_lifecycle() {
        let mut batch = Batch::create_ex(
            PrimType::Tris, Some(VertBufId(1)), 12,
            Some(IndexBufId(2)),
            Some(IndexInfo { index_len: 6, index_start: 3,
                             index_base: 0, is_32bit: false }),
            BatchFlag::OWNS_VBO | BatchFlag::OWNS_INDEX);
        assert_eq!(batch.draw_parameter_get(), (6, 3, 0, 1));
        assert_eq!(batch.vertbuf_add(VertBufId(3), 12, true), 1);
        assert!(batch.vertbuf_has(VertBufId(3)));
        batch.draw();
        assert!(matches!(batch.actions.last(),
            Some(BatchAction::Draw { vertex_count: 6, .. })));
        batch.clear();
        assert_eq!(batch.flag, BatchFlag::INVALID);
        assert_eq!(draw_expanded_parameter_get(
            PrimType::Lines, PrimType::Tris, 10, 0, 2), (0, 30));
        assert_eq!(draw_expanded_parameter_get(
            PrimType::LineStrip, PrimType::Tris, 11, 0, 2), (0, 60));
    }
}
