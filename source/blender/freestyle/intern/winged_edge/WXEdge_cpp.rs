//! Smooth-silhouette layer logic: locating the zero crossing of the
//! view dot products around a face and building the smooth edge segment.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WXEdge.cpp";
pub const ORIGINAL_LINES: u32 = 311;
pub const STATUS: &str = "written-partial: WXShape::MakeFace reduced to face record creation (edge wiring in WEdge_cpp)";
pub type Vec3f = [f32; 3];
pub const SILHOUETTE: u16 = 1 << 0;
pub const CONFIG_EDGE_EDGE: u8 = 1;
pub const CONFIG_VERTEX_EDGE: u8 = 2;
pub const CONFIG_EDGE_VERTEX: u8 = 3;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WxSmoothEdge { pub woea: Option<usize>, pub woeb: Option<usize>,
    pub ta: f32, pub tb: f32, pub front: bool, pub config: u8 }
impl Default for WxSmoothEdge {
    fn default() -> Self { Self { woea: None, woeb: None, ta: 0.0, tb: 0.0,
        front: false, config: CONFIG_EDGE_EDGE } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WxFaceLayer {
    pub face: usize, pub smooth_edge: Option<WxSmoothEdge>, pub dot_p: Vec<f32>,
    pub nature: u16, pub n_pos: u32, pub n_null: u32, pub view_dependant: bool,
}
impl WxFaceLayer {
    pub fn new(face: usize, nature: u16, view_dependant: bool, dot_p: Vec<f32>) -> Self {
        let mut l = Self { face, smooth_edge: None, dot_p, nature,
            n_pos: 0, n_null: 0, view_dependant };
        l.update_dot_p_infos();
        l
    }
    pub fn update_dot_p_infos(&mut self) {
        self.n_pos = self.dot_p.iter().filter(|&&d| d > 0.0).count() as u32;
        self.n_null = self.dot_p.iter().filter(|&&d| d == 0.0).count() as u32;
    }
    pub fn zero_vertex_index(&self) -> Option<usize> {
        self.dot_p.iter().position(|&d| d == 0.0)
    }
    /// Edge index (corner i -> i+1) where the smooth segment starts: the
    /// first sign change when walking the corners.
    pub fn smooth_edge_index(&self) -> Option<usize> {
        let n = self.dot_p.len();
        (0..n).find(|&i| {
            let (a, b) = (self.dot_p[i], self.dot_p[(i + 1) % n]);
            (a > 0.0 && b < 0.0) || a == 0.0
        })
    }
    /// Corner indices where a cusp can occur: sign changes of dot_p.
    pub fn cusp_edges_indices(&self) -> Vec<i32> {
        let n = self.dot_p.len();
        (0..n).filter(|&i| {
            let (a, b) = (self.dot_p[i], self.dot_p[(i + 1) % n]);
            a * b < 0.0 || a == 0.0
        }).map(|i| i as i32).collect()
    }
    /// Build the smooth segment: interpolate zero crossings on the two
    /// edges where dot_p changes sign. `edge_ids[i]` is corner i's edge.
    pub fn build_smooth_edge(&mut self, edge_ids: &[usize]) -> Option<WxSmoothEdge> {
        let n = self.dot_p.len();
        if n < 3 || edge_ids.len() < n { return None; }
        let mut crossings: Vec<(usize, f32, bool)> = Vec::new(); // (edge, t, at_vertex)
        for i in 0..n {
            let (a, b) = (self.dot_p[i], self.dot_p[(i + 1) % n]);
            if a == 0.0 {
                crossings.push((edge_ids[i], 0.0, true));
            } else if a * b < 0.0 {
                crossings.push((edge_ids[i], a / (a - b), false));
            }
        }
        if crossings.len() < 2 { self.smooth_edge = None; return None; }
        let (ea, ta, va) = crossings[0];
        let (eb, tb, vb) = crossings[1];
        let config = match (va, vb) {
            (true, false) => CONFIG_VERTEX_EDGE,
            (false, true) => CONFIG_EDGE_VERTEX,
            _ => CONFIG_EDGE_EDGE,
        };
        let front = self.dot_p.iter().any(|&d| d > 0.0);
        let se = WxSmoothEdge { woea: Some(ea), woeb: Some(eb), ta, tb, front, config };
        self.smooth_edge = Some(se);
        Some(se)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WxFace { pub id: i32, pub corners: Vec<usize>, pub normal: Vec3f,
    pub center: Vec3f, pub z: f32, pub front: bool, pub layers: Vec<WxFaceLayer> }
impl WxFace {
    pub fn compute_center(&mut self, positions: &[Vec3f]) {
        if self.corners.is_empty() { self.center = [0.0; 3]; return; }
        let mut c = [0.0f32; 3];
        for &i in &self.corners { let p = positions[i]; c[0] += p[0]; c[1] += p[1]; c[2] += p[2]; }
        let n = self.corners.len() as f32;
        self.center = [c[0] / n, c[1] / n, c[2] / n];
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WxShape { pub id: i32, pub vertices: Vec<Vec3f>, pub faces: Vec<WxFace> }
impl WxShape {
    pub fn make_face(&mut self, corners: &[usize]) -> Option<usize> {
        if corners.len() < 3 || corners.iter().any(|&c| c >= self.vertices.len()) {
            return None;
        }
        let mut face = WxFace { id: self.faces.len() as i32, corners: corners.to_vec(),
            ..WxFace::default() };
        face.compute_center(&self.vertices);
        self.faces.push(face);
        Some(self.faces.len() - 1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smooth_edge_from_sign_changes() {
        let mut l = WxFaceLayer::new(0, SILHOUETTE, true, vec![1.0, -1.0, -1.0]);
        assert_eq!(l.cusp_edges_indices(), vec![0, 2]);
        let se = l.build_smooth_edge(&[10, 11, 12]).unwrap();
        assert_eq!((se.woea, se.woeb), (Some(10), Some(12)));
        assert!((se.ta - 0.5).abs() < 1e-6);
        assert_eq!(se.config, CONFIG_EDGE_EDGE);
        assert!(se.front);
    }
    #[test]
    fn vertex_crossing_config_and_no_crossing() {
        let mut l = WxFaceLayer::new(0, SILHOUETTE, true, vec![0.0, 1.0, -1.0]);
        assert_eq!(l.zero_vertex_index(), Some(0));
        assert_eq!(l.build_smooth_edge(&[1, 2, 3]).unwrap().config, CONFIG_VERTEX_EDGE);
        let mut flat = WxFaceLayer::new(0, SILHOUETTE, true, vec![1.0, 2.0, 3.0]);
        assert!(flat.build_smooth_edge(&[1, 2, 3]).is_none());
    }
    #[test]
    fn shape_make_face_center() {
        let mut s = WxShape { vertices: vec![[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 3.0, 0.0]],
            ..WxShape::default() };
        let f = s.make_face(&[0, 1, 2]).unwrap();
        assert_eq!(s.faces[f].center, [1.0, 1.0, 0.0]);
        assert!(s.make_face(&[0, 1, 9]).is_none());
    }
}
