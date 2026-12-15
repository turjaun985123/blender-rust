//! Encapsulated PostScript drawing of a graph with node coordinates.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `graph_to_eps.h`. Self-contained builder that
//! renders to a String instead of LEMON's trait/stream machinery.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/graph_to_eps.h";
pub const ORIGINAL_LINES: u32 = 1186;
pub const STATUS: &str = "written-partial: parallel-arc curve separation, node/arc map trait plumbing and PostScript text preamble customisation; shapes, colours, scaling, arrows, labels and A4 fitting are implemented";

/// RGB colour, components in `0.0..=1.0` (LEMON `Color`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color { pub r: f64, pub g: f64, pub b: f64 }
impl Color {
    pub fn new(r: f64, g: f64, b: f64) -> Self { Self { r, g, b } }
    pub const BLACK: Color = Color { r: 0.0, g: 0.0, b: 0.0 };
    pub const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0 };
    pub const RED: Color = Color { r: 1.0, g: 0.0, b: 0.0 };
    pub const GREEN: Color = Color { r: 0.0, g: 0.8, b: 0.0 };
    pub const BLUE: Color = Color { r: 0.0, g: 0.0, b: 1.0 };
    fn ps(self) -> String {
        format!("{:.3} {:.3} {:.3} setrgbcolor",
                self.r.clamp(0.0, 1.0), self.g.clamp(0.0, 1.0), self.b.clamp(0.0, 1.0))
    }
}

/// LEMON `NodeShapes`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeShape { Circle, Square, Diamond, Male, Female }
/// LEMON `NodeTextColorType`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeTextColorType { DistantColor, DistantBw, Custom, SameColor }

/// One drawable arc/edge between node indices.
#[derive(Clone, Copy, Debug)]
pub struct EpsArc { pub source: usize, pub target: usize }
impl EpsArc {
    pub fn new(source: usize, target: usize) -> Self { Self { source, target } }
}

