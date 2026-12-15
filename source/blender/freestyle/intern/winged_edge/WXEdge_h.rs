//! Extended winged-edge types carrying feature nature, front/back facing
//! and smooth-silhouette layers. Links are indices; `None` = null.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WXEdge.h";
pub const ORIGINAL_LINES: u32 = 823;
pub const STATUS: &str = "written-partial: smooth-edge construction geometry in WXEdge_cpp; layer dot-product storage kept, closest-point search simplified";
pub type Vec3f = [f32; 3];
pub type WxNature = u16;
pub const NO_FEATURE: WxNature = 0;
pub const SILHOUETTE: WxNature = 1 << 0;
pub const BORDER: WxNature = 1 << 1;
pub const CREASE: WxNature = 1 << 2;
pub const RIDGE: WxNature = 1 << 3;
pub const VALLEY: WxNature = 1 << 4;
pub const SUGGESTIVE_CONTOUR: WxNature = 1 << 5;
pub const MATERIAL_BOUNDARY: WxNature = 1 << 6;
pub const EDGE_MARK: WxNature = 1 << 7;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurvatureInfo { pub k1: f64, pub k2: f64, pub kr: f64, pub dkr: f64,
    pub e1: [f64; 3], pub e2: [f64; 3], pub er: [f64; 3] }

#[derive(Clone, Debug, PartialEq)]
pub struct WxVertex {
    pub id: i32, pub vertex: Vec3f, pub edge_list: Vec<usize>,
    pub smooth: bool, pub border: i16, pub curvatures: Option<CurvatureInfo>,
}
impl WxVertex {
    pub fn new(v: Vec3f) -> Self {
        Self { id: 0, vertex: v, edge_list: Vec::new(), smooth: true, border: -1, curvatures: None }
    }
    pub fn reset(&mut self) { if let Some(c) = &mut self.curvatures { c.kr = 0.0; } }
    pub fn is_feature(&self, edge_natures: &[WxNature]) -> bool {
        self.edge_list.iter().any(|&e| edge_natures.get(e).is_some_and(|n| *n != NO_FEATURE))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WxEdge {
    pub a_oedge: Option<usize>, pub b_oedge: Option<usize>, pub n_oedges: i16,
    pub mark: bool, pub id: i32,
    pub nature: WxNature, pub front: bool, pub order: i16,
}
impl WxEdge {
    pub fn new() -> Self { Self::default() }
    pub fn from_oedge(a: usize) -> Self { Self { a_oedge: Some(a), n_oedges: 1, ..Self::default() } }
    pub fn from_oedges(a: usize, b: usize) -> Self {
        Self { a_oedge: Some(a), b_oedge: Some(b), n_oedges: 2, ..Self::default() }
    }
    /// Clears view-dependent natures, keeping intrinsic ones.
    pub fn reset(&mut self) { self.nature &= !(SILHOUETTE | SUGGESTIVE_CONTOUR); }
    pub fn add_nature(&mut self, n: WxNature) { self.nature |= n; }
    pub fn set_order(&mut self, i: i32) { self.order = i as i16; }
}

/// Smooth silhouette segment inside a face, parameterised on two edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WxSmoothEdge {
    pub woea: Option<usize>, pub woeb: Option<usize>,
    pub ta: f32, pub tb: f32, pub front: bool, pub config: u8,
}
pub const CONFIG_EDGE_EDGE: u8 = 1;
pub const CONFIG_VERTEX_EDGE: u8 = 2;
pub const CONFIG_EDGE_VERTEX: u8 = 3;
impl Default for WxSmoothEdge {
    fn default() -> Self {
        Self { woea: None, woeb: None, ta: 0.0, tb: 0.0, front: false, config: CONFIG_EDGE_EDGE }
    }
}
impl WxSmoothEdge {
    pub fn start_point(&self, a0: Vec3f, a1: Vec3f) -> Vec3f { lerp3(a0, a1, self.ta) }
    pub fn end_point(&self, b0: Vec3f, b1: Vec3f) -> Vec3f { lerp3(b0, b1, self.tb) }
}
pub fn lerp3(a: Vec3f, b: Vec3f, t: f32) -> Vec3f {
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])]
}

