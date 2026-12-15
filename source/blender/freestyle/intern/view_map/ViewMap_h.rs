//! View-map data model: embedded vertices/edges (SVertex/FEdge), view
//! vertices (T and non-T), view edges and view shapes. All links are
//! indices into the owning `ViewMap` stores; `None` = null.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewMap.h";
pub const ORIGINAL_LINES: u32 = 1809;
pub const STATUS: &str = "written-partial: Interface0D/1D base classes flattened into fields; iterator classes in ViewMapIterators_h";
use std::collections::HashMap;
pub type Vec3 = [f64; 3];
pub const S_VERTEX: u16 = 1 << 0;
pub const VIEW_VERTEX: u16 = 1 << 1;
pub const NON_T_VERTEX: u16 = 1 << 2;
pub const T_VERTEX: u16 = 1 << 3;
pub const CUSP: u16 = 1 << 4;
pub const NO_FEATURE: u16 = 0;
pub const SILHOUETTE: u16 = 1 << 0;
pub const BORDER: u16 = 1 << 1;
pub const CREASE: u16 = 1 << 2;
pub const RIDGE: u16 = 1 << 3;
pub const VALLEY: u16 = 1 << 4;
pub const SUGGESTIVE_CONTOUR: u16 = 1 << 5;
pub const MATERIAL_BOUNDARY: u16 = 1 << 6;
pub const EDGE_MARK: u16 = 1 << 7;
/// Two-part identifier (shape/edge id, sub-id).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Id { pub first: i32, pub second: i32 }
impl Id { pub fn new(first: i32, second: i32) -> Self { Self { first, second } } }

#[derive(Clone, Debug, PartialEq)]
pub struct SVertex {
    pub point3d: Vec3, pub point2d: Vec3, pub id: Id,
    pub nature: u16, pub view_vertex: Option<usize>,
    pub shape_id: i32, pub curvature: [f64; 7],
}
impl SVertex {
    pub fn new(point3d: Vec3, point2d: Vec3, id: Id) -> Self {
        Self { point3d, point2d, id, nature: S_VERTEX, view_vertex: None,
            shape_id: id.first, curvature: [0.0; 7] }
    }
    pub fn x(&self) -> f64 { self.point3d[0] }
    pub fn projected_x(&self) -> f64 { self.point2d[0] }
    pub fn projected_y(&self) -> f64 { self.point2d[1] }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FEdge {
    pub vertex_a: usize, pub vertex_b: usize, pub id: Id, pub nature: u16,
    pub next_edge: Option<usize>, pub previous_edge: Option<usize>,
    pub view_edge: Option<usize>, pub invisibility: i32, pub qi: i32,
    pub smooth: bool, pub occludee: Option<usize>, pub occluder_face: Option<usize>,
    pub shape_id: i32,
}
impl FEdge {
    pub fn new(vertex_a: usize, vertex_b: usize, id: Id) -> Self {
        Self { vertex_a, vertex_b, id, nature: NO_FEATURE, next_edge: None,
            previous_edge: None, view_edge: None, invisibility: 0, qi: 0,
            smooth: false, occludee: None, occluder_face: None, shape_id: id.first }
    }
    pub fn center3d(&self, vs: &[SVertex]) -> Vec3 {
        let (a, b) = (vs[self.vertex_a].point3d, vs[self.vertex_b].point3d);
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]
    }
    pub fn center2d(&self, vs: &[SVertex]) -> Vec3 {
        let (a, b) = (vs[self.vertex_a].point2d, vs[self.vertex_b].point2d);
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]
    }
    pub fn length2d(&self, vs: &[SVertex]) -> f64 {
        let (a, b) = (vs[self.vertex_a].point2d, vs[self.vertex_b].point2d);
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
    }
}

/// (view-edge index, incoming?) directed incidence.
pub type DirectedViewEdge = (Option<usize>, bool);

