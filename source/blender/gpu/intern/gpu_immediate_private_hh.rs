//! Private immediate-mode interface: the per-context immediate state
//! (vertex buffer cursor, attribute assignment bits, bound shader, batch
//! under construction, wide-line workaround state).

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_immediate_private.hh";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: backend mapped-buffer begin/end are recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BatchHandle(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimType { None, Points, Lines, LineStrip, LineLoop, Tris, TriStrip, TriFan, LineAdj, TriAdj }
impl PrimType {
    pub fn vertices_per_primitive(self) -> usize {
        match self { Self::None => 0, Self::Points => 1, Self::Lines => 2,
            Self::Tris => 3, Self::LineAdj => 4, Self::TriAdj => 6, _ => 1 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VertexFormat {
    pub attributes: Vec<(String, usize)>, // name, component count
    pub stride: usize,
}
impl VertexFormat {
    pub fn clear(&mut self) { self.attributes.clear(); self.stride = 0; }
    pub fn add(&mut self, name: &str, components: usize) -> usize {
        self.attributes.push((name.into(), components));
        self.stride += components * 4;
        self.attributes.len() - 1
    }
    pub fn attr_offset(&self, index: usize) -> Option<usize> {
        if index > self.attributes.len() { return None; }
        Some(self.attributes.iter().take(index).map(|(_, c)| c * 4).sum())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Begin { vertex_len: usize },
    End { vertex_count: usize },
    PolylineWorkaround { offset: u64 },
    Activate, Deactivate,
}

#[derive(Debug)]
pub struct Immediate {
    pub vertex_data_len: usize,
    pub vertex_idx: usize,
    pub vertex_len: usize,
    pub unassigned_attr_bits: u16,
    pub enabled_attr_bits: u16,
    pub prim_type: PrimType,
    pub vertex_format: VertexFormat,
    pub shader: Option<ShaderHandle>,
    pub strict_vertex_len: bool,
    pub batch: Option<BatchHandle>,
    pub prev_builtin_shader: Option<u32>,
    pub builtin_shader_bound: Option<u32>,
    pub uniform_color: [f32; 4],
    pub active: bool,
    pub actions: Vec<Action>,
}
impl Default for Immediate {
    fn default() -> Self {
        Self { vertex_data_len: 0, vertex_idx: 0, vertex_len: 0,
            unassigned_attr_bits: 0, enabled_attr_bits: 0, prim_type: PrimType::None,
            vertex_format: VertexFormat::default(), shader: None, strict_vertex_len: true,
            batch: None, prev_builtin_shader: None, builtin_shader_bound: None,
            uniform_color: [0.0; 4], active: false, actions: Vec::new() }
    }
}
impl Immediate {
    pub fn begin(&mut self, prim: PrimType, vertex_len: usize, strict: bool) {
        self.prim_type = prim;
        self.vertex_len = vertex_len;
        self.vertex_idx = 0;
        self.strict_vertex_len = strict;
        self.enabled_attr_bits = if self.vertex_format.attributes.is_empty() { 0 }
            else { (1u16 << self.vertex_format.attributes.len().min(16)) - 1 };
        self.unassigned_attr_bits = self.enabled_attr_bits;
        self.vertex_data_len = vertex_len * self.vertex_format.stride;
        self.actions.push(Action::Begin { vertex_len });
    }
    pub fn end(&mut self) -> usize {
        let count = self.vertex_idx;
        self.actions.push(Action::End { vertex_count: count });
        self.prim_type = PrimType::None;
        count
    }
    pub fn set_attr_bit(&mut self, attr_id: usize) {
        self.unassigned_attr_bits &= !(1u16 << attr_id.min(15));
    }
    pub fn all_attrs_assigned(&self) -> bool { self.unassigned_attr_bits == 0 }
    pub fn advance_vertex(&mut self) -> bool {
        if self.vertex_idx >= self.vertex_len { return false; }
        self.vertex_idx += 1;
        self.unassigned_attr_bits = self.enabled_attr_bits;
        true
    }
    pub fn polyline_draw_workaround(&mut self, offset: u64) {
        self.actions.push(Action::PolylineWorkaround { offset });
    }
    pub fn activate(&mut self) {
        self.active = true;
        self.actions.push(Action::Activate);
    }
    pub fn deactivate(&mut self) {
        self.active = false;
        self.shader = None;
        self.actions.push(Action::Deactivate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attribute_bits_cycle() {
        let mut imm = Immediate::default();
        imm.vertex_format.add("pos", 3);
        imm.vertex_format.add("color", 4);
        imm.begin(PrimType::Tris, 3, true);
        assert!(!imm.all_attrs_assigned());
        imm.set_attr_bit(0);
        imm.set_attr_bit(1);
        assert!(imm.all_attrs_assigned());
        assert!(imm.advance_vertex());
        assert!(!imm.all_attrs_assigned());
        assert_eq!(imm.end(), 1);
    }
}