/// Builder mirroring LEMON `GraphToEps` options. Coordinates are
/// per node; sizes/colours/shapes/texts are per node or per arc
/// vectors, falling back to defaults when shorter than the graph.
#[derive(Clone, Debug)]
pub struct GraphToEps {
    coords: Vec<(f64, f64)>,
    arcs: Vec<EpsArc>,
    node_sizes: Vec<f64>,
    node_shapes: Vec<NodeShape>,
    node_colors: Vec<Color>,
    node_texts: Vec<String>,
    arc_colors: Vec<Color>,
    arc_widths: Vec<f64>,
    node_scale: f64,
    auto_node_scale: bool,
    absolute_node_sizes: bool,
    arc_width_scale: f64,
    auto_arc_width_scale: bool,
    absolute_arc_widths: bool,
    x_border: f64,
    y_border: f64,
    scale: f64,
    pre_scale: f64,
    node_border_quotient: f64,
    draw_arrows: bool,
    arrow_length: f64,
    arrow_width: f64,
    show_nodes: bool,
    show_arcs: bool,
    show_node_text: bool,
    node_text_size: f64,
    node_text_color_type: NodeTextColorType,
    undirected: bool,
    negate_y: bool,
    scale_to_a4: bool,
    title: String,
    copyright: String,
}
impl GraphToEps {
    pub fn new(coords: Vec<(f64, f64)>, arcs: Vec<EpsArc>) -> Self {
        Self {
            coords, arcs,
            node_sizes: Vec::new(), node_shapes: Vec::new(),
            node_colors: Vec::new(), node_texts: Vec::new(),
            arc_colors: Vec::new(), arc_widths: Vec::new(),
            node_scale: 0.01, auto_node_scale: true, absolute_node_sizes: false,
            arc_width_scale: 0.001, auto_arc_width_scale: true,
            absolute_arc_widths: false,
            x_border: 10.0, y_border: 10.0, scale: 1.0, pre_scale: 1.0,
            node_border_quotient: 4.0,
            draw_arrows: true, arrow_length: 3.0, arrow_width: 2.0,
            show_nodes: true, show_arcs: true,
            show_node_text: false, node_text_size: 12.0,
            node_text_color_type: NodeTextColorType::DistantBw,
            undirected: false, negate_y: false, scale_to_a4: false,
            title: String::new(), copyright: String::new(),
        }
    }
    // --- LEMON-style option setters (builder form) ---
    pub fn node_sizes(mut self, v: Vec<f64>) -> Self { self.node_sizes = v; self }
    pub fn node_shapes(mut self, v: Vec<NodeShape>) -> Self { self.node_shapes = v; self }
    pub fn node_colors(mut self, v: Vec<Color>) -> Self { self.node_colors = v; self }
    pub fn node_texts(mut self, v: Vec<String>) -> Self {
        self.show_node_text = true; self.node_texts = v; self
    }
    pub fn arc_colors(mut self, v: Vec<Color>) -> Self { self.arc_colors = v; self }
    pub fn arc_widths(mut self, v: Vec<f64>) -> Self { self.arc_widths = v; self }
    pub fn edge_colors(self, v: Vec<Color>) -> Self { self.arc_colors(v) }
    pub fn edge_widths(self, v: Vec<f64>) -> Self { self.arc_widths(v) }
    pub fn node_scale(mut self, v: f64) -> Self {
        self.node_scale = v; self.auto_node_scale = false; self
    }
    pub fn auto_node_scale(mut self, on: bool) -> Self { self.auto_node_scale = on; self }
    pub fn absolute_node_sizes(mut self, on: bool) -> Self {
        self.absolute_node_sizes = on; self
    }
    pub fn arc_width_scale(mut self, v: f64) -> Self {
        self.arc_width_scale = v; self.auto_arc_width_scale = false; self
    }
    pub fn auto_arc_width_scale(mut self, on: bool) -> Self {
        self.auto_arc_width_scale = on; self
    }
    pub fn absolute_arc_widths(mut self, on: bool) -> Self {
        self.absolute_arc_widths = on; self
    }
    pub fn scale(mut self, v: f64) -> Self { self.scale = v; self }
    pub fn pre_scale(mut self, v: f64) -> Self { self.pre_scale = v; self }
    pub fn border(mut self, x: f64, y: f64) -> Self {
        self.x_border = x; self.y_border = y; self
    }
    pub fn draw_arrows(mut self, on: bool) -> Self { self.draw_arrows = on; self }
    pub fn arrow_length(mut self, v: f64) -> Self { self.arrow_length = v; self }
    pub fn arrow_width(mut self, v: f64) -> Self { self.arrow_width = v; self }
    pub fn hide_nodes(mut self, hide: bool) -> Self { self.show_nodes = !hide; self }
    pub fn hide_arcs(mut self, hide: bool) -> Self { self.show_arcs = !hide; self }
    pub fn hide_edges(self, hide: bool) -> Self { self.hide_arcs(hide) }
    pub fn node_text_size(mut self, v: f64) -> Self { self.node_text_size = v; self }
    pub fn distant_color_node_texts(mut self) -> Self {
        self.node_text_color_type = NodeTextColorType::DistantColor; self
    }
    pub fn distant_bw_node_texts(mut self) -> Self {
        self.node_text_color_type = NodeTextColorType::DistantBw; self
    }
    pub fn undirected(mut self) -> Self { self.undirected = true; self }
    pub fn directed(mut self) -> Self { self.undirected = false; self }
    pub fn negate_y(mut self, on: bool) -> Self { self.negate_y = on; self }
    pub fn scale_to_a4(mut self, on: bool) -> Self { self.scale_to_a4 = on; self }
    pub fn title(mut self, t: &str) -> Self { self.title = t.to_string(); self }
    pub fn copyright(mut self, t: &str) -> Self { self.copyright = t.to_string(); self }

