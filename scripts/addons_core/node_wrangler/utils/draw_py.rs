//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Geometry and colour logic is modelled as batch data;
//! bpy/gpu drawing is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/utils/draw.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 220;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy/gpu shader batch creation and drawing omitted (all geometry, colour and outline-callback logic modelled as batch data)";

use std::f32::consts::PI;

pub type Colour = [f32; 4];
pub type Vertex = (f32, f32);

/// A GPU batch as data: shader name, primitive type, vertices,
/// optional per-vertex colours and triangle indices.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub shader: &'static str,
    pub primitive: &'static str,
    pub vertices: Vec<Vertex>,
    pub vertex_colours: Vec<Colour>,
    pub indices: Vec<(usize, usize, usize)>,
    pub uniform_colour: Option<Colour>,
    pub line_width: Option<f32>,
}

/// `draw_line`: POLYLINE_SMOOTH_COLOR strip, first vertex colour
/// brightened a quarter of the way to white per channel.
pub fn draw_line(x1: f32, y1: f32, x2: f32, y2: f32, size: f32,
                 colour: Colour, prefs_line_width: f32) -> Batch {
    let brightened = [
        colour[0] + (1.0 - colour[0]) / 4.0,
        colour[1] + (1.0 - colour[1]) / 4.0,
        colour[2] + (1.0 - colour[2]) / 4.0,
        colour[3] + (1.0 - colour[3]) / 4.0,
    ];
    Batch { shader: "POLYLINE_SMOOTH_COLOR", primitive: "LINE_STRIP",
        vertices: vec![(x1, y1), (x2, y2)],
        vertex_colours: vec![brightened, colour], indices: Vec::new(),
        uniform_colour: None, line_width: Some(size * prefs_line_width) }
}

/// `draw_circle_2d_filled`: 12-sided triangle fan, radius scaled by
/// the preference line width.
pub fn draw_circle_2d_filled(mx: f32, my: f32, radius: f32, colour: Colour,
                             prefs_line_width: f32) -> Batch {
    let radius = radius * prefs_line_width;
    let sides = 12;
    let vertices = (0..=sides).map(|i| {
        let angle = i as f32 * 2.0 * PI / sides as f32;
        (radius * angle.cos() + mx, radius * angle.sin() + my)
    }).collect();
    Batch { shader: "UNIFORM_COLOR", primitive: "TRI_FAN", vertices,
        vertex_colours: Vec::new(), indices: Vec::new(),
        uniform_colour: Some(colour), line_width: None }
}

/// Node geometry needed by the rounded-border outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutlineNode {
    pub abs_location: (f32, f32),
    pub dimensions: (f32, f32),
    pub hide: bool,
    pub is_reroute: bool,
}

/// `draw_rounded_node_border`: four corner fans (16 sides, quarter
/// arcs) plus one indexed TRIS batch for the four edges, skipping
/// left/right edges and corner vertices beyond the area width and
/// clamping top/bottom edge x to it. `view_to_region` converts node
/// space to region pixels (bpy View2D upstream).
pub fn draw_rounded_node_border(node: &OutlineNode, radius: f32, colour: Colour,
                                area_width: f32, dpi_fac: f32, prefs_line_width: f32,
                                view_to_region: &dyn Fn(f32, f32) -> (f32, f32))
    -> Vec<Batch> {
    let sides = 16i32;
    let mut radius = radius * prefs_line_width;
    let (mut nlocx, mut nlocy) = node.abs_location;
    nlocx = (nlocx + 1.0) * dpi_fac;
    nlocy = (nlocy + 1.0) * dpi_fac;
    let (mut ndimx, mut ndimy) = node.dimensions;
    if node.hide {
        nlocx += -1.0;
        nlocy += ndimy / 2.0 - 10.0 - 1.0;
    }
    if node.is_reroute {
        nlocy -= 1.0;
        ndimx = 0.0;
        ndimy = 0.0;
        radius += 6.0;
    }
    let mut batches = Vec::new();
    // Corners: (origin, first side index, last side index).
    let corners = [
        ((nlocx, nlocy), 4, 8),
        ((nlocx + ndimx, nlocy), 0, 4),
        ((nlocx, nlocy - ndimy), 8, 12),
        ((nlocx + ndimx, nlocy - ndimy), 12, 16),
    ];
    for ((cx, cy), first, last) in corners {
        let (mx, my) = view_to_region(cx, cy);
        let mut vertices = vec![(mx, my)];
        for i in 0..=sides {
            if first <= i && i <= last && mx < area_width {
                let angle = i as f32 * 2.0 * PI / sides as f32;
                vertices.push((radius * angle.cos() + mx, radius * angle.sin() + my));
            }
        }
        batches.push(Batch { shader: "UNIFORM_COLOR", primitive: "TRI_FAN",
            vertices, vertex_colours: Vec::new(), indices: Vec::new(),
            uniform_colour: Some(colour), line_width: None });
    }
    // Edges in one indexed batch.
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<(usize, usize, usize)> = Vec::new();
    let mut quad = |verts: [Vertex; 4], vertices: &mut Vec<Vertex>,
                    indices: &mut Vec<(usize, usize, usize)>| {
        let base = vertices.len();
        vertices.extend(verts);
        indices.push((base, base + 1, base + 3));
        indices.push((base + 3, base + 1, base + 2));
    };
    let (m1x, m1y) = view_to_region(nlocx, nlocy);
    let (m2x, m2y) = view_to_region(nlocx, nlocy - ndimy);
    if m1x < area_width && m2x < area_width {
        quad([(m2x - radius, m2y), (m2x, m2y), (m1x, m1y), (m1x - radius, m1y)],
            &mut vertices, &mut indices);
    }
    let (m1x, m1y) = view_to_region(nlocx, nlocy);
    let (m2x, m2y) = view_to_region(nlocx + ndimx, nlocy);
    let (m1x, m2x) = (m1x.min(area_width), m2x.min(area_width));
    quad([(m1x, m1y), (m2x, m1y), (m2x, m1y + radius), (m1x, m1y + radius)],
        &mut vertices, &mut indices);
    let (m1x, m1y) = view_to_region(nlocx + ndimx, nlocy);
    let (m2x, m2y) = view_to_region(nlocx + ndimx, nlocy - ndimy);
    if m1x < area_width && m2x < area_width {
        quad([(m1x, m2y), (m1x + radius, m2y), (m1x + radius, m1y), (m1x, m1y)],
            &mut vertices, &mut indices);
    }
    let (m1x, m1y) = view_to_region(nlocx, nlocy - ndimy);
    let (m2x, m2y) = view_to_region(nlocx + ndimx, nlocy - ndimy);
    let (m1x, m2x) = (m1x.min(area_width), m2x.min(area_width));
    quad([(m1x, m2y), (m2x, m2y), (m2x, m1y - radius), (m1x, m1y - radius)],
        &mut vertices, &mut indices);
    if !vertices.is_empty() {
        batches.push(Batch { shader: "UNIFORM_COLOR", primitive: "TRIS",
            vertices, vertex_colours: Vec::new(), indices,
            uniform_colour: Some(colour), line_width: None });
    }
    batches
}

