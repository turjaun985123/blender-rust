//! Rust mirror of `source/blender/gpu/opengl/gl_shader_interface.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_shader_interface.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

pub type GlUint = u32;

/// One shader input (attribute / uniform / block / sampler / image / SSBO).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShaderInput {
    pub name: String,
    pub location: i32,
    pub binding: i32,
}

/// Declaration mirror of `GLShaderInterface`: input tables, enabled
/// masks, builtin locations, and VAO-cache back-references (ids here).
/// Construction from a program / create-info is in the `.cc` mirror.
#[derive(Clone, Debug, Default)]
pub struct GlShaderInterfaceDecl {
    pub program: GlUint,
    pub attrs: Vec<ShaderInput>,
    pub ubos: Vec<ShaderInput>,
    pub uniforms: Vec<ShaderInput>,
    pub ssbos: Vec<ShaderInput>,
    pub constants: Vec<ShaderInput>,
    pub enabled_attr_mask: u16,
    pub enabled_ubo_mask: u16,
    pub enabled_tex_mask: u64,
    pub enabled_ima_mask: u64,
    pub enabled_ssbo_mask: u64,
    pub ssbo_attr_mask: u32,
    pub attr_types: [u8; 16],
    pub builtins: Vec<i32>,
    pub builtin_blocks: Vec<i32>,
    /// `refs_`: VAO caches using this interface; `None` = freed slot.
    pub refs: Vec<Option<u64>>,
}
impl GlShaderInterfaceDecl {
    pub fn ref_add(&mut self, cache_id: u64) {
        if let Some(slot) = self.refs.iter_mut().find(|s| s.is_none()) {
            *slot = Some(cache_id);
        } else {
            self.refs.push(Some(cache_id));
        }
    }
    pub fn ref_remove(&mut self, cache_id: u64) {
        if let Some(slot) = self.refs.iter_mut().find(|s| **s == Some(cache_id)) {
            *slot = None; // cannot have duplicates
        }
    }
    pub fn attr_get(&self, name: &str) -> Option<&ShaderInput> {
        self.attrs.iter().find(|a| a.name == name)
    }
    pub fn ubo_get(&self, name: &str) -> Option<&ShaderInput> {
        self.ubos.iter().find(|a| a.name == name)
    }
    pub fn uniform_get(&self, name: &str) -> Option<&ShaderInput> {
        self.uniforms.iter().find(|a| a.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ref_slots_reused() {
        let mut i = GlShaderInterfaceDecl::default();
        i.ref_add(1);
        i.ref_add(2);
        i.ref_remove(1);
        i.ref_add(3);
        assert_eq!(i.refs, vec![Some(3), Some(2)]);
    }
}
