//! Rust mirror of Blender's `GPU_batch.hh`: the geometry batch — vertex
//! buffers, an optional index buffer and the shader they are drawn with,
//! bundled as one drawable entity for large reusable geometry where
//! immediate-mode drawing is inadequate.
//!
//! Backend batches (GL/Vulkan/Metal) subclass this upstream; here the
//! common state and every header-level operation are modelled over
//! stand-in buffer/shader handles, and each draw or bind the backend
//! would issue is recorded as a [`BatchAction`] in order. Ownership is
//! tracked with the same flag bits upstream uses, so clear/discard
//! semantics (owned buffers die with the batch, borrowed ones survive)
//! are preserved exactly.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_batch.hh";
pub const ORIGINAL_LINES: u32 = 439;
pub const STATUS: &str = "written";

/// Maximum vertex buffers a batch can hold.
pub const GPU_BATCH_VBO_MAX_LEN: usize = 16;
/// Vertex-array objects cached inline before dynamic allocation.
pub const GPU_BATCH_VAO_STATIC_LEN: usize = 3;
/// How many extra VAOs are allocated at a time once the static ones fill.
pub const GPU_BATCH_VAO_DYN_ALLOC_COUNT: usize = 16;

/// Batch state/ownership flags, bit-for-bit the upstream layout: one
/// ownership bit per vertex-buffer slot, then the index-buffer ownership
/// bit, then status bits well clear of both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GpuBatchFlag(pub u32);

impl GpuBatchFlag {
    /// Invalid default state; also "owns nothing".
    pub const INVALID: Self = Self(0);
    pub const OWNS_NONE: Self = Self::INVALID;
    /// Ownership of vertex buffer slot 0; slot `i` is this shifted by `i`.
    pub const OWNS_VBO: Self = Self(1 << 0);
    pub const OWNS_VBO_MAX: Self = Self(1 << (GPU_BATCH_VBO_MAX_LEN - 1));
    /// Any vertex-buffer ownership bit.
    pub const OWNS_VBO_ANY: Self = Self((1 << GPU_BATCH_VBO_MAX_LEN) - 1);
    /// Ownership of the index buffer.
    pub const OWNS_INDEX: Self = Self(1 << GPU_BATCH_VBO_MAX_LEN);
    /// Initialised: at least one vertex buffer is set. (Upstream aliases
    /// "building" onto this same bit.)
    pub const INIT: Self = Self(1 << 26);
    pub const BUILDING: Self = Self::INIT;
    /// Cached backend data (VAO/PSO) needs rebuilding.
    pub const DIRTY: Self = Self(1 << 27);

    pub const fn owns_vbo_slot(slot: usize) -> Self {
        Self(1 << slot)
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    pub fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }

    pub const fn is_initialised(self) -> bool {
        self.contains(Self::INIT)
    }

    pub const fn is_dirty(self) -> bool {
        self.contains(Self::DIRTY)
    }
}

impl std::ops::BitOr for GpuBatchFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitAnd for GpuBatchFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl std::ops::Not for GpuBatchFlag {
    type Output = Self;
    fn not(self) -> Self {
        Self(!self.0)
    }
}

/// Primitive topology a batch draws (`GPUPrimType` upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum GpuPrimType {
    #[default]
    Points = 0,
    Lines,
    Tris,
    LineStrip,
    LineLoop,
    TriStrip,
    TriFan,
    LinesAdj,
    TrisAdj,
    LineStripAdj,
    None,
}

impl GpuPrimType {
    /// Vertices per primitive for topologies with a fixed count; `None`
    /// for strip/fan/loop forms whose count depends on the run length.
    /// This is the divisor primitive expansion relies on.
    pub const fn indices_per_primitive(self) -> Option<i32> {
        match self {
            Self::Points => Some(1),
            Self::Lines | Self::LineStrip | Self::LineLoop => Some(2),
            Self::Tris | Self::TriStrip | Self::TriFan => Some(3),
            Self::LinesAdj | Self::LineStripAdj => Some(4),
            Self::TrisAdj => Some(6),
            Self::None => None,
        }
    }
}