    fn node_size(&self, i: usize, extent: f64) -> f64 {
        let base = self.node_sizes.get(i).copied().unwrap_or(1.0);
        if self.absolute_node_sizes { base }
        else if self.auto_node_scale { base * extent * 0.01 }
        else { base * self.node_scale * extent }
    }
    fn arc_width(&self, i: usize, extent: f64) -> f64 {
        let base = self.arc_widths.get(i).copied().unwrap_or(1.0);
        if self.absolute_arc_widths { base }
        else if self.auto_arc_width_scale { base * extent * 0.001 }
        else { base * self.arc_width_scale * extent }
    }
    /// Render the EPS document (LEMON `run()`).
    pub fn run(&self) -> String {
        if self.coords.is_empty() {
            return "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 0 0\n%%EOF\n".to_string();
        }
        let pts: Vec<(f64, f64)> = self.coords.iter()
            .map(|&(x, y)| (x * self.pre_scale,
                            (if self.negate_y { -y } else { y }) * self.pre_scale))
            .collect();
        let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
        let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for &(x, y) in &pts {
            min_x = min_x.min(x); max_x = max_x.max(x);
            min_y = min_y.min(y); max_y = max_y.max(y);
        }
        let extent = (max_x - min_x).max(max_y - min_y).max(1e-9);
        let mut factor = self.scale;
        if self.scale_to_a4 {
            // Fit inside A4 (595x842 pt) minus borders.
            let fx = (595.0 - 2.0 * self.x_border) / (max_x - min_x).max(1e-9);
            let fy = (842.0 - 2.0 * self.y_border) / (max_y - min_y).max(1e-9);
            factor *= fx.min(fy);
        }
        let map = |x: f64, y: f64| (
            (x - min_x) * factor + self.x_border,
            (y - min_y) * factor + self.y_border,
        );
        let width = (max_x - min_x) * factor + 2.0 * self.x_border;
        let height = (max_y - min_y) * factor + 2.0 * self.y_border;
        let mut out = String::new();
        out.push_str("%!PS-Adobe-3.0 EPSF-3.0\n");
        out.push_str(&format!("%%BoundingBox: 0 0 {:.0} {:.0}\n",
                              width.ceil(), height.ceil()));
        if !self.title.is_empty() {
            out.push_str(&format!("%%Title: {}\n", self.title.replace('\n', " ")));
        }
        if !self.copyright.is_empty() {
            out.push_str(&format!("%%Copyright: {}\n",
                                  self.copyright.replace('\n', " ")));
        }
        out.push_str("%%Creator: blender-rust lemon graph_to_eps port\n%%EndComments\n");
        out.push_str("/Helvetica findfont 12 scalefont setfont\n1 setlinecap\n");
        // Arcs first, under the nodes.
        if self.show_arcs {
            for (i, arc) in self.arcs.iter().enumerate() {
                if arc.source >= pts.len() || arc.target >= pts.len() { continue; }
                let (x1, y1) = map(pts[arc.source].0, pts[arc.source].1);
                let (x2, y2) = map(pts[arc.target].0, pts[arc.target].1);
                let color = self.arc_colors.get(i).copied().unwrap_or(Color::BLACK);
                out.push_str(&format!("{} {:.3} setlinewidth\n", color.ps(),
                                      self.arc_width(i, extent) * factor));
                out.push_str(&format!("newpath {x1:.2} {y1:.2} moveto {x2:.2} {y2:.2} lineto stroke\n"));
                if self.draw_arrows && !self.undirected && arc.source != arc.target {
                    let (dx, dy) = (x2 - x1, y2 - y1);
                    let len = (dx * dx + dy * dy).sqrt().max(1e-9);
                    let (ux, uy) = (dx / len, dy / len);
                    let r = self.node_size(arc.target, extent) * factor;
                    let tip = (x2 - ux * r, y2 - uy * r);
                    let base = (tip.0 - ux * self.arrow_length,
                                tip.1 - uy * self.arrow_length);
                    let perp = (-uy * self.arrow_width / 2.0,
                                ux * self.arrow_width / 2.0);
                    out.push_str(&format!(
                        "newpath {:.2} {:.2} moveto {:.2} {:.2} lineto {:.2} {:.2} lineto closepath fill\n",
                        tip.0, tip.1, base.0 + perp.0, base.1 + perp.1,
                        base.0 - perp.0, base.1 - perp.1));
                }
            }
        }
        if self.show_nodes {
            for (i, &(px, py)) in pts.iter().enumerate() {
                let (x, y) = map(px, py);
                let r = self.node_size(i, extent) * factor;
                let color = self.node_colors.get(i).copied().unwrap_or(Color::WHITE);
                let shape = self.node_shapes.get(i).copied().unwrap_or(NodeShape::Circle);
                let path = match shape {
                    NodeShape::Circle | NodeShape::Male | NodeShape::Female =>
                        format!("newpath {x:.2} {y:.2} {r:.2} 0 360 arc closepath"),
                    NodeShape::Square => format!(
                        "newpath {:.2} {:.2} moveto {:.2} {:.2} lineto {:.2} {:.2} lineto {:.2} {:.2} lineto closepath",
                        x - r, y - r, x + r, y - r, x + r, y + r, x - r, y + r),
                    NodeShape::Diamond => format!(
                        "newpath {:.2} {:.2} moveto {:.2} {:.2} lineto {:.2} {:.2} lineto {:.2} {:.2} lineto closepath",
                        x, y - r, x + r, y, x, y + r, x - r, y),
                };
                out.push_str(&format!("{} {path} fill\n", color.ps()));
                out.push_str(&format!(
                    "{} {:.3} setlinewidth {path} stroke\n", Color::BLACK.ps(),
                    (r / self.node_border_quotient.max(1e-9)).max(0.1)));
                if shape == NodeShape::Male {
                    out.push_str(&format!(
                        "newpath {:.2} {:.2} moveto {:.2} {:.2} lineto stroke\n",
                        x + r * 0.7, y + r * 0.7, x + r * 1.4, y + r * 1.4));
                } else if shape == NodeShape::Female {
                    out.push_str(&format!(
                        "newpath {x:.2} {:.2} moveto {x:.2} {:.2} lineto stroke\n",
                        y - r, y - r * 1.8));
                    out.push_str(&format!(
                        "newpath {:.2} {:.2} moveto {:.2} {:.2} lineto stroke\n",
                        x - r * 0.5, y - r * 1.4, x + r * 0.5, y - r * 1.4));
                }
            }
        }
        if self.show_node_text {
            out.push_str(&format!(
                "/Helvetica findfont {:.1} scalefont setfont\n", self.node_text_size));
            for (i, text) in self.node_texts.iter().enumerate() {
                if i >= pts.len() || text.is_empty() { continue; }
                let (x, y) = map(pts[i].0, pts[i].1);
                let fill = self.node_colors.get(i).copied().unwrap_or(Color::WHITE);
                let luminance = 0.299 * fill.r + 0.587 * fill.g + 0.114 * fill.b;
                let text_color = match self.node_text_color_type {
                    NodeTextColorType::SameColor => fill,
                    _ if luminance > 0.5 => Color::BLACK,
                    _ => Color::WHITE,
                };
                out.push_str(&format!("{}\n", text_color.ps()));
                out.push_str(&format!(
                    "{x:.2} {y:.2} moveto ({}) dup stringwidth pop -2 div \
                     {:.1} -3 div rmoveto show\n",
                    escape_ps(text), self.node_text_size));
            }
        }
        out.push_str("showpage\n%%EOF\n");
        out
    }
}

