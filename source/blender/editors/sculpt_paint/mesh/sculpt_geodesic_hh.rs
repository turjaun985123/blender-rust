//! Geodesic distance declaration (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_geodesic.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";
pub type Float3 = [f32; 3];
/// Stand-in topology views mirroring the upstream spans/maps.
#[derive(Clone, Debug, Default)]
pub struct GeodesicInput {
    pub vert_positions: Vec<Float3>,
    pub edges: Vec<[i32; 2]>,
    /// Face corner ranges as (start, len) into `corner_verts`.
    pub faces: Vec<(usize, usize)>,
    pub corner_verts: Vec<i32>,
    pub vert_to_edge_map: Vec<Vec<i32>>,
    pub edge_to_face_map: Vec<Vec<i32>>,
    pub hide_poly: Vec<bool>,
}
/// Distance to closest initial vertex; unreachable verts stay `f32::MAX`.
/// Implemented in the companion `.cc` conversion; declared here as the
/// header contract over the stand-in input.
pub fn distances_create_signature(input: &GeodesicInput, initial_verts: &[i32],
    limit_radius: f32) -> (usize, usize, f32) {
    (input.vert_positions.len(), initial_verts.len(), limit_radius)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signature_reports_sizes() {
        let input = GeodesicInput { vert_positions: vec![[0.0; 3]; 4], ..Default::default() };
        assert_eq!(distances_create_signature(&input, &[1, 2], 3.0), (4, 2, 3.0));
    }
}
