//! Immediate-mode shape helpers: circles/disks (wire and filled, partial
//! arcs, aspect-corrected, 2D and 3D), rectangles, rounded boxes, checker
//! boxes, cubes, cylinders and the circball gizmo.
//!
//! Geometry is generated into a CPU vertex list (the mirror of what would
//! be submitted through immediate mode); submission is recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_immediate_util.cc";
pub const ORIGINAL_LINES: u32 = 961;
pub const STATUS: &str = "written-partial: immediate-mode submission is recorded as actions over generated vertices";

use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimType { Points, Lines, LineStrip, Tris, TriFan }
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Draw { prim: PrimType, vertex_count: usize },
    SetColor([f32; 4]),
}
#[derive(Clone, Debug, Default)]
pub struct ShapeBatch {
    pub prim: Option<PrimType>,
    pub vertices: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub texcoords: Vec<[f32; 2]>,
    pub actions: Vec<Action>,
}
impl ShapeBatch {
    pub fn new() -> Self { Self::default() }
    fn begin(&mut self, prim: PrimType) {
        self.prim = Some(prim);
        self.vertices.clear();
        self.colors.clear();
        self.texcoords.clear();
    }
    fn vertex(&mut self, v: [f32; 3]) { self.vertices.push(v); }
    fn finish(&mut self) {
        if let Some(prim) = self.prim {
            self.actions.push(Action::Draw { prim, vertex_count: self.vertices.len() });
        }
    }
    pub fn cpack(&mut self, packed: u32) {
        let color = [((packed >> 24) & 0xff) as f32 / 255.0,
                     ((packed >> 16) & 0xff) as f32 / 255.0,
                     ((packed >> 8) & 0xff) as f32 / 255.0,
                     (packed & 0xff) as f32 / 255.0];
        self.actions.push(Action::SetColor(color));
    }

    pub fn rect_f(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.begin(PrimType::TriFan);
        for v in [[x1, y1, 0.0], [x2, y1, 0.0], [x2, y2, 0.0], [x1, y2, 0.0]] {
            self.vertex(v);
        }
        self.finish();
    }
    pub fn rect_i(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        self.rect_f(x1 as f32, y1 as f32, x2 as f32, y2 as f32);
    }
    pub fn rect_f_fast(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.rect_f(x1, y1, x2, y2);
    }
    pub fn rect_f_fast_with_color(&mut self, x1: f32, y1: f32, x2: f32, y2: f32,
                                  color: [f32; 4]) {
        self.actions.push(Action::SetColor(color));
        self.rect_f(x1, y1, x2, y2);
        self.colors = vec![color; self.vertices.len()];
    }
    pub fn rect_i_fast_with_color(&mut self, x1: i32, y1: i32, x2: i32, y2: i32,
                                  color: [f32; 4]) {
        self.rect_f_fast_with_color(x1 as f32, y1 as f32, x2 as f32, y2 as f32, color);
    }
    pub fn rect_f_with_texco(&mut self, rect: [f32; 4], uv: [f32; 4]) {
        self.rect_f(rect[0], rect[1], rect[2], rect[3]);
        self.texcoords = vec![[uv[0], uv[1]], [uv[2], uv[1]], [uv[2], uv[3]], [uv[0], uv[3]]];
    }
    pub fn rect_i_complete(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, color: [f32; 4]) {
        self.rect_i_fast_with_color(x1, y1, x2, y2, color);
    }
    pub fn box_wire_2d(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.begin(PrimType::LineStrip);
        for v in [[x1, y1, 0.0], [x2, y1, 0.0], [x2, y2, 0.0], [x1, y2, 0.0], [x1, y1, 0.0]] {
            self.vertex(v);
        }
        self.finish();
    }
    pub fn box_wire_3d(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.box_wire_2d(x1, y1, x2, y2);
    }
    pub fn box_checker_2d(&mut self, x1: f32, y1: f32, x2: f32, y2: f32,
                          checker_size: f32, clear_alpha: bool) {
        let size = checker_size.max(1.0);
        let cols = ((x2 - x1) / size).ceil().max(1.0) as i32;
        let rows = ((y2 - y1) / size).ceil().max(1.0) as i32;
        self.begin(PrimType::Tris);
        for row in 0..rows {
            for col in 0..cols {
                if (row + col) % 2 == 0 && !clear_alpha { continue; }
                let cx = x1 + col as f32 * size;
                let cy = y1 + row as f32 * size;
                let cx2 = (cx + size).min(x2);
                let cy2 = (cy + size).min(y2);
                for v in [[cx, cy, 0.0], [cx2, cy, 0.0], [cx2, cy2, 0.0],
                          [cx, cy, 0.0], [cx2, cy2, 0.0], [cx, cy2, 0.0]] {
                    self.vertex(v);
                }
            }
        }
        self.finish();
    }

