//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader_generate.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader_generate.hh";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written";

//! MSL generation entry points: patching create-info for the atomic
//! workaround and generating entry-point wrappers per stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Vertex, Fragment, Compute }
impl ShaderStage {
    pub fn suffix(self) -> &'static str {
        match self { Self::Vertex => "_vert", Self::Fragment => "_frag",
                     Self::Compute => "_comp" } }
    pub fn msl_keyword(self) -> &'static str {
        match self { Self::Vertex => "vertex", Self::Fragment => "fragment",
                     Self::Compute => "kernel" } }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceBinding { pub name: String, pub slot: u32, pub kind: ResourceKind }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResourceKind { #[default] UniformBuffer, StorageBuffer, Texture,
    Image, Sampler, AccelerationStructure }

#[derive(Clone, Debug, Default)]
pub struct ShaderCreateInfo {
    pub name: String,
    pub vertex_source: String, pub fragment_source: String, pub compute_source: String,
    pub resources: Vec<ResourceBinding>,
    pub push_constants: Vec<String>,
    pub uses_texture_atomic: bool,
}
impl ShaderCreateInfo {
    pub fn source_for(&self, stage: ShaderStage) -> &str {
        match stage { ShaderStage::Vertex => &self.vertex_source,
            ShaderStage::Fragment => &self.fragment_source,
            ShaderStage::Compute => &self.compute_source }
    }
    pub fn has_stage(&self, stage: ShaderStage) -> bool {
        !self.source_for(stage).is_empty() }
}
/// Create-info after backend patching (extra atomic-workaround buffer).
#[derive(Clone, Debug, Default)]
pub struct PatchedShaderCreateInfo {
    pub info: ShaderCreateInfo,
    pub atomic_workaround_slot: Option<u32>,
}
pub const MTL_MAX_BUFFER_BINDINGS: u32 = 31;
/// Buffer slots not taken by declared buffer resources.
pub fn available_buffer_slots(info: &ShaderCreateInfo) -> u32 {
    let used = info.resources.iter()
        .filter(|r| matches!(r.kind, ResourceKind::UniformBuffer
            | ResourceKind::StorageBuffer)).count() as u32;
    MTL_MAX_BUFFER_BINDINGS.saturating_sub(used)
}
pub fn entry_point_name(base: &str, stage: ShaderStage) -> String {
    format!("{base}{}", stage.suffix())
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn slots_and_names() {
        let mut info = ShaderCreateInfo::default();
        info.resources.push(ResourceBinding { name: "ubo".into(), slot: 0,
            kind: ResourceKind::UniformBuffer });
        info.resources.push(ResourceBinding { name: "tex".into(), slot: 0,
            kind: ResourceKind::Texture });
        assert_eq!(available_buffer_slots(&info), 30);
        assert_eq!(entry_point_name("main", ShaderStage::Vertex), "main_vert");
        assert!(!info.has_stage(ShaderStage::Compute));
    }
}
