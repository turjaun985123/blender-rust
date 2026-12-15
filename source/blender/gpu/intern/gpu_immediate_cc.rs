// Immediate-mode drawing: vertex format setup, shader binding, begin/end
// with strict or at-most vertex counts, per-vertex attribute values,
// uniforms, texture/UBO binding, uniform colors and theme colors.
// The wide-line workaround reroutes line draws through a polyline shader.
//
// Vertices are accumulated in a CPU mirror; the draw itself is recorded
// as an action over stand-in handles.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_immediate.cc";
pub const ORIGINAL_LINES: u32 = 772;
pub const STATUS: &str = "written-partial: backend buffer upload and draw are recorded as actions; theme palette is a stand-in table";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UniformBufHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BatchHandle(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrimType { #[default] None, Points, Lines, LineStrip, LineLoop, Tris, TriStrip, TriFan,
    LineAdj, TriAdj }
impl PrimType {
    pub fn is_line(self) -> bool {
        matches!(self, Self::Lines | Self::LineStrip | Self::LineLoop | Self::LineAdj)
    }
}

pub fn vertex_count_makes_sense(vertex_len: usize, prim: PrimType) -> bool {
    match prim {
        PrimType::None => vertex_len == 0,
        PrimType::Points => true,
        PrimType::Lines => vertex_len % 2 == 0,
        PrimType::LineStrip | PrimType::LineLoop => vertex_len >= 2,
        PrimType::Tris => vertex_len % 3 == 0,
        PrimType::TriStrip | PrimType::TriFan => vertex_len >= 3,
        PrimType::LineAdj => vertex_len % 4 == 0,
        PrimType::TriAdj => vertex_len % 6 == 0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct VertexFormat {
    pub attributes: Vec<(String, usize)>,
}
impl VertexFormat {
    pub fn clear(&mut self) { self.attributes.clear(); }
    pub fn add(&mut self, name: &str, components: usize) -> usize {
        self.attributes.push((name.into(), components));
        self.attributes.len() - 1
    }
    pub fn stride(&self) -> usize { self.attributes.iter().map(|(_, c)| c * 4).sum() }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    BindShader(ShaderHandle), BindBuiltin(u32), UnbindProgram,
    Draw { prim: PrimType, vertex_count: usize },
    DrawBatch(BatchHandle),
    BindTexture { name: String, tex: TextureHandle },
    BindUniformBuf { name: String, ubo: UniformBufHandle },
    WideLineStart, WideLineEnd,
    PolylineWorkaround { offset: u64 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue { Float(f32), Vec2([f32; 2]), Vec3([f32; 3]), Vec4([f32; 4]),
    Int(i32), Mat4([f32; 16]), Vec4Array(Vec<[f32; 4]>) }

#[derive(Debug, Default)]
pub struct ImmediateMode {
    pub format: VertexFormat,
    pub shader: Option<ShaderHandle>,
    pub builtin: Option<u32>,
    pub prim: PrimType,
    pub vertices: Vec<Vec<f32>>,
    current: Vec<f32>,
    assigned: u16,
    capacity: usize,
    strict: bool,
    in_batch: bool,
    pub uniform_color: [f32; 4],
    pub uniforms: HashMap<String, UniformValue>,
    pub line_width: f32,
    pub viewport: [f32; 4],
    pub actions: Vec<Action>,
}
impl ImmediateMode {
    pub fn new() -> Self { Self { prim: PrimType::None, line_width: 1.0, ..Default::default() } }
    pub fn activate(&mut self) { self.format.clear(); }
    pub fn deactivate(&mut self) {
        self.shader = None;
        self.builtin = None;
        self.vertices.clear();
    }
    pub fn bind_shader(&mut self, shader: ShaderHandle) {
        self.shader = Some(shader);
        self.builtin = None;
        self.actions.push(Action::BindShader(shader));
    }
    pub fn bind_builtin(&mut self, builtin: u32) {
        self.builtin = Some(builtin);
        self.shader = Some(ShaderHandle(builtin));
        self.actions.push(Action::BindBuiltin(builtin));
    }
    pub fn unbind_program(&mut self) {
        self.shader = None;
        self.builtin = None;
        self.actions.push(Action::UnbindProgram);
    }
    pub fn is_shader_bound(&self) -> bool { self.shader.is_some() }
    pub fn get_shader(&self) -> Option<ShaderHandle> { self.shader }

    fn wide_line_needed(&self, prim: PrimType) -> bool {
        prim.is_line() && self.line_width > 1.0 && self.builtin.is_some()
    }
    pub fn begin(&mut self, prim: PrimType, vertex_len: usize) {
        self.begin_ex(prim, vertex_len, true, false);
    }
    pub fn begin_at_most(&mut self, prim: PrimType, vertex_len: usize) {
        self.begin_ex(prim, vertex_len, false, false);
    }
    pub fn begin_batch(&mut self, prim: PrimType, vertex_len: usize) -> BatchHandle {
        self.begin_ex(prim, vertex_len, true, true);
        BatchHandle(1)
    }
    pub fn begin_batch_at_most(&mut self, prim: PrimType, vertex_len: usize) -> BatchHandle {
        self.begin_ex(prim, vertex_len, false, true);
        BatchHandle(1)
    }
    fn begin_ex(&mut self, prim: PrimType, vertex_len: usize, strict: bool, batch: bool) {
        if self.wide_line_needed(prim) {
            self.actions.push(Action::WideLineStart);
        }
        self.prim = prim;
        self.capacity = vertex_len;
        self.strict = strict;
        self.in_batch = batch;
        self.vertices.clear();
        self.current = vec![0.0; self.format.attributes.iter().map(|(_, c)| *c).sum()];
        self.assigned = 0;
    }
    pub fn end(&mut self) -> Result<usize, String> {
        let count = self.vertices.len();
        if self.strict && count != self.capacity {
            return Err(format!("expected {} vertices, got {count}", self.capacity));
        }
        if count > self.capacity {
            return Err("more vertices than reserved".into());
        }
        if !vertex_count_makes_sense(count, self.prim) && self.strict {
            return Err("vertex count does not fit primitive type".into());
        }
        if self.in_batch {
            self.actions.push(Action::DrawBatch(BatchHandle(1)));
        } else {
            self.actions.push(Action::Draw { prim: self.prim, vertex_count: count });
        }
        if self.wide_line_needed(self.prim) {
            self.actions.push(Action::WideLineEnd);
        }
        self.prim = PrimType::None;
        Ok(count)
    }
    pub fn polyline_draw_workaround(&mut self, offset: u64) {
        self.actions.push(Action::PolylineWorkaround { offset });
    }

    fn attr_offset(&self, attr_id: usize) -> Option<usize> {
        if attr_id >= self.format.attributes.len() { return None; }
        Some(self.format.attributes.iter().take(attr_id).map(|(_, c)| *c).sum())
    }
    fn set_attr(&mut self, attr_id: usize, values: &[f32]) {
        if let Some(offset) = self.attr_offset(attr_id) {
            let components = self.format.attributes[attr_id].1;
            for (i, value) in values.iter().take(components).enumerate() {
                if offset + i < self.current.len() { self.current[offset + i] = *value; }
            }
            self.assigned |= 1 << attr_id.min(15);
        }
    }
    pub fn attr_1f(&mut self, id: usize, x: f32) { self.set_attr(id, &[x]); }
    pub fn attr_2f(&mut self, id: usize, x: f32, y: f32) { self.set_attr(id, &[x, y]); }
    pub fn attr_3f(&mut self, id: usize, x: f32, y: f32, z: f32) {
        self.set_attr(id, &[x, y, z]);
    }
    pub fn attr_4f(&mut self, id: usize, x: f32, y: f32, z: f32, w: f32) {
        self.set_attr(id, &[x, y, z, w]);
    }
    pub fn attr_1u(&mut self, id: usize, x: u32) { self.set_attr(id, &[x as f32]); }
    pub fn attr_2i(&mut self, id: usize, x: i32, y: i32) {
        self.set_attr(id, &[x as f32, y as f32]);
    }
    pub fn attr_2fv(&mut self, id: usize, data: [f32; 2]) { self.set_attr(id, &data); }
    pub fn attr_3fv(&mut self, id: usize, data: [f32; 3]) { self.set_attr(id, &data); }
    pub fn attr_4fv(&mut self, id: usize, data: [f32; 4]) { self.set_attr(id, &data); }
    pub fn attr_4ub(&mut self, id: usize, r: u8, g: u8, b: u8, a: u8) {
        self.set_attr(id, &[r as f32 / 255.0, g as f32 / 255.0,
                            b as f32 / 255.0, a as f32 / 255.0]);
    }
    pub fn attr_4ubv(&mut self, id: usize, data: [u8; 4]) {
        self.attr_4ub(id, data[0], data[1], data[2], data[3]);
    }
    pub fn attr_skip(&mut self, id: usize) { self.assigned |= 1 << id.min(15); }

    fn end_vertex(&mut self) {
        self.vertices.push(self.current.clone());
        self.assigned = 0;
    }
    pub fn vertex_2f(&mut self, id: usize, x: f32, y: f32) {
        self.attr_2f(id, x, y); self.end_vertex();
    }
    pub fn vertex_3f(&mut self, id: usize, x: f32, y: f32, z: f32) {
        self.attr_3f(id, x, y, z); self.end_vertex();
    }
    pub fn vertex_4f(&mut self, id: usize, x: f32, y: f32, z: f32, w: f32) {
        self.attr_4f(id, x, y, z, w); self.end_vertex();
    }
    pub fn vertex_2i(&mut self, id: usize, x: i32, y: i32) {
        self.attr_2i(id, x, y); self.end_vertex();
    }
    pub fn vertex_2fv(&mut self, id: usize, data: [f32; 2]) {
        self.attr_2fv(id, data); self.end_vertex();
    }
    pub fn vertex_3fv(&mut self, id: usize, data: [f32; 3]) {
        self.attr_3fv(id, data); self.end_vertex();
    }
    pub fn vertex_2iv(&mut self, id: usize, data: [i32; 2]) {
        self.attr_2i(id, data[0], data[1]); self.end_vertex();
    }

    pub fn uniform_1f(&mut self, name: &str, x: f32) {
        self.uniforms.insert(name.into(), UniformValue::Float(x));
    }
    pub fn uniform_2f(&mut self, name: &str, x: f32, y: f32) {
        self.uniforms.insert(name.into(), UniformValue::Vec2([x, y]));
    }
    pub fn uniform_3f(&mut self, name: &str, x: f32, y: f32, z: f32) {
        self.uniforms.insert(name.into(), UniformValue::Vec3([x, y, z]));
    }
    pub fn uniform_4f(&mut self, name: &str, x: f32, y: f32, z: f32, w: f32) {
        self.uniforms.insert(name.into(), UniformValue::Vec4([x, y, z, w]));
    }
    pub fn uniform_4fv(&mut self, name: &str, data: [f32; 4]) {
        self.uniforms.insert(name.into(), UniformValue::Vec4(data));
    }
    pub fn uniform_array_4fv(&mut self, name: &str, data: Vec<[f32; 4]>) {
        self.uniforms.insert(name.into(), UniformValue::Vec4Array(data));
    }
    pub fn uniform_matrix_4fv(&mut self, name: &str, data: [f32; 16]) {
        self.uniforms.insert(name.into(), UniformValue::Mat4(data));
    }
    pub fn uniform_1i(&mut self, name: &str, x: i32) {
        self.uniforms.insert(name.into(), UniformValue::Int(x));
    }
    pub fn bind_texture(&mut self, name: &str, tex: TextureHandle) {
        self.actions.push(Action::BindTexture { name: name.into(), tex });
    }
    pub fn bind_uniform_buf(&mut self, name: &str, ubo: UniformBufHandle) {
        self.actions.push(Action::BindUniformBuf { name: name.into(), ubo });
    }

    pub fn uniform_color_4f(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.uniform_color = [r, g, b, a];
        self.uniform_4fv("color", self.uniform_color);
    }
    pub fn uniform_color_3f(&mut self, r: f32, g: f32, b: f32) {
        self.uniform_color_4f(r, g, b, 1.0);
    }
    pub fn uniform_color_3fv_alpha(&mut self, rgb: [f32; 3], a: f32) {
        self.uniform_color_4f(rgb[0], rgb[1], rgb[2], a);
    }
    pub fn uniform_color_4ub(&mut self, r: u8, g: u8, b: u8, a: u8) {
        self.uniform_color_4f(r as f32 / 255.0, g as f32 / 255.0,
                               b as f32 / 255.0, a as f32 / 255.0);
    }
    pub fn uniform_color_3ubv_alpha(&mut self, rgb: [u8; 3], a: u8) {
        self.uniform_color_4ub(rgb[0], rgb[1], rgb[2], a);
    }
    /// Stand-in theme palette: deterministic color per theme id.
    pub fn theme_color(color_id: i32) -> [f32; 4] {
        let v = (color_id.unsigned_abs() % 256) as f32 / 255.0;
        [v, v, v, 1.0]
    }
    pub fn uniform_theme_color(&mut self, color_id: i32) {
        let c = Self::theme_color(color_id);
        self.uniform_color_4f(c[0], c[1], c[2], c[3]);
    }
    pub fn uniform_theme_color_alpha(&mut self, color_id: i32, alpha: f32) {
        let c = Self::theme_color(color_id);
        self.uniform_color_4f(c[0], c[1], c[2], alpha);
    }
    pub fn uniform_theme_color_shade(&mut self, color_id: i32, offset: i32) {
        let c = Self::theme_color(color_id);
        let shade = offset as f32 / 255.0;
        self.uniform_color_4f(c[0] + shade, c[1] + shade, c[2] + shade, c[3]);
    }
    pub fn uniform_theme_color_blend(&mut self, id1: i32, id2: i32, fac: f32) {
        let a = Self::theme_color(id1);
        let b = Self::theme_color(id2);
        let mix = |x: f32, y: f32| x + (y - x) * fac.clamp(0.0, 1.0);
        self.uniform_color_4f(mix(a[0], b[0]), mix(a[1], b[1]),
                              mix(a[2], b[2]), mix(a[3], b[3]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_triangle() {
        let mut imm = ImmediateMode::new();
        imm.activate();
        let pos = imm.format.add("pos", 2);
        imm.bind_builtin(1);
        imm.begin(PrimType::Tris, 3);
        imm.vertex_2f(pos, 0.0, 0.0);
        imm.vertex_2f(pos, 1.0, 0.0);
        imm.vertex_2f(pos, 0.0, 1.0);
        assert_eq!(imm.end().unwrap(), 3);
        assert!(vertex_count_makes_sense(4, PrimType::Lines));
        assert!(!vertex_count_makes_sense(4, PrimType::Tris));
    }
    #[test]
    fn at_most_allows_fewer() {
        let mut imm = ImmediateMode::new();
        let pos = imm.format.add("pos", 2);
        imm.begin_at_most(PrimType::Points, 10);
        imm.vertex_2f(pos, 0.0, 0.0);
        assert_eq!(imm.end().unwrap(), 1);
    }
}
