//! Scene-visitor builder state: current shape/material/transform stack and
//! the winged-edge scene being accumulated.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WingedEdgeBuilder.h";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written-partial: visitor dispatch represented by explicit visit methods in the _cpp file";
pub type Matrix44 = [[f64; 4]; 4];
pub fn identity() -> Matrix44 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 { m[i][i] = 1.0; }
    m
}
pub fn multiply(a: &Matrix44, b: &Matrix44) -> Matrix44 {
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 {
        r[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
    } }
    r
}
#[derive(Clone, Debug, PartialEq)]
pub struct FrsMaterial { pub diffuse: [f64; 4] }
impl Default for FrsMaterial { fn default() -> Self { Self { diffuse: [0.0, 0.0, 0.0, 1.0] } } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuiltShape {
    pub id: i32, pub name: String, pub library_path: String,
    pub vertices: Vec<[f32; 3]>, pub normals: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>, pub face_materials: Vec<u32>,
    pub edge_marks: Vec<bool>, pub materials: Vec<FrsMaterial>,
}
#[derive(Clone, Debug, Default)]
pub struct IndexedFaceSet {
    pub id_first: i32, pub name: String, pub library_path: String,
    pub vertices: Vec<f32>, pub normals: Vec<f32>, pub tex_coords: Vec<f32>,
    pub materials: Vec<FrsMaterial>,
    /// (vertex, normal, material, texcoord) index quads per corner, grouped
    /// by `face_sizes`; edge marks parallel to corners.
    pub corners: Vec<(u32, u32, u32, u32)>,
    pub face_sizes: Vec<usize>,
    pub face_edge_marks: Vec<bool>,
    pub primitive: Primitive,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Primitive { #[default] Triangles, TriangleStrip, TriangleFan }

#[derive(Clone, Debug)]
pub struct WingedEdgeBuilder {
    pub shapes: Vec<BuiltShape>,
    pub current_wshape: Option<usize>,
    pub current_frs_material: Option<FrsMaterial>,
    pub matrices_stack: Vec<Matrix44>,
    pub break_requested: bool,
}
impl Default for WingedEdgeBuilder {
    fn default() -> Self {
        Self { shapes: Vec::new(), current_wshape: None, current_frs_material: None,
            matrices_stack: Vec::new(), break_requested: false }
    }
}
impl WingedEdgeBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn current_matrix(&self) -> Matrix44 {
        self.matrices_stack.last().copied().unwrap_or_else(identity)
    }
    pub fn push_transform(&mut self, m: Matrix44) {
        let cur = self.current_matrix();
        self.matrices_stack.push(multiply(&cur, &m));
    }
    pub fn pop_transform(&mut self) { self.matrices_stack.pop(); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transform_stack_composes() {
        let mut b = WingedEdgeBuilder::new();
        assert_eq!(b.current_matrix(), identity());
        let mut t = identity(); t[0][3] = 2.0;
        b.push_transform(t);
        let mut s = identity(); s[0][0] = 3.0;
        b.push_transform(s);
        assert_eq!(b.current_matrix()[0][3], 2.0);
        assert_eq!(b.current_matrix()[0][0], 3.0);
        b.pop_transform(); b.pop_transform();
        assert_eq!(b.current_matrix(), identity());
    }
}