/// Stand-in vertex buffer: identity plus the vertex count draws use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertBuf {
    pub id: u64,
    pub vertex_len: u32,
    /// True for instance-rate buffers (one element per instance).
    pub instance_rate: bool,
}

impl VertBuf {
    pub const fn new(id: u64, vertex_len: u32) -> Self {
        Self {
            id,
            vertex_len,
            instance_rate: false,
        }
    }
}

/// Stand-in index buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IndexBuf {
    pub id: u64,
    pub index_len: u32,
    /// Index of the first element, for sub-range draws.
    pub index_start: u32,
    /// Base vertex added to every index.
    pub base_index: i32,
}

impl IndexBuf {
    pub const fn new(id: u64, index_len: u32) -> Self {
        Self {
            id,
            index_len,
            index_start: 0,
            base_index: 0,
        }
    }
}

/// Stand-in shader handle. The batch's shader reference is deprecated
/// upstream (kept for uniform binding); it is modelled the same way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u64);

/// Built-in shader selector (`GPUBuiltinShader` stand-in).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuiltinShader(pub i32);

/// Built-in shader configuration (`GPUShaderConfig` stand-in).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShaderConfig(pub u32);

/// Specialisation constants state bound alongside a shader.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpecializationConstants {
    pub values: Vec<(String, u32)>,
}

/// A uniform value set through the deprecated batch uniform macros.
#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue {
    Int(i32),
    Bool(bool),
    Float(f32),
    Vec2([f32; 2]),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    Vec2Array(Vec<[f32; 2]>),
    Vec4Array(Vec<[f32; 4]>),
    Mat4([f32; 16]),
}

/// Backend effects a batch requests, recorded in issue order. Real
/// GL/Vulkan/Metal calls happen in the backend subclasses; this is the
/// exact sequence they would be asked to perform.
#[derive(Clone, Debug, PartialEq)]
pub enum BatchAction {
    DiscardVertBuf { id: u64 },
    DiscardIndexBuf { id: u64 },
    BindShader { shader: ShaderHandle },
    BindBuiltinShader {
        shader: BuiltinShader,
        config: Option<ShaderConfig>,
    },
    BindImmShader,
    SetUniform {
        shader: ShaderHandle,
        name: String,
        value: UniformValue,
    },
    BindUniformBuf {
        shader: ShaderHandle,
        name: String,
        ubo_id: u64,
    },
    BindTexture {
        shader: ShaderHandle,
        name: String,
        texture_id: u64,
    },
    /// Bind vertex/index buffers as shader resources (geometry frequency).
    BindAsResources { shader: ShaderHandle },
    Draw {
        vertex_first: i32,
        vertex_count: i32,
        index_first: i32,
        index_count: i32,
        instance_first: i32,
        instance_count: i32,
    },
    DrawIndirect {
        indirect_buf_id: u64,
        offset: i64,
    },
    MultiDrawIndirect {
        indirect_buf_id: u64,
        count: i32,
        offset: i64,
        stride: i64,
    },
}

/// The common, backend-independent part of a batch.
#[derive(Clone, Debug)]
pub struct Batch {
    /// Vertex buffer slots; slot 0 is required once initialised.
    pub verts: [Option<VertBuf>; GPU_BATCH_VBO_MAX_LEN],
    /// Index buffer, when the geometry is indexed.
    pub elem: Option<IndexBuf>,
    /// Vertices to draw for procedural draw calls; -1 otherwise.
    pub procedural_vertices: i32,
    pub flag: GpuBatchFlag,
    pub prim_type: GpuPrimType,
    /// Currently assigned shader (deprecated; uniform binding only).
    pub shader: Option<ShaderHandle>,
    pub actions: Vec<BatchAction>,
}

impl Default for Batch {
    fn default() -> Self {
        Self::calloc()
    }
}

impl Batch {
    /// `GPU_batch_calloc`: a cleared batch, not yet usable; pass it to
    /// [`Batch::init_ex`] before drawing.
    pub fn calloc() -> Self {
        Self {
            verts: [None; GPU_BATCH_VBO_MAX_LEN],
            elem: None,
            procedural_vertices: -1,
            flag: GpuBatchFlag::INVALID,
            prim_type: GpuPrimType::None,
            shader: None,
            actions: Vec::new(),
        }
    }

