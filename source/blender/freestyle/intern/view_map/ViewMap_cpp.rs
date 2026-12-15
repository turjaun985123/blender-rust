//! View-map operations: closest-edge queries, T-vertex creation, inserting
//! a vertex into an edge (splitting it), and incidence maintenance.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewMap.cpp";
pub const ORIGINAL_LINES: u32 = 848;
pub const STATUS: &str = "written-partial: edge splitting simplified to single FEdge/ViewEdge split; sorted-edge angle ordering by atan2";
use std::collections::HashMap;
pub type Vec3 = [f64; 3];
pub const VIEW_VERTEX: u16 = 1 << 1;
pub const NON_T_VERTEX: u16 = 1 << 2;
pub const T_VERTEX: u16 = 1 << 3;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Id { pub first: i32, pub second: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct SVertex { pub point3d: Vec3, pub point2d: Vec3, pub id: Id,
    pub view_vertex: Option<usize>, pub shape_id: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct FEdge { pub vertex_a: usize, pub vertex_b: usize, pub id: Id, pub nature: u16,
    pub next_edge: Option<usize>, pub previous_edge: Option<usize>,
    pub view_edge: Option<usize>, pub qi: i32, pub invisibility: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct ViewEdge { pub a: Option<usize>, pub b: Option<usize>,
    pub fedge_a: Option<usize>, pub fedge_b: Option<usize>, pub nature: u16, pub qi: i32 }
#[derive(Clone, Debug, PartialEq)]
pub enum ViewVertexKind {
    T { front: Option<usize>, back: Option<usize>,
        front_a: (Option<usize>, bool), front_b: (Option<usize>, bool),
        back_a: (Option<usize>, bool), back_b: (Option<usize>, bool),
        sorted: Vec<(usize, bool)> },
    NonT { svertex: Option<usize>, edges: Vec<(usize, bool)> },
}
#[derive(Clone, Debug, PartialEq)]
pub struct ViewVertex { pub nature: u16, pub id: Id, pub kind: ViewVertexKind }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewShape { pub id: i32, pub vertices: Vec<usize>, pub edges: Vec<usize> }

#[derive(Clone, Debug, Default)]
pub struct ViewMap {
    pub vshapes: Vec<ViewShape>, pub vedges: Vec<ViewEdge>,
    pub vvertices: Vec<ViewVertex>, pub fedges: Vec<FEdge>, pub svertices: Vec<SVertex>,
    pub shape_id_to_index: HashMap<i32, usize>, pub scene3d_bbox: (Vec3, Vec3),
}
fn dist2_point_segment(p: [f64; 2], a: Vec3, b: Vec3) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2 } else { 0.0 }
        .clamp(0.0, 1.0);
    let (cx, cy) = (a[0] + t * dx - p[0], a[1] + t * dy - p[1]);
    cx * cx + cy * cy
}
impl ViewMap {
    pub fn clean(&mut self) {
        self.vshapes.clear(); self.vedges.clear(); self.vvertices.clear();
        self.fedges.clear(); self.svertices.clear(); self.shape_id_to_index.clear();
    }
    pub fn view_shape(&self, id: i32) -> Option<usize> { self.shape_id_to_index.get(&id).copied() }
    pub fn add_view_shape(&mut self, s: ViewShape) -> usize {
        self.shape_id_to_index.insert(s.id, self.vshapes.len());
        self.vshapes.push(s); self.vshapes.len() - 1
    }
    pub fn closest_fedge(&self, x: f64, y: f64) -> Option<usize> {
        self.fedges.iter().enumerate().min_by(|(_, e1), (_, e2)| {
            let d = |e: &FEdge| dist2_point_segment([x, y],
                self.svertices[e.vertex_a].point2d, self.svertices[e.vertex_b].point2d);
            d(e1).partial_cmp(&d(e2)).unwrap_or(std::cmp::Ordering::Equal)
        }).map(|(i, _)| i)
    }
    pub fn closest_view_edge(&self, x: f64, y: f64) -> Option<usize> {
        let fe = self.closest_fedge(x, y)?;
        self.fedges[fe].view_edge
    }
    /// Create a T-vertex from front/back embedded vertices at a crossing.
    pub fn create_t_vertex(&mut self, front: SVertex, back: SVertex, id: Id) -> usize {
        let fi = self.svertices.len(); self.svertices.push(front);
        let bi = self.svertices.len(); self.svertices.push(back);
        let vi = self.vvertices.len();
        self.svertices[fi].view_vertex = Some(vi);
        self.svertices[bi].view_vertex = Some(vi);
        self.vvertices.push(ViewVertex { nature: VIEW_VERTEX | T_VERTEX, id,
            kind: ViewVertexKind::T { front: Some(fi), back: Some(bi),
                front_a: (None, true), front_b: (None, true),
                back_a: (None, true), back_b: (None, true), sorted: Vec::new() } });
        vi
    }
    pub fn set_t_edge(&mut self, v: usize, slot: usize, edge: usize, incoming: bool) {
        if let ViewVertexKind::T { front_a, front_b, back_a, back_b, sorted, .. } =
            &mut self.vvertices[v].kind {
            match slot { 0 => *front_a = (Some(edge), incoming),
                1 => *front_b = (Some(edge), incoming),
                2 => *back_a = (Some(edge), incoming),
                _ => *back_b = (Some(edge), incoming) }
            if !sorted.iter().any(|&(e, _)| e == edge) { sorted.push((edge, incoming)); }
        }
    }
    /// Sort a T-vertex's incident edges by angle around the vertex (2D).
    pub fn sort_t_edges(&mut self, v: usize) {
        let center = match &self.vvertices[v].kind {
            ViewVertexKind::T { front: Some(f), .. } => self.svertices[*f].point2d,
            _ => return,
        };
        let vedges = &self.vedges; let fedges = &self.fedges; let sv = &self.svertices;
        let angle = |e: usize, incoming: bool| -> f64 {
            let ve = &vedges[e];
            let fe = if incoming { ve.fedge_b } else { ve.fedge_a };
            match fe.and_then(|i| fedges.get(i)) {
                Some(fe) => {
                    let other = if incoming { sv[fe.vertex_a].point2d } else { sv[fe.vertex_b].point2d };
                    (other[1] - center[1]).atan2(other[0] - center[0])
                }
                None => 0.0,
            }
        };
        if let ViewVertexKind::T { sorted, .. } = &mut self.vvertices[v].kind {
            sorted.sort_by(|&(e1, i1), &(e2, i2)|
                angle(e1, i1).partial_cmp(&angle(e2, i2)).unwrap_or(std::cmp::Ordering::Equal));
        }
    }
    pub fn add_non_t_edge(&mut self, v: usize, edge: usize, incoming: bool) {
        if let ViewVertexKind::NonT { edges, .. } = &mut self.vvertices[v].kind {
            edges.push((edge, incoming));
        }
    }
    /// Insert an embedded vertex on a feature edge: splits the FEdge and
    /// its view edge, returning (new view vertex, new view edges).
    pub fn insert_view_vertex(&mut self, svertex: usize, fedge: usize) -> (usize, Vec<usize>) {
        let old = self.fedges[fedge].clone();
        let vi = self.vvertices.len();
        self.svertices[svertex].view_vertex = Some(vi);
        self.vvertices.push(ViewVertex { nature: VIEW_VERTEX | NON_T_VERTEX,
            id: self.svertices[svertex].id,
            kind: ViewVertexKind::NonT { svertex: Some(svertex), edges: Vec::new() } });
        // Second half of the split feature edge.
        let new_fe = self.fedges.len();
        self.fedges.push(FEdge { vertex_a: svertex, previous_edge: Some(fedge), ..old.clone() });
        self.fedges[fedge].vertex_b = svertex;
        self.fedges[fedge].next_edge = Some(new_fe);
        let mut new_vedges = Vec::new();
        if let Some(ve) = old.view_edge {
            let new_ve = self.vedges.len();
            let mut tail = self.vedges[ve].clone();
            tail.a = Some(vi); tail.fedge_a = Some(new_fe);
            self.vedges.push(tail);
            self.vedges[ve].b = Some(vi);
            self.vedges[ve].fedge_b = Some(fedge);
            self.fedges[new_fe].view_edge = Some(new_ve);
            new_vedges.push(new_ve);
            self.add_non_t_edge(vi, ve, true);
            self.add_non_t_edge(vi, new_ve, false);
        }
        (vi, new_vedges)
    }
    /// Recompute a view edge's nature/qi from its first feature edge.
    pub fn update_fedges(&mut self, ve: usize) {
        if let Some(fe) = self.vedges[ve].fedge_a {
            self.vedges[ve].nature = self.fedges[fe].nature;
            self.vedges[ve].qi = self.fedges[fe].qi;
        }
    }
    pub fn remove_shape_edge(&mut self, shape: usize, edge: usize) {
        self.vshapes[shape].edges.retain(|&e| e != edge);
    }
    pub fn remove_shape_vertex(&mut self, shape: usize, vertex: usize) {
        self.vshapes[shape].vertices.retain(|&v| v != vertex);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sv(x: f64, y: f64) -> SVertex {
        SVertex { point3d: [x, y, 0.0], point2d: [x, y, 0.0],
            id: Id::default(), view_vertex: None, shape_id: 0 }
    }
    fn map_with_edge() -> ViewMap {
        let mut vm = ViewMap::default();
        vm.svertices = vec![sv(0.0, 0.0), sv(10.0, 0.0), sv(5.0, 0.0)];
        vm.fedges.push(FEdge { vertex_a: 0, vertex_b: 1, id: Id::default(), nature: 1,
            next_edge: None, previous_edge: None, view_edge: Some(0), qi: 0, invisibility: 0 });
        vm.vedges.push(ViewEdge { a: None, b: None, fedge_a: Some(0), fedge_b: Some(0),
            nature: 1, qi: 0 });
        vm
    }
    #[test]
    fn closest_and_split() {
        let mut vm = map_with_edge();
        assert_eq!(vm.closest_fedge(5.0, 1.0), Some(0));
        assert_eq!(vm.closest_view_edge(5.0, 1.0), Some(0));
        let (vi, new_ves) = vm.insert_view_vertex(2, 0);
        assert_eq!(new_ves.len(), 1);
        assert_eq!(vm.fedges[0].vertex_b, 2);
        assert_eq!(vm.fedges[1].vertex_a, 2);
        assert_eq!(vm.vedges[0].b, Some(vi));
        assert_eq!(vm.svertices[2].view_vertex, Some(vi));
    }
    #[test]
    fn t_vertex_creation() {
        let mut vm = ViewMap::default();
        let v = vm.create_t_vertex(sv(1.0, 1.0), sv(1.0, 1.0), Id { first: 3, second: 0 });
        assert_eq!(vm.vvertices[v].nature, VIEW_VERTEX | T_VERTEX);
        vm.set_t_edge(v, 0, 7, true);
        if let ViewVertexKind::T { front_a, sorted, .. } = &vm.vvertices[v].kind {
            assert_eq!(*front_a, (Some(7), true));
            assert_eq!(sorted.len(), 1);
        } else { panic!("expected T vertex"); }
    }
}
