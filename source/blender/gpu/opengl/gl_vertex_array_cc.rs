//! Rust mirror of `source/blender/gpu/opengl/gl_vertex_array.cc`.
//! VAO attribute-binding logic over stand-ins; GL calls recorded.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_vertex_array.cc";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str =
    "written-partial: real GL VAO state/driver calls replaced by recorded actions over stand-in batch/interface";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_FLOAT: GlEnum = 0x1406;
/// `GPU_BATCH_VBO_MAX_LEN` slots scanned in reverse order.
pub const BATCH_VBO_MAX_LEN: usize = 16;

#[derive(Clone, Debug, Default)]
pub struct VertAttr {
    pub names: Vec<String>,
    pub comp_len: u32,
    pub comp_type_gl: GlEnum,
    /// `GPU_FETCH_INT`; float / int-to-float-unit use the float pointer.
    pub fetch_int: bool,
    pub offset: u32,
    pub type_size: u32,
}
#[derive(Clone, Debug, Default)]
pub struct VertFormat { pub attrs: Vec<VertAttr>, pub stride: u32, pub deinterleaved: bool }
#[derive(Clone, Debug)]
pub struct ShaderAttrInput { pub name: String, pub location: i32 }
#[derive(Clone, Debug, Default)]
pub struct ShaderInterface { pub attrs: Vec<ShaderAttrInput>, pub enabled_attr_mask: u16 }
impl ShaderInterface {
    pub fn attr_get(&self, name: &str) -> Option<&ShaderAttrInput> {
        self.attrs.iter().find(|a| a.name == name)
    }
}
#[derive(Clone, Debug, Default)]
pub struct BatchStandIn {
    pub verts: Vec<Option<(GlUint, VertFormat, u32)>>,
    pub elem_ibo: Option<GlUint>,
    pub default_attr_vbo: GlUint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    BindVertexArray { vao: GlUint },
    BindArrayBuffer { vbo: GlUint },
    EnableVertexAttribArray { location: u32 },
    VertexAttribDivisor { location: u32, divisor: u32 },
    VertexAttribPointer { location: u32, comp_len: u32, ty: GlEnum,
                          normalized: bool, stride: u32, offset: usize },
    VertexAttribIPointer { location: u32, comp_len: u32, ty: GlEnum,
                           stride: u32, offset: usize },
    BindVertexBuffer { binding: u32, vbo: GlUint, offset: usize, stride: usize },
    VertexAttribFormat { location: u32, comp_len: u32, ty: GlEnum, normalized: bool, offset: u32 },
    VertexAttribBinding { location: u32, binding: u32 },
    BindElementBuffer { ibo: GlUint },
}

/// `vbo_bind`: enable/point every attribute the interface consumes;
/// returns the enabled-attribute bitmask. Deinterleaved formats lay
/// attributes out as successive blocks of `v_len` elements.
pub fn vbo_bind(interface: &ShaderInterface, format: &VertFormat, v_first: u32,
                v_len: u32, use_instancing: bool, actions: &mut Vec<GlAction>) -> u16 {
    let mut enabled: u16 = 0;
    let mut stride = format.stride;
    let mut offset: u32 = 0;
    let divisor = u32::from(use_instancing);
    for (a_idx, attr) in format.attrs.iter().enumerate() {
        if format.deinterleaved {
            offset += if a_idx == 0 { 0 } else {
                format.attrs[a_idx - 1].type_size * v_len
            };
            stride = attr.type_size;
        } else {
            offset = attr.offset;
        }
        let pointer = offset as usize + v_first as usize * stride as usize;
        for name in &attr.names {
            let Some(input) = interface.attr_get(name) else { continue };
            if input.location == -1 { continue; }
            let location = input.location as u32;
            enabled |= 1 << location;
            actions.push(GlAction::EnableVertexAttribArray { location });
            actions.push(GlAction::VertexAttribDivisor { location, divisor });
            if attr.fetch_int {
                actions.push(GlAction::VertexAttribIPointer { location,
                    comp_len: attr.comp_len, ty: attr.comp_type_gl, stride, offset: pointer });
            } else {
                actions.push(GlAction::VertexAttribPointer { location,
                    comp_len: attr.comp_len, ty: attr.comp_type_gl,
                    normalized: true, stride, offset: pointer });
            }
        }
    }
    enabled
}

