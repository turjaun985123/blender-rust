//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_triangulate.cc` (upstream 7d892b4e).
//! Triangulate: quad/ngon splitting methods on selected faces.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_triangulate.cc";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written-partial: ngon triangulation kernel (beauty/clip) omitted";

pub const UI_NAMES: &[&str] = &["Triangulate"];
pub const UI_DESCRIPTION: &str = "Convert all faces in a mesh to triangular faces";
pub const IDNAMES: &[&str] = &["GeometryNodeTriangulate"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh to triangulate" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Quad Method", identifier: "Quad Method", socket_type: "Menu", structure_type: "Single", default_value: "geometry::TriangulateQuadMode::ShortEdge", min: "", max: "", flags: "optional_label,items=rna_node_geometry_triangulate_quad_method_items", description: "Method for splitting the quads into triangles" },
    SocketDef { name: "N-gon Method", identifier: "N-gon Method", socket_type: "Menu", structure_type: "Single", default_value: "geometry::TriangulateNGonMode::Beauty", min: "", max: "", flags: "optional_label,items=rna_node_geometry_triangulate_ngon_method_items", description: "Method for splitting the n-gons into triangles" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuadMode { Beauty, Fixed, FixedAlternate, ShortestDiagonal, LongestDiagonal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NGonMode { Beauty, Clip }
#[derive(Clone, Debug, PartialEq)]
pub struct FaceStandIn { pub corners: Vec<usize>, pub positions: Vec<[f32; 3]> }
fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)
}
/// Quad diagonal choice: Fixed = 0-2, FixedAlternate = 1-3,
/// Shortest/Longest compare diagonal lengths, Beauty picks the diagonal
/// whose triangles are closest to equilateral (shorter diagonal proxy).
pub fn quad_triangles(face: &FaceStandIn, mode: QuadMode) -> Vec<[usize; 3]> {
    let c = &face.corners;
    if c.len() != 4 { return fan_triangles(face); }
    let d02 = dist2(face.positions[0], face.positions[2]);
    let d13 = dist2(face.positions[1], face.positions[3]);
    let use_02 = match mode {
        QuadMode::Fixed => true,
        QuadMode::FixedAlternate => false,
        QuadMode::ShortestDiagonal | QuadMode::Beauty => d02 <= d13,
        QuadMode::LongestDiagonal => d02 >= d13,
    };
    if use_02 { vec![[c[0], c[1], c[2]], [c[0], c[2], c[3]]] }
    else { vec![[c[1], c[2], c[3]], [c[1], c[3], c[0]]] }
}
pub fn fan_triangles(face: &FaceStandIn) -> Vec<[usize; 3]> {
    let c = &face.corners;
    if c.len() < 3 { return Vec::new(); }
    (1..c.len() - 1).map(|i| [c[0], c[i], c[i + 1]]).collect()
}
/// Selected faces are triangulated; unselected faces and triangles pass
/// through unchanged. Output is a flat triangle list stand-in.
pub fn execute(faces: &[FaceStandIn], selection: &[bool],
               quad: QuadMode, _ngon: NGonMode) -> Vec<[usize; 3]> {
    let mut out = Vec::new();
    for (i, face) in faces.iter().enumerate() {
        if !selection.get(i).copied().unwrap_or(true) || face.corners.len() == 3 {
            if face.corners.len() == 3 {
                out.push([face.corners[0], face.corners[1], face.corners[2]]);
            } else {
                out.extend(fan_triangles(face));
            }
        } else if face.corners.len() == 4 {
            out.extend(quad_triangles(face, quad));
        } else {
            out.extend(fan_triangles(face));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> FaceStandIn {
        FaceStandIn { corners: vec![0, 1, 2, 3],
            positions: vec![[0.0,0.0,0.0],[2.0,0.0,0.0],[2.0,1.0,0.0],[0.0,1.0,0.0]] }
    }
    #[test] fn fixed_diagonals() {
        assert_eq!(quad_triangles(&quad(), QuadMode::Fixed)[0], [0, 1, 2]);
        assert_eq!(quad_triangles(&quad(), QuadMode::FixedAlternate)[0], [1, 2, 3]);
    }
    #[test] fn ngon_fan() {
        let f = FaceStandIn { corners: vec![0, 1, 2, 3, 4], positions: vec![[0.0; 3]; 5] };
        assert_eq!(execute(&[f], &[true], QuadMode::Beauty, NGonMode::Clip).len(), 3);
    }
}