    /// `GPU_batch_create_ex`: create with explicit buffer ownership.
    pub fn create_ex(
        prim_type: GpuPrimType,
        vertex_buf: VertBuf,
        index_buf: Option<IndexBuf>,
        owns_flag: GpuBatchFlag,
    ) -> Self {
        let mut batch = Self::calloc();
        batch.init_ex(prim_type, vertex_buf, index_buf, owns_flag);
        batch
    }

    /// `GPU_batch_create`: create without buffer ownership.
    pub fn create(
        prim_type: GpuPrimType,
        vertex_buf: VertBuf,
        index_buf: Option<IndexBuf>,
    ) -> Self {
        Self::create_ex(prim_type, vertex_buf, index_buf, GpuBatchFlag::OWNS_NONE)
    }

    /// `GPU_batch_create_procedural`: no vertex data, fixed vertex count.
    pub fn create_procedural(prim_type: GpuPrimType, vertex_count: i32) -> Self {
        let mut batch = Self::calloc();
        batch.prim_type = prim_type;
        batch.procedural_vertices = vertex_count;
        batch.flag.insert(GpuBatchFlag::INIT);
        batch
    }

    /// `GPU_batch_init_ex`: initialise a cleared batch.
    pub fn init_ex(
        &mut self,
        prim_type: GpuPrimType,
        vertex_buf: VertBuf,
        index_buf: Option<IndexBuf>,
        owns_flag: GpuBatchFlag,
    ) {
        self.prim_type = prim_type;
        self.verts[0] = Some(vertex_buf);
        self.elem = index_buf;
        self.procedural_vertices = -1;
        self.flag = owns_flag | GpuBatchFlag::INIT | GpuBatchFlag::DIRTY;
    }

    /// `GPU_batch_init`: initialise without buffer ownership.
    pub fn init(
        &mut self,
        prim_type: GpuPrimType,
        vertex_buf: VertBuf,
        index_buf: Option<IndexBuf>,
    ) {
        self.init_ex(prim_type, vertex_buf, index_buf, GpuBatchFlag::OWNS_NONE);
    }

    /// `GPU_batch_copy` (deprecated upstream): share the source's buffers
    /// and state. Ownership is *not* transferred — the known footgun the
    /// deprecation warns about — so the copy owns nothing.
    pub fn copy_from(&mut self, src: &Batch) {
        self.verts = src.verts;
        self.elem = src.elem;
        self.procedural_vertices = src.procedural_vertices;
        self.prim_type = src.prim_type;
        self.shader = src.shader;
        self.flag = (src.flag & !GpuBatchFlag::OWNS_VBO_ANY)
            & !GpuBatchFlag::OWNS_INDEX
            | GpuBatchFlag::DIRTY;
    }

    fn discard_owned(&mut self) {
        for (slot, vert) in self.verts.iter().enumerate() {
            if let Some(buf) = vert {
                if self.flag.contains(GpuBatchFlag::owns_vbo_slot(slot)) {
                    self.actions.push(BatchAction::DiscardVertBuf { id: buf.id });
                }
            }
        }
        if let Some(elem) = self.elem {
            if self.flag.contains(GpuBatchFlag::OWNS_INDEX) {
                self.actions
                    .push(BatchAction::DiscardIndexBuf { id: elem.id });
            }
        }
    }

    /// `GPU_batch_clear`: drop owned buffers and return to the cleared
    /// state, ready for re-initialisation. The batch itself survives.
    pub fn clear(&mut self) {
        self.discard_owned();
        self.verts = [None; GPU_BATCH_VBO_MAX_LEN];
        self.elem = None;
        self.procedural_vertices = -1;
        self.flag = GpuBatchFlag::INVALID;
        self.prim_type = GpuPrimType::None;
        self.shader = None;
    }

