//! Rust mirror of `source/blender/gpu/opengl/gl_vertex_array.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_vertex_array.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

pub type GlUint = u32;

/// Stand-in for one vertex-format attribute (name aliases included).
#[derive(Clone, Debug, Default)]
pub struct VertAttr {
    pub names: Vec<String>,
    pub comp_len: u32,
    pub comp_type_gl: u32,
    pub fetch_int: bool,
    pub offset: u32,
    pub type_size: u32,
}
/// Stand-in for `GPUVertFormat`.
#[derive(Clone, Debug, Default)]
pub struct VertFormat {
    pub attrs: Vec<VertAttr>,
    pub stride: u32,
    pub deinterleaved: bool,
}
/// Stand-in for one shader-interface attribute input.
#[derive(Clone, Debug)]
pub struct ShaderAttrInput { pub name: String, pub location: i32 }
/// Stand-in for `ShaderInterface` as used by the binding update.
#[derive(Clone, Debug, Default)]
pub struct ShaderInterface {
    pub attrs: Vec<ShaderAttrInput>,
    pub enabled_attr_mask: u16,
}
impl ShaderInterface {
    pub fn attr_get(&self, name: &str) -> Option<&ShaderAttrInput> {
        self.attrs.iter().find(|a| a.name == name)
    }
}
/// Stand-in for a batch's vertex buffers + optional index buffer.
#[derive(Clone, Debug, Default)]
pub struct BatchStandIn {
    /// `(vbo_id, format, vertex_len)` per slot; `None` = empty slot.
    pub verts: Vec<Option<(GlUint, VertFormat, u32)>>,
    pub elem_ibo: Option<GlUint>,
    pub default_attr_vbo: GlUint,
}

/// The two `GLVertArray::update_bindings` overloads, as a request type:
/// either a whole batch, or immediate mode (`v_first` + format).
#[derive(Clone, Debug)]
pub enum UpdateBindings<'a> {
    Batch { vao: GlUint, batch: &'a BatchStandIn, interface: &'a ShaderInterface },
    Immediate { vao: GlUint, v_first: u32, format: &'a VertFormat,
                interface: &'a ShaderInterface },
}
impl UpdateBindings<'_> {
    pub fn vao(&self) -> GlUint {
        match self { Self::Batch { vao, .. } | Self::Immediate { vao, .. } => *vao }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interface_lookup() {
        let iface = ShaderInterface { attrs: vec![
            ShaderAttrInput { name: "pos".into(), location: 0 },
            ShaderAttrInput { name: "nor".into(), location: -1 }],
            enabled_attr_mask: 0b11 };
        assert_eq!(iface.attr_get("pos").unwrap().location, 0);
        assert!(iface.attr_get("uv").is_none());
    }
}
