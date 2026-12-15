//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader_interface.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader_interface.mm";
pub const ORIGINAL_LINES: u32 = 208;
pub const STATUS: &str = "written-partial: native argument-encoder creation recorded as action; layout/name-table construction is a CPU mirror";

//! Building the shader interface from create-info: uniforms get locations,
//! resources get slots, image/sampler names are interned, and the sampler
//! argument encoder is created on demand.
pub const MTL_MAX_BUFFER_BINDINGS: u32 = 31;
pub const MTL_MAX_IMAGE_SLOTS: usize = 8;
pub const MTL_MAX_SAMPLER_SLOTS: usize = 16;
pub mod builtin_bits {
    pub const LAYER: u32 = 1 << 0;
    pub const VIEWPORT_INDEX: u32 = 1 << 1;
    pub const USE_SAMPLER_ARG_BUFFER: u32 = 1 << 2;
    pub const TEXTURE_ATOMIC: u32 = 1 << 3;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind { UniformBuffer, StorageBuffer, Texture, Image,
    Sampler, AccelerationStructure }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceDecl { pub name: String, pub kind: ResourceKind,
    pub slot: u32, pub stage_mask: u32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushConstDecl { pub name: String, pub size: u32, pub offset: u32 }
#[derive(Clone, Debug, Default)]
pub struct CreateInfo {
    pub resources: Vec<ResourceDecl>, pub push_constants: Vec<PushConstDecl>,
    pub builtins: u32, pub vertex_buffer_slots: Vec<u32>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum MtlInterfaceAction { CreateArgumentEncoder { function: u64, encoder: u64 } }

#[derive(Clone, Debug)]
pub struct MtlShaderInterface {
    pub arg_encoder: u64, pub vertex_buffer_mask: u32,
    pub image_names_offsets: [i32; MTL_MAX_IMAGE_SLOTS],
    pub sampler_names_offsets: [i32; MTL_MAX_SAMPLER_SLOTS],
    pub name: String, pub shader_builtins: u32,
    pub name_table: Vec<u8>,
    pub uniforms: Vec<(String, i32)>, // push constants act as uniforms
    pub buffers: Vec<ResourceDecl>, pub textures: Vec<ResourceDecl>,
    pub images: Vec<ResourceDecl>, pub samplers: Vec<ResourceDecl>,
    pub push_constant_size: usize,
    next_encoder: u64, pub actions: Vec<MtlInterfaceAction>,
}
impl MtlShaderInterface {
    pub fn new(name: &str, info: &CreateInfo, has_push_constant_buf: bool) -> Self {
        let mut iface = Self { arg_encoder: 0,
            vertex_buffer_mask: u32::MAX >> (32 - MTL_MAX_BUFFER_BINDINGS),
            image_names_offsets: [-1; MTL_MAX_IMAGE_SLOTS],
            sampler_names_offsets: [-1; MTL_MAX_SAMPLER_SLOTS],
            name: name.chars().take(255).collect(), shader_builtins: info.builtins,
            name_table: Vec::new(), uniforms: Vec::new(), buffers: Vec::new(),
            textures: Vec::new(), images: Vec::new(), samplers: Vec::new(),
            push_constant_size: 0, next_encoder: 1, actions: Vec::new() };
        // Vertex buffers occupy the top slots; mask out the rest once known.
        if !info.vertex_buffer_slots.is_empty() {
            iface.vertex_buffer_mask = info.vertex_buffer_slots.iter()
                .fold(0u32, |m, s| m | (1u32 << s.min(&30)));
        }
        for (loc, pc) in info.push_constants.iter().enumerate() {
            iface.uniforms.push((pc.name.clone(), loc as i32));
            iface.push_constant_size = iface.push_constant_size
                .max((pc.offset + pc.size) as usize);
        }
        if !has_push_constant_buf { iface.push_constant_size = 0; }
        for res in &info.resources {
            match res.kind {
                ResourceKind::UniformBuffer | ResourceKind::StorageBuffer
                    | ResourceKind::AccelerationStructure => iface.buffers.push(res.clone()),
                ResourceKind::Texture => iface.textures.push(res.clone()),
                ResourceKind::Image => {
                    if (res.slot as usize) < MTL_MAX_IMAGE_SLOTS {
                        let off = iface.intern_name(&res.name);
                        iface.image_names_offsets[res.slot as usize] = off;
                    }
                    iface.images.push(res.clone());
                }
                ResourceKind::Sampler => {
                    if (res.slot as usize) < MTL_MAX_SAMPLER_SLOTS {
                        let off = iface.intern_name(&res.name);
                        iface.sampler_names_offsets[res.slot as usize] = off;
                    }
                    iface.samplers.push(res.clone());
                }
            }
        }
        iface
    }
    fn intern_name(&mut self, name: &str) -> i32 {
        let offset = self.name_table.len() as i32;
        self.name_table.extend_from_slice(name.as_bytes()); self.name_table.push(0);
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
    pub fn uniform_location(&self, name: &str) -> Option<i32> {
        self.uniforms.iter().find(|(n, _)| n == name).map(|(_, l)| *l) }
    /// Lazily create (record) the sampler argument encoder for a function.
    pub fn ensure_argument_encoder(&mut self, mtl_function: u64) -> u64 {
        if self.arg_encoder == 0 {
            self.arg_encoder = self.next_encoder; self.next_encoder += 1;
            self.actions.push(MtlInterfaceAction::CreateArgumentEncoder {
                function: mtl_function, encoder: self.arg_encoder });
        }
        self.arg_encoder
    }
}

#[cfg(test)]
mod tests { use super::*;
    fn info() -> CreateInfo { CreateInfo {
        resources: vec![
            ResourceDecl { name: "ubo".into(), kind: ResourceKind::UniformBuffer, slot: 0, stage_mask: 3 },
            ResourceDecl { name: "img".into(), kind: ResourceKind::Image, slot: 2, stage_mask: 2 },
            ResourceDecl { name: "smp".into(), kind: ResourceKind::Sampler, slot: 0, stage_mask: 2 }],
        push_constants: vec![PushConstDecl { name: "scale".into(), size: 4, offset: 0 }],
        builtins: builtin_bits::USE_SAMPLER_ARG_BUFFER, vertex_buffer_slots: vec![30, 29] } }
    #[test] fn builds_layout() {
        let mut i = MtlShaderInterface::new("sh", &info(), true);
        assert_eq!(i.vertex_buffer_mask, (1 << 30) | (1 << 29));
        assert_eq!(i.image_name_get(2), Some("img"));
        assert_eq!(i.sampler_name_get(0), Some("smp"));
        assert_eq!(i.uniform_location("scale"), Some(0));
        assert_eq!(i.push_constant_size, 4);
        let enc = i.ensure_argument_encoder(42);
        assert_eq!(i.ensure_argument_encoder(43), enc); // cached
        assert_eq!(i.actions.len(), 1);
    }
}