    /// `GPU_batch_zero`: zero the state without discarding anything.
    pub fn zero(&mut self) {
        self.verts = [None; GPU_BATCH_VBO_MAX_LEN];
        self.elem = None;
        self.procedural_vertices = -1;
        self.flag = GpuBatchFlag::INVALID;
        self.prim_type = GpuPrimType::None;
        self.shader = None;
    }

    /// `GPU_batch_discard`: clear, then the batch is gone. Returns the
    /// recorded actions so the caller can inspect the teardown.
    pub fn discard(mut self) -> Vec<BatchAction> {
        self.clear();
        self.actions
    }

    /// `GPU_batch_vertbuf_add`: append a vertex buffer; returns its slot,
    /// or `None` when all slots are full.
    pub fn vertbuf_add(&mut self, vertex_buf: VertBuf, own_vbo: bool) -> Option<usize> {
        let slot = self.verts.iter().position(|v| v.is_none())?;
        self.verts[slot] = Some(vertex_buf);
        if own_vbo {
            self.flag.insert(GpuBatchFlag::owns_vbo_slot(slot));
        }
        self.flag.insert(GpuBatchFlag::INIT | GpuBatchFlag::DIRTY);
        Some(slot)
    }

    /// `GPU_batch_elembuf_set`: replace the index buffer, discarding the
    /// previous one if it was owned.
    pub fn elembuf_set(&mut self, index_buf: Option<IndexBuf>, own_ibo: bool) {
        if let Some(old) = self.elem {
            if self.flag.contains(GpuBatchFlag::OWNS_INDEX) {
                self.actions
                    .push(BatchAction::DiscardIndexBuf { id: old.id });
            }
        }
        self.elem = index_buf;
        self.flag.remove(GpuBatchFlag::OWNS_INDEX);
        if own_ibo && index_buf.is_some() {
            self.flag.insert(GpuBatchFlag::OWNS_INDEX);
        }
        self.flag.insert(GpuBatchFlag::DIRTY);
    }

    /// `GPU_batch_vertbuf_has`: search the non-instance-rate slots.
    pub fn vertbuf_has(&self, vertex_buf_id: u64) -> bool {
        self.verts
            .iter()
            .flatten()
            .any(|buf| !buf.instance_rate && buf.id == vertex_buf_id)
    }

    pub fn verts(&self, index: usize) -> Option<VertBuf> {
        self.verts.get(index).copied().flatten()
    }

    pub fn elem(&self) -> Option<IndexBuf> {
        self.elem
    }

    /// Vertices a draw covers: index count when indexed, else the first
    /// vertex buffer's length, else the procedural count.
    pub fn vertex_count_get(&self) -> u32 {
        if let Some(elem) = self.elem {
            return elem.index_len;
        }
        if let Some(first) = self.verts[0] {
            return first.vertex_len;
        }
        self.procedural_vertices.max(0) as u32
    }

    /// Instance count from instance-rate buffers; 1 when there are none.
    fn instance_count_get(&self) -> i32 {
        self.verts
            .iter()
            .flatten()
            .filter(|buf| buf.instance_rate)
            .map(|buf| buf.vertex_len as i32)
            .min()
            .unwrap_or(1)
    }

    // -- Shader binding & uniforms (deprecated section upstream) --------

    /// `GPU_batch_set_shader`.
    pub fn set_shader(
        &mut self,
        shader: ShaderHandle,
        _constants: Option<&SpecializationConstants>,
    ) {
        self.shader = Some(shader);
        self.actions.push(BatchAction::BindShader { shader });
    }

    /// `GPU_batch_program_set_builtin`.
    pub fn program_set_builtin(&mut self, shader_id: BuiltinShader) {
        self.actions.push(BatchAction::BindBuiltinShader {
            shader: shader_id,
            config: None,
        });
    }

    /// `GPU_batch_program_set_builtin_with_config`.
    pub fn program_set_builtin_with_config(
        &mut self,
        shader_id: BuiltinShader,
        config: ShaderConfig,
    ) {
        self.actions.push(BatchAction::BindBuiltinShader {
            shader: shader_id,
            config: Some(config),
        });
    }