/// Batch overload: VBOs in reverse slot order (first VBO wins attribute
/// overrides), unfilled interface attributes get the default attribute
/// buffer (0,0,0,1), then the index buffer is bound into the VAO.
pub fn update_bindings_batch(vao: GlUint, batch: &BatchStandIn,
                             interface: &ShaderInterface) -> Vec<GlAction> {
    let mut actions = vec![GlAction::BindVertexArray { vao }];
    let mut attr_mask = interface.enabled_attr_mask;
    for v in (0..BATCH_VBO_MAX_LEN).rev() {
        if let Some(Some((vbo, format, vertex_len))) = batch.verts.get(v) {
            actions.push(GlAction::BindArrayBuffer { vbo: *vbo });
            attr_mask &= !vbo_bind(interface, format, 0, *vertex_len, false, &mut actions);
        }
    }
    if attr_mask != 0 {
        for a in 0..16u32 {
            if attr_mask & (1 << a) != 0 {
                actions.push(GlAction::BindVertexBuffer {
                    binding: a, vbo: batch.default_attr_vbo, offset: 0, stride: 0 });
                actions.push(GlAction::EnableVertexAttribArray { location: a });
                actions.push(GlAction::VertexAttribFormat { location: a, comp_len: 4,
                    ty: GL_FLOAT, normalized: false, offset: 0 });
                actions.push(GlAction::VertexAttribBinding { location: a, binding: a });
            }
        }
    }
    if let Some(ibo) = batch.elem_ibo {
        actions.push(GlAction::BindElementBuffer { ibo });
    }
    actions
}

/// Immediate-mode overload.
pub fn update_bindings_immediate(vao: GlUint, v_first: u32, format: &VertFormat,
                                 interface: &ShaderInterface) -> Vec<GlAction> {
    let mut actions = vec![GlAction::BindVertexArray { vao }];
    vbo_bind(interface, format, v_first, 0, false, &mut actions);
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (VertFormat, ShaderInterface) {
        let format = VertFormat { stride: 24, deinterleaved: false, attrs: vec![
            VertAttr { names: vec!["pos".into()], comp_len: 3, comp_type_gl: GL_FLOAT,
                       fetch_int: false, offset: 0, type_size: 12 },
            VertAttr { names: vec!["id".into(), "unused".into()], comp_len: 1,
                       comp_type_gl: 0x1404, fetch_int: true, offset: 12, type_size: 4 },
        ]};
        let iface = ShaderInterface { enabled_attr_mask: 0b111, attrs: vec![
            ShaderAttrInput { name: "pos".into(), location: 0 },
            ShaderAttrInput { name: "id".into(), location: 1 },
            ShaderAttrInput { name: "col".into(), location: 2 },
        ]};
        (format, iface)
    }
    #[test]
    fn batch_fills_missing_attribute_with_default() {
        let (format, iface) = fixture();
        let batch = BatchStandIn { verts: vec![Some((10, format, 100))],
                                   elem_ibo: Some(20), default_attr_vbo: 30 };
        let actions = update_bindings_batch(1, &batch, &iface);
        // col (location 2) unfilled -> default buffer binding.
        assert!(actions.contains(&GlAction::BindVertexBuffer {
            binding: 2, vbo: 30, offset: 0, stride: 0 }));
        assert!(matches!(actions.last(), Some(GlAction::BindElementBuffer { ibo: 20 })));
        assert!(actions.iter().any(|a| matches!(a,
            GlAction::VertexAttribIPointer { location: 1, offset: 12, .. })));
    }
    #[test]
    fn deinterleaved_offsets() {
        let (mut format, iface) = fixture();
        format.deinterleaved = true;
        let mut actions = Vec::new();
        let mask = vbo_bind(&iface, &format, 0, 100, true, &mut actions);
        assert_eq!(mask, 0b011);
        // Second attribute block starts after 100 * 12 bytes.
        assert!(actions.iter().any(|a| matches!(a,
            GlAction::VertexAttribIPointer { offset: 1200, stride: 4, .. })));
        assert!(actions.iter().any(|a| matches!(a,
            GlAction::VertexAttribDivisor { divisor: 1, .. })));
    }
}
