//! Entry points turning a view map (or a winged shape) into line geometry.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewMapTesselator.cpp";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";
pub type Vec3 = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineStyle { Lines, LineStrip }
#[derive(Clone, Debug, PartialEq)]
pub struct LineRep { pub style: LineStyle, pub vertices: Vec<Vec3>, pub diffuse: [f64; 4] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeGroup { pub lines: Vec<LineRep>, pub diffuse: [f64; 4] }
/// One view edge reduced to its ordered 2D/3D polyline points.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewEdgeInput { pub points2d: Vec<Vec3>, pub points3d: Vec<Vec3> }

/// Tesselate all view edges; `None` when the view map has no view edges.
/// `use_3d` selects which point set the concrete tesselator emits.
pub fn tesselate_view_map(edges: &[ViewEdgeInput], use_3d: bool, diffuse: [f64; 4]) -> Option<NodeGroup> {
    if edges.is_empty() { return None; }
    let mut group = NodeGroup { lines: Vec::new(), diffuse };
    for e in edges {
        let pts = if use_3d { &e.points3d } else { &e.points2d };
        if pts.len() < 2 { continue; }
        let style = if pts.len() == 2 { LineStyle::Lines } else { LineStyle::LineStrip };
        group.lines.push(LineRep { style, vertices: pts.clone(), diffuse });
    }
    Some(group)
}
/// Winged-shape tesselation is unimplemented upstream and yields nothing.
pub fn tesselate_w_shape(_shape_id: i32) -> Option<NodeGroup> { None }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_view_map_yields_none() {
        assert!(tesselate_view_map(&[], false, [0.0, 0.0, 0.0, 1.0]).is_none());
        assert!(tesselate_w_shape(0).is_none());
    }
    #[test]
    fn edges_become_lines_or_strips() {
        let e = |n: usize| ViewEdgeInput { points2d: vec![[0.0; 3]; n], points3d: vec![[1.0; 3]; n] };
        let g = tesselate_view_map(&[e(2), e(4)], true, [0.0, 0.0, 0.0, 1.0]).unwrap();
        assert_eq!(g.lines[0].style, LineStyle::Lines);
        assert_eq!(g.lines[1].style, LineStyle::LineStrip);
        assert_eq!(g.lines[1].vertices[0], [1.0; 3]);
    }
}