    /// `GPU_batch_program_set_imm_shader`: bind the immediate-mode
    /// program. Upstream warns not to draw before unbinding IMM.
    pub fn program_set_imm_shader(&mut self) {
        self.actions.push(BatchAction::BindImmShader);
    }

    /// The `GPU_batch_uniform_*` macro family: set a uniform on the
    /// batch's currently bound shader. No shader bound, no action.
    pub fn uniform_set(&mut self, name: &str, value: UniformValue) {
        if let Some(shader) = self.shader {
            self.actions.push(BatchAction::SetUniform {
                shader,
                name: name.to_string(),
                value,
            });
        }
    }

    pub fn uniform_1i(&mut self, name: &str, x: i32) {
        self.uniform_set(name, UniformValue::Int(x));
    }
    pub fn uniform_1b(&mut self, name: &str, x: bool) {
        self.uniform_set(name, UniformValue::Bool(x));
    }
    pub fn uniform_1f(&mut self, name: &str, x: f32) {
        self.uniform_set(name, UniformValue::Float(x));
    }
    pub fn uniform_2f(&mut self, name: &str, x: f32, y: f32) {
        self.uniform_set(name, UniformValue::Vec2([x, y]));
    }
    pub fn uniform_3f(&mut self, name: &str, x: f32, y: f32, z: f32) {
        self.uniform_set(name, UniformValue::Vec3([x, y, z]));
    }
    pub fn uniform_4f(&mut self, name: &str, x: f32, y: f32, z: f32, w: f32) {
        self.uniform_set(name, UniformValue::Vec4([x, y, z, w]));
    }
    pub fn uniform_2fv(&mut self, name: &str, val: [f32; 2]) {
        self.uniform_set(name, UniformValue::Vec2(val));
    }
    pub fn uniform_3fv(&mut self, name: &str, val: [f32; 3]) {
        self.uniform_set(name, UniformValue::Vec3(val));
    }
    pub fn uniform_4fv(&mut self, name: &str, val: [f32; 4]) {
        self.uniform_set(name, UniformValue::Vec4(val));
    }
    pub fn uniform_2fv_array(&mut self, name: &str, val: &[[f32; 2]]) {
        self.uniform_set(name, UniformValue::Vec2Array(val.to_vec()));
    }
    pub fn uniform_4fv_array(&mut self, name: &str, val: &[[f32; 4]]) {
        self.uniform_set(name, UniformValue::Vec4Array(val.to_vec()));
    }
    pub fn uniform_mat4(&mut self, name: &str, val: [f32; 16]) {
        self.uniform_set(name, UniformValue::Mat4(val));
    }

    /// `GPU_batch_uniformbuf_bind`.
    pub fn uniformbuf_bind(&mut self, name: &str, ubo_id: u64) {
        if let Some(shader) = self.shader {
            self.actions.push(BatchAction::BindUniformBuf {
                shader,
                name: name.to_string(),
                ubo_id,
            });
        }
    }

    /// `GPU_batch_texture_bind`.
    pub fn texture_bind(&mut self, name: &str, texture_id: u64) {
        if let Some(shader) = self.shader {
            self.actions.push(BatchAction::BindTexture {
                shader,
                name: name.to_string(),
                texture_id,
            });
        }
    }

    /// `GPU_batch_bind_as_resources`: expose vertex/index buffers to the
    /// shader as storage resources.
    pub fn bind_as_resources(
        &mut self,
        shader: ShaderHandle,
        _constants: Option<&SpecializationConstants>,
    ) {
        self.actions.push(BatchAction::BindAsResources { shader });
    }

    // -- Drawing --------------------------------------------------------

    /// `GPU_batch_draw`: full-range draw, shader ensured bound.
    pub fn draw(&mut self) {
        if let Some(shader) = self.shader {
            self.actions.push(BatchAction::BindShader { shader });
        }
        self.draw_advanced(0, 0, 0, 0);
    }

