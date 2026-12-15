//! Rust port of upstream Blender file `source/blender/gpu/GPU_immediate_util.hh`.
//! Upstream commit: 7d892b4e. Procedural 2D/3D helper geometry (rects, circles, disks, boxes, cubes, cylinders, circball).
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_immediate_util.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 197;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: immediate-mode submission of the generated vertices omitted; checker/cpack color state recorded only";

use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }
impl Rect {
    pub fn width(self) -> f32 { self.xmax - self.xmin }
    pub fn height(self) -> f32 { self.ymax - self.ymin }
}

/// A generated vertex stream plus the primitive kind it forms.
#[derive(Clone, Debug, PartialEq)]
pub struct Geometry {
    pub prim: &'static str,
    pub positions: Vec<[f32; 3]>,
    pub tex_coords: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub normals: Vec<[f32; 3]>,
}
impl Geometry {
    fn new(prim: &'static str) -> Self {
        Self { prim, positions: Vec::new(), tex_coords: Vec::new(),
               colors: Vec::new(), normals: Vec::new() }
    }
    pub fn vertex_len(&self) -> usize { self.positions.len() }
}

fn push2(g: &mut Geometry, x: f32, y: f32) { g.positions.push([x, y, 0.0]); }
fn push3(g: &mut Geometry, p: [f32; 3]) { g.positions.push(p); }

/// Triangle-strip rectangle corners in upstream order.
pub fn rect_f(x1: f32, y1: f32, x2: f32, y2: f32) -> Geometry {
    let mut g = Geometry::new("tri_strip");
    push2(&mut g, x1, y1); push2(&mut g, x1, y2);
    push2(&mut g, x2, y1); push2(&mut g, x2, y2);
    g
}
pub fn rect_i(x1: i32, y1: i32, x2: i32, y2: i32) -> Geometry {
    rect_f(x1 as f32, y1 as f32, x2 as f32, y2 as f32)
}
pub fn rect_f_with_texco(p: Rect, uv: Rect) -> Geometry {
    let mut g = rect_f(p.xmin, p.ymin, p.xmax, p.ymax);
    g.tex_coords = vec![[uv.xmin, uv.ymin], [uv.xmin, uv.ymax],
                        [uv.xmax, uv.ymin], [uv.xmax, uv.ymax]];
    g
}
/// "Fast" variants skip attribute setup upstream; geometry is identical.
pub fn rect_f_fast(x1: f32, y1: f32, x2: f32, y2: f32) -> Geometry { rect_f(x1, y1, x2, y2) }
pub fn rect_f_fast_with_color(x1: f32, y1: f32, x2: f32, y2: f32, color: [f32; 4]) -> Geometry {
    let mut g = rect_f(x1, y1, x2, y2);
    g.colors = vec![color; 4];
    g
}
pub fn rect_i_fast_with_color(x1: i32, y1: i32, x2: i32, y2: i32, color: [f32; 4]) -> Geometry {
    rect_f_fast_with_color(x1 as f32, y1 as f32, x2 as f32, y2 as f32, color)
}
/// Packed-color attribute value passthrough (cpack writes one u32).
pub fn cpack(x: u32) -> u32 { x }

