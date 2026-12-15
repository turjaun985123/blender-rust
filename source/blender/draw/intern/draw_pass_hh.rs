//! Rust port of the draw pass command-recording API.
//!
//! A pass records headers plus commands; sub-passes are nested
//! records sharing the parent's shader state at creation. Submission
//! walks headers in order and emits operations into a recording
//! state instead of issuing GPU calls. Named resource binds resolve
//! slots through the bound shader's interface record.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_pass.hh";
pub const ORIGINAL_LINES: u32 = 1681;
pub const STATUS: &str =
    "written-partial: multi-draw command-buffer batching/culling and material texture acquisition are recorded, not executed";

use std::collections::HashMap;
use std::marker::PhantomData;

pub type DrwState = u32;
pub const DRW_STATE_CLIP_PLANES: DrwState = 1 << 29;
pub const DRW_STATE_PROGRAM_POINT_SIZE: DrwState = 1 << 31;

pub const GPU_COLOR_BIT: u8 = 1 << 0;
pub const GPU_DEPTH_BIT: u8 = 1 << 1;
pub const GPU_STENCIL_BIT: u8 = 1 << 2;
pub const GPU_NODE_TREE_UBO_SLOT: i32 = 0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum GpuAttachmentState {
    #[default]
    Ignore = 0,
    Write = 1,
    Read = 2,
}

pub type GpuBarrier = u32;
pub const GPU_BARRIER_FRAMEBUFFER: GpuBarrier = 1 << 0;
pub const GPU_BARRIER_SHADER_IMAGE_ACCESS: GpuBarrier = 1 << 1;
pub const GPU_BARRIER_TEXTURE_FETCH: GpuBarrier = 1 << 2;
pub const GPU_BARRIER_TEXTURE_UPDATE: GpuBarrier = 1 << 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum GpuPrimType {
    #[default]
    Points = 0,
    Lines = 1,
    Tris = 2,
    LineStrip = 3,
    LineLoop = 4,
    TriStrip = 5,
    TriFan = 6,
    LinesAdj = 7,
    TrisAdj = 8,
    LineStripAdj = 9,
    None = 10,
}

/// Resource handle; the top bit marks inverted handedness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceId {
    pub raw: u32,
}