    /// `GPU_batch_draw_range`: vertex sub-range; count 0 means "to end".
    pub fn draw_range(&mut self, vertex_first: i32, vertex_count: i32) {
        if let Some(shader) = self.shader {
            self.actions.push(BatchAction::BindShader { shader });
        }
        self.draw_advanced(vertex_first, vertex_count, 0, 0);
    }

    /// `GPU_batch_draw_instance_range`: instance sub-range; count 0
    /// means the default instance count.
    pub fn draw_instance_range(&mut self, instance_first: i32, instance_count: i32) {
        if let Some(shader) = self.shader {
            self.actions.push(BatchAction::BindShader { shader });
        }
        self.draw_advanced(0, 0, instance_first, instance_count);
    }

    /// `GPU_batch_draw_advanced`: the raw draw. Does not bind the shader
    /// or matrices. Zero counts resolve to the batch's full extents.
    pub fn draw_advanced(
        &mut self,
        vertex_first: i32,
        vertex_count: i32,
        instance_first: i32,
        instance_count: i32,
    ) {
        let params = self.draw_parameter_get();
        let resolved_vertices = if vertex_count == 0 {
            params.vertex_count - vertex_first
        } else {
            vertex_count
        };
        let resolved_instances = if instance_count == 0 {
            params.instance_count - instance_first
        } else {
            instance_count
        };
        let (index_first, index_count) = match self.elem {
            Some(elem) => (
                elem.index_start as i32 + vertex_first,
                resolved_vertices,
            ),
            None => (0, 0),
        };
        self.flag.remove(GpuBatchFlag::DIRTY);
        self.actions.push(BatchAction::Draw {
            vertex_first: params.vertex_first + vertex_first,
            vertex_count: resolved_vertices,
            index_first,
            index_count,
            instance_first,
            instance_count: resolved_instances,
        });
    }

    /// `GPU_batch_draw_indirect`: one draw whose arguments come from a
    /// storage buffer at `offset` (must be synced beforehand upstream).
    pub fn draw_indirect(&mut self, indirect_buf_id: u64, offset: i64) {
        self.actions.push(BatchAction::DrawIndirect {
            indirect_buf_id,
            offset,
        });
    }

    /// `GPU_batch_multi_draw_indirect`: `count` indirect draws spaced
    /// `stride` bytes apart in the argument buffer.
    pub fn multi_draw_indirect(
        &mut self,
        indirect_buf_id: u64,
        count: i32,
        offset: i64,
        stride: i64,
    ) {
        self.actions.push(BatchAction::MultiDrawIndirect {
            indirect_buf_id,
            count,
            offset,
            stride,
        });
    }

    /// `GPU_batch_draw_parameter_get`.
    pub fn draw_parameter_get(&self) -> DrawParameters {
        match self.elem {
            Some(elem) => DrawParameters {
                vertex_count: elem.index_len as i32,
                vertex_first: elem.index_start as i32,
                base_index: elem.base_index,
                instance_count: self.instance_count_get(),
            },
            None => DrawParameters {
                vertex_count: self.vertex_count_get() as i32,
                vertex_first: 0,
                base_index: -1,
                instance_count: self.instance_count_get(),
            },
        }
    }
}

/// Result of `GPU_batch_draw_parameter_get`; `base_index` is -1 when the
/// batch has no index buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawParameters {
    pub vertex_count: i32,
    pub vertex_first: i32,
    pub base_index: i32,
    pub instance_count: i32,
}

/// A half-open integer range (`IndexRange` upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange {
    pub start: i32,
    pub size: i32,
}

impl IndexRange {
    pub const fn new(start: i32, size: i32) -> Self {
        Self { start, size }
    }
    pub const fn end(self) -> i32 {
        self.start + self.size
    }
}