    fn arc_point(center: [f32; 3], radius: [f32; 2], angle: f32) -> [f32; 3] {
        [center[0] + angle.cos() * radius[0],
         center[1] + angle.sin() * radius[1], center[2]]
    }
    /// Partial arc; angles in degrees, measured like a clock face starting
    /// at the top and sweeping clockwise (matching the original helpers).
    pub fn circle_partial(&mut self, fill: bool, center: [f32; 3], radius: [f32; 2],
                          start_deg: f32, sweep_deg: f32, segments: usize) {
        let segments = segments.max(1);
        let start = -start_deg.to_radians() + PI / 2.0;
        let end = start - sweep_deg.to_radians();
        if fill {
            self.begin(PrimType::TriFan);
            self.vertex(center);
        } else {
            self.begin(PrimType::LineStrip);
        }
        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            let angle = end + (start - end) * t;
            self.vertex(Self::arc_point(center, radius, angle));
        }
        self.finish();
    }
    pub fn circle_wire_2d(&mut self, x: f32, y: f32, radius: f32, segments: usize) {
        self.circle_partial(false, [x, y, 0.0], [radius, radius], 0.0, 360.0, segments);
    }
    pub fn circle_fill_2d(&mut self, x: f32, y: f32, radius: f32, segments: usize) {
        self.circle_partial(true, [x, y, 0.0], [radius, radius], 0.0, 360.0, segments);
    }
    pub fn circle_wire_aspect_2d(&mut self, x: f32, y: f32, radius: f32,
                                 aspect: [f32; 2], segments: usize) {
        self.circle_partial(false, [x, y, 0.0],
            [radius * aspect[0], radius * aspect[1]], 0.0, 360.0, segments);
    }
    pub fn circle_fill_aspect_2d(&mut self, x: f32, y: f32, radius: f32,
                                 aspect: [f32; 2], segments: usize) {
        self.circle_partial(true, [x, y, 0.0],
            [radius * aspect[0], radius * aspect[1]], 0.0, 360.0, segments);
    }
    pub fn circle_partial_wire_2d(&mut self, x: f32, y: f32, radius: f32,
                                  start: f32, sweep: f32, segments: usize) {
        self.circle_partial(false, [x, y, 0.0], [radius, radius], start, sweep, segments);
    }
    pub fn disk_partial_fill_2d(&mut self, x: f32, y: f32, radius: f32,
                                start: f32, sweep: f32, segments: usize) {
        self.circle_partial(true, [x, y, 0.0], [radius, radius], start, sweep, segments);
    }
    pub fn circle_wire_3d(&mut self, x: f32, y: f32, radius: f32, segments: usize) {
        self.circle_partial(false, [x, y, 0.0], [radius, radius], 0.0, 360.0, segments);
    }
    pub fn circle_fill_3d(&mut self, x: f32, y: f32, radius: f32, segments: usize) {
        self.circle_partial(true, [x, y, 0.0], [radius, radius], 0.0, 360.0, segments);
    }
    pub fn circle_dashed_3d(&mut self, x: f32, y: f32, radius: f32, segments: usize) {
        self.begin(PrimType::Lines);
        let segments = segments.max(2);
        for i in (0..segments).step_by(2) {
            for j in [i, i + 1] {
                let angle = TAU * j as f32 / segments as f32;
                self.vertex([x + angle.cos() * radius, y + angle.sin() * radius, 0.0]);
            }
        }
        self.finish();
    }
    pub fn rounded_box_wire_2d(&mut self, rect: [f32; 4], radius: f32, segments: usize) {
        let [x1, y1, x2, y2] = rect;
        let r = radius.min((x2 - x1) / 2.0).min((y2 - y1) / 2.0).max(0.0);
        let corners = [([x2 - r, y2 - r], 0.0f32), ([x1 + r, y2 - r], PI / 2.0),
                       ([x1 + r, y1 + r], PI), ([x2 - r, y1 + r], 3.0 * PI / 2.0)];
        self.begin(PrimType::LineStrip);
        for (center, start) in corners {
            for i in 0..=segments.max(1) {
                let angle = start + (PI / 2.0) * i as f32 / segments.max(1) as f32;
                self.vertex([center[0] + angle.cos() * r,
                             center[1] + angle.sin() * r, 0.0]);
            }
        }
        if let Some(first) = self.vertices.first().copied() { self.vertex(first); }
        self.finish();
    }
    pub fn rounded_box_wire_3d(&mut self, rect: [f32; 4], radius: f32, segments: usize) {
        self.rounded_box_wire_2d(rect, radius, segments);
    }

    pub fn cube(&mut self, fill: bool, center: [f32; 3], aspect: [f32; 3]) {
        let mut corners = [[0.0f32; 3]; 8];
        for (i, corner) in corners.iter_mut().enumerate() {
            for axis in 0..3 {
                let sign = if i & (1 << axis) != 0 { 1.0 } else { -1.0 };
                corner[axis] = center[axis] + sign * aspect[axis];
            }
        }
        let edges = [(0, 1), (1, 3), (3, 2), (2, 0), (4, 5), (5, 7), (7, 6), (6, 4),
                     (0, 4), (1, 5), (2, 6), (3, 7)];
        if fill {
            let faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1),
                         (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)];
            self.begin(PrimType::Tris);
            for (a, b, c, d) in faces {
                for idx in [a, b, c, a, c, d] { self.vertex(corners[idx]); }
            }
        } else {
            self.begin(PrimType::Lines);
            for (a, b) in edges {
                self.vertex(corners[a]);
                self.vertex(corners[b]);
            }
        }
        self.finish();
    }
    pub fn cube_corners_3d(&mut self, center: [f32; 3], aspect: [f32; 3], corner_len: f32) {
        self.begin(PrimType::Lines);
        for i in 0..8 {
            let mut corner = center;
            let mut signs = [0.0f32; 3];
            for axis in 0..3 {
                signs[axis] = if i & (1 << axis) != 0 { 1.0 } else { -1.0 };
                corner[axis] += signs[axis] * aspect[axis];
            }
            for axis in 0..3 {
                let mut end = corner;
                end[axis] -= signs[axis] * corner_len;
                self.vertex(corner);
                self.vertex(end);
            }
        }
        self.finish();
    }
    pub fn cylinder(&mut self, fill: bool, base: f32, top: f32, height: f32,
                    slices: usize, stacks: usize) {
        let slices = slices.max(3);
        let stacks = stacks.max(1);
        self.begin(if fill { PrimType::Tris } else { PrimType::Lines });
        for stack in 0..stacks {
            let f1 = stack as f32 / stacks as f32;
            let f2 = (stack + 1) as f32 / stacks as f32;
            let r1 = base + (top - base) * f1;
            let r2 = base + (top - base) * f2;
            let h1 = height * f1;
            let h2 = height * f2;
            for slice in 0..slices {
                let a1 = TAU * slice as f32 / slices as f32;
                let a2 = TAU * (slice + 1) as f32 / slices as f32;
                let p = |angle: f32, r: f32, h: f32|
                    [angle.cos() * r, angle.sin() * r, h];
                if fill {
                    for v in [p(a1, r1, h1), p(a2, r1, h1), p(a2, r2, h2),
                              p(a1, r1, h1), p(a2, r2, h2), p(a1, r2, h2)] {
                        self.vertex(v);
                    }
                } else {
                    for v in [p(a1, r1, h1), p(a2, r1, h1), p(a1, r1, h1), p(a1, r2, h2)] {
                        self.vertex(v);
                    }
                }
            }
        }
        self.finish();
    }
    /// Circball: three orthogonal circles transformed by a 4x4 matrix.
    pub fn circball(&mut self, center: [f32; 3], radius: f32, matrix: [[f32; 4]; 4],
                    segments: usize) {
        self.begin(PrimType::Lines);
        let segments = segments.max(8);
        for plane in 0..3 {
            for i in 0..segments {
                for j in [i, i + 1] {
                    let angle = TAU * j as f32 / segments as f32;
                    let mut local = [0.0f32; 3];
                    local[plane] = 0.0;
                    local[(plane + 1) % 3] = angle.cos() * radius;
                    local[(plane + 2) % 3] = angle.sin() * radius;
                    let mut out = center;
                    for row in 0..3 {
                        out[row] += matrix[0][row] * local[0]
                            + matrix[1][row] * local[1]
                            + matrix[2][row] * local[2];
                    }
                    self.vertex(out);
                }
            }
        }
        self.finish();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn circle_and_rect_counts() {
        let mut batch = ShapeBatch::new();
        batch.circle_wire_2d(0.0, 0.0, 1.0, 8);
        assert_eq!(batch.vertices.len(), 9);
        batch.circle_fill_2d(0.0, 0.0, 1.0, 8);
        assert_eq!(batch.vertices.len(), 10);
        batch.rect_f(0.0, 0.0, 2.0, 1.0);
        assert_eq!(batch.vertices.len(), 4);
    }
    #[test]
    fn cube_and_cylinder() {
        let mut batch = ShapeBatch::new();
        batch.cube(true, [0.0; 3], [1.0; 3]);
        assert_eq!(batch.vertices.len(), 36);
        batch.cube(false, [0.0; 3], [1.0; 3]);
        assert_eq!(batch.vertices.len(), 24);
        batch.cylinder(true, 1.0, 0.5, 2.0, 4, 1);
        assert_eq!(batch.vertices.len(), 24);
    }
}