fn circle_points(cx: f32, cy: f32, rx: f32, ry: f32, segments: i32,
                 start: f32, sweep: f32) -> Vec<[f32; 2]> {
    let n = segments.max(1);
    (0..=n).map(|i| {
        let a = start + sweep * (i as f32 / n as f32);
        [cx + rx * a.cos(), cy + ry * a.sin()]
    }).collect()
}
pub fn circle_partial_wire_aspect_2d(x: f32, y: f32, radius: [f32; 2],
                                     segments: i32, start: f32, sweep: f32) -> Geometry {
    let mut g = Geometry::new("line_strip");
    for p in circle_points(x, y, radius[0], radius[1], segments, start, sweep) {
        push2(&mut g, p[0], p[1]);
    }
    g
}
pub fn circle_partial_wire_aspect_3d(x: f32, y: f32, z: f32, radius: [f32; 2],
                                     segments: i32, start: f32, sweep: f32) -> Geometry {
    let mut g = circle_partial_wire_aspect_2d(x, y, radius, segments, start, sweep);
    for p in &mut g.positions { p[2] = z; }
    g
}
pub fn circle_wire_2d(x: f32, y: f32, radius: f32, segments: i32) -> Geometry {
    circle_partial_wire_aspect_2d(x, y, [radius, radius], segments, 0.0, TAU)
}
pub fn circle_wire_aspect_2d(x: f32, y: f32, rx: f32, ry: f32, segments: i32) -> Geometry {
    circle_partial_wire_aspect_2d(x, y, [rx, ry], segments, 0.0, TAU)
}
pub fn circle_wire_3d(x: f32, y: f32, radius: f32, segments: i32) -> Geometry {
    circle_wire_2d(x, y, radius, segments)
}
pub fn circle_wire_aspect_3d(x: f32, y: f32, rx: f32, ry: f32, segments: i32) -> Geometry {
    circle_wire_aspect_2d(x, y, rx, ry, segments)
}
pub fn circle_partial_wire_2d(x: f32, y: f32, radius: f32, segments: i32,
                              start: f32, sweep: f32) -> Geometry {
    circle_partial_wire_aspect_2d(x, y, [radius, radius], segments, start, sweep)
}
pub fn circle_partial_wire_3d(x: f32, y: f32, z: f32, radius: f32, segments: i32,
                              start: f32, sweep: f32) -> Geometry {
    circle_partial_wire_aspect_3d(x, y, z, [radius, radius], segments, start, sweep)
}
/// Dashed circle: alternate segments of the wire outline as line pairs.
pub fn circle_dashed_3d(x: f32, y: f32, radius: f32, segments: i32) -> Geometry {
    let pts = circle_points(x, y, radius, radius, segments, 0.0, TAU);
    let mut g = Geometry::new("lines");
    for pair in pts.windows(2).step_by(2) {
        push2(&mut g, pair[0][0], pair[0][1]);
        push2(&mut g, pair[1][0], pair[1][1]);
    }
    g
}
fn circle_fill(cx: f32, cy: f32, rx: f32, ry: f32, segments: i32) -> Geometry {
    let mut g = Geometry::new("tri_fan");
    push2(&mut g, cx, cy);
    for p in circle_points(cx, cy, rx, ry, segments, 0.0, TAU) {
        push2(&mut g, p[0], p[1]);
    }
    g
}
pub fn circle_fill_2d(x: f32, y: f32, radius: f32, segments: i32) -> Geometry {
    circle_fill(x, y, radius, radius, segments)
}
pub fn circle_fill_aspect_2d(x: f32, y: f32, rx: f32, ry: f32, segments: i32) -> Geometry {
    circle_fill(x, y, rx, ry, segments)
}
pub fn circle_fill_3d(x: f32, y: f32, radius: f32, segments: i32) -> Geometry {
    circle_fill_2d(x, y, radius, segments)
}
pub fn circle_fill_aspect_3d(x: f32, y: f32, rx: f32, ry: f32, segments: i32) -> Geometry {
    circle_fill_aspect_2d(x, y, rx, ry, segments)
}
/// Annulus sector as a triangle strip (inner/outer vertex pairs).
pub fn disk_partial_fill_2d(x: f32, y: f32, rad_inner: f32, rad_outer: f32,
                            segments: i32, start: f32, sweep: f32) -> Geometry {
    let inner = circle_points(x, y, rad_inner, rad_inner, segments, start, sweep);
    let outer = circle_points(x, y, rad_outer, rad_outer, segments, start, sweep);
    let mut g = Geometry::new("tri_strip");
    for (i, o) in inner.iter().zip(&outer) {
        push2(&mut g, i[0], i[1]);
        push2(&mut g, o[0], o[1]);
    }
    g
}
pub fn disk_partial_fill_3d(x: f32, y: f32, z: f32, rad_inner: f32, rad_outer: f32,
                            segments: i32, start: f32, sweep: f32) -> Geometry {
    let mut g = disk_partial_fill_2d(x, y, rad_inner, rad_outer, segments, start, sweep);
    for p in &mut g.positions { p[2] = z; }
    g
}
/// Rounded-box outline: four corner arcs joined by straight runs.
pub fn rounded_box_wire_2d(x: f32, y: f32, radius: [f32; 2],
                           corner_radius: [f32; 2], segments: i32) -> Geometry {
    let mut g = Geometry::new("line_loop");
    let corners = [
        ([x + radius[0] - corner_radius[0], y + radius[1] - corner_radius[1]], 0.0),
        ([x - radius[0] + corner_radius[0], y + radius[1] - corner_radius[1]],
         std::f32::consts::FRAC_PI_2),
        ([x - radius[0] + corner_radius[0], y - radius[1] + corner_radius[1]],
         std::f32::consts::PI),
        ([x + radius[0] - corner_radius[0], y - radius[1] + corner_radius[1]],
         3.0 * std::f32::consts::FRAC_PI_2),
    ];
    for (center, start) in corners {
        for p in circle_points(center[0], center[1], corner_radius[0], corner_radius[1],
                               segments.max(1), start, std::f32::consts::FRAC_PI_2) {
            push2(&mut g, p[0], p[1]);
        }
    }
    g
}
pub fn rounded_box_wire_3d(x: f32, y: f32, radius: [f32; 2],
                           corner_radius: [f32; 2], segments: i32) -> Geometry {
    rounded_box_wire_2d(x, y, radius, corner_radius, segments)
}
pub fn box_wire_2d(x1: f32, y1: f32, x2: f32, y2: f32) -> Geometry {
    let mut g = Geometry::new("line_loop");
    push2(&mut g, x1, y1); push2(&mut g, x2, y1);
    push2(&mut g, x2, y2); push2(&mut g, x1, y2);
    g
}
pub fn box_wire_3d(x1: f32, y1: f32, x2: f32, y2: f32) -> Geometry { box_wire_2d(x1, y1, x2, y2) }