impl ResourceId {
    pub fn new(index: u32, inverted_handedness: bool) -> Self {
        Self { raw: index | if inverted_handedness { 0x8000_0000 } else { 0 } }
    }
    pub fn has_inverted_handedness(&self) -> bool {
        self.raw & 0x8000_0000 != 0
    }
    pub fn index(&self) -> u32 {
        self.raw & 0x7FFF_FFFF
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceIdRange {
    pub first: ResourceId,
    pub count: u32,
}

impl Default for ResourceIdRange {
    fn default() -> Self {
        Self { first: ResourceId { raw: 0 }, count: 1 }
    }
}

impl ResourceIdRange {
    pub fn single(id: ResourceId) -> Self {
        Self { first: id, count: 1 }
    }
    pub fn new(first: ResourceId, count: u32) -> Self {
        Self { first, count }
    }
    pub fn has_inverted_handedness(&self) -> bool {
        self.first.has_inverted_handedness()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: u64,
    pub has_elements: bool,
    pub prim_type: GpuPrimType,
}

impl Batch {
    pub fn new(id: u64) -> Self {
        Self { id, has_elements: true, prim_type: GpuPrimType::Tris }
    }
    pub fn procedural(prim_type: GpuPrimType) -> Self {
        Self { id: 0x9000 + prim_type as u64, has_elements: true, prim_type }
    }
}

/// Shader record with the interface slots named binds resolve through.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shader {
    pub id: u64,
    pub name: String,
    pub sampler_bindings: HashMap<String, i32>,
    pub ssbo_bindings: HashMap<String, i32>,
    pub ubo_bindings: HashMap<String, i32>,
    pub tlas_bindings: HashMap<String, i32>,
    pub uniform_locations: HashMap<String, i32>,
    pub constant_locations: HashMap<String, i32>,
}

impl Shader {
    pub fn new(id: u64, name: &str) -> Self {
        Self { id, name: name.to_string(), ..Default::default() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SamplerState {
    pub filtering: u32,
    pub internal: bool,
}

impl SamplerState {
    pub fn internal_sampler() -> Self {
        Self { filtering: 0, internal: true }
    }
}

pub const GPU_SAMPLER_FILTERING_ANISOTROPIC_MASK: u32 = (2 << 2) | (3 << 2) | (4 << 2) | (5 << 2);
pub const GPU_SAMPLER_FILTERING_ANISOTROPIC_ENABLE: u32 = GPU_SAMPLER_FILTERING_ANISOTROPIC_MASK;

/// Command kinds in upstream `command::Type` order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CommandType {
    #[default]
    None = 0,
    Barrier,
    Clear,
    ClearMulti,
    Dispatch,
    DispatchIndirect,
    Draw,
    DrawIndirect,
    FramebufferBind,
    PushConstant,
    SpecializeConstant,
    ResourceBind,
    ShaderBind,
    SubPassTransition,
    StateSet,
    StencilSet,
    TextureCopy,
    SubPass,
    DrawMulti,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub command_type: CommandType,
    pub index: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind {
    Sampler,
    BufferSampler,
    Image,
    UniformBuf,
    StorageBuf,
    UniformAsStorageBuf,
    VertexAsStorageBuf,
    IndexAsStorageBuf,
    TopLevelAs,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConstantValue {
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Float4([f32; 4]),
    Int(i32),
    Int2([i32; 2]),
    Int3([i32; 3]),
    Int4([i32; 4]),
    UInt(u32),
    Bool(bool),
    FloatArray(Vec<f32>),
    IntArray(Vec<i32>),
    UIntArray(Vec<u32>),
    BoolArray(Vec<bool>),
    Float4x4([[f32; 4]; 4]),
}

impl ConstantValue {
    pub fn comp_len(&self) -> usize {
        match self {
            Self::Float(_) | Self::Int(_) | Self::UInt(_) | Self::Bool(_) => 1,
            Self::Float2(_) | Self::Int2(_) => 2,
            Self::Float3(_) | Self::Int3(_) => 3,
            Self::Float4(_) | Self::Int4(_) => 4,
            Self::FloatArray(v) => v.len(),
            Self::IntArray(v) => v.len(),
            Self::UIntArray(v) => v.len(),
            Self::BoolArray(v) => v.len(),
            Self::Float4x4(_) => 16,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    None,
    Barrier { barrier: GpuBarrier },
    Clear { planes: u8, stencil: u8, depth: f32, color: [f32; 4] },
    ClearMulti { colors: Vec<[f64; 4]> },
    Dispatch { groups: [i32; 3] },
    DispatchIndirect { buffer_id: u64 },
    Draw {
        batch: Batch,
        instance_len: u32,
        vertex_len: u32,
        vertex_first: u32,
        res_id: ResourceIdRange,
        custom_id: u32,
        expand_prim: GpuPrimType,
        expand_len: u32,
    },
    DrawIndirect { batch: Batch, buffer_id: u64, res_id: ResourceId },
    FramebufferBind { framebuffer_id: Option<u64>, is_ref: bool },
    PushConstant { location: i32, name: String, value: ConstantValue },
    SpecializeConstant { shader_id: u64, location: i32, name: String, value: ConstantValue },
    ResourceBind {
        kind: ResourceKind,
        slot: i32,
        resource_id: u64,
        is_ref: bool,
        sampler: SamplerState,
    },
    ShaderBind { shader: Option<Shader> },
    SubPassTransition { depth: u8, colors: [u8; 8] },
    StateSet { state: DrwState, clip_plane_count: i32 },
    StencilSet { write_mask: u8, compare_mask: u8, reference: u8 },
    TextureCopy { src_id: u64, dst_id: u64, src_is_ref: bool, dst_is_ref: bool },
}

impl Command {
    pub fn command_type(&self) -> CommandType {
        match self {
            Self::None => CommandType::None,
            Self::Barrier { .. } => CommandType::Barrier,
            Self::Clear { .. } => CommandType::Clear,
            Self::ClearMulti { .. } => CommandType::ClearMulti,
            Self::Dispatch { .. } => CommandType::Dispatch,
            Self::DispatchIndirect { .. } => CommandType::DispatchIndirect,
            Self::Draw { .. } => CommandType::Draw,
            Self::DrawIndirect { .. } => CommandType::DrawIndirect,
            Self::FramebufferBind { .. } => CommandType::FramebufferBind,
            Self::PushConstant { .. } => CommandType::PushConstant,
            Self::SpecializeConstant { .. } => CommandType::SpecializeConstant,
            Self::ResourceBind { .. } => CommandType::ResourceBind,
            Self::ShaderBind { .. } => CommandType::ShaderBind,
            Self::SubPassTransition { .. } => CommandType::SubPassTransition,
            Self::StateSet { .. } => CommandType::StateSet,
            Self::StencilSet { .. } => CommandType::StencilSet,
            Self::TextureCopy { .. } => CommandType::TextureCopy,
        }
    }

    fn serialize(&self) -> String {
        match self {
            Self::None => "None".into(),
            Self::Barrier { barrier } => format!("Barrier({barrier:#x})"),
            Self::Clear { planes, stencil, depth, color } => {
                format!("Clear(planes={planes}, color={color:?}, depth={depth}, stencil={stencil})")
            }
            Self::ClearMulti { colors } => format!("ClearMulti({} colors)", colors.len()),
            Self::Dispatch { groups } => format!("Dispatch({groups:?})"),
            Self::DispatchIndirect { buffer_id } => format!("DispatchIndirect(buf={buffer_id})"),
            Self::Draw { batch, instance_len, vertex_len, res_id, custom_id, .. } => format!(
                "Draw(batch={}, instances={instance_len}, vertices={vertex_len}, res={}, custom={custom_id})",
                batch.id, res_id.first.raw
            ),
            Self::DrawIndirect { batch, buffer_id, res_id } => {
                format!("DrawIndirect(batch={}, buf={buffer_id}, res={})", batch.id, res_id.raw)
            }
            Self::FramebufferBind { framebuffer_id, .. } => {
                format!("FramebufferBind({framebuffer_id:?})")
            }
            Self::PushConstant { name, location, .. } => {
                format!("PushConstant({name}@{location})")
            }
            Self::SpecializeConstant { name, location, .. } => {
                format!("SpecializeConstant({name}@{location})")
            }
            Self::ResourceBind { kind, slot, resource_id, .. } => {
                format!("ResourceBind({kind:?} slot={slot} id={resource_id})")
            }
            Self::ShaderBind { shader } => match shader {
                Some(shader) => format!("ShaderBind({})", shader.name),
                None => "ShaderBind(None)".into(),
            },
            Self::SubPassTransition { depth, colors } => {
                format!("SubPassTransition(depth={depth}, colors={colors:?})")
            }
            Self::StateSet { state, clip_plane_count } => {
                format!("StateSet({state:#x}, clip_planes={clip_plane_count})")
            }
            Self::StencilSet { write_mask, compare_mask, reference } => format!(
                "StencilSet(write={write_mask:#x}, compare={compare_mask:#x}, ref={reference})"
            ),
            Self::TextureCopy { src_id, dst_id, .. } => {
                format!("TextureCopy({src_id} -> {dst_id})")
            }
        }
    }
}

/// Block-allocated vector whose elements never move: blocks of
/// `BLOCK_SIZE` are appended, existing elements stay put.
#[derive(Clone, Debug)]
pub struct SubPassVector<T, const BLOCK_SIZE: usize = 16> {
    blocks: Vec<Vec<T>>,
    len: usize,
}

impl<T, const BLOCK_SIZE: usize> Default for SubPassVector<T, BLOCK_SIZE> {
    fn default() -> Self {
        Self { blocks: Vec::new(), len: 0 }
    }
}

impl<T, const BLOCK_SIZE: usize> SubPassVector<T, BLOCK_SIZE> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear(&mut self) {
        self.blocks.clear();
        self.len = 0;
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn append_and_get_index(&mut self, elem: T) -> usize {
        if self.blocks.is_empty() || self.blocks.last().unwrap().len() == BLOCK_SIZE {
            self.blocks.push(Vec::with_capacity(BLOCK_SIZE));
        }
        let index = self.len;
        self.blocks.last_mut().unwrap().push(elem);
        self.len += 1;
        index
    }
    pub fn get(&self, index: usize) -> &T {
        &self.blocks[index / BLOCK_SIZE][index % BLOCK_SIZE]
    }
    pub fn get_mut(&mut self, index: usize) -> &mut T {
        &mut self.blocks[index / BLOCK_SIZE][index % BLOCK_SIZE]
    }
}

/// Marker types for the two command-buffer flavors.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawCommandBuf;
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawMultiBuf;

/// Submission sink: operations in execution order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordingState {
    pub ops: Vec<String>,
    pub debug_groups: Vec<String>,
}

/// Material texture record for `material_set`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaterialTexture {
    pub sampler_name: String,
    pub image_id: Option<u64>,
    pub tiled_mapping_name: String,
    pub sampler_state: SamplerState,
    pub colorband_id: Option<u64>,
    pub sky_id: Option<u64>,
    /// Acquired GPU texture, `None` when not loaded yet.
    pub gpu_texture_id: Option<u64>,
    pub tile_mapping_id: Option<u64>,
    pub need_tile_mapping: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuMaterial {
    pub shader: Option<Shader>,
    pub textures: Vec<MaterialTexture>,
    pub uniform_buffer_id: Option<u64>,
}

/// Manager hooks `material_set` needs: deferred texture loading and
/// keeping acquired textures alive.
pub trait MaterialManager {
    /// Register a deferred texture; returns (texture slot id,
    /// tile-mapping slot id) bound by reference.
    fn add_texture_deferred(&mut self, image_id: u64, use_tile_mapping: bool) -> (u64, Option<u64>);
    fn hold_texture(&mut self, texture_id: u64);
}

/// Resources that can bind themselves into a pass.
pub trait BindResources<T> {
    fn bind_resources(&self, pass: &mut PassBase<T>);
}

/// The pass itself. `T` selects the command-buffer flavor.
#[derive(Clone, Debug)]
pub struct PassBase<T> {
    pub headers: Vec<Header>,
    pub commands: Vec<Command>,
    pub sub_passes: SubPassVector<PassBase<T>>,
    pub shader: Option<Shader>,
    pub manager_fingerprint: u64,
    pub view_fingerprint: u64,
    pub is_empty_flag: bool,
    pub debug_name: String,
    pub use_custom_ids: bool,
    _marker: PhantomData<T>,
}

impl<T> PassBase<T> {
    pub fn new(name: &str) -> Self {
        Self {
            headers: Vec::new(),
            commands: Vec::new(),
            sub_passes: SubPassVector::new(),
            shader: None,
            manager_fingerprint: 0,
            view_fingerprint: 0,
            is_empty_flag: true,
            debug_name: name.to_string(),
            use_custom_ids: false,
            _marker: PhantomData,
        }
    }

    fn with_shader(name: &str, shader: Option<Shader>) -> Self {
        Self { shader, ..Self::new(name) }
    }

    pub fn has_generated_commands(&self) -> bool {
        self.manager_fingerprint != 0
    }

    /// True when neither this pass nor any sub-pass draws/dispatches.
    pub fn is_empty(&self) -> bool {
        if !self.is_empty_flag {
            return false;
        }
        for header in &self.headers {
            if header.command_type == CommandType::SubPass
                && !self.sub_passes.get(header.index as usize).is_empty()
            {
                return false;
            }
        }
        true
    }

    fn create_command(&mut self, command: Command) {
        debug_assert!(
            !self.has_generated_commands(),
            "command added after submission"
        );
        let command_type = command.command_type();
        let index = self.commands.len();
        self.commands.push(command);
        self.headers.push(Header { command_type, index: index as u32 });
        if matches!(
            command_type,
            CommandType::Barrier
                | CommandType::Clear
                | CommandType::ClearMulti
                | CommandType::Dispatch
                | CommandType::DispatchIndirect
                | CommandType::Draw
                | CommandType::DrawIndirect
                | CommandType::TextureCopy
        ) {
            self.is_empty_flag = false;
        }
    }

    /// Create a sub-pass inheriting the current shader.
    pub fn sub(&mut self, name: &str) -> &mut PassBase<T> {
        let shader = self.shader.clone();
        let index = self.sub_passes.append_and_get_index(Self::with_shader(name, shader));
        self.headers.push(Header { command_type: CommandType::SubPass, index: index as u32 });
        self.sub_passes.get_mut(index)
    }

    pub fn state_set(&mut self, mut state: DrwState, clip_plane_count: i32) {
        if clip_plane_count > 0 {
            state |= DRW_STATE_CLIP_PLANES;
        }
        state |= DRW_STATE_PROGRAM_POINT_SIZE;
        self.create_command(Command::StateSet { state, clip_plane_count });
    }

    fn clear(&mut self, planes: u8, color: [f32; 4], depth: f32, stencil: u8) {
        self.create_command(Command::Clear { planes, stencil, depth, color });
    }
    pub fn clear_color(&mut self, color: [f32; 4]) {
        self.clear(GPU_COLOR_BIT, color, 0.0, 0);
    }
    pub fn clear_depth(&mut self, depth: f32) {
        self.clear(GPU_DEPTH_BIT, [0.0; 4], depth, 0);
    }
    pub fn clear_stencil(&mut self, stencil: u8) {
        self.clear(GPU_STENCIL_BIT, [0.0; 4], 0.0, stencil);
    }
    pub fn clear_depth_stencil(&mut self, depth: f32, stencil: u8) {
        self.clear(GPU_DEPTH_BIT | GPU_STENCIL_BIT, [0.0; 4], depth, stencil);
    }
    pub fn clear_color_depth_stencil(&mut self, color: [f32; 4], depth: f32, stencil: u8) {
        self.clear(GPU_DEPTH_BIT | GPU_STENCIL_BIT | GPU_COLOR_BIT, color, depth, stencil);
    }
    pub fn clear_multi(&mut self, colors: Vec<[f64; 4]>) {
        self.create_command(Command::ClearMulti { colors });
    }

    pub fn state_stencil(&mut self, write_mask: u8, reference: u8, compare_mask: u8) {
        self.create_command(Command::StencilSet { write_mask, compare_mask, reference });
    }

    pub fn shader_set(&mut self, shader: Option<Shader>) {
        self.shader = shader.clone();
        self.create_command(Command::ShaderBind { shader });
    }

    pub fn framebuffer_set(&mut self, framebuffer_id: Option<u64>, is_ref: bool) {
        self.create_command(Command::FramebufferBind { framebuffer_id, is_ref });
    }

    pub fn subpass_transition(
        &mut self,
        depth_attachment: GpuAttachmentState,
        color_attachments: &[GpuAttachmentState],
    ) {
        let mut colors = [GpuAttachmentState::Ignore as u8; 8];
        for (slot, state) in colors.iter_mut().zip(color_attachments) {
            *slot = *state as u8;
        }
        self.create_command(Command::SubPassTransition {
            depth: depth_attachment as u8,
            colors,
        });
    }

    /// Bind a material's shader, textures, and uniform buffer.
    pub fn material_set<M: MaterialManager>(
        &mut self,
        manager: &mut M,
        material: &GpuMaterial,
        deferred_texture_loading: bool,
        anisotropic_filtering: u32,
    ) {
        self.shader_set(material.shader.clone());
        for tex in &material.textures {
            if let Some(image_id) = tex.image_id {
                let use_tile_mapping = !tex.tiled_mapping_name.is_empty();
                let mut sampler_state = tex.sampler_state;
                if sampler_state.filtering & GPU_SAMPLER_FILTERING_ANISOTROPIC_ENABLE != 0 {
                    sampler_state.filtering &= !GPU_SAMPLER_FILTERING_ANISOTROPIC_MASK;
                    sampler_state.filtering |= anisotropic_filtering;
                }
                if tex.gpu_texture_id.is_none() && deferred_texture_loading {
                    let (texture_slot, tile_slot) =
                        manager.add_texture_deferred(image_id, use_tile_mapping);
                    self.bind_texture_ref(&tex.sampler_name, texture_slot, sampler_state);
                    if tex.need_tile_mapping {
                        if let Some(tile_slot) = tile_slot {
                            self.bind_texture_ref(&tex.tiled_mapping_name, tile_slot, sampler_state);
                        }
                    }
                } else {
                    if let Some(texture_id) = tex.gpu_texture_id {
                        self.bind_texture(&tex.sampler_name, texture_id, sampler_state);
                        manager.hold_texture(texture_id);
                    }
                    if let Some(tile_id) = tex.tile_mapping_id {
                        self.bind_texture(&tex.tiled_mapping_name, tile_id, sampler_state);
                        manager.hold_texture(tile_id);
                    }
                }
            } else if let Some(colorband_id) = tex.colorband_id {
                self.bind_texture(&tex.sampler_name, colorband_id, SamplerState::internal_sampler());
            } else if let Some(sky_id) = tex.sky_id {
                self.bind_texture(&tex.sampler_name, sky_id, tex.sampler_state);
            }
        }
        if let Some(ubo_id) = material.uniform_buffer_id {
            self.bind_ubo_slot(GPU_NODE_TREE_UBO_SLOT, ubo_id, false);
        }
    }

    /// Record a draw. Counts of `u32::MAX` mean "from the batch";
    /// a zero instance/vertex count discards the call.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        batch: Batch,
        instance_len: u32,
        vertex_len: u32,
        vertex_first: u32,
        res_id: ResourceIdRange,
        custom_id: u32,
    ) {
        if instance_len == 0 || vertex_len == 0 {
            return;
        }
        debug_assert!(self.shader.is_some());
        self.create_command(Command::Draw {
            batch,
            instance_len,
            vertex_len,
            vertex_first,
            res_id,
            custom_id,
            expand_prim: GpuPrimType::None,
            expand_len: 0,
        });
        self.is_empty_flag = false;
    }

    pub fn draw_simple(&mut self, batch: Batch, res_id: ResourceIdRange, custom_id: u32) {
        self.draw(batch, u32::MAX, u32::MAX, u32::MAX, res_id, custom_id);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_expand(
        &mut self,
        batch: Batch,
        primitive_type: GpuPrimType,
        primitive_len: u32,
        instance_len: u32,
        vertex_len: u32,
        vertex_first: u32,
        res_id: ResourceIdRange,
        custom_id: u32,
    ) {
        if instance_len == 0 || vertex_len == 0 || primitive_len == 0 {
            return;
        }
        debug_assert!(self.shader.is_some());
        self.create_command(Command::Draw {
            batch,
            instance_len,
            vertex_len,
            vertex_first,
            res_id,
            custom_id,
            expand_prim: primitive_type,
            expand_len: primitive_len,
        });
        self.is_empty_flag = false;
    }

    pub fn draw_expand_simple(
        &mut self,
        batch: Batch,
        primitive_type: GpuPrimType,
        primitive_len: u32,
        instance_len: u32,
        res_id: ResourceIdRange,
        custom_id: u32,
    ) {
        self.draw_expand(
            batch,
            primitive_type,
            primitive_len,
            instance_len,
            u32::MAX,
            u32::MAX,
            res_id,
            custom_id,
        );
    }

    pub fn draw_procedural(
        &mut self,
        primitive: GpuPrimType,
        instance_len: u32,
        vertex_len: u32,
        vertex_first: u32,
        res_id: ResourceIdRange,
        custom_id: u32,
    ) {
        self.draw(
            Batch::procedural(primitive),
            instance_len,
            vertex_len,
            vertex_first,
            res_id,
            custom_id,
        );
    }

    pub fn draw_indirect(&mut self, batch: Batch, buffer_id: u64, res_id: ResourceId) {
        debug_assert!(self.shader.is_some());
        self.create_command(Command::DrawIndirect { batch, buffer_id, res_id });
    }

    pub fn draw_procedural_indirect(
        &mut self,
        primitive: GpuPrimType,
        buffer_id: u64,
        res_id: ResourceId,
    ) {
        self.draw_indirect(Batch::procedural(primitive), buffer_id, res_id);
    }

    pub fn dispatch(&mut self, groups: [i32; 3]) {
        debug_assert!(self.shader.is_some());
        self.create_command(Command::Dispatch { groups });
    }
    pub fn dispatch_1d(&mut self, group_len: i32) {
        self.dispatch([group_len, 1, 1]);
    }
    pub fn dispatch_2d(&mut self, group_len: [i32; 2]) {
        self.dispatch([group_len[0], group_len[1], 1]);
    }
    pub fn dispatch_indirect(&mut self, buffer_id: u64) {
        debug_assert!(self.shader.is_some());
        self.create_command(Command::DispatchIndirect { buffer_id });
    }

    pub fn barrier(&mut self, barrier: GpuBarrier) {
        self.create_command(Command::Barrier { barrier });
    }

    // -- Resource binds -------------------------------------------------
    fn bind_resource(&mut self, kind: ResourceKind, slot: i32, resource_id: u64, is_ref: bool, sampler: SamplerState) {
        self.create_command(Command::ResourceBind { kind, slot, resource_id, is_ref, sampler });
    }
    fn sampler_slot(&self, name: &str) -> i32 {
        self.shader
            .as_ref()
            .and_then(|s| s.sampler_bindings.get(name).copied())
            .unwrap_or(-1)
    }
    fn ssbo_slot(&self, name: &str) -> i32 {
        self.shader
            .as_ref()
            .and_then(|s| s.ssbo_bindings.get(name).copied())
            .unwrap_or(-1)
    }
    fn ubo_slot(&self, name: &str) -> i32 {
        self.shader
            .as_ref()
            .and_then(|s| s.ubo_bindings.get(name).copied())
            .unwrap_or(-1)
    }
    fn tlas_slot(&self, name: &str) -> i32 {
        self.shader
            .as_ref()
            .and_then(|s| s.tlas_bindings.get(name).copied())
            .unwrap_or(-1)
    }

    pub fn bind_texture(&mut self, name: &str, texture_id: u64, sampler: SamplerState) {
        let slot = self.sampler_slot(name);
        self.bind_resource(ResourceKind::Sampler, slot, texture_id, false, sampler);
    }
    pub fn bind_texture_ref(&mut self, name: &str, texture_slot_id: u64, sampler: SamplerState) {
        let slot = self.sampler_slot(name);
        self.bind_resource(ResourceKind::Sampler, slot, texture_slot_id, true, sampler);
    }
    pub fn bind_texture_slot(&mut self, slot: i32, texture_id: u64, sampler: SamplerState) {
        self.bind_resource(ResourceKind::Sampler, slot, texture_id, false, sampler);
    }
    pub fn bind_buffer_texture(&mut self, name: &str, buffer_id: u64, is_ref: bool) {
        let slot = self.sampler_slot(name);
        self.bind_resource(
            ResourceKind::BufferSampler,
            slot,
            buffer_id,
            is_ref,
            SamplerState::internal_sampler(),
        );
    }
    pub fn bind_buffer_texture_slot(&mut self, slot: i32, buffer_id: u64, is_ref: bool) {
        self.bind_resource(
            ResourceKind::BufferSampler,
            slot,
            buffer_id,
            is_ref,
            SamplerState::internal_sampler(),
        );
    }
    pub fn bind_image(&mut self, name: &str, image_id: u64, is_ref: bool) {
        let slot = self.sampler_slot(name);
        self.bind_resource(ResourceKind::Image, slot, image_id, is_ref, SamplerState::default());
    }
    pub fn bind_image_slot(&mut self, slot: i32, image_id: u64, is_ref: bool) {
        self.bind_resource(ResourceKind::Image, slot, image_id, is_ref, SamplerState::default());
    }
    pub fn bind_ssbo(&mut self, name: &str, buffer_id: u64, is_ref: bool) {
        let slot = self.ssbo_slot(name);
        self.bind_resource(ResourceKind::StorageBuf, slot, buffer_id, is_ref, SamplerState::default());
    }
    pub fn bind_ssbo_slot(&mut self, slot: i32, buffer_id: u64, is_ref: bool) {
        self.bind_resource(ResourceKind::StorageBuf, slot, buffer_id, is_ref, SamplerState::default());
    }
    pub fn bind_ssbo_uniform(&mut self, name: &str, buffer_id: u64, is_ref: bool) {
        let slot = self.ssbo_slot(name);
        self.bind_resource(ResourceKind::UniformAsStorageBuf, slot, buffer_id, is_ref, SamplerState::default());
    }
    pub fn bind_ssbo_vertex(&mut self, name: &str, buffer_id: u64, is_ref: bool) {
        let slot = self.ssbo_slot(name);
        self.bind_resource(ResourceKind::VertexAsStorageBuf, slot, buffer_id, is_ref, SamplerState::default());
    }
    pub fn bind_ssbo_index(&mut self, name: &str, buffer_id: u64, is_ref: bool) {
        let slot = self.ssbo_slot(name);
        self.bind_resource(ResourceKind::IndexAsStorageBuf, slot, buffer_id, is_ref, SamplerState::default());
    }
    pub fn bind_tlas(&mut self, name: &str, tlas_id: u64) {
        let slot = self.tlas_slot(name);
        self.bind_resource(ResourceKind::TopLevelAs, slot, tlas_id, false, SamplerState::default());
    }
    pub fn bind_tlas_slot(&mut self, slot: i32, tlas_id: u64) {
        self.bind_resource(ResourceKind::TopLevelAs, slot, tlas_id, false, SamplerState::default());
    }
    pub fn bind_ubo(&mut self, name: &str, buffer_id: u64, is_ref: bool) {
        let slot = self.ubo_slot(name);
        self.bind_ubo_slot(slot, buffer_id, is_ref);
    }
    pub fn bind_ubo_slot(&mut self, slot: i32, buffer_id: u64, is_ref: bool) {
        self.bind_resource(ResourceKind::UniformBuf, slot, buffer_id, is_ref, SamplerState::default());
    }

    // -- Constants ------------------------------------------------------
    pub fn push_constant_offset(&self, name: &str) -> i32 {
        self.shader
            .as_ref()
            .and_then(|s| s.uniform_locations.get(name).copied())
            .unwrap_or(-1)
    }

    pub fn push_constant(&mut self, name: &str, value: ConstantValue) {
        let location = self.push_constant_offset(name);
        self.create_command(Command::PushConstant {
            location,
            name: name.to_string(),
            value,
        });
    }

    pub fn specialize_constant(&mut self, shader: &Shader, name: &str, value: ConstantValue) {
        let location = shader.constant_locations.get(name).copied().unwrap_or(-1);
        self.create_command(Command::SpecializeConstant {
            shader_id: shader.id,
            location,
            name: name.to_string(),
            value,
        });
    }

    pub fn texture_copy(&mut self, src_id: u64, dst_id: u64, src_is_ref: bool, dst_is_ref: bool) {
        self.create_command(Command::TextureCopy { src_id, dst_id, src_is_ref, dst_is_ref });
    }

    pub fn bind_resources<U: BindResources<T>>(&mut self, resources: &U) {
        resources.bind_resources(self);
    }

    // -- Submission -----------------------------------------------------
    /// Pre-compile specialization constants so submission does not stall.
    pub fn warm_shader_specialization(&self, state: &mut RecordingState) {
        state.debug_groups.push("warm_shader_specialization".into());
        state.debug_groups.push(self.debug_name.clone());
        for header in &self.headers {
            match header.command_type {
                CommandType::SubPass => {
                    self.sub_passes.get(header.index as usize).warm_shader_specialization(state)
                }
                CommandType::ShaderBind | CommandType::SpecializeConstant => {
                    state.ops.push(self.commands[header.index as usize].serialize())
                }
                _ => {}
            }
        }
    }

    pub fn submit(&self, state: &mut RecordingState) {
        if self.headers.is_empty() {
            return;
        }
        state.debug_groups.push(self.debug_name.clone());
        for header in &self.headers {
            match header.command_type {
                CommandType::None => {}
                CommandType::SubPass => {
                    self.sub_passes.get(header.index as usize).submit(state)
                }
                _ => state.ops.push(self.commands[header.index as usize].serialize()),
            }
        }
    }

    pub fn serialize(&self, line_prefix: &str) -> String {
        let mut out = format!("{line_prefix}.{}\n", self.debug_name);
        let prefix = format!("{line_prefix}  ");
        for header in &self.headers {
            match header.command_type {
                CommandType::None => {}
                CommandType::SubPass => {
                    out.push_str(&self.sub_passes.get(header.index as usize).serialize(&prefix));
                }
                _ => {
                    out.push_str(&prefix);
                    out.push_str(&self.commands[header.index as usize].serialize());
                    out.push('\n');
                }
            }
        }
        out
    }
}

impl<T> std::fmt::Display for PassBase<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.serialize(""))
    }
}

/// A top-level pass owning its sub-pass tree.
#[derive(Clone, Debug)]
pub struct Pass<T> {
    pub base: PassBase<T>,
}

impl<T> Pass<T> {
    pub fn new(name: &str) -> Self {
        Self { base: PassBase::new(name) }
    }
    /// Reset the command pool for re-recording.
    pub fn init(&mut self) {
        self.base.manager_fingerprint = 0;
        self.base.view_fingerprint = 0;
        self.base.headers.clear();
        self.base.commands.clear();
        self.base.sub_passes.clear();
        self.base.is_empty_flag = true;
    }
}

impl<T> std::ops::Deref for Pass<T> {
    type Target = PassBase<T>;
    fn deref(&self) -> &PassBase<T> {
        &self.base
    }
}
impl<T> std::ops::DerefMut for Pass<T> {
    fn deref_mut(&mut self) -> &mut PassBase<T> {
        &mut self.base
    }
}

/// Normal pass: no visibility or draw-call optimization.
pub type PassSimple = Pass<DrawCommandBuf>;
/// Main pass: optimized for many draw calls and sub-passes.
pub type PassMain = Pass<DrawMultiBuf>;

/// Transparent-object pass: top-level sub-passes sorted by value.
#[derive(Clone, Debug)]
pub struct PassSortable {
    pub pass: PassMain,
    pub sorting_values: Vec<f32>,
    pub sorted: bool,
}

impl PassSortable {
    pub fn new(name: &str) -> Self {
        Self { pass: PassMain::new(name), sorting_values: Vec::new(), sorted: false }
    }
    pub fn init(&mut self) {
        self.sorting_values.clear();
        self.sorted = false;
        self.pass.init();
    }
    /// Add a sub-pass with a sorting value. The sorting table is
    /// flooded so its indices stay aligned with sub-pass indices even
    /// when sub-sub-passes are created in between.
    pub fn sub(&mut self, name: &str, sorting_value: f32) -> &mut PassBase<DrawMultiBuf> {
        let index = self.pass.base.sub_passes.len();
        let sub = self.pass.base.sub(name);
        let _ = sub;
        let mut sorting_index;
        loop {
            sorting_index = self.sorting_values.len();
            self.sorting_values.push(sorting_value);
            if sorting_index == index {
                break;
            }
        }
        self.pass.base.sub_passes.get_mut(index)
    }
    pub fn sort(&mut self) {
        if self.sorted {
            return;
        }
        let values = &self.sorting_values;
        self.pass.base.headers.sort_by(|a, b| {
            debug_assert_eq!(a.command_type, CommandType::SubPass);
            debug_assert_eq!(b.command_type, CommandType::SubPass);
            let (va, vb) = (values[a.index as usize], values[b.index as usize]);
            va.total_cmp(&vb).then(a.index.cmp(&b.index))
        });
        self.sorted = true;
    }
    pub fn serialize(&mut self, line_prefix: &str) -> String {
        if !self.sorted {
            self.sort();
        }
        self.pass.base.serialize(line_prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shader() -> Shader {
        let mut shader = Shader::new(1, "test_shader");
        shader.sampler_bindings.insert("tex".into(), 3);
        shader.ssbo_bindings.insert("buf".into(), 5);
        shader.uniform_locations.insert("scale".into(), 7);
        shader.constant_locations.insert("USE_X".into(), 2);
        shader
    }

    #[test]
    fn record_and_submit_in_order() {
        let mut pass = PassSimple::new("main");
        assert!(pass.is_empty());
        pass.shader_set(Some(shader()));
        pass.state_set(0x3, 2);
        pass.bind_texture("tex", 42, SamplerState::internal_sampler());
        pass.push_constant("scale", ConstantValue::Float(2.0));
        pass.draw_simple(Batch::new(9), ResourceIdRange::default(), 0);
        // Zero-count draws are discarded.
        pass.draw(Batch::new(10), 0, 3, 0, ResourceIdRange::default(), 0);
        assert!(!pass.is_empty());

        let mut state = RecordingState::default();
        pass.submit(&mut state);
        assert_eq!(state.ops.len(), 5);
        assert!(state.ops[0].contains("ShaderBind"));
        assert!(state.ops[2].contains("slot=3"));
        assert!(state.ops[4].contains("Draw(batch=9"));
        // State gained clip-planes and point-size bits.
        assert!(state.ops[1].contains(&format!("{:#x}", 0x3 | DRW_STATE_CLIP_PLANES | DRW_STATE_PROGRAM_POINT_SIZE)));
    }

    #[test]
    fn sub_pass_inherits_shader_and_emptiness() {
        let mut pass = PassMain::new("root");
        pass.shader_set(Some(shader()));
        {
            let sub = pass.sub("child");
            assert!(sub.shader.is_some());
            sub.clear_color([0.0, 0.0, 0.0, 1.0]);
        }
        assert!(!pass.is_empty());
        let text = pass.serialize("");
        assert!(text.contains(".root"));
        assert!(text.contains("  .child"));
        assert!(text.contains("Clear("));
        pass.init();
        assert!(pass.is_empty());
        assert!(pass.headers.is_empty());
    }

    #[test]
    fn sortable_orders_sub_passes() {
        let mut pass = PassSortable::new("transparent");
        pass.sub("far", 10.0);
        pass.sub("near", 1.0);
        pass.sub("mid", 5.0);
        let text = pass.serialize("");
        let near = text.find(".near").unwrap();
        let mid = text.find(".mid").unwrap();
        let far = text.find(".far").unwrap();
        assert!(near < mid && mid < far);
    }

    #[test]
    fn warm_specialization_only_binds() {
        let mut pass = PassSimple::new("p");
        let shader = shader();
        pass.shader_set(Some(shader.clone()));
        pass.specialize_constant(&shader, "USE_X", ConstantValue::Bool(true));
        pass.dispatch_1d(4);
        let mut state = RecordingState::default();
        pass.warm_shader_specialization(&mut state);
        assert_eq!(state.ops.len(), 2);
    }

    #[test]
    fn subpass_vector_blocks() {
        let mut vector: SubPassVector<i32, 4> = SubPassVector::new();
        for i in 0..10 {
            assert_eq!(vector.append_and_get_index(i * 2), i as usize);
        }
        assert_eq!(*vector.get(9), 18);
        *vector.get_mut(9) = 1;
        assert_eq!(*vector.get(9), 1);
        vector.clear();
        assert!(vector.is_empty());
    }
}
