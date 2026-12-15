//! Visiting an indexed face set builds one extended winged-edge shape.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WXEdgeBuilder.cpp";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct WxVertex { pub id: i32, pub position: [f32; 3] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WxShape {
    pub id: i32, pub name: String, pub library_path: String,
    pub vertices: Vec<WxVertex>, pub faces: Vec<Vec<usize>>,
}
#[derive(Clone, Debug, Default)]
pub struct IndexedFaceSet {
    pub id_first: i32, pub name: String, pub library_path: String,
    pub vertices: Vec<f32>, pub faces: Vec<Vec<usize>>,
}
#[derive(Clone, Debug, Default)]
pub struct WxEdgeBuilder { pub shapes: Vec<WxShape>, pub break_requested: bool }
impl WxEdgeBuilder {
    pub fn build_w_vertices(shape: &mut WxShape, vertices: &[f32]) {
        for (i, c) in vertices.chunks_exact(3).enumerate() {
            shape.vertices.push(WxVertex { id: i as i32, position: [c[0], c[1], c[2]] });
        }
    }
    fn build_w_shape(shape: &mut WxShape, ifs: &IndexedFaceSet) -> bool {
        if ifs.vertices.len() % 3 != 0 { return false; }
        Self::build_w_vertices(shape, &ifs.vertices);
        if ifs.faces.iter().any(|f| f.len() < 3 || f.iter().any(|&i| i >= shape.vertices.len())) {
            return false;
        }
        shape.faces = ifs.faces.clone();
        true
    }
    /// Returns the new shape index, or `None` on break / build failure
    /// (the half-built shape is discarded, as upstream deletes it).
    pub fn visit_indexed_face_set(&mut self, ifs: &IndexedFaceSet) -> Option<usize> {
        if self.break_requested { return None; }
        let mut shape = WxShape::default();
        if !Self::build_w_shape(&mut shape, ifs) { return None; }
        shape.id = ifs.id_first;
        shape.name = ifs.name.clone();
        shape.library_path = ifs.library_path.clone();
        self.shapes.push(shape);
        Some(self.shapes.len() - 1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ifs() -> IndexedFaceSet { IndexedFaceSet { id_first: 7, name: "cube".into(),
        library_path: "lib".into(), vertices: vec![0.0; 9], faces: vec![vec![0, 1, 2]] } }
    #[test]
    fn visit_builds_and_tags_shape() {
        let mut b = WxEdgeBuilder::default();
        let i = b.visit_indexed_face_set(&ifs()).unwrap();
        assert_eq!((b.shapes[i].id, b.shapes[i].name.as_str()), (7, "cube"));
        assert_eq!(b.shapes[i].vertices.len(), 3);
    }
    #[test]
    fn break_and_bad_faces_reject() {
        let mut b = WxEdgeBuilder { break_requested: true, ..Default::default() };
        assert_eq!(b.visit_indexed_face_set(&ifs()), None);
        let mut bad = ifs(); bad.faces = vec![vec![0, 1, 99]];
        assert_eq!(WxEdgeBuilder::default().visit_indexed_face_set(&bad), None);
    }
}