/// `GPU_batch_draw_expanded_parameter_get`: vertex range for a draw where
/// each input primitive expands into `output_primitive_count` output
/// primitives (geometry-shader-style expansion done procedurally).
/// Line strips are the special case: a strip of N vertices is N-1
/// primitives, not N/2.
pub fn batch_draw_expanded_parameter_get(
    input_prim_type: GpuPrimType,
    output_prim_type: GpuPrimType,
    vertex_count: i32,
    vertex_first: i32,
    output_primitive_count: i32,
) -> IndexRange {
    let vert_per_input = input_prim_type
        .indices_per_primitive()
        .expect("primitive expansion needs a fixed vertices-per-primitive count");
    let vert_per_output = output_prim_type
        .indices_per_primitive()
        .expect("primitive expansion needs a fixed vertices-per-primitive count");
    let prim_first = vertex_first / vert_per_input;
    let prim_len = if input_prim_type == GpuPrimType::LineStrip {
        (vertex_count - 1).max(0)
    } else {
        vertex_count / vert_per_input
    };
    IndexRange::new(
        prim_first * vert_per_output * output_primitive_count,
        prim_len * vert_per_output * output_primitive_count,
    )
}

/// Which procedural dummy batch is requested. These carry no vertex data
/// and exist so a draw call can be issued for shader-generated geometry;
/// upstream each is valid only for the current context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProceduralKind {
    Points,
    Lines,
    Triangles,
    TriangleStrips,
}

impl ProceduralKind {
    pub const fn prim_type(self) -> GpuPrimType {
        match self {
            Self::Points => GpuPrimType::Points,
            Self::Lines => GpuPrimType::Lines,
            Self::Triangles => GpuPrimType::Tris,
            Self::TriangleStrips => GpuPrimType::TriStrip,
        }
    }
}

/// Per-context procedural batches plus module init/exit state
/// (`gpu_batch_init` / `gpu_batch_exit` and the `*_procedural_*_get`
/// family).
#[derive(Debug, Default)]
pub struct BatchModule {
    initialised: bool,
    procedural: Vec<(ProceduralKind, Batch)>,
}