/// Checkerboard quads with alternating colors.
pub fn box_checker_2d_ex(x1: f32, y1: f32, x2: f32, y2: f32,
                         primary: [f32; 4], secondary: [f32; 4],
                         checker_size: i32) -> Geometry {
    let size = checker_size.max(1) as f32;
    let cols = ((x2 - x1) / size).ceil().max(1.0) as i32;
    let rows = ((y2 - y1) / size).ceil().max(1.0) as i32;
    let mut g = Geometry::new("tris");
    for row in 0..rows {
        for col in 0..cols {
            let cx = x1 + col as f32 * size;
            let cy = y1 + row as f32 * size;
            let ex = (cx + size).min(x2);
            let ey = (cy + size).min(y2);
            let color = if (row + col) % 2 == 0 { primary } else { secondary };
            for p in [[cx, cy], [ex, cy], [ex, ey], [cx, cy], [ex, ey], [cx, ey]] {
                push2(&mut g, p[0], p[1]);
                g.colors.push(color);
            }
        }
    }
    g
}
pub fn box_checker_2d(x1: f32, y1: f32, x2: f32, y2: f32, clear_alpha: bool) -> Geometry {
    let a = if clear_alpha { 0.0 } else { 1.0 };
    box_checker_2d_ex(x1, y1, x2, y2, [0.2, 0.2, 0.2, a], [0.4, 0.4, 0.4, a], 8)
}

fn cube_corners(center: [f32; 3], aspect: [f32; 3]) -> [[f32; 3]; 8] {
    let mut out = [[0.0; 3]; 8];
    for (i, c) in out.iter_mut().enumerate() {
        for axis in 0..3 {
            let sign = if i & (1 << axis) != 0 { 1.0 } else { -1.0 };
            c[axis] = center[axis] + sign * aspect[axis];
        }
    }
    out
}
const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1), (1, 3), (3, 2), (2, 0), (4, 5), (5, 7),
    (7, 6), (6, 4), (0, 4), (1, 5), (2, 6), (3, 7),
];
const CUBE_TRIS: [(usize, usize, usize); 12] = [
    (0, 1, 3), (0, 3, 2), (4, 6, 7), (4, 7, 5), (0, 4, 5), (0, 5, 1),
    (2, 3, 7), (2, 7, 6), (0, 2, 6), (0, 6, 4), (1, 5, 7), (1, 7, 3),
];
pub fn cube_wire_3d(center: [f32; 3], aspect: [f32; 3]) -> Geometry {
    let corners = cube_corners(center, aspect);
    let mut g = Geometry::new("lines");
    for (a, b) in CUBE_EDGES { push3(&mut g, corners[a]); push3(&mut g, corners[b]); }
    g
}
pub fn cube_fill_3d(center: [f32; 3], aspect: [f32; 3]) -> Geometry {
    let corners = cube_corners(center, aspect);
    let mut g = Geometry::new("tris");
    for (a, b, c) in CUBE_TRIS {
        push3(&mut g, corners[a]); push3(&mut g, corners[b]); push3(&mut g, corners[c]);
    }
    g
}
/// Short edge stubs at each corner, scaled by `factor` of the extent.
pub fn cube_corners_3d(center: [f32; 3], aspect: [f32; 3], factor: f32) -> Geometry {
    let corners = cube_corners(center, aspect);
    let mut g = Geometry::new("lines");
    for (a, b) in CUBE_EDGES {
        for (from, to) in [(a, b), (b, a)] {
            let start = corners[from];
            let end = corners[to];
            push3(&mut g, start);
            push3(&mut g, [
                start[0] + (end[0] - start[0]) * factor,
                start[1] + (end[1] - start[1]) * factor,
                start[2] + (end[2] - start[2]) * factor,
            ]);
        }
    }
    g
}

