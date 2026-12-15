//! Implementation-side equivalent: index generation and buffered
//! quad/line accumulation with automatic flush at capacity.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_quads_batch.cc";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial: GPU vertex/index buffers, shader program binding and device draw calls omitted; CPU-side vertex streams and flush semantics are complete";

pub type Color4b = [u8; 4];
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorVertex { pub pos: [f32; 2], pub color: Color4b }
const _: () = assert!(std::mem::size_of::<ColorVertex>() == 12);

/// Two triangles per quad, winding (0,1,2) and (2,1,3) as upstream.
pub fn create_quads_index_buffer(quads_count: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(quads_count * 6);
    for i in 0..quads_count as u32 {
        let (a, b, c, d) = (i * 4, i * 4 + 1, i * 4 + 2, i * 4 + 3);
        out.extend_from_slice(&[a, b, c, c, b, d]);
    }
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertAttrType { SFloat32x2, Unorm8x4 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VertFormat { pub attrs: Vec<(&'static str, VertAttrType)> }
pub fn color_vertex_format() -> VertFormat {
    VertFormat { attrs: vec![("pos", VertAttrType::SFloat32x2), ("color", VertAttrType::Unorm8x4)] }
}
pub const SHADER_NAME: &str = "GPU_SHADER_3D_SMOOTH_COLOR";

#[derive(Clone, Debug, Default)]
pub struct SeqQuadsBatch {
    pub index_buffer: Vec<u32>,
    pub format: Option<VertFormat>,
    pub verts_quads: Vec<ColorVertex>,
    pub quads_num: usize,
    pub verts_lines: Vec<ColorVertex>,
    pub lines_num: usize,
    pub flushed_quad_vertices: usize,
    pub flushed_line_vertices: usize,
    pub draw_calls: usize,
}
impl SeqQuadsBatch {
    pub const MAX_QUADS: usize = 1024;
    pub const MAX_LINES: usize = 4096;
    pub fn new() -> Self {
        Self { index_buffer: create_quads_index_buffer(Self::MAX_QUADS),
               format: Some(color_vertex_format()), ..Self::default() }
    }
    pub fn draw(&mut self) {
        if self.quads_num > 0 {
            self.flushed_quad_vertices += self.quads_num * 4;
            self.verts_quads.clear(); self.quads_num = 0; self.draw_calls += 1;
        }
        if self.lines_num > 0 {
            self.flushed_line_vertices += self.lines_num * 2;
            self.verts_lines.clear(); self.lines_num = 0; self.draw_calls += 1;
        }
    }
    pub fn add_quad(&mut self, pts: [[f32; 2]; 4], colors: [Color4b; 4]) {
        if self.quads_num >= Self::MAX_QUADS { self.draw(); }
        for (pos, color) in pts.into_iter().zip(colors) {
            self.verts_quads.push(ColorVertex { pos, color });
        }
        self.quads_num += 1;
    }
    pub fn add_quad_rect(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: Color4b) {
        self.add_quad([[x1, y1], [x1, y2], [x2, y1], [x2, y2]], [color; 4]);
    }
    pub fn add_wire_quad(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: Color4b) {
        if self.lines_num + 4 > Self::MAX_LINES { self.draw(); }
        let v = [[x1, y1], [x1, y2], [x2, y1], [x2, y2]];
        for (a, b) in [(0, 1), (2, 3), (0, 2), (1, 3)] {
            self.add_line_raw(v[a], v[b], color, color);
        }
    }
    fn add_line_raw(&mut self, a: [f32; 2], b: [f32; 2], c1: Color4b, c2: Color4b) {
        self.verts_lines.push(ColorVertex { pos: a, color: c1 });
        self.verts_lines.push(ColorVertex { pos: b, color: c2 });
        self.lines_num += 1;
    }
    pub fn add_line(&mut self, a: [f32; 2], b: [f32; 2], c1: Color4b, c2: Color4b) {
        if self.lines_num + 1 > Self::MAX_LINES { self.draw(); }
        self.add_line_raw(a, b, c1, c2);
    }
    /// Mirrors the destructor assertion: undrawn primitives are a bug.
    pub fn assert_drained(&self) {
        assert!(self.quads_num == 0 && self.lines_num == 0,
                "SeqQuadsBatch destroyed without drawing its primitives");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn indices_and_flush() {
        assert_eq!(create_quads_index_buffer(2), vec![0,1,2,2,1,3,4,5,6,6,5,7]);
        let mut b = SeqQuadsBatch::new();
        for _ in 0..=SeqQuadsBatch::MAX_QUADS { b.add_quad_rect(0.0,0.0,1.0,1.0,[0;4]); }
        assert_eq!(b.flushed_quad_vertices, SeqQuadsBatch::MAX_QUADS * 4);
        b.draw(); b.assert_drained();
    }
}