#[derive(Clone, Debug, PartialEq)]
pub enum ViewVertexKind {
    T {
        front_svertex: Option<usize>, back_svertex: Option<usize>,
        front_edge_a: DirectedViewEdge, front_edge_b: DirectedViewEdge,
        back_edge_a: DirectedViewEdge, back_edge_b: DirectedViewEdge,
        sorted_edges: Vec<DirectedViewEdge>,
    },
    NonT { svertex: Option<usize>, view_edges: Vec<DirectedViewEdge> },
}
#[derive(Clone, Debug, PartialEq)]
pub struct ViewVertex { pub nature: u16, pub id: Id, pub kind: ViewVertexKind }
impl ViewVertex {
    pub fn new_t(front: Option<usize>, back: Option<usize>) -> Self {
        Self { nature: VIEW_VERTEX | T_VERTEX, id: Id::default(), kind: ViewVertexKind::T {
            front_svertex: front, back_svertex: back,
            front_edge_a: (None, true), front_edge_b: (None, true),
            back_edge_a: (None, true), back_edge_b: (None, true), sorted_edges: Vec::new() } }
    }
    pub fn new_non_t(svertex: Option<usize>) -> Self {
        Self { nature: VIEW_VERTEX | NON_T_VERTEX, id: Id::default(),
            kind: ViewVertexKind::NonT { svertex, view_edges: Vec::new() } }
    }
    pub fn is_t_vertex(&self) -> bool { self.nature & T_VERTEX != 0 }
    pub fn svertex(&self) -> Option<usize> {
        match &self.kind {
            ViewVertexKind::T { front_svertex, .. } => *front_svertex,
            ViewVertexKind::NonT { svertex, .. } => *svertex,
        }
    }
    pub fn point3d(&self, vs: &[SVertex]) -> Option<Vec3> {
        self.svertex().map(|i| vs[i].point3d)
    }
    pub fn point2d(&self, vs: &[SVertex]) -> Option<Vec3> {
        self.svertex().map(|i| vs[i].point2d)
    }
    /// The edge paired with `edge` across a T junction.
    pub fn mate(&self, edge: usize) -> Option<usize> {
        if let ViewVertexKind::T { front_edge_a, front_edge_b, back_edge_a, back_edge_b, .. } = &self.kind {
            for (a, b) in [(front_edge_a, front_edge_b), (front_edge_b, front_edge_a),
                (back_edge_a, back_edge_b), (back_edge_b, back_edge_a)] {
                if a.0 == Some(edge) { return b.0; }
            }
        }
        None
    }
    pub fn replace(&mut self, old: usize, new: usize) {
        let fix = |d: &mut DirectedViewEdge| if d.0 == Some(old) { d.0 = Some(new) };
        match &mut self.kind {
            ViewVertexKind::T { front_edge_a, front_edge_b, back_edge_a, back_edge_b, sorted_edges, .. } => {
                fix(front_edge_a); fix(front_edge_b); fix(back_edge_a); fix(back_edge_b);
                for d in sorted_edges.iter_mut() { fix(d); }
            }
            ViewVertexKind::NonT { view_edges, .. } => {
                for d in view_edges.iter_mut() { fix(d); }
            }
        }
    }
    pub fn directed_edges(&self) -> Vec<DirectedViewEdge> {
        match &self.kind {
            ViewVertexKind::T { sorted_edges, .. } => sorted_edges.clone(),
            ViewVertexKind::NonT { view_edges, .. } => view_edges.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewEdge {
    pub a: Option<usize>, pub b: Option<usize>,
    pub fedge_a: Option<usize>, pub fedge_b: Option<usize>,
    pub nature: u16, pub qi: i32, pub id: Id, pub shape_id: i32,
    pub invisibility: i32,
}
impl ViewEdge {
    pub fn new() -> Self {
        Self { a: None, b: None, fedge_a: None, fedge_b: None, nature: NO_FEATURE,
            qi: 0, id: Id::default(), shape_id: 0, invisibility: 0 }
    }
    /// Ordered feature-edge chain from fedge_a following next links.
    pub fn fedge_chain(&self, fedges: &[FEdge]) -> Vec<usize> {
        let mut chain = Vec::new();
        let mut cur = self.fedge_a;
        while let Some(i) = cur {
            if chain.contains(&i) { break; }
            chain.push(i);
            if Some(i) == self.fedge_b { break; }
            cur = fedges.get(i).and_then(|e| e.next_edge);
        }
        chain
    }
    pub fn length2d(&self, fedges: &[FEdge], vs: &[SVertex]) -> f64 {
        self.fedge_chain(fedges).iter().map(|&i| fedges[i].length2d(vs)).sum()
    }
}
impl Default for ViewEdge { fn default() -> Self { Self::new() } }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewShape {
    pub id: i32, pub vertices: Vec<usize>, pub edges: Vec<usize>,
    pub name: String, pub library_path: String,
}
impl ViewShape {
    pub fn remove_edge(&mut self, e: usize) { self.edges.retain(|&x| x != e); }
    pub fn remove_vertex(&mut self, v: usize) { self.vertices.retain(|&x| x != v); }
}

#[derive(Clone, Debug, Default)]
pub struct ViewMap {
    pub vshapes: Vec<ViewShape>, pub vedges: Vec<ViewEdge>,
    pub vvertices: Vec<ViewVertex>, pub fedges: Vec<FEdge>, pub svertices: Vec<SVertex>,
    pub shape_id_to_index: HashMap<i32, usize>,
    pub scene3d_bbox: (Vec3, Vec3),
}
impl ViewMap {
    pub fn new() -> Self { Self::default() }
    pub fn add_view_shape(&mut self, s: ViewShape) -> usize {
        self.shape_id_to_index.insert(s.id, self.vshapes.len());
        self.vshapes.push(s); self.vshapes.len() - 1
    }
    pub fn add_view_edge(&mut self, e: ViewEdge) -> usize { self.vedges.push(e); self.vedges.len() - 1 }
    pub fn add_view_vertex(&mut self, v: ViewVertex) -> usize { self.vvertices.push(v); self.vvertices.len() - 1 }
    pub fn add_fedge(&mut self, e: FEdge) -> usize { self.fedges.push(e); self.fedges.len() - 1 }
    pub fn add_svertex(&mut self, v: SVertex) -> usize { self.svertices.push(v); self.svertices.len() - 1 }
    pub fn view_shape(&self, id: i32) -> Option<usize> { self.shape_id_to_index.get(&id).copied() }
    pub fn clean(&mut self) {
        self.vshapes.clear(); self.vedges.clear(); self.vvertices.clear();
        self.fedges.clear(); self.svertices.clear(); self.shape_id_to_index.clear();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_map_stores_and_lookup() {
        let mut vm = ViewMap::new();
        let si = vm.add_view_shape(ViewShape { id: 42, ..Default::default() });
        assert_eq!(vm.view_shape(42), Some(si));
        let a = vm.add_svertex(SVertex::new([0.0; 3], [0.0; 3], Id::new(42, 0)));
        let b = vm.add_svertex(SVertex::new([3.0, 4.0, 0.0], [3.0, 4.0, 0.0], Id::new(42, 1)));
        let fe = vm.add_fedge(FEdge::new(a, b, Id::new(42, 0)));
        assert_eq!(vm.fedges[fe].length2d(&vm.svertices), 5.0);
        vm.clean();
        assert!(vm.vedges.is_empty() && vm.view_shape(42).is_none());
    }
    #[test]
    fn t_vertex_mate_and_replace() {
        let mut v = ViewVertex::new_t(Some(0), Some(1));
        if let ViewVertexKind::T { front_edge_a, front_edge_b, .. } = &mut v.kind {
            *front_edge_a = (Some(10), true); *front_edge_b = (Some(11), false);
        }
        assert_eq!(v.mate(10), Some(11));
        v.replace(11, 12);
        assert_eq!(v.mate(10), Some(12));
    }
}
