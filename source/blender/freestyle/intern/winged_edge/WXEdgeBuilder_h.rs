//! Builder producing extended (WX) winged-edge shapes from indexed faces.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WXEdgeBuilder.h";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct WxVertex { pub id: i32, pub position: [f32; 3], pub has_curvature: bool }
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
    pub fn new() -> Self { Self::default() }
    /// Vertex construction hook overridden relative to the base builder:
    /// one WX vertex (curvature slot present) per xyz triple.
    pub fn build_w_vertices(shape: &mut WxShape, vertices: &[f32]) {
        for (i, chunk) in vertices.chunks_exact(3).enumerate() {
            shape.vertices.push(WxVertex { id: i as i32,
                position: [chunk[0], chunk[1], chunk[2]], has_curvature: true });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds_vertices_from_triples() {
        let mut s = WxShape::default();
        WxEdgeBuilder::build_w_vertices(&mut s, &[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(s.vertices.len(), 1);
        assert_eq!(s.vertices[0].position, [1.0, 2.0, 3.0]);
    }
}
