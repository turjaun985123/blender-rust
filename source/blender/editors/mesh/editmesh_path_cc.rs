//! Shortest-path selection operators, mirroring `editmesh_path.cc`:
//! `MESH_OT_shortest_path_pick` (click a target, path from active) and
//! `MESH_OT_shortest_path_select` (between two selected elems), over
//! verts/edges/faces with topology or spatial distance, face stepping,
//! fill region, checker interval and edge-tag modes. Dijkstra here is
//! the stand-in for the BMesh shortest-path kernel.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_path.cc";
pub const ORIGINAL_LINES: u32 = 987;
pub const STATUS: &str = "written";

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EdgeMode {
    #[default] Select, TagSeam, TagSharp, TagCrease, TagBevel, TagFreestyle,
}
impl EdgeMode {
    pub fn value(self) -> i32 {
        match self { EdgeMode::Select => 0, EdgeMode::TagSeam => 1,
            EdgeMode::TagSharp => 2, EdgeMode::TagCrease => 3,
            EdgeMode::TagBevel => 4, EdgeMode::TagFreestyle => 5 }
    }
    pub fn identifier(self) -> &'static str {
        match self { EdgeMode::Select => "SELECT", EdgeMode::TagSeam => "SEAM",
            EdgeMode::TagSharp => "SHARP", EdgeMode::TagCrease => "CREASE",
            EdgeMode::TagBevel => "BEVEL", EdgeMode::TagFreestyle => "FREESTYLE" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckerInterval { pub nth: i32, pub skip: i32, pub offset: i32 }
impl Default for CheckerInterval {
    fn default() -> Self { Self { nth: 1, skip: 1, offset: 0 } }
}
impl CheckerInterval {
    /// Checker deselect pattern along the ordered path.
    pub fn keep(&self, index: usize) -> bool {
        let period = (self.nth + self.skip).max(1) as usize;
        let i = (index + self.offset.max(0) as usize) % period;
        i < self.nth.max(1) as usize
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathSelectParams {
    pub track_active: bool, pub use_topology_distance: bool,
    pub use_face_step: bool, pub use_fill: bool,
    pub edge_mode: EdgeMode, pub interval: CheckerInterval,
}

/// Operator props as set/unset, mirroring `path_select_params_from_op`:
/// unset edge_mode falls back to tool settings (and is written back);
/// on invoke a set edge_mode updates tool settings.
#[derive(Clone, Copy, Debug, Default)]
pub struct PathProps {
    pub edge_mode: Option<EdgeMode>, pub use_face_step: bool,
    pub use_topology_distance: bool, pub use_fill: bool,
    pub interval: CheckerInterval,
}
pub fn path_select_params_from_op(props: &mut PathProps, tool_edge_mode: &mut EdgeMode,
    is_invoke: bool, track_active: bool) -> PathSelectParams {
    let edge_mode = match props.edge_mode {
        Some(m) => { if is_invoke { *tool_edge_mode = m; } m }
        None => { props.edge_mode = Some(*tool_edge_mode); *tool_edge_mode }
    };
    PathSelectParams { track_active,
        use_topology_distance: props.use_topology_distance,
        use_face_step: props.use_face_step, use_fill: props.use_fill,
        edge_mode, interval: props.interval }
}
/// `path_select_poll_property`: edge_mode only editable in edge mode.
pub fn path_select_poll_property(prop_id: &str, select_mode_edge: bool) -> bool {
    prop_id != "edge_mode" || select_mode_edge
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn dist(self, o: Self) -> f32 {
        (0..3).map(|i| (self.0[i] - o.0[i]).powi(2)).sum::<f32>().sqrt()
    }
    pub fn centroid(points: &[Vec3]) -> Self {
        let mut s = [0.0f32; 3];
        for p in points { for i in 0..3 { s[i] += p.0[i]; } }
        let n = points.len().max(1) as f32;
        Self([s[0] / n, s[1] / n, s[2] / n])
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>, pub vert_selected: Vec<bool>, pub vert_hidden: Vec<bool>,
    pub edges: Vec<(usize, usize)>, pub edge_selected: Vec<bool>,
    pub edge_hidden: Vec<bool>, pub edge_tags: Vec<[bool; 5]>, // seam..freestyle
    pub faces: Vec<Vec<usize>>, pub face_selected: Vec<bool>,
    pub face_hidden: Vec<bool>,
}
impl Mesh {
    pub fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges.iter().enumerate()
            .filter(|(_, e)| e.0 == v || e.1 == v).map(|(i, _)| i).collect()
    }
    pub fn edge_faces(&self, e: usize) -> Vec<usize> {
        let (a, b) = self.edges[e];
        self.faces.iter().enumerate().filter(|(_, f)| {
            (0..f.len()).any(|i| (f[i] == a && f[(i + 1) % f.len()] == b)
                || (f[i] == b && f[(i + 1) % f.len()] == a))
        }).map(|(i, _)| i).collect()
    }
    pub fn face_centre(&self, f: usize) -> Vec3 {
        Vec3::centroid(&self.faces[f].iter().map(|&v| self.verts[v]).collect::<Vec<_>>())
    }
    pub fn edge_centre(&self, e: usize) -> Vec3 {
        let (a, b) = self.edges[e];
        Vec3::centroid(&[self.verts[a], self.verts[b]])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elem { Vert(usize), Edge(usize), Face(usize) }

#[derive(Clone, Copy, PartialEq)]
struct QueueItem { cost: f32, node: usize }
impl Eq for QueueItem {}
impl PartialOrd for QueueItem {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) }
}
impl Ord for QueueItem {
    fn cmp(&self, o: &Self) -> Ordering {
        o.cost.partial_cmp(&self.cost).unwrap_or(Ordering::Equal)
    }
}

/// Generic Dijkstra over `n` nodes; returns (path, distances).
fn dijkstra(n: usize, start: usize, goal: usize,
    neighbours: impl Fn(usize) -> Vec<(usize, f32)>) -> (Vec<usize>, Vec<f32>) {
    let mut dist = vec![f32::INFINITY; n];
    let mut prev = vec![usize::MAX; n];
    let mut heap = BinaryHeap::new();
    dist[start] = 0.0;
    heap.push(QueueItem { cost: 0.0, node: start });
    while let Some(QueueItem { cost, node }) = heap.pop() {
        if cost > dist[node] { continue; }
        if node == goal && goal < n { break; }
        for (next, w) in neighbours(node) {
            let nd = cost + w;
            if nd < dist[next] {
                dist[next] = nd; prev[next] = node;
                heap.push(QueueItem { cost: nd, node: next });
            }
        }
    }
    if goal >= n || dist[goal].is_infinite() { return (Vec::new(), dist); }
    let mut path = vec![goal];
    let mut cur = goal;
    while cur != start { cur = prev[cur]; path.push(cur); }
    path.reverse();
    (path, dist)
}

fn step_cost(topology: bool, spatial: f32) -> f32 {
    if topology { 1.0 } else { spatial }
}

/// Vert path: traverse non-hidden edges; face stepping also allows
/// diagonal hops across a face between its verts.
pub fn shortest_path_vert(mesh: &Mesh, start: usize, goal: usize,
    params: &PathSelectParams) -> Vec<usize> {
    let (path, _) = dijkstra(mesh.verts.len(), start, goal, |v| {
        let mut out = Vec::new();
        for e in mesh.vert_edges(v) {
            if mesh.edge_hidden.get(e).copied().unwrap_or(false) { continue; }
            let (a, b) = mesh.edges[e];
            let o = if a == v { b } else { a };
            if mesh.vert_hidden.get(o).copied().unwrap_or(false) { continue; }
            out.push((o, step_cost(params.use_topology_distance,
                mesh.verts[v].dist(mesh.verts[o]))));
        }
        if params.use_face_step {
            for f in mesh.faces.iter().filter(|f| f.contains(&v)) {
                for &o in f.iter() {
                    if o != v {
                        out.push((o, step_cost(params.use_topology_distance,
                            mesh.verts[v].dist(mesh.verts[o]))));
                    }
                }
            }
        }
        out
    });
    path
}

/// Edge path: edges adjacent through a shared vert (face stepping:
/// also edges of a shared face, i.e. edge-ring hops).
pub fn shortest_path_edge(mesh: &Mesh, start: usize, goal: usize,
    params: &PathSelectParams) -> Vec<usize> {
    let (path, _) = dijkstra(mesh.edges.len(), start, goal, |e| {
        let mut out = Vec::new();
        let (a, b) = mesh.edges[e];
        let mut cand: Vec<usize> = mesh.vert_edges(a);
        cand.extend(mesh.vert_edges(b));
        if params.use_face_step {
            for f in mesh.edge_faces(e) {
                let lp = &mesh.faces[f];
                for i in 0..lp.len() {
                    let (x, y) = (lp[i], lp[(i + 1) % lp.len()]);
                    if let Some(e2) = mesh.edges.iter()
                        .position(|&ed| ed == (x, y) || ed == (y, x)) {
                        cand.push(e2);
                    }
                }
            }
        }
        cand.sort_unstable(); cand.dedup();
        for e2 in cand {
            if e2 == e || mesh.edge_hidden.get(e2).copied().unwrap_or(false) { continue; }
            out.push((e2, step_cost(params.use_topology_distance,
                mesh.edge_centre(e).dist(mesh.edge_centre(e2)))));
        }
        out
    });
    path
}

/// Face path: faces adjacent through a shared edge (face stepping:
/// also through a shared vert).
pub fn shortest_path_face(mesh: &Mesh, start: usize, goal: usize,
    params: &PathSelectParams) -> Vec<usize> {
    let (path, _) = dijkstra(mesh.faces.len(), start, goal, |f| {
        let mut out = Vec::new();
        for (f2, lp) in mesh.faces.iter().enumerate() {
            if f2 == f || mesh.face_hidden.get(f2).copied().unwrap_or(false) { continue; }
            let shared = lp.iter().filter(|v| mesh.faces[f].contains(v)).count();
            let adjacent = if params.use_face_step { shared >= 1 } else { shared >= 2 };
            if adjacent {
                out.push((f2, step_cost(params.use_topology_distance,
                    mesh.face_centre(f).dist(mesh.face_centre(f2)))));
            }
        }
        out
    });
    path
}

/// Apply a path: checker interval filters, edge_mode tags instead of
/// selecting (edge paths), fill selects the whole region between the
/// endpoints (all elems whose detour cost equals the path cost —
/// approximated by elems on some shortest route via two Dijkstras).
pub fn apply_path(mesh: &mut Mesh, kind: Elem, path: &[usize],
    params: &PathSelectParams) {
    for (i, &idx) in path.iter().enumerate() {
        if !params.interval.keep(i) && i != 0 && i + 1 != path.len() { continue; }
        match kind {
            Elem::Vert(_) => { if let Some(s) = mesh.vert_selected.get_mut(idx) { *s = true; } }
            Elem::Face(_) => { if let Some(s) = mesh.face_selected.get_mut(idx) { *s = true; } }
            Elem::Edge(_) => {
                if params.edge_mode == EdgeMode::Select {
                    if let Some(s) = mesh.edge_selected.get_mut(idx) { *s = true; }
                } else if let Some(tags) = mesh.edge_tags.get_mut(idx) {
                    tags[params.edge_mode.value() as usize - 1] = true;
                }
            }
        }
    }
}

/// Fill-region vert selection: verts lying on any shortest route.
pub fn fill_region_verts(mesh: &Mesh, start: usize, goal: usize,
    params: &PathSelectParams) -> Vec<usize> {
    let neighbours = |v: usize| -> Vec<(usize, f32)> {
        mesh.vert_edges(v).iter().filter_map(|&e| {
            let (a, b) = mesh.edges[e];
            let o = if a == v { b } else { a };
            Some((o, step_cost(params.use_topology_distance,
                mesh.verts[v].dist(mesh.verts[o]))))
        }).collect()
    };
    let (_, from_start) = dijkstra(mesh.verts.len(), start, usize::MAX, &neighbours);
    let (_, from_goal) = dijkstra(mesh.verts.len(), goal, usize::MAX, &neighbours);
    let total = from_start[goal];
    if total.is_infinite() { return Vec::new(); }
    (0..mesh.verts.len())
        .filter(|&v| (from_start[v] + from_goal[v] - total).abs() < 1e-4)
        .collect()
}

/// Pick exec: path from active elem to picked elem of same kind.
pub fn edbm_shortest_path_pick_exec(mesh: &mut Mesh, active: Option<Elem>,
    picked: Option<Elem>, params: &PathSelectParams) -> OperatorStatus {
    let (Some(active), Some(picked)) = (active, picked) else {
        return OperatorStatus::Cancelled;
    };
    let path = match (active, picked) {
        (Elem::Vert(a), Elem::Vert(b)) => {
            if params.use_fill {
                let region = fill_region_verts(mesh, a, b, params);
                apply_path(mesh, active, &region, params);
                return if region.is_empty() { OperatorStatus::Cancelled }
                    else { OperatorStatus::Finished };
            }
            shortest_path_vert(mesh, a, b, params)
        }
        (Elem::Edge(a), Elem::Edge(b)) => shortest_path_edge(mesh, a, b, params),
        (Elem::Face(a), Elem::Face(b)) => shortest_path_face(mesh, a, b, params),
        _ => return OperatorStatus::Cancelled,
    };
    if path.is_empty() { return OperatorStatus::Cancelled; }
    apply_path(mesh, active, &path, params);
    OperatorStatus::Finished
}

/// Select exec: exactly two selected elems of the active kind.
pub fn edbm_shortest_path_select_exec(mesh: &mut Mesh, kind: Elem,
    params: &PathSelectParams) -> OperatorStatus {
    let selected: Vec<usize> = match kind {
        Elem::Vert(_) => mesh.vert_selected.iter().enumerate()
            .filter(|(_, &s)| s).map(|(i, _)| i).collect(),
        Elem::Edge(_) => mesh.edge_selected.iter().enumerate()
            .filter(|(_, &s)| s).map(|(i, _)| i).collect(),
        Elem::Face(_) => mesh.face_selected.iter().enumerate()
            .filter(|(_, &s)| s).map(|(i, _)| i).collect(),
    };
    if selected.len() != 2 { return OperatorStatus::Cancelled; }
    let mk = |i: usize| match kind {
        Elem::Vert(_) => Elem::Vert(i), Elem::Edge(_) => Elem::Edge(i),
        Elem::Face(_) => Elem::Face(i) };
    edbm_shortest_path_pick_exec(mesh, Some(mk(selected[0])),
        Some(mk(selected[1])), params)
}

/// Nearest elem of a kind to a 3D point (`edbm_elem_find_nearest`
/// stand-in; upstream projects to screen space).
pub fn edbm_elem_find_nearest(mesh: &Mesh, kind: Elem, point: Vec3) -> Option<Elem> {
    let (count, centre): (usize, Box<dyn Fn(usize) -> Vec3>) = match kind {
        Elem::Vert(_) => (mesh.verts.len(), Box::new(|i| mesh.verts[i])),
        Elem::Edge(_) => (mesh.edges.len(), Box::new(|i| mesh.edge_centre(i))),
        Elem::Face(_) => (mesh.faces.len(), Box::new(|i| mesh.face_centre(i))),
    };
    (0..count).min_by(|&a, &b| centre(a).dist(point)
        .partial_cmp(&centre(b).dist(point)).unwrap_or(Ordering::Equal))
        .map(|i| match kind { Elem::Vert(_) => Elem::Vert(i),
            Elem::Edge(_) => Elem::Edge(i), Elem::Face(_) => Elem::Face(i) })
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static str }
pub const PATH_OPS: &[OperatorDef] = &[
    OperatorDef { name: "Pick Shortest Path", idname: "MESH_OT_shortest_path_pick",
        description: "Select shortest path between two selections",
        poll: "ED_operator_editmesh_region_view3d", flags: "REGISTER|UNDO" },
    OperatorDef { name: "Select Shortest Path", idname: "MESH_OT_shortest_path_select",
        description: "Select shortest path between two vertices/edges/faces",
        poll: "ED_operator_editmesh", flags: "REGISTER|UNDO" },
];
pub const PATH_PROPS: &[(&str, &str)] = &[
    ("edge_mode", "enum SELECT/SEAM/SHARP/CREASE/BEVEL/FREESTYLE default SELECT"),
    ("use_face_step", "bool Face Stepping"),
    ("use_topology_distance", "bool Topology Distance"),
    ("use_fill", "bool Fill Region"),
    ("checker_interval", "nth/skip/offset"),
    ("index", "int hidden skip_save, pick redo only"),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> Mesh {
        // 3x3 verts, grid edges, 4 quad faces.
        let verts: Vec<Vec3> = (0..9)
            .map(|i| Vec3([(i % 3) as f32, (i / 3) as f32, 0.0])).collect();
        let mut edges = Vec::new();
        for y in 0..3 { for x in 0..2 { edges.push((y * 3 + x, y * 3 + x + 1)); } }
        for y in 0..2 { for x in 0..3 { edges.push((y * 3 + x, (y + 1) * 3 + x)); } }
        Mesh { vert_selected: vec![false; 9], vert_hidden: vec![false; 9],
            edge_selected: vec![false; edges.len()],
            edge_hidden: vec![false; edges.len()],
            edge_tags: vec![[false; 5]; edges.len()],
            faces: vec![vec![0, 1, 4, 3], vec![1, 2, 5, 4],
                        vec![3, 4, 7, 6], vec![4, 5, 8, 7]],
            face_selected: vec![false; 4], face_hidden: vec![false; 4],
            verts, edges }
    }
    #[test]
    fn vert_path_and_checker() {
        let m = grid();
        let p = PathSelectParams::default();
        let path = shortest_path_vert(&m, 0, 8, &p);
        assert_eq!(path.len(), 5);
        assert_eq!(path[0], 0); assert_eq!(path[4], 8);
        // Face stepping allows diagonals: 0 -> 4 -> 8.
        let mut p2 = p; p2.use_face_step = true;
        assert_eq!(shortest_path_vert(&m, 0, 8, &p2).len(), 3);
    }
    #[test]
    fn pick_select_and_tag_mode() {
        let mut m = grid();
        m.vert_selected[0] = true; m.vert_selected[2] = true;
        let p = PathSelectParams::default();
        assert_eq!(edbm_shortest_path_select_exec(&mut m, Elem::Vert(0), &p),
            OperatorStatus::Finished);
        assert!(m.vert_selected[1]);
        // Edge tag mode tags instead of selecting.
        let mut m2 = grid();
        let mut p2 = p; p2.edge_mode = EdgeMode::TagSeam;
        assert_eq!(edbm_shortest_path_pick_exec(&mut m2,
            Some(Elem::Edge(0)), Some(Elem::Edge(1)), &p2), OperatorStatus::Finished);
        assert!(m2.edge_tags[0][0] && m2.edge_tags[1][0]);
        assert!(!m2.edge_selected[0]);
    }
    #[test]
    fn params_fallback_to_tool_settings() {
        let mut props = PathProps::default();
        let mut tool = EdgeMode::TagSharp;
        let params = path_select_params_from_op(&mut props, &mut tool, false, true);
        assert_eq!(params.edge_mode, EdgeMode::TagSharp);
        assert_eq!(props.edge_mode, Some(EdgeMode::TagSharp));
        assert!(!path_select_poll_property("edge_mode", false));
    }
}
