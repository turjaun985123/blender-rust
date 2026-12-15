//! Declaration-side equivalent of the flat-colour quad/line batcher.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_quads_batch.hh";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";

pub type Color4b = [u8; 4];
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorVertex { pub pos: [f32; 2], pub color: Color4b }
const _: () = assert!(std::mem::size_of::<ColorVertex>() == 12);

/// GPU buffer stand-ins: capacities and dirty state, no device objects.
#[derive(Clone, Debug, Default)]
pub struct VertBuf { pub capacity: usize, pub dirty: bool }
#[derive(Clone, Debug, Default)]
pub struct IndexBuf { pub index_count: usize }
#[derive(Clone, Debug, Default)]
pub struct Batch { pub primitive: Primitive, pub owns_vbo: bool, pub owns_index: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Primitive { #[default] Tris, Lines }

#[derive(Clone, Debug)]
pub struct SeqQuadsBatch {
    pub vbo_quads: VertBuf,
    pub ibo_quads: IndexBuf,
    pub batch_quads: Batch,
    pub verts_quads: Vec<ColorVertex>,
    pub quads_num: usize,
    pub vbo_lines: VertBuf,
    pub batch_lines: Batch,
    pub verts_lines: Vec<ColorVertex>,
    pub lines_num: usize,
    /// Vertices flushed by `draw`, retained for inspection/testing.
    pub flushed_quads: Vec<ColorVertex>,
    pub flushed_lines: Vec<ColorVertex>,
}
impl SeqQuadsBatch {
    pub const MAX_QUADS: usize = 1024;
    pub const MAX_LINES: usize = 4096;
    pub fn new() -> Self {
        Self {
            vbo_quads: VertBuf { capacity: Self::MAX_QUADS * 4, dirty: false },
            ibo_quads: IndexBuf { index_count: Self::MAX_QUADS * 6 },
            batch_quads: Batch { primitive: Primitive::Tris, owns_vbo: true, owns_index: true },
            verts_quads: Vec::new(), quads_num: 0,
            vbo_lines: VertBuf { capacity: Self::MAX_LINES * 2, dirty: false },
            batch_lines: Batch { primitive: Primitive::Lines, owns_vbo: true, owns_index: false },
            verts_lines: Vec::new(), lines_num: 0,
            flushed_quads: Vec::new(), flushed_lines: Vec::new(),
        }
    }
    pub fn add_quad_rect(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: Color4b) {
        self.add_quad([x1, y1], [x1, y2], [x2, y1], [x2, y2], [color; 4]);
    }
    pub fn add_quad(&mut self, p: [f32; 2], q: [f32; 2], r: [f32; 2], s: [f32; 2], colors: [Color4b; 4]) {
        if self.quads_num >= Self::MAX_QUADS { self.draw(); }
        for (pos, color) in [p, q, r, s].into_iter().zip(colors) {
            self.verts_quads.push(ColorVertex { pos, color });
        }
        self.quads_num += 1;
    }
    pub fn add_wire_quad(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: Color4b) {
        if self.lines_num + 4 > Self::MAX_LINES { self.draw(); }
        let v = [[x1, y1], [x1, y2], [x2, y1], [x2, y2]];
        for (a, b) in [(0, 1), (2, 3), (0, 2), (1, 3)] {
            self.verts_lines.push(ColorVertex { pos: v[a], color });
            self.verts_lines.push(ColorVertex { pos: v[b], color });
        }
        self.lines_num += 4;
    }
    pub fn add_line(&mut self, a: [f32; 2], b: [f32; 2], c1: Color4b, c2: Color4b) {
        if self.lines_num + 1 > Self::MAX_LINES { self.draw(); }
        self.verts_lines.push(ColorVertex { pos: a, color: c1 });
        self.verts_lines.push(ColorVertex { pos: b, color: c2 });
        self.lines_num += 1;
    }
    pub fn draw(&mut self) {
        if self.quads_num > 0 {
            self.vbo_quads.dirty = true;
            self.flushed_quads.append(&mut self.verts_quads);
            self.quads_num = 0;
        }
        if self.lines_num > 0 {
            self.vbo_lines.dirty = true;
            self.flushed_lines.append(&mut self.verts_lines);
            self.lines_num = 0;
        }
    }
    pub fn is_empty(&self) -> bool { self.quads_num == 0 && self.lines_num == 0 }
}
impl Default for SeqQuadsBatch { fn default() -> Self { Self::new() } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn vertex_layout_and_wire() {
        assert_eq!(std::mem::size_of::<ColorVertex>(), 12);
        let mut b = SeqQuadsBatch::new();
        b.add_wire_quad(0.0, 0.0, 2.0, 3.0, [1, 2, 3, 4]);
        assert_eq!(b.lines_num, 4);
        b.draw(); assert!(b.is_empty()); assert_eq!(b.flushed_lines.len(), 8);
    }
}
