//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader_interface.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader_interface.hh";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written";

//! Shader interface declaration: binding layout, name table offsets for
//! images/samplers, builtin usage bits and the argument encoder handle.
pub const MTL_MAX_BUFFER_BINDINGS: u32 = 31;
pub const MTL_MAX_IMAGE_SLOTS: usize = 8;
pub const MTL_MAX_SAMPLER_SLOTS: usize = 16;
pub const MTL_MAX_TEXTURE_SLOTS: usize = 31;

pub mod builtin_bits {
    pub const LAYER: u32 = 1 << 0;
    pub const VIEWPORT_INDEX: u32 = 1 << 1;
    pub const USE_SAMPLER_ARG_BUFFER: u32 = 1 << 2;
    pub const TEXTURE_ATOMIC: u32 = 1 << 3;
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UniformBinding { pub name: String, pub location: i32,
    pub buffer_slot: u32, pub offset: u32, pub size: u32 }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceSlot { pub name: String, pub slot: u32, pub stage_mask: u32 }

#[derive(Clone, Debug)]
pub struct MtlShaderInterface {
    pub arg_encoder: u64,
    pub vertex_buffer_mask: u32,
    pub image_names_offsets: [i32; MTL_MAX_IMAGE_SLOTS],
    pub sampler_names_offsets: [i32; MTL_MAX_SAMPLER_SLOTS],
    pub name: String,
    pub shader_builtins: u32,
    pub uniforms: Vec<UniformBinding>,
    pub textures: Vec<ResourceSlot>, pub images: Vec<ResourceSlot>,
    pub samplers: Vec<ResourceSlot>, pub buffers: Vec<ResourceSlot>,
    pub name_table: Vec<u8>, // NUL-separated names, offsets index into it
    pub push_constant_size: usize,
}
impl MtlShaderInterface {
    pub fn new(name: &str) -> Self { Self { arg_encoder: 0,
        vertex_buffer_mask: u32::MAX >> (32 - MTL_MAX_BUFFER_BINDINGS),
        image_names_offsets: [-1; MTL_MAX_IMAGE_SLOTS],
        sampler_names_offsets: [-1; MTL_MAX_SAMPLER_SLOTS],
        name: name.chars().take(255).collect(), shader_builtins: 0,
        uniforms: Vec::new(), textures: Vec::new(), images: Vec::new(),
        samplers: Vec::new(), buffers: Vec::new(), name_table: Vec::new(),
        push_constant_size: 0 } }
    pub fn vertex_buffer_mask(&self) -> u32 { self.vertex_buffer_mask }
    pub fn use_layer(&self) -> bool { self.shader_builtins & builtin_bits::LAYER != 0 }
    pub fn use_viewport_index(&self) -> bool {
        self.shader_builtins & builtin_bits::VIEWPORT_INDEX != 0 }
    pub fn use_samplers_argument_buffer(&self) -> bool {
        self.shader_builtins & builtin_bits::USE_SAMPLER_ARG_BUFFER != 0 }
    pub fn use_texture_atomic(&self) -> bool {
        self.shader_builtins & builtin_bits::TEXTURE_ATOMIC != 0 }
    pub fn name_get(&self) -> &str { &self.name }
    /// Append a name to the table, returning its offset.
    pub fn intern_name(&mut self, name: &str) -> i32 {
        let offset = self.name_table.len() as i32;
        self.name_table.extend_from_slice(name.as_bytes());
        self.name_table.push(0);
        offset
    }
    pub fn name_at_offset(&self, offset: i32) -> Option<&str> {
        if offset < 0 { return None; }
        let bytes = self.name_table.get(offset as usize..)?;
        let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
        std::str::from_utf8(&bytes[..end]).ok()
    }
    pub fn image_name_get(&self, slot: usize) -> Option<&str> {
        self.name_at_offset(*self.image_names_offsets.get(slot)?) }
    pub fn sampler_name_get(&self, slot: usize) -> Option<&str> {
        self.name_at_offset(*self.sampler_names_offsets.get(slot)?) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn mask_builtins_names() {
        let mut i = MtlShaderInterface::new("sh");
        assert_eq!(i.vertex_buffer_mask(), (1u32 << 31) - 1);
        i.shader_builtins |= builtin_bits::LAYER | builtin_bits::TEXTURE_ATOMIC;
        assert!(i.use_layer() && i.use_texture_atomic() && !i.use_viewport_index());
        let off = i.intern_name("img0"); i.image_names_offsets[0] = off;
        assert_eq!(i.image_name_get(0), Some("img0"));
        assert_eq!(i.sampler_name_get(0), None);
    }
}