fn escape_ps(text: &str) -> String {
    text.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)")
}

/// Convenience entry point (LEMON `graphToEps(...)` free function).
pub fn graph_to_eps(coords: Vec<(f64, f64)>, arcs: Vec<EpsArc>) -> String {
    GraphToEps::new(coords, arcs).run()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_triangle_with_arrows_and_labels() {
        let eps = GraphToEps::new(
            vec![(0.0, 0.0), (10.0, 0.0), (5.0, 8.0)],
            vec![EpsArc::new(0, 1), EpsArc::new(1, 2), EpsArc::new(2, 0)],
        ).title("tri").node_texts(vec!["a".into(), "b(c)".into(), "c".into()])
         .node_colors(vec![Color::RED, Color::WHITE, Color::BLUE])
         .run();
        assert!(eps.starts_with("%!PS-Adobe-3.0 EPSF-3.0"));
        assert!(eps.contains("%%Title: tri"));
        assert!(eps.contains("(b\\(c\\))"));
        assert!(eps.trim_end().ends_with("%%EOF"));
    }
    #[test]
    fn empty_and_a4() {
        assert!(graph_to_eps(Vec::new(), Vec::new()).contains("%%EOF"));
        let eps = GraphToEps::new(vec![(0.0, 0.0), (100.0, 50.0)],
                                  vec![EpsArc::new(0, 1)])
            .scale_to_a4(true).undirected().run();
        assert!(eps.contains("%%BoundingBox: 0 0 595"));
    }
}