/// Per-face layer for one nature: vertex dot products + optional smooth edge.
#[derive(Clone, Debug, PartialEq)]
pub struct WxFaceLayer {
    pub face: usize, pub smooth_edge: Option<WxSmoothEdge>,
    pub dot_p: Vec<f32>, pub nature: WxNature,
    pub n_pos_dot_p: u32, pub n_null_dot_p: u32,
    pub closest_point_index: u32, pub view_dependant: bool,
}
impl WxFaceLayer {
    pub fn new(face: usize, nature: WxNature, view_dependant: bool) -> Self {
        Self { face, smooth_edge: None, dot_p: Vec::new(), nature, n_pos_dot_p: 0,
            n_null_dot_p: 0, closest_point_index: 0, view_dependant }
    }
    pub fn has_smooth_edge(&self) -> bool { self.smooth_edge.is_some() }
    pub fn remove_smooth_edge(&mut self) { self.dot_p.clear(); self.smooth_edge = None; }
    pub fn push_dot_p(&mut self, d: f32) { self.dot_p.push(d); }
    pub fn replace_dot_p(&mut self, index: usize, d: f32) { self.dot_p[index] = d; }
    pub fn update_dot_p_infos(&mut self) {
        self.n_pos_dot_p = self.dot_p.iter().filter(|&&d| d > 0.0).count() as u32;
        self.n_null_dot_p = self.dot_p.iter().filter(|&&d| d == 0.0).count() as u32;
        self.closest_point_index = self.dot_p.iter().enumerate()
            .min_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap_or(std::cmp::Ordering::Equal))
            .map_or(0, |(i, _)| i as u32);
    }
    /// Index of the vertex whose dot product is (near) zero, if any.
    pub fn zero_vertex_index(&self) -> Option<u32> {
        self.dot_p.iter().position(|&d| d.abs() < 1e-6).map(|i| i as u32)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WxFace {
    pub oedge_list: Vec<usize>, pub normal: Vec3f, pub id: i32,
    pub frs_material_index: u32, pub mark: bool,
    pub center: Vec3f, pub z: f32, pub front: bool, pub dotp: f32,
    pub smooth_layers: Vec<WxFaceLayer>,
}
impl WxFace {
    pub fn new() -> Self { Self::default() }
    pub fn compute_center(&mut self, corners: &[Vec3f]) {
        if corners.is_empty() { self.center = [0.0; 3]; return; }
        let mut c = [0.0f32; 3];
        for p in corners { c[0] += p[0]; c[1] += p[1]; c[2] += p[2]; }
        let n = corners.len() as f32;
        self.center = [c[0] / n, c[1] / n, c[2] / n];
    }
    /// Front-facing iff the normal points toward the viewpoint.
    pub fn update_front(&mut self, viewpoint: Vec3f) {
        let v = [viewpoint[0] - self.center[0], viewpoint[1] - self.center[1],
            viewpoint[2] - self.center[2]];
        self.dotp = self.normal[0] * v[0] + self.normal[1] * v[1] + self.normal[2] * v[2];
        self.front = self.dotp > 0.0;
        self.z = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    }
    pub fn has_smooth_edges(&self) -> bool {
        self.smooth_layers.iter().any(|l| l.has_smooth_edge())
    }
    pub fn retrieve_smooth_edges(&self, nature: WxNature) -> Vec<WxSmoothEdge> {
        self.smooth_layers.iter().filter(|l| l.nature == nature)
            .filter_map(|l| l.smooth_edge).collect()
    }
    /// Drop view-dependant layers, keep intrinsic ones.
    pub fn reset(&mut self) { self.smooth_layers.retain(|l| !l.view_dependant); }
    pub fn clear(&mut self) { self.smooth_layers.clear(); }
    pub fn reset_user_data(&mut self) { self.mark = false; self.clear(); }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WxShape {
    pub vertices: Vec<WxVertex>, pub edges: Vec<WxEdge>, pub faces: Vec<WxFace>,
    pub id: i32, pub name: String, pub library_path: String,
}
impl WxShape {
    pub fn add_vertex(&mut self, v: WxVertex) -> usize { self.vertices.push(v); self.vertices.len() - 1 }
    pub fn reset(&mut self) {
        for v in &mut self.vertices { v.reset(); }
        for e in &mut self.edges { e.reset(); }
        for f in &mut self.faces { f.reset(); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_reset_keeps_intrinsic_nature() {
        let mut e = WxEdge::new();
        e.add_nature(SILHOUETTE | CREASE | SUGGESTIVE_CONTOUR);
        e.reset();
        assert_eq!(e.nature, CREASE);
    }
    #[test]
    fn layer_dot_p_infos() {
        let mut l = WxFaceLayer::new(0, SILHOUETTE, true);
        for d in [0.5, 0.0, -0.25] { l.push_dot_p(d); }
        l.update_dot_p_infos();
        assert_eq!((l.n_pos_dot_p, l.n_null_dot_p, l.closest_point_index), (1, 1, 1));
        assert_eq!(l.zero_vertex_index(), Some(1));
    }
    #[test]
    fn face_front_facing() {
        let mut f = WxFace { normal: [0.0, 0.0, 1.0], ..WxFace::new() };
        f.compute_center(&[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]]);
        f.update_front([0.0, 0.0, 10.0]);
        assert!(f.front && f.z > 9.0);
    }
}