fn cylinder(base: f32, top: f32, height: f32, slices: i32, stacks: i32,
            with_normals: bool, wire: bool) -> Geometry {
    let slices = slices.max(3);
    let stacks = stacks.max(1);
    let mut g = Geometry::new(if wire { "lines" } else { "tris" });
    let ring = |t: f32, i: i32| -> ([f32; 3], [f32; 3]) {
        let a = TAU * (i as f32 / slices as f32);
        let r = base + (top - base) * t;
        ([r * a.cos(), r * a.sin(), height * t], [a.cos(), a.sin(), 0.0])
    };
    for stack in 0..stacks {
        let t0 = stack as f32 / stacks as f32;
        let t1 = (stack + 1) as f32 / stacks as f32;
        for i in 0..slices {
            let (p00, n00) = ring(t0, i);
            let (p01, n01) = ring(t0, i + 1);
            let (p10, n10) = ring(t1, i);
            let (p11, n11) = ring(t1, i + 1);
            if wire {
                for (a, b) in [(p00, p01), (p00, p10)] {
                    push3(&mut g, a); push3(&mut g, b);
                }
            } else {
                for (p, n) in [(p00, n00), (p01, n01), (p11, n11),
                               (p00, n00), (p11, n11), (p10, n10)] {
                    push3(&mut g, p);
                    if with_normals { g.normals.push(n); }
                }
            }
        }
    }
    g
}
pub fn cylinder_fill_normal_3d(base: f32, top: f32, height: f32,
                               slices: i32, stacks: i32) -> Geometry {
    cylinder(base, top, height, slices, stacks, true, false)
}
pub fn cylinder_fill_3d(base: f32, top: f32, height: f32,
                        slices: i32, stacks: i32) -> Geometry {
    cylinder(base, top, height, slices, stacks, false, false)
}
pub fn cylinder_wire_3d(base: f32, top: f32, height: f32,
                        slices: i32, stacks: i32) -> Geometry {
    cylinder(base, top, height, slices, stacks, false, true)
}

/// Three great circles of a sphere, oriented by a 4x4 matrix
/// (column-major rows as supplied), like the rotation gizmo ball.
pub fn drawcircball(center: [f32; 3], radius: f32, tmat: [[f32; 4]; 4]) -> Geometry {
    let mut g = Geometry::new("line_strip");
    let segments = 64;
    for axis in 0..3 {
        for i in 0..=segments {
            let a = TAU * (i as f32 / segments as f32);
            let mut local = [0.0f32; 3];
            local[(axis + 1) % 3] = radius * a.cos();
            local[(axis + 2) % 3] = radius * a.sin();
            let mut world = center;
            for row in 0..3 {
                world[row] += tmat[0][row] * local[0]
                    + tmat[1][row] * local[1]
                    + tmat[2][row] * local[2];
            }
            push3(&mut g, world);
        }
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_counts() {
        assert_eq!(rect_f(0.0, 0.0, 1.0, 1.0).vertex_len(), 4);
        assert_eq!(circle_wire_2d(0.0, 0.0, 1.0, 8).vertex_len(), 9);
        assert_eq!(circle_fill_2d(0.0, 0.0, 1.0, 8).vertex_len(), 10);
        assert_eq!(cube_wire_3d([0.0; 3], [1.0; 3]).vertex_len(), 24);
        assert_eq!(cube_fill_3d([0.0; 3], [1.0; 3]).vertex_len(), 36);
        assert_eq!(cylinder_fill_3d(1.0, 1.0, 2.0, 8, 1).vertex_len(), 48);
        let checker = box_checker_2d_ex(0.0, 0.0, 16.0, 16.0,
                                        [1.0; 4], [0.0; 4], 8);
        assert_eq!(checker.vertex_len(), 24);
        assert_ne!(checker.colors[0], checker.colors[6]);
    }
}