/// Colour triple for a lazy-connect mode: (outer, inner, circle inner).
pub fn mode_colours(mode: &str, same_node: bool) -> Option<(Colour, Colour, Colour)> {
    if same_node {
        return Some(([0.4, 0.4, 0.4, 0.4], [0.0, 0.0, 0.0, 0.5], [0.2, 0.2, 0.2, 1.0]));
    }
    match mode {
        "LINK" => Some(([1.0, 0.2, 0.2, 0.4], [0.0, 0.0, 0.0, 0.5], [0.3, 0.05, 0.05, 1.0])),
        "LINKMENU" => Some(([0.4, 0.6, 1.0, 0.4], [0.0, 0.0, 0.0, 0.5], [0.08, 0.15, 0.3, 1.0])),
        "MIX" => Some(([0.2, 1.0, 0.2, 0.4], [0.0, 0.0, 0.0, 0.5], [0.05, 0.3, 0.05, 1.0])),
        _ => None,
    }
}

/// `draw_callback_nodeoutline` as an ordered draw-command list, with
/// ALPHA blending set first and NONE restored last. Empty when the
/// mouse path is empty. Border batches are produced by the caller via
/// `draw_rounded_node_border` for source/target at radii 6 and 5.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand {
    BlendAlpha,
    Border { node: &'static str, radius: f32, colour: Colour },
    Line(Batch),
    Circle(Batch),
    BlendNone,
}

pub fn draw_callback_nodeoutline(mouse_path: &[(f32, f32)], mode: &str,
                                 same_node: bool, prefs_line_width: f32)
    -> Vec<DrawCommand> {
    if mouse_path.is_empty() { return Vec::new(); }
    let Some((outer, inner, circle_inner)) = mode_colours(mode, same_node)
        else { return Vec::new() };
    let (m1x, m1y) = mouse_path[0];
    let (m2x, m2y) = mouse_path[mouse_path.len() - 1];
    vec![
        DrawCommand::BlendAlpha,
        DrawCommand::Border { node: "source", radius: 6.0, colour: outer },
        DrawCommand::Border { node: "source", radius: 5.0, colour: inner },
        DrawCommand::Border { node: "target", radius: 6.0, colour: outer },
        DrawCommand::Border { node: "target", radius: 5.0, colour: inner },
        DrawCommand::Line(draw_line(m1x, m1y, m2x, m2y, 5.0, outer, prefs_line_width)),
        DrawCommand::Line(draw_line(m1x, m1y, m2x, m2y, 2.0, inner, prefs_line_width)),
        DrawCommand::Circle(draw_circle_2d_filled(m1x, m1y, 7.0, outer, prefs_line_width)),
        DrawCommand::Circle(draw_circle_2d_filled(m2x, m2y, 7.0, outer, prefs_line_width)),
        DrawCommand::Circle(draw_circle_2d_filled(m1x, m1y, 5.0, circle_inner, prefs_line_width)),
        DrawCommand::Circle(draw_circle_2d_filled(m2x, m2y, 5.0, circle_inner, prefs_line_width)),
        DrawCommand::BlendNone,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn circle_has_13_vertices() {
        let batch = draw_circle_2d_filled(0.0, 0.0, 7.0, [1.0, 1.0, 1.0, 0.7], 1.0);
        assert_eq!(batch.vertices.len(), 13);
        assert_eq!(batch.primitive, "TRI_FAN");
    }
    #[test]
    fn border_batches_and_callback() {
        let node = OutlineNode { abs_location: (0.0, 100.0), dimensions: (140.0, 80.0),
            hide: false, is_reroute: false };
        let batches = draw_rounded_node_border(&node, 6.0, [1.0, 0.0, 0.0, 0.4],
            1000.0, 1.0, 1.0, &|x, y| (x, y));
        assert_eq!(batches.len(), 5);
        assert_eq!(batches[4].indices.len(), 8);
        assert!(draw_callback_nodeoutline(&[], "LINK", false, 1.0).is_empty());
        assert_eq!(draw_callback_nodeoutline(&[(0.0, 0.0), (9.0, 9.0)], "MIX", false, 1.0).len(), 12);
    }
}