impl BatchModule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn init(&mut self) {
        self.initialised = true;
    }

    pub fn exit(&mut self) {
        self.procedural.clear();
        self.initialised = false;
    }

    pub fn is_initialised(&self) -> bool {
        self.initialised
    }

    /// The shared procedural batch for `kind`, created on first use.
    pub fn procedural_batch(&mut self, kind: ProceduralKind) -> &mut Batch {
        if let Some(index) = self.procedural.iter().position(|(k, _)| *k == kind) {
            return &mut self.procedural[index].1;
        }
        // Procedural batches start with no fixed vertex count; the draw
        // range supplies it.
        let batch = Batch::create_procedural(kind.prim_type(), 0);
        self.procedural.push((kind, batch));
        let last = self.procedural.len() - 1;
        &mut self.procedural[last].1
    }

    pub fn procedural_points_get(&mut self) -> &mut Batch {
        self.procedural_batch(ProceduralKind::Points)
    }
    pub fn procedural_lines_get(&mut self) -> &mut Batch {
        self.procedural_batch(ProceduralKind::Lines)
    }
    pub fn procedural_triangles_get(&mut self) -> &mut Batch {
        self.procedural_batch(ProceduralKind::Triangles)
    }
    pub fn procedural_triangle_strips_get(&mut self) -> &mut Batch {
        self.procedural_batch(ProceduralKind::TriangleStrips)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri_batch() -> Batch {
        Batch::create(
            GpuPrimType::Tris,
            VertBuf::new(1, 300),
            Some(IndexBuf::new(2, 900)),
        )
    }

    #[test]
    fn flag_layout_keeps_status_clear_of_ownership() {
        assert!(GpuBatchFlag::OWNS_INDEX.0 < GpuBatchFlag::INIT.0);
        assert_eq!(GpuBatchFlag::OWNS_VBO_ANY.0, 0xffff);
        assert_eq!(GpuBatchFlag::BUILDING, GpuBatchFlag::INIT);
    }

    #[test]
    fn vertex_count_prefers_index_buffer() {
        assert_eq!(tri_batch().vertex_count_get(), 900);
        let plain = Batch::create(GpuPrimType::Lines, VertBuf::new(1, 42), None);
        assert_eq!(plain.vertex_count_get(), 42);
        let procedural = Batch::create_procedural(GpuPrimType::Points, 7);
        assert_eq!(procedural.vertex_count_get(), 7);
    }

    #[test]
    fn clear_discards_only_owned_buffers() {
        let mut batch = Batch::create_ex(
            GpuPrimType::Tris,
            VertBuf::new(1, 10),
            Some(IndexBuf::new(2, 30)),
            GpuBatchFlag::owns_vbo_slot(0),
        );
        batch.vertbuf_add(VertBuf::new(3, 10), true);
        batch.clear();
        assert_eq!(
            batch.actions,
            vec![
                BatchAction::DiscardVertBuf { id: 1 },
                BatchAction::DiscardVertBuf { id: 3 },
            ]
        );
        assert!(!batch.flag.is_initialised());
    }

    #[test]
    fn replacing_owned_index_buffer_discards_it() {
        let mut batch = Batch::create_ex(
            GpuPrimType::Tris,
            VertBuf::new(1, 10),
            Some(IndexBuf::new(2, 30)),
            GpuBatchFlag::OWNS_INDEX,
        );
        batch.elembuf_set(Some(IndexBuf::new(4, 12)), false);
        assert_eq!(
            batch.actions,
            vec![BatchAction::DiscardIndexBuf { id: 2 }]
        );
        assert!(!batch.flag.contains(GpuBatchFlag::OWNS_INDEX));
    }

    #[test]
    fn vertbuf_add_fills_slots_then_reports_full() {
        let mut batch = Batch::calloc();
        for i in 0..GPU_BATCH_VBO_MAX_LEN {
            assert_eq!(
                batch.vertbuf_add(VertBuf::new(i as u64, 1), false),
                Some(i)
            );
        }
        assert_eq!(batch.vertbuf_add(VertBuf::new(99, 1), false), None);
        assert!(batch.vertbuf_has(3));
        assert!(!batch.vertbuf_has(99));
    }

    #[test]
    fn draw_resolves_zero_counts_to_full_extents() {
        let mut batch = tri_batch();
        batch.set_shader(ShaderHandle(5), None);
        batch.draw();
        assert_eq!(
            batch.actions.last(),
            Some(&BatchAction::Draw {
                vertex_first: 0,
                vertex_count: 900,
                index_first: 0,
                index_count: 900,
                instance_first: 0,
                instance_count: 1,
            })
        );
    }

    #[test]
    fn draw_parameters_report_base_index() {
        let params = tri_batch().draw_parameter_get();
        assert_eq!(params.base_index, 0);
        let plain = Batch::create(GpuPrimType::Tris, VertBuf::new(1, 9), None);
        assert_eq!(plain.draw_parameter_get().base_index, -1);
    }

    #[test]
    fn expanded_range_scales_by_output_primitives() {
        // 10 lines -> 2 triangles each: 10 * 3 * 2 = 60 vertices.
        let range = batch_draw_expanded_parameter_get(
            GpuPrimType::Lines,
            GpuPrimType::Tris,
            20,
            0,
            2,
        );
        assert_eq!(range, IndexRange::new(0, 60));
        // Line strip of 11 vertices is 10 primitives.
        let strip = batch_draw_expanded_parameter_get(
            GpuPrimType::LineStrip,
            GpuPrimType::Tris,
            11,
            0,
            2,
        );
        assert_eq!(strip, IndexRange::new(0, 60));
    }

    #[test]
    fn uniforms_need_a_bound_shader() {
        let mut batch = tri_batch();
        batch.uniform_1f("alpha", 0.5);
        assert!(batch.actions.is_empty());
        batch.set_shader(ShaderHandle(5), None);
        batch.uniform_1f("alpha", 0.5);
        assert!(matches!(
            batch.actions.last(),
            Some(BatchAction::SetUniform { .. })
        ));
    }

    #[test]
    fn procedural_batches_are_cached_per_kind() {
        let mut module = BatchModule::new();
        module.init();
        module.procedural_triangles_get().procedural_vertices = 3;
        assert_eq!(module.procedural_triangles_get().procedural_vertices, 3);
        assert_eq!(
            module.procedural_points_get().prim_type,
            GpuPrimType::Points
        );
        module.exit();
        assert!(!module.is_initialised());
    }
}
