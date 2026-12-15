// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_pso_descriptor_state.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal calls recorded as actions.
// No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_pso_descriptor_state.hh";
pub const ORIGINAL_LINES: u32 = 327;
pub const STATUS: &str = "written-partial: hash/equality and descriptor state mirrored; native PSO descriptor construction recorded by consumers";

// Pipeline-state descriptor state used as PSO cache keys: vertex layout,
// specialization values, render/compute pipeline descriptors, each with
// equality and a deterministic hash.
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
pub const GPU_VERT_ATTR_MAX_LEN: usize = 16;
pub const GPU_BATCH_VBO_MAX_LEN: usize = 16;
pub const GPU_FB_MAX_COLOR_ATTACHMENT: usize = 8;

fn hash_of<T: Hash>(v: &T) -> u64 { let mut h = DefaultHasher::new(); v.hash(&mut h); h.finish() }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GpuVertFetchMode { Float, Int, IntToFloat, UintToFloat }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MtlVertexAttributeDescriptorPso {
    pub offset: i32, pub buffer_index: i32,
    pub format_conversion_mode: GpuVertFetchMode, pub format: u32,
}
impl Default for MtlVertexAttributeDescriptorPso {
    fn default() -> Self { Self { offset: -1, buffer_index: -1,
        format_conversion_mode: GpuVertFetchMode::Float, format: 0 } }
}
impl MtlVertexAttributeDescriptorPso {
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn is_used(&self) -> bool { self.buffer_index >= 0 }
    pub fn hash(&self) -> u64 { hash_of(self) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MtlVertexBufferLayoutDescriptorPso {
    pub step_rate: i32, pub stride: i32, pub buffer_slot: i32, pub step_function: u32,
}
impl Default for MtlVertexBufferLayoutDescriptorPso {
    fn default() -> Self { Self { step_rate: 1, stride: 0, buffer_slot: -1, step_function: 0 } }
}
impl MtlVertexBufferLayoutDescriptorPso {
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn hash(&self) -> u64 { hash_of(self) }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MtlVertexDescriptor {
    pub attributes: [MtlVertexAttributeDescriptorPso; GPU_VERT_ATTR_MAX_LEN],
    pub buffer_layouts: [MtlVertexBufferLayoutDescriptorPso; GPU_BATCH_VBO_MAX_LEN],
    pub max_attribute_value: i32, pub total_attributes: i32, pub num_vert_buffers: i32,
}
impl Default for MtlVertexDescriptor {
    fn default() -> Self { Self {
        attributes: [MtlVertexAttributeDescriptorPso::default(); GPU_VERT_ATTR_MAX_LEN],
        buffer_layouts: [MtlVertexBufferLayoutDescriptorPso::default(); GPU_BATCH_VBO_MAX_LEN],
        max_attribute_value: -1, total_attributes: 0, num_vert_buffers: 0 } }
}
impl MtlVertexDescriptor {
    pub fn hash(&self) -> u64 { hash_of(self) }
    pub fn set_attribute(&mut self, index: usize, attr: MtlVertexAttributeDescriptorPso) {
        if index >= GPU_VERT_ATTR_MAX_LEN { return; }
        if !self.attributes[index].is_used() && attr.is_used() { self.total_attributes += 1; }
        self.attributes[index] = attr;
        self.max_attribute_value = self.max_attribute_value.max(index as i32);
    }
    pub fn set_layout(&mut self, index: usize, layout: MtlVertexBufferLayoutDescriptorPso) {
        if index >= GPU_BATCH_VBO_MAX_LEN { return; }
        self.buffer_layouts[index] = layout;
        self.num_vert_buffers = self.num_vert_buffers.max(index as i32 + 1);
    }
    pub fn reset(&mut self) { *self = Self::default(); }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpecializationValue { Bool(bool), Int(i32), Uint(u32), Float(f32) }
impl Eq for SpecializationValue {}
impl Hash for SpecializationValue {
    fn hash<H: Hasher>(&self, h: &mut H) {
        match self { Self::Bool(v) => { 0u8.hash(h); v.hash(h); }
            Self::Int(v) => { 1u8.hash(h); v.hash(h); }
            Self::Uint(v) => { 2u8.hash(h); v.hash(h); }
            Self::Float(v) => { 3u8.hash(h); v.to_bits().hash(h); } }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct SpecializationStateDescriptor { pub values: Vec<SpecializationValue> }
impl SpecializationStateDescriptor {
    pub fn new(values: Vec<SpecializationValue>) -> Self { Self { values } }
    pub fn hash(&self) -> u64 { hash_of(self) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MtlBlendOperation { Add, Subtract, ReverseSubtract, Min, Max }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MtlBlendFactor { Zero, One, SrcColor, OneMinusSrcColor, SrcAlpha,
    OneMinusSrcAlpha, DstColor, OneMinusDstColor, DstAlpha, OneMinusDstAlpha }

#[derive(Clone, Debug, PartialEq)]
pub struct MtlRenderPipelineStateDescriptor {
    pub vertex_descriptor: MtlVertexDescriptor,
    pub num_color_attachments: i32,
    pub color_attachment_format: [u32; GPU_FB_MAX_COLOR_ATTACHMENT],
    pub depth_attachment_format: u32, pub stencil_attachment_format: u32,
    pub color_attachment_mask: u8,
    pub blending_enabled: bool,
    pub alpha_blend_op: MtlBlendOperation, pub rgb_blend_op: MtlBlendOperation,
    pub dest_alpha_blend_factor: MtlBlendFactor, pub dest_rgb_blend_factor: MtlBlendFactor,
    pub src_alpha_blend_factor: MtlBlendFactor, pub src_rgb_blend_factor: MtlBlendFactor,
    pub color_write_mask: u32,
    pub clipping_plane_enable_mask: u8,
    pub point_size: f32,
    pub specialization_state: SpecializationStateDescriptor,
    pub primitive_topology_class: u32, pub sample_count: u32,
}
impl Default for MtlRenderPipelineStateDescriptor {
    fn default() -> Self { Self { vertex_descriptor: MtlVertexDescriptor::default(),
        num_color_attachments: 0, color_attachment_format: [0; GPU_FB_MAX_COLOR_ATTACHMENT],
        depth_attachment_format: 0, stencil_attachment_format: 0,
        color_attachment_mask: 0xFF, blending_enabled: false,
        alpha_blend_op: MtlBlendOperation::Add, rgb_blend_op: MtlBlendOperation::Add,
        dest_alpha_blend_factor: MtlBlendFactor::Zero,
        dest_rgb_blend_factor: MtlBlendFactor::Zero,
        src_alpha_blend_factor: MtlBlendFactor::One,
        src_rgb_blend_factor: MtlBlendFactor::One,
        color_write_mask: 0xF, clipping_plane_enable_mask: 0, point_size: 0.0,
        specialization_state: SpecializationStateDescriptor::default(),
        primitive_topology_class: 0, sample_count: 1 } }
}
impl Eq for MtlRenderPipelineStateDescriptor {}
impl Hash for MtlRenderPipelineStateDescriptor {
    fn hash<H: Hasher>(&self, h: &mut H) {
        <MtlVertexDescriptor as Hash>::hash(&self.vertex_descriptor, h);
        self.num_color_attachments.hash(h);
        self.color_attachment_format.hash(h); self.depth_attachment_format.hash(h);
        self.stencil_attachment_format.hash(h); self.color_attachment_mask.hash(h);
        self.blending_enabled.hash(h); self.alpha_blend_op.hash(h); self.rgb_blend_op.hash(h);
        self.dest_alpha_blend_factor.hash(h); self.dest_rgb_blend_factor.hash(h);
        self.src_alpha_blend_factor.hash(h); self.src_rgb_blend_factor.hash(h);
        self.color_write_mask.hash(h); self.clipping_plane_enable_mask.hash(h);
        self.point_size.to_bits().hash(h);
        <SpecializationStateDescriptor as Hash>::hash(&self.specialization_state, h);
        self.primitive_topology_class.hash(h); self.sample_count.hash(h);
    }
}
impl MtlRenderPipelineStateDescriptor {
    pub fn hash(&self) -> u64 { hash_of(self) }
    pub fn reset_vertex_descriptor(&mut self) {
        self.vertex_descriptor = MtlVertexDescriptor::default(); }
    pub fn set_color_format(&mut self, slot: usize, format: u32) {
        if slot < GPU_FB_MAX_COLOR_ATTACHMENT {
            self.color_attachment_format[slot] = format;
            self.num_color_attachments = self.num_color_attachments.max(slot as i32 + 1);
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct MtlComputePipelineStateDescriptor {
    pub specialization_state: SpecializationStateDescriptor,
}
impl MtlComputePipelineStateDescriptor {
    pub fn new(values: Vec<SpecializationValue>) -> Self {
        Self { specialization_state: SpecializationStateDescriptor::new(values) } }
    pub fn hash(&self) -> u64 { hash_of(self) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn vertex_descriptor_counts() {
        let mut d = MtlVertexDescriptor::default();
        d.set_attribute(2, MtlVertexAttributeDescriptorPso { offset: 0, buffer_index: 30,
            format_conversion_mode: GpuVertFetchMode::Float, format: 1 });
        assert_eq!(d.total_attributes, 1); assert_eq!(d.max_attribute_value, 2);
        d.set_layout(0, MtlVertexBufferLayoutDescriptorPso::default());
        assert_eq!(d.num_vert_buffers, 1);
        let h = d.hash(); d.reset(); assert_ne!(d.hash(), h);
    }
    #[test] fn descriptor_hash_distinguishes_state() {
        let mut a = MtlRenderPipelineStateDescriptor::default();
        let b = a.clone(); assert_eq!(a, b); assert_eq!(a.hash(), b.hash());
        a.set_color_format(0, 80); a.blending_enabled = true;
        assert_ne!(a.hash(), b.hash()); assert_eq!(a.num_color_attachments, 1);
        let c = MtlComputePipelineStateDescriptor::new(vec![SpecializationValue::Int(3)]);
        assert_ne!(c.hash(), MtlComputePipelineStateDescriptor::default().hash());
    }
}
