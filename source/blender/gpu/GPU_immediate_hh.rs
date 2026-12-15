//! Rust port of upstream Blender file `source/blender/gpu/GPU_immediate.hh`.
//! Upstream commit: 7d892b4e. Immediate-mode vertex submission: attributes, uniforms, textures and colors recorded per draw.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_immediate.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 149;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend vertex streaming, shader binding and theme-color lookup omitted";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum PrimType {
    #[default]
    Points = 0, Lines, Tris, LineStrip, LineLoop, TriStrip, TriFan,
    LinesAdj, TrisAdj, LineStripAdj, None,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UniformBufId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BatchId(pub u32);

/// One attribute value written for the current vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttrValue {
    F1(f32), F2([f32; 2]), F3([f32; 3]), F4([f32; 4]),
    I2([i32; 2]), U1(u32), Ub4([u8; 4]), Skip,
}
impl AttrValue {
    pub fn components(self) -> usize {
        match self {
            Self::F1(_) | Self::U1(_) => 1,
            Self::F2(_) | Self::I2(_) => 2,
            Self::F3(_) => 3,
            Self::F4(_) | Self::Ub4(_) => 4,
            Self::Skip => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue {
    I1(i32), B1(bool), F1(f32), F2([f32; 2]), F3([f32; 3]), F4([f32; 4]),
    Array4(Vec<[f32; 4]>), Mat4([[f32; 4]; 4]),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImmAction {
    BindShader(ShaderId),
    UnbindProgram,
    Begin { prim: PrimType, vertex_len: u32, at_most: bool },
    End { vertices_written: u32 },
    BeginBatch { prim: PrimType, vertex_len: u32, at_most: bool, batch: BatchId },
    Uniform { name: String, value: UniformValue },
    BindTexture { name: String, texture: TextureId, sampler_state: Option<u32> },
    BindUniformBuf { name: String, ubo: UniformBufId },
    UniformColor([f32; 4]),
    BindBuiltinProgram(u32),
    ThemeColor { color_id: i32, alpha: Option<f32>, shade: Option<i32>,
                 alpha_offset: Option<i32>, blend_with: Option<(i32, f32)> },
}

/// Immediate-mode state: current shader, open draw, per-vertex
/// attribute writes. Vertex-closing calls (`vertex_*`) finalize one
/// vertex from the attributes written since the previous one.
#[derive(Clone, Debug, Default)]
pub struct Immediate {
    pub shader: Option<ShaderId>,
    pub prim: Option<PrimType>,
    pub vertex_capacity: u32,
    pub at_most: bool,
    pub vertices: Vec<Vec<(u32, AttrValue)>>,
    current: Vec<(u32, AttrValue)>,
    next_batch: u32,
    pub actions: Vec<ImmAction>,
}
impl Immediate {
    pub fn new() -> Self { Self { next_batch: 1, ..Self::default() } }
    /// Attribute id the position attribute conventionally occupies is
    /// format-dependent; the mirror exposes the count of distinct ids
    /// seen so callers can sanity-check their format.
    pub fn vertex_format_attr_count(&self) -> usize {
        let mut ids: Vec<u32> = self.vertices.iter().flatten().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.len()
    }
    pub fn bind_shader(&mut self, shader: ShaderId) {
        self.shader = Some(shader);
        self.actions.push(ImmAction::BindShader(shader));
    }
    pub fn unbind_program(&mut self) {
        self.shader = None;
        self.actions.push(ImmAction::UnbindProgram);
    }
    pub fn is_shader_bound(&self) -> bool { self.shader.is_some() }
    pub fn begin(&mut self, prim: PrimType, vertex_len: u32) {
        self.begin_ex(prim, vertex_len, false);
    }
    pub fn begin_at_most(&mut self, prim: PrimType, max_vertex_len: u32) {
        self.begin_ex(prim, max_vertex_len, true);
    }
    fn begin_ex(&mut self, prim: PrimType, vertex_len: u32, at_most: bool) {
        self.prim = Some(prim);
        self.vertex_capacity = vertex_len;
        self.at_most = at_most;
        self.vertices.clear();
        self.current.clear();
        self.actions.push(ImmAction::Begin { prim, vertex_len, at_most });
    }
    /// Closes the draw; returns vertices written. Exact-length draws
    /// report a mismatch through `end_checked`.
    pub fn end(&mut self) -> u32 {
        let written = self.vertices.len() as u32;
        self.prim = None;
        self.actions.push(ImmAction::End { vertices_written: written });
        written
    }
    pub fn end_checked(&mut self) -> Result<u32, String> {
        let written = self.vertices.len() as u32;
        if !self.at_most && written != self.vertex_capacity {
            return Err(format!("expected {} vertices, wrote {}", self.vertex_capacity, written));
        }
        if self.at_most && written > self.vertex_capacity {
            return Err(format!("wrote {} over capacity {}", written, self.vertex_capacity));
        }
        Ok(self.end())
    }
    pub fn begin_batch(&mut self, prim: PrimType, vertex_len: u32) -> BatchId {
        self.begin_batch_ex(prim, vertex_len, false)
    }
    pub fn begin_batch_at_most(&mut self, prim: PrimType, vertex_len: u32) -> BatchId {
        self.begin_batch_ex(prim, vertex_len, true)
    }
    fn begin_batch_ex(&mut self, prim: PrimType, vertex_len: u32, at_most: bool) -> BatchId {
        let batch = BatchId(self.next_batch);
        self.next_batch += 1;
        self.prim = Some(prim);
        self.vertex_capacity = vertex_len;
        self.at_most = at_most;
        self.vertices.clear();
        self.actions.push(ImmAction::BeginBatch { prim, vertex_len, at_most, batch });
        batch
    }

    fn attr(&mut self, attr_id: u32, value: AttrValue) {
        self.current.retain(|(id, _)| *id != attr_id);
        self.current.push((attr_id, value));
    }
    pub fn attr_1f(&mut self, id: u32, x: f32) { self.attr(id, AttrValue::F1(x)); }
    pub fn attr_2f(&mut self, id: u32, x: f32, y: f32) { self.attr(id, AttrValue::F2([x, y])); }
    pub fn attr_3f(&mut self, id: u32, x: f32, y: f32, z: f32) {
        self.attr(id, AttrValue::F3([x, y, z]));
    }
    pub fn attr_4f(&mut self, id: u32, x: f32, y: f32, z: f32, w: f32) {
        self.attr(id, AttrValue::F4([x, y, z, w]));
    }
    pub fn attr_2i(&mut self, id: u32, x: i32, y: i32) { self.attr(id, AttrValue::I2([x, y])); }
    pub fn attr_1u(&mut self, id: u32, x: u32) { self.attr(id, AttrValue::U1(x)); }
    pub fn attr_2fv(&mut self, id: u32, data: [f32; 2]) { self.attr(id, AttrValue::F2(data)); }
    pub fn attr_3fv(&mut self, id: u32, data: [f32; 3]) { self.attr(id, AttrValue::F3(data)); }
    pub fn attr_4fv(&mut self, id: u32, data: [f32; 4]) { self.attr(id, AttrValue::F4(data)); }
    pub fn attr_4ub(&mut self, id: u32, r: u8, g: u8, b: u8, a: u8) {
        self.attr(id, AttrValue::Ub4([r, g, b, a]));
    }
    pub fn attr_4ubv(&mut self, id: u32, data: [u8; 4]) { self.attr(id, AttrValue::Ub4(data)); }
    pub fn attr_skip(&mut self, id: u32) { self.attr(id, AttrValue::Skip); }

    fn close_vertex(&mut self) {
        self.vertices.push(std::mem::take(&mut self.current));
    }
    pub fn vertex_2f(&mut self, id: u32, x: f32, y: f32) {
        self.attr_2f(id, x, y); self.close_vertex();
    }
    pub fn vertex_3f(&mut self, id: u32, x: f32, y: f32, z: f32) {
        self.attr_3f(id, x, y, z); self.close_vertex();
    }
    pub fn vertex_4f(&mut self, id: u32, x: f32, y: f32, z: f32, w: f32) {
        self.attr_4f(id, x, y, z, w); self.close_vertex();
    }
    pub fn vertex_2i(&mut self, id: u32, x: i32, y: i32) {
        self.attr_2i(id, x, y); self.close_vertex();
    }
    pub fn vertex_2fv(&mut self, id: u32, data: [f32; 2]) {
        self.attr_2fv(id, data); self.close_vertex();
    }
    pub fn vertex_3fv(&mut self, id: u32, data: [f32; 3]) {
        self.attr_3fv(id, data); self.close_vertex();
    }
    pub fn vertex_2iv(&mut self, id: u32, data: [i32; 2]) {
        self.attr_2i(id, data[0], data[1]); self.close_vertex();
    }

    fn uniform(&mut self, name: &str, value: UniformValue) {
        self.actions.push(ImmAction::Uniform { name: name.to_string(), value });
    }
    pub fn uniform_1i(&mut self, name: &str, x: i32) { self.uniform(name, UniformValue::I1(x)); }
    pub fn uniform_1f(&mut self, name: &str, x: f32) { self.uniform(name, UniformValue::F1(x)); }
    pub fn uniform_2f(&mut self, name: &str, x: f32, y: f32) {
        self.uniform(name, UniformValue::F2([x, y]));
    }
    pub fn uniform_2fv(&mut self, name: &str, data: [f32; 2]) {
        self.uniform(name, UniformValue::F2(data));
    }
    pub fn uniform_3f(&mut self, name: &str, x: f32, y: f32, z: f32) {
        self.uniform(name, UniformValue::F3([x, y, z]));
    }
    pub fn uniform_3fv(&mut self, name: &str, data: [f32; 3]) {
        self.uniform(name, UniformValue::F3(data));
    }
    pub fn uniform_4f(&mut self, name: &str, x: f32, y: f32, z: f32, w: f32) {
        self.uniform(name, UniformValue::F4([x, y, z, w]));
    }
    pub fn uniform_4fv(&mut self, name: &str, data: [f32; 4]) {
        self.uniform(name, UniformValue::F4(data));
    }
    pub fn uniform_array_4fv(&mut self, bare_name: &str, data: &[[f32; 4]]) {
        self.uniform(bare_name, UniformValue::Array4(data.to_vec()));
    }
    pub fn uniform_matrix_4fv(&mut self, name: &str, data: [[f32; 4]; 4]) {
        self.uniform(name, UniformValue::Mat4(data));
    }
    pub fn bind_texture(&mut self, name: &str, tex: TextureId) {
        self.actions.push(ImmAction::BindTexture {
            name: name.to_string(), texture: tex, sampler_state: None });
    }
    pub fn bind_texture_sampler(&mut self, name: &str, tex: TextureId, state: u32) {
        self.actions.push(ImmAction::BindTexture {
            name: name.to_string(), texture: tex, sampler_state: Some(state) });
    }
    pub fn bind_uniform_buf(&mut self, name: &str, ubo: UniformBufId) {
        self.actions.push(ImmAction::BindUniformBuf { name: name.to_string(), ubo });
    }

    fn color(&mut self, rgba: [f32; 4]) {
        self.actions.push(ImmAction::UniformColor(rgba));
    }
    pub fn uniform_color_4f(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.color([r, g, b, a]);
    }
    pub fn uniform_color_4fv(&mut self, rgba: [f32; 4]) { self.color(rgba); }
    pub fn uniform_color_3f(&mut self, r: f32, g: f32, b: f32) { self.color([r, g, b, 1.0]); }
    pub fn uniform_color_3fv(&mut self, rgb: [f32; 3]) {
        self.color([rgb[0], rgb[1], rgb[2], 1.0]);
    }
    pub fn uniform_color_3fv_alpha(&mut self, rgb: [f32; 3], a: f32) {
        self.color([rgb[0], rgb[1], rgb[2], a]);
    }
    fn ub(v: u8) -> f32 { f32::from(v) / 255.0 }
    pub fn uniform_color_3ub(&mut self, r: u8, g: u8, b: u8) {
        self.color([Self::ub(r), Self::ub(g), Self::ub(b), 1.0]);
    }
    pub fn uniform_color_4ub(&mut self, r: u8, g: u8, b: u8, a: u8) {
        self.color([Self::ub(r), Self::ub(g), Self::ub(b), Self::ub(a)]);
    }
    pub fn uniform_color_3ubv(&mut self, rgb: [u8; 3]) {
        self.uniform_color_3ub(rgb[0], rgb[1], rgb[2]);
    }
    pub fn uniform_color_3ubv_alpha(&mut self, rgb: [u8; 3], a: u8) {
        self.uniform_color_4ub(rgb[0], rgb[1], rgb[2], a);
    }
    pub fn uniform_color_4ubv(&mut self, rgba: [u8; 4]) {
        self.uniform_color_4ub(rgba[0], rgba[1], rgba[2], rgba[3]);
    }
    pub fn bind_builtin_program(&mut self, shader_id: u32) {
        self.actions.push(ImmAction::BindBuiltinProgram(shader_id));
    }
    fn theme(&mut self, color_id: i32, alpha: Option<f32>, shade: Option<i32>,
             alpha_offset: Option<i32>, blend_with: Option<(i32, f32)>) {
        self.actions.push(ImmAction::ThemeColor {
            color_id, alpha, shade, alpha_offset, blend_with });
    }
    pub fn uniform_theme_color(&mut self, id: i32) { self.theme(id, None, None, None, None); }
    pub fn uniform_theme_color_alpha(&mut self, id: i32, a: f32) {
        self.theme(id, Some(a), None, None, None);
    }
    pub fn uniform_theme_color3(&mut self, id: i32) { self.theme(id, Some(1.0), None, None, None); }
    pub fn uniform_theme_color_shade(&mut self, id: i32, offset: i32) {
        self.theme(id, None, Some(offset), None, None);
    }
    pub fn uniform_theme_color_shade_alpha(&mut self, id: i32, color_offset: i32,
                                           alpha_offset: i32) {
        self.theme(id, None, Some(color_offset), Some(alpha_offset), None);
    }
    pub fn uniform_theme_color_blend_shade(&mut self, id1: i32, id2: i32, fac: f32,
                                           offset: i32) {
        self.theme(id1, None, Some(offset), None, Some((id2, fac)));
    }
    pub fn uniform_theme_color_blend(&mut self, id1: i32, id2: i32, fac: f32) {
        self.theme(id1, None, None, None, Some((id2, fac)));
    }
    pub fn theme_color_shade_alpha(&mut self, id: i32, color_offset: i32, alpha_offset: i32) {
        self.uniform_theme_color_shade_alpha(id, color_offset, alpha_offset);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draw_lifecycle() {
        let mut imm = Immediate::new();
        imm.bind_shader(ShaderId(1));
        assert!(imm.is_shader_bound());
        imm.begin(PrimType::Tris, 3);
        for i in 0..3 {
            imm.attr_4ub(1, 255, 0, 0, 255);
            imm.vertex_2f(0, i as f32, 0.0);
        }
        assert_eq!(imm.end_checked(), Ok(3));
        assert_eq!(imm.vertex_format_attr_count(), 2);
        imm.uniform_color_4ub(255, 128, 0, 255);
        assert!(matches!(imm.actions.last(), Some(ImmAction::UniformColor(c))
            if (c[1] - 128.0 / 255.0).abs() < 1e-6));
    }
}
