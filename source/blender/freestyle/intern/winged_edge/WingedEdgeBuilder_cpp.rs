//! Building winged-edge shapes from indexed face sets: vertex/normal
//! transformation and triangle / strip / fan face assembly.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WingedEdgeBuilder.cpp";
pub const ORIGINAL_LINES: u32 = 450;
pub const STATUS: &str = "written-partial: scene-graph visitor dispatch as explicit visit methods; texcoord/material indices recorded per face";
pub type Matrix44 = [[f64; 4]; 4];
pub fn identity() -> Matrix44 { let mut m = [[0.0; 4]; 4]; for i in 0..4 { m[i][i] = 1.0; } m }
pub fn multiply(a: &Matrix44, b: &Matrix44) -> Matrix44 {
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 { r[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum(); } }
    r
}
#[derive(Clone, Debug, PartialEq)]
pub struct FrsMaterial { pub diffuse: [f64; 4] }
impl Default for FrsMaterial { fn default() -> Self { Self { diffuse: [0.0, 0.0, 0.0, 1.0] } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Primitive { #[default] Triangles, TriangleStrip, TriangleFan }
#[derive(Clone, Debug, Default)]
pub struct IndexedFaceSet {
    pub id_first: i32, pub name: String, pub library_path: String,
    pub vertices: Vec<f32>, pub normals: Vec<f32>, pub tex_coords: Vec<f32>,
    pub materials: Vec<FrsMaterial>,
    pub corners: Vec<(u32, u32, u32, u32)>, // vertex, normal, material, texcoord
    pub face_sizes: Vec<usize>, pub face_edge_marks: Vec<bool>, pub primitive: Primitive,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuiltShape {
    pub id: i32, pub name: String, pub library_path: String,
    pub vertices: Vec<[f32; 3]>, pub normals: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>, pub face_materials: Vec<u32>,
    pub edge_marks: Vec<bool>, pub materials: Vec<FrsMaterial>,
}
pub fn transform_vertices(vertices: &[f32], m: &Matrix44) -> Vec<f32> {
    vertices.chunks_exact(3).flat_map(|v| {
        let (x, y, z) = (v[0] as f64, v[1] as f64, v[2] as f64);
        [0, 1, 2].map(|i| (m[i][0] * x + m[i][1] * y + m[i][2] * z + m[i][3]) as f32)
    }).collect()
}
pub fn transform_normals(normals: &[f32], m: &Matrix44) -> Vec<f32> {
    normals.chunks_exact(3).flat_map(|v| {
        let (x, y, z) = (v[0] as f64, v[1] as f64, v[2] as f64);
        let r = [0, 1, 2].map(|i| m[i][0] * x + m[i][1] * y + m[i][2] * z);
        let len = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if len > 0.0 { r.map(|c| (c / len) as f32) } else { r.map(|c| c as f32) }
    }).collect()
}
/// Expand a corner stream into faces per primitive type. Strip winding
/// alternates so all triangles keep a consistent orientation.
pub fn expand_faces(corners: &[(u32, u32, u32, u32)], face_sizes: &[usize],
    primitive: Primitive) -> Vec<Vec<usize>> {
    let vid = |i: usize| corners[i].0 as usize;
    let mut faces = Vec::new();
    match primitive {
        Primitive::Triangles => {
            let mut start = 0;
            for &size in face_sizes {
                if size >= 3 && start + size <= corners.len() {
                    faces.push((start..start + size).map(vid).collect());
                }
                start += size;
            }
        }
        Primitive::TriangleStrip => {
            for i in 0..corners.len().saturating_sub(2) {
                if i % 2 == 0 { faces.push(vec![vid(i), vid(i + 1), vid(i + 2)]); }
                else { faces.push(vec![vid(i + 1), vid(i), vid(i + 2)]); }
            }
        }
        Primitive::TriangleFan => {
            for i in 1..corners.len().saturating_sub(1) {
                faces.push(vec![vid(0), vid(i), vid(i + 1)]);
            }
        }
    }
    faces
}
#[derive(Clone, Debug)]
pub struct WingedEdgeBuilder {
    pub shapes: Vec<BuiltShape>, pub current_wshape: Option<usize>,
    pub current_frs_material: Option<FrsMaterial>,
    pub matrices_stack: Vec<Matrix44>, pub break_requested: bool,
}
impl Default for WingedEdgeBuilder {
    fn default() -> Self { Self { shapes: Vec::new(), current_wshape: None,
        current_frs_material: None, matrices_stack: Vec::new(), break_requested: false } }
}
impl WingedEdgeBuilder {
    pub fn current_matrix(&self) -> Matrix44 {
        self.matrices_stack.last().copied().unwrap_or_else(identity)
    }
    pub fn visit_node_transform(&mut self, m: Matrix44) {
        let cur = self.current_matrix();
        self.matrices_stack.push(multiply(&cur, &m));
    }
    pub fn visit_node_transform_after(&mut self) { self.matrices_stack.pop(); }
    pub fn build_w_vertices(shape: &mut BuiltShape, vertices: &[f32]) {
        shape.vertices = vertices.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    }
    pub fn build_w_shape(&self, shape: &mut BuiltShape, ifs: &IndexedFaceSet) -> bool {
        if ifs.vertices.len() % 3 != 0 { return false; }
        let m = self.current_matrix();
        let verts = transform_vertices(&ifs.vertices, &m);
        Self::build_w_vertices(shape, &verts);
        let normals = transform_normals(&ifs.normals, &m);
        shape.normals = normals.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        shape.faces = expand_faces(&ifs.corners, &ifs.face_sizes, ifs.primitive);
        if shape.faces.iter().flatten().any(|&i| i >= shape.vertices.len()) { return false; }
        shape.face_materials = ifs.corners.iter().step_by(3).map(|c| c.2).collect();
        shape.edge_marks = ifs.face_edge_marks.clone();
        shape.materials = ifs.materials.clone();
        true
    }
    pub fn visit_indexed_face_set(&mut self, ifs: &IndexedFaceSet) -> Option<usize> {
        if self.break_requested { return None; }
        let mut shape = BuiltShape::default();
        if !self.build_w_shape(&mut shape, ifs) { return None; }
        shape.id = ifs.id_first;
        shape.name = ifs.name.clone();
        shape.library_path = ifs.library_path.clone();
        if let Some(mat) = &self.current_frs_material {
            if shape.materials.is_empty() { shape.materials.push(mat.clone()); }
        }
        self.shapes.push(shape);
        self.current_wshape = Some(self.shapes.len() - 1);
        self.current_wshape
    }
    /// A node shape just records the material for following face sets.
    pub fn visit_node_shape(&mut self, material: Option<FrsMaterial>) {
        self.current_frs_material = material;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ifs(primitive: Primitive, n: u32) -> IndexedFaceSet {
        IndexedFaceSet { id_first: 5, name: "s".into(), library_path: String::new(),
            vertices: (0..n).flat_map(|i| [i as f32, 0.0, 0.0]).collect(),
            normals: vec![0.0, 0.0, 1.0], tex_coords: Vec::new(), materials: Vec::new(),
            corners: (0..n).map(|i| (i, 0, 0, 0)).collect(),
            face_sizes: vec![n as usize], face_edge_marks: vec![false; n as usize], primitive }
    }
    #[test]
    fn strip_and_fan_expansion() {
        let strip = expand_faces(&ifs(Primitive::TriangleStrip, 4).corners, &[4], Primitive::TriangleStrip);
        assert_eq!(strip, vec![vec![0, 1, 2], vec![2, 1, 3]]);
        let fan = expand_faces(&ifs(Primitive::TriangleFan, 4).corners, &[4], Primitive::TriangleFan);
        assert_eq!(fan, vec![vec![0, 1, 2], vec![0, 2, 3]]);
    }
    #[test]
    fn transform_applies_to_vertices_not_normal_translation() {
        let mut b = WingedEdgeBuilder::default();
        let mut t = identity(); t[0][3] = 10.0;
        b.visit_node_transform(t);
        let i = b.visit_indexed_face_set(&ifs(Primitive::Triangles, 3)).unwrap();
        assert_eq!(b.shapes[i].vertices[0][0], 10.0);
        assert_eq!(b.shapes[i].normals[0], [0.0, 0.0, 1.0]);
        b.visit_node_transform_after();
        assert_eq!(b.current_matrix(), identity());
    }
}
