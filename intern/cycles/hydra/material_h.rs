//! Rust port of `intern/cycles/hydra/material.h`: declaration of the
//! Hydra material sprim owning one Cycles shader and its node table.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/material.h";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: HdMaterial base, Shader/ShaderNode and schema types are stand-ins";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaterialDirty { pub resource: bool, pub params: bool }
impl MaterialDirty {
    pub const INITIAL: Self = Self { resource: true, params: true };
    pub const CLEAN: Self = Self { resource: false, params: false };
    pub fn any(&self) -> bool { self.resource || self.params }
}

/// One built node plus the USD->Cycles mapping that produced it, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeDesc {
    pub node_type: String,
    pub mapping: Option<String>, // e.g. "UsdPreviewSurface"
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesMaterial {
    pub id: String,
    pub shader: Option<String>,
    pub nodes: HashMap<String, NodeDesc>,
    pub dirty: MaterialDirty,
    pub finalized: bool,
}
impl HdCyclesMaterial {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), dirty: MaterialDirty::INITIAL, ..Default::default() }
    }
    pub fn initial_dirty_bits_mask(&self) -> MaterialDirty { MaterialDirty::INITIAL }
    pub fn cycles_shader(&self) -> Option<&str> { self.shader.as_deref() }
    /// Parameter-only updates are possible once a graph exists and the
    /// resource itself is not dirty.
    pub fn can_update_parameters_only(&self, dirty: MaterialDirty) -> bool {
        !self.nodes.is_empty() && !dirty.resource
    }
    pub fn interface() -> &'static [&'static str] {
        &["GetInitialDirtyBitsMask", "Sync", "Finalize", "GetCyclesShader",
          "UpdateParameters", "UpdateConnections", "BuildShaderGraph"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parameter_only_gate() {
        let mut m = HdCyclesMaterial::new("/mat");
        assert!(!m.can_update_parameters_only(MaterialDirty::INITIAL));
        m.nodes.insert("/n".into(), NodeDesc { node_type: "principled_bsdf".into(),
                                               mapping: None });
        assert!(m.can_update_parameters_only(
            MaterialDirty { resource: false, params: true }));
        assert!(!m.can_update_parameters_only(MaterialDirty::INITIAL));
    }
}
