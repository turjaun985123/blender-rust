//! Winged-edge mesh types. Pointer links become indices into the owning
//! shape's stores (`usize`), with `None` for a null link.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/WEdge.h";
pub const ORIGINAL_LINES: u32 = 1369;
pub const STATUS: &str = "written-partial: iterator classes reduced to index walks; material lookup by index only";
pub type Vec3f = [f32; 3];
pub type Vec2f = [f32; 2];
fn sub(a: Vec3f, b: Vec3f) -> Vec3f { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: Vec3f, b: Vec3f) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: Vec3f) -> f32 { dot(a, a).sqrt() }

#[derive(Clone, Debug, PartialEq)]
pub struct WVertex {
    pub id: i32, pub vertex: Vec3f, pub edge_list: Vec<usize>,
    pub shape: Option<usize>, pub smooth: bool,
    /// 1 = border, 0 = not border, -1 = unset.
    pub border: i16,
}
impl WVertex {
    pub fn new(v: Vec3f) -> Self {
        Self { id: 0, vertex: v, edge_list: Vec::new(), shape: None, smooth: true, border: -1 }
    }
    pub fn set_border(&mut self, b: bool) { self.border = if b { 1 } else { 0 }; }
    pub fn add_edge(&mut self, e: usize) { if !self.edge_list.contains(&e) { self.edge_list.push(e); } }
    pub fn reset_user_data(&mut self) { self.border = -1; }
}

/// One oriented half of an edge: from `a_vertex` to `b_vertex`, with the
/// neighbouring oriented edges around each endpoint and its owning face.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WOEdge {
    pub a_cw_edge: Option<usize>, pub b_cw_edge: Option<usize>,
    pub a_ccw_edge: Option<usize>, pub b_ccw_edge: Option<usize>,
    pub a_vertex: Option<usize>, pub b_vertex: Option<usize>,
    pub a_face: Option<usize>, pub b_face: Option<usize>,
    pub owner: Option<usize>, pub vec: Vec3f, pub angle: f32,
}
impl WOEdge {
    pub fn new() -> Self { Self::default() }
    pub fn set_vec_and_angle(&mut self, a: Vec3f, b: Vec3f) {
        self.vec = sub(b, a);
        self.angle = self.vec[1].atan2(self.vec[0]);
    }
    pub fn reset_user_data(&mut self) { self.angle = 0.0; }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WEdge {
    pub a_oedge: Option<usize>, pub b_oedge: Option<usize>,
    pub n_oedges: i16, pub mark: bool, pub id: i32,
}
impl WEdge {
    pub fn new() -> Self { Self::default() }
    pub fn from_oedge(a: usize) -> Self { Self { a_oedge: Some(a), n_oedges: 1, ..Self::default() } }
    pub fn from_oedges(a: usize, b: usize) -> Self {
        Self { a_oedge: Some(a), b_oedge: Some(b), n_oedges: 2, ..Self::default() }
    }
    pub fn add_oedge(&mut self, e: usize) {
        if self.a_oedge.is_none() { self.a_oedge = Some(e); }
        else if self.b_oedge.is_none() { self.b_oedge = Some(e); }
        else { return; }
        self.n_oedges += 1;
    }
    pub fn other_oedge(&self, e: usize) -> Option<usize> {
        if self.a_oedge == Some(e) { self.b_oedge } else { self.a_oedge }
    }
    pub fn is_border(&self) -> bool { self.n_oedges == 1 }
    /// Shared endpoint of two edges given their endpoint pairs.
    pub fn common_vertex(e1: (usize, usize), e2: (usize, usize)) -> Option<usize> {
        [e1.0, e1.1].into_iter().find(|v| *v == e2.0 || *v == e2.1)
    }
    pub fn reset_user_data(&mut self) { self.mark = false; }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WFace {
    pub oedge_list: Vec<usize>, pub normal: Vec3f, pub id: i32,
    pub frs_material_index: u32, pub mark: bool,
    pub vertices_normals: Vec<Vec3f>, pub vertices_tex_coords: Vec<Vec2f>,
}
impl WFace {
    pub fn new() -> Self { Self::default() }
    /// Newell normal + area from ordered corner positions.
    pub fn compute_normal_and_area(&mut self, corners: &[Vec3f]) -> f32 {
        let mut n = [0.0f32; 3];
        for i in 0..corners.len() {
            let a = corners[i]; let b = corners[(i + 1) % corners.len()];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let len = norm(n);
        self.normal = if len > 0.0 { [n[0] / len, n[1] / len, n[2] / len] } else { n };
        len * 0.5
    }
    pub fn vertex_index(&self, a_vertices: &[usize], v: usize) -> Option<usize> {
        a_vertices.iter().position(|&x| x == v)
    }
    pub fn reset_user_data(&mut self) { self.mark = false; }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WShape {
    pub vertex_list: Vec<WVertex>, pub edge_list: Vec<WEdge>, pub face_list: Vec<WFace>,
    pub oedge_list: Vec<WOEdge>,
    pub id: i32, pub name: String, pub library_path: String,
    pub frs_materials: Vec<[f64; 4]>,
}
impl WShape {
    pub fn new(id: i32) -> Self { Self { id, ..Self::default() } }
    pub fn add_vertex(&mut self, v: WVertex) -> usize { self.vertex_list.push(v); self.vertex_list.len() - 1 }
    pub fn mean_edge_size(&self) -> f64 {
        if self.edge_list.is_empty() { return 0.0; }
        let mut total = 0.0f64; let mut count = 0usize;
        for e in &self.edge_list {
            if let Some(oe) = e.a_oedge.and_then(|i| self.oedge_list.get(i)) {
                if let (Some(a), Some(b)) = (oe.a_vertex, oe.b_vertex) {
                    total += norm(sub(self.vertex_list[b].vertex, self.vertex_list[a].vertex)) as f64;
                    count += 1;
                }
            }
        }
        if count == 0 { 0.0 } else { total / count as f64 }
    }
    pub fn reset_user_data(&mut self) {
        for v in &mut self.vertex_list { v.reset_user_data(); }
        for e in &mut self.edge_list { e.reset_user_data(); }
        for f in &mut self.face_list { f.reset_user_data(); }
    }
}

/// Whole scene: shapes plus the total face count.
#[derive(Clone, Debug, Default)]
pub struct WingedEdge { pub shapes: Vec<WShape>, pub num_faces: u32 }
impl WingedEdge {
    pub fn new() -> Self { Self::default() }
    pub fn add_shape(&mut self, s: WShape) {
        self.num_faces += s.face_list.len() as u32;
        self.shapes.push(s);
    }
    pub fn get_wshapes(&self) -> &[WShape] { &self.shapes }
}
pub fn face_normal(a: Vec3f, b: Vec3f, c: Vec3f) -> Vec3f {
    let n = cross(sub(b, a), sub(c, a)); let l = norm(n);
    if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { n }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_oedge_bookkeeping() {
        let mut e = WEdge::new();
        e.add_oedge(3); e.add_oedge(4); e.add_oedge(5);
        assert_eq!(e.n_oedges, 2);
        assert_eq!(e.other_oedge(3), Some(4));
        assert!(WEdge::from_oedge(1).is_border());
        assert_eq!(WEdge::common_vertex((1, 2), (2, 3)), Some(2));
    }
    #[test]
    fn face_normal_and_area() {
        let mut f = WFace::new();
        let area = f.compute_normal_and_area(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        assert!((area - 0.5).abs() < 1e-6);
        assert!((f.normal[2] - 1.0).abs() < 1e-6);
    }
}
