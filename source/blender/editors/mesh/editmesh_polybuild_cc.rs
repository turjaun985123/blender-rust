//! Poly Build at-cursor operators, mirroring `editmesh_polybuild.cc`:
//! transform / delete / face / split / dissolve act on the preselected
//! (or active) element under the cursor, then mostly hand off to
//! transform with the new/remaining vertex selected.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_polybuild.cc";
pub const ORIGINAL_LINES: u32 = 638;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
pub const SELECT_VERTEX: u8 = 1;
pub const SELECT_EDGE: u8 = 2;
pub const SELECT_FACE: u8 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn centroid(points: &[Vec3]) -> Self {
        let mut s = [0.0f32; 3];
        for p in points { for i in 0..3 { s[i] += p.0[i]; } }
        let n = points.len().max(1) as f32;
        Self([s[0] / n, s[1] / n, s[2] / n])
    }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self([self.0[0] + (o.0[0] - self.0[0]) * t,
              self.0[1] + (o.0[1] - self.0[1]) * t,
              self.0[2] + (o.0[2] - self.0[2]) * t])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elem { Vert(usize), Edge(usize), Face(usize) }

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>, pub vert_selected: Vec<bool>, pub vert_tag: Vec<bool>,
    pub edges: Vec<(usize, usize)>, pub edge_selected: Vec<bool>,
    pub faces: Vec<Vec<usize>>, pub face_selected: Vec<bool>,
    pub selectmode: u8, pub updated: bool,
}
impl Mesh {
    pub fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges.iter().enumerate()
            .filter(|(_, e)| e.0 == v || e.1 == v).map(|(i, _)| i).collect()
    }
    pub fn vert_faces(&self, v: usize) -> Vec<usize> {
        self.faces.iter().enumerate().filter(|(_, f)| f.contains(&v))
            .map(|(i, _)| i).collect()
    }
    pub fn edge_faces(&self, e: usize) -> Vec<usize> {
        let (a, b) = self.edges[e];
        self.faces.iter().enumerate().filter(|(_, f)| {
            (0..f.len()).any(|i| (f[i] == a && f[(i + 1) % f.len()] == b)
                || (f[i] == b && f[(i + 1) % f.len()] == a))
        }).map(|(i, _)| i).collect()
    }
    pub fn is_wire_edge(&self, e: usize) -> bool { self.edge_faces(e).is_empty() }
    pub fn is_boundary_edge(&self, e: usize) -> bool { self.edge_faces(e).len() == 1 }
    /// Vert with exactly two incident edges (`BM_vert_is_edge_pair`).
    pub fn vert_is_edge_pair(&self, v: usize) -> bool { self.vert_edges(v).len() == 2 }
    pub fn vert_is_wire(&self, v: usize) -> bool {
        !self.vert_edges(v).is_empty() && self.vert_faces(v).is_empty()
    }
    fn add_vert(&mut self, co: Vec3) -> usize {
        self.verts.push(co); self.vert_selected.push(false); self.vert_tag.push(false);
        self.verts.len() - 1
    }
    fn deselect_all(&mut self) {
        self.vert_selected.iter_mut().for_each(|s| *s = false);
        self.edge_selected.iter_mut().for_each(|s| *s = false);
        self.face_selected.iter_mut().for_each(|s| *s = false);
    }
    fn select_only_vert(&mut self, v: usize) {
        self.deselect_all();
        if let Some(s) = self.vert_selected.get_mut(v) { *s = true; }
    }
}

/// `edbm_selectmode_ensure`: add the mode bit if missing.
pub fn edbm_selectmode_ensure(mesh: &mut Mesh, mode: u8) -> bool {
    if mesh.selectmode & mode == 0 { mesh.selectmode |= mode; true } else { false }
}
/// `edbm_flag_disable_all_multi` stand-in: clear selection everywhere.
pub fn edbm_flag_disable_all_multi(mesh: &mut Mesh) { mesh.deselect_all(); }

/// Preselected element wins, else the active element.
pub fn edbm_preselect_or_active(preselect: Option<Elem>, active: Option<Elem>)
    -> Option<Elem> { preselect.or(active) }

/// What an invoke hands off to (transform properties are forwarded).
#[derive(Clone, Debug, PartialEq)]
pub enum Handoff {
    Transform { selected: Elem },
    None,
}
#[derive(Clone, Debug)]
pub struct InvokeResult { pub status: OperatorStatus, pub handoff: Handoff,
    pub new_vert: Option<usize>, pub action: &'static str }
fn cancelled(action: &'static str) -> InvokeResult {
    InvokeResult { status: OperatorStatus::Cancelled, handoff: Handoff::None,
        new_vert: None, action }
}
fn finished(action: &'static str, new_vert: Option<usize>, transform: bool) -> InvokeResult {
    InvokeResult { status: OperatorStatus::Finished,
        handoff: if transform {
            Handoff::Transform { selected: Elem::Vert(new_vert.unwrap_or(0)) }
        } else { Handoff::None },
        new_vert, action }
}

/// Split edge `e` at factor `fac` (clamped), returning the new vert.
fn edge_split(mesh: &mut Mesh, e: usize, fac: f32) -> usize {
    let (a, b) = mesh.edges[e];
    let co = mesh.verts[a].lerp(mesh.verts[b], fac.clamp(0.0, 1.0));
    let v = mesh.add_vert(co);
    mesh.edges[e] = (a, v);
    mesh.edges.push((v, b));
    mesh.edge_selected.push(false);
    for f in mesh.faces.iter_mut() {
        if let Some(i) = (0..f.len()).find(|&i| {
            (f[i] == a && f[(i + 1) % f.len()] == b)
                || (f[i] == b && f[(i + 1) % f.len()] == a)
        }) {
            // Insert v between the edge's endpoints in winding order.
            let insert_at = if f[i] == a { i + 1 } else { i + 1 };
            f.insert(insert_at % (f.len() + 1), v);
        }
    }
    v
}

pub fn polybuild_transform_at_cursor(mesh: &mut Mesh, elem: Option<Elem>) -> InvokeResult {
    let Some(elem) = elem else { return cancelled("transform") };
    edbm_selectmode_ensure(mesh, SELECT_VERTEX);
    mesh.deselect_all();
    match elem {
        Elem::Vert(v) => mesh.vert_selected[v] = true,
        Elem::Edge(e) => mesh.edge_selected[e] = true,
        Elem::Face(f) => mesh.face_selected[f] = true,
    }
    mesh.updated = true;
    InvokeResult { status: OperatorStatus::Finished,
        handoff: Handoff::Transform { selected: elem }, new_vert: None,
        action: "transform" }
}

/// Delete: face -> delete faces; edge-pair non-wire vert -> collapse;
/// otherwise dissolve verts. Edge -> delete edge's faces context.
pub fn polybuild_delete_at_cursor(mesh: &mut Mesh, elem: Option<Elem>) -> InvokeResult {
    let Some(elem) = elem else { return cancelled("delete") };
    edbm_selectmode_ensure(mesh, SELECT_VERTEX);
    mesh.deselect_all();
    match elem {
        Elem::Face(f) => {
            mesh.faces.remove(f); mesh.face_selected.remove(f);
            mesh.updated = true;
            finished("delete_faces", None, false)
        }
        Elem::Edge(e) => {
            let faces = mesh.edge_faces(e);
            for &f in faces.iter().rev() { mesh.faces.remove(f); mesh.face_selected.remove(f); }
            mesh.edges.remove(e); mesh.edge_selected.remove(e);
            mesh.updated = true;
            finished("delete_edge", None, false)
        }
        Elem::Vert(v) => {
            if mesh.vert_is_edge_pair(v) && !mesh.vert_is_wire(v) {
                // Collapse: merge v into the other end of its first edge.
                let e = mesh.vert_edges(v)[0];
                let (a, b) = mesh.edges[e];
                let keep = if a == v { b } else { a };
                for f in mesh.faces.iter_mut() {
                    for x in f.iter_mut() { if *x == v { *x = keep; } }
                    f.dedup();
                }
                mesh.updated = true;
                finished("collapse_vert", Some(keep), false)
            } else {
                // Dissolve: drop v from faces, remove its edges.
                for f in mesh.faces.iter_mut() { f.retain(|&x| x != v); }
                let mut i = 0;
                while i < mesh.edges.len() {
                    if mesh.edges[i].0 == v || mesh.edges[i].1 == v {
                        mesh.edges.remove(i); mesh.edge_selected.remove(i);
                    } else { i += 1; }
                }
                mesh.updated = true;
                finished("dissolve_verts", None, false)
            }
        }
    }
}

/// Face at cursor: no elem -> new vert at cursor; edge -> split +
/// triangle fan; boundary/wire vert -> quad from shortest edge pair
/// (create_quads) or triangle; isolated vert -> new edge to cursor.
pub fn polybuild_face_at_cursor(mesh: &mut Mesh, elem: Option<Elem>,
    cursor: Vec3, split_fac: f32, create_quads: bool) -> InvokeResult {
    edbm_selectmode_ensure(mesh, SELECT_VERTEX);
    match elem {
        None => {
            let v = mesh.add_vert(cursor);
            mesh.select_only_vert(v);
            mesh.updated = true;
            finished("create_vert", Some(v), true)
        }
        Some(Elem::Edge(e)) => {
            let v = edge_split(mesh, e, split_fac);
            mesh.select_only_vert(v);
            mesh.updated = true;
            finished("split_edge", Some(v), true)
        }
        Some(Elem::Face(f)) => {
            let centre = Vec3::centroid(
                &mesh.faces[f].iter().map(|&v| mesh.verts[v]).collect::<Vec<_>>());
            let lp = mesh.faces[f].clone();
            let v = mesh.add_vert(centre);
            // Fan the face into triangles around the new centre vert.
            mesh.faces.remove(f); mesh.face_selected.remove(f);
            for i in 0..lp.len() {
                mesh.faces.push(vec![lp[i], lp[(i + 1) % lp.len()], v]);
                mesh.face_selected.push(false);
            }
            mesh.select_only_vert(v);
            mesh.updated = true;
            finished("face_fan", Some(v), true)
        }
        Some(Elem::Vert(v)) => {
            let incident = mesh.vert_edges(v);
            if incident.is_empty() {
                let nv = mesh.add_vert(cursor);
                mesh.edges.push((v, nv)); mesh.edge_selected.push(false);
                mesh.select_only_vert(nv);
                mesh.updated = true;
                return finished("create_edge", Some(nv), true);
            }
            // Boundary (or wire, when quads allowed) edge pair, shortest first.
            let mut pair: Vec<usize> = incident.iter().copied().filter(|&e| {
                if create_quads { mesh.is_wire_edge(e) || mesh.is_boundary_edge(e) }
                else { mesh.is_boundary_edge(e) }
            }).collect();
            pair.sort_by(|&a, &b| {
                let len = |e: usize| { let (x, y) = mesh.edges[e];
                    (0..3).map(|i| (mesh.verts[x].0[i] - mesh.verts[y].0[i]).powi(2)).sum::<f32>() };
                len(a).partial_cmp(&len(b)).unwrap_or(std::cmp::Ordering::Equal)
            });
            let other = |mesh: &Mesh, e: usize| {
                let (a, b) = mesh.edges[e]; if a == v { b } else { a } };
            if create_quads && pair.len() >= 2 {
                let (o1, o2) = (other(mesh, pair[0]), other(mesh, pair[1]));
                let nv = mesh.add_vert(cursor);
                mesh.faces.push(vec![o1, v, o2, nv]);
                mesh.face_selected.push(false);
                mesh.edges.push((o1, nv)); mesh.edge_selected.push(false);
                mesh.edges.push((nv, o2)); mesh.edge_selected.push(false);
                mesh.select_only_vert(nv);
                mesh.updated = true;
                finished("create_quad", Some(nv), true)
            } else if let Some(&e) = pair.first() {
                let o = other(mesh, e);
                let nv = mesh.add_vert(cursor);
                mesh.faces.push(vec![v, o, nv]);
                mesh.face_selected.push(false);
                mesh.edges.push((o, nv)); mesh.edge_selected.push(false);
                mesh.edges.push((nv, v)); mesh.edge_selected.push(false);
                mesh.select_only_vert(nv);
                mesh.updated = true;
                finished("create_tri", Some(nv), true)
            } else {
                let nv = mesh.add_vert(cursor);
                mesh.edges.push((v, nv)); mesh.edge_selected.push(false);
                mesh.select_only_vert(nv);
                mesh.updated = true;
                finished("create_edge", Some(nv), true)
            }
        }
    }
}

/// Split at cursor: only edges split; other elems cancel.
pub fn polybuild_split_at_cursor(mesh: &mut Mesh, elem: Option<Elem>,
    split_fac: f32) -> InvokeResult {
    let Some(Elem::Edge(e)) = elem else { return cancelled("split") };
    edbm_selectmode_ensure(mesh, SELECT_VERTEX);
    let v = edge_split(mesh, e, split_fac);
    mesh.select_only_vert(v);
    mesh.updated = true;
    finished("split_edge", Some(v), true)
}

/// Dissolve at cursor: edge with two faces joins them; edge-pair vert
/// collapses; other vert dissolves; face cancels.
pub fn polybuild_dissolve_at_cursor(mesh: &mut Mesh, elem: Option<Elem>) -> InvokeResult {
    match elem {
        Some(Elem::Edge(e)) => {
            let faces = mesh.edge_faces(e);
            if faces.len() != 2 { return cancelled("dissolve"); }
            let (a, b) = mesh.edges[e];
            // Join: union of both loops minus the shared edge endpoints'
            // duplicate occurrence, preserving first face's winding.
            let mut joined: Vec<usize> = Vec::new();
            for &f in &faces {
                for &v in &mesh.faces[f] {
                    if !joined.contains(&v) { joined.push(v); }
                }
            }
            let _ = (a, b);
            for &f in faces.iter().rev() { mesh.faces.remove(f); mesh.face_selected.remove(f); }
            mesh.faces.push(joined); mesh.face_selected.push(false);
            mesh.edges.remove(e); mesh.edge_selected.remove(e);
            mesh.updated = true;
            finished("join_faces", None, false)
        }
        Some(Elem::Vert(_)) => polybuild_delete_at_cursor(mesh, elem),
        _ => cancelled("dissolve"),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub poll: &'static str, pub flags: &'static str, pub props: &'static str }
pub const POLYBUILD_OPS: &[OperatorDef] = &[
    OperatorDef { name: "Poly Build Transform at Cursor", idname: "MESH_OT_polybuild_transform_at_cursor", poll: "EDBM_view3d_poll", flags: "REGISTER|UNDO", props: "transform P_PROPORTIONAL|P_MIRROR_DUMMY" },
    OperatorDef { name: "Poly Build Delete at Cursor", idname: "MESH_OT_polybuild_delete_at_cursor", poll: "EDBM_view3d_poll", flags: "REGISTER|UNDO", props: "transform P_PROPORTIONAL|P_MIRROR_DUMMY" },
    OperatorDef { name: "Poly Build Face at Cursor", idname: "MESH_OT_polybuild_face_at_cursor", poll: "EDBM_view3d_poll", flags: "REGISTER|UNDO", props: "create_quads bool default true + transform" },
    OperatorDef { name: "Poly Build Split at Cursor", idname: "MESH_OT_polybuild_split_at_cursor", poll: "EDBM_view3d_poll", flags: "REGISTER|UNDO", props: "transform P_PROPORTIONAL|P_MIRROR_DUMMY" },
    OperatorDef { name: "Poly Build Dissolve at Cursor", idname: "MESH_OT_polybuild_dissolve_at_cursor", poll: "EDBM_view3d_poll", flags: "REGISTER|UNDO", props: "" },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> Mesh {
        Mesh { verts: vec![Vec3([0.0, 0.0, 0.0]), Vec3([1.0, 0.0, 0.0]),
                Vec3([1.0, 1.0, 0.0]), Vec3([0.0, 1.0, 0.0])],
            vert_selected: vec![false; 4], vert_tag: vec![false; 4],
            edges: vec![(0, 1), (1, 2), (2, 3), (3, 0)],
            edge_selected: vec![false; 4],
            faces: vec![vec![0, 1, 2, 3]], face_selected: vec![false],
            selectmode: SELECT_FACE, updated: false }
    }
    #[test]
    fn face_at_boundary_vert_makes_quad() {
        let mut m = quad();
        let r = polybuild_face_at_cursor(&mut m, Some(Elem::Vert(1)),
            Vec3([2.0, -1.0, 0.0]), 0.5, true);
        assert_eq!(r.action, "create_quad");
        assert_eq!(m.faces.len(), 2);
        assert!(m.vert_selected[r.new_vert.unwrap()]);
        assert!(m.selectmode & SELECT_VERTEX != 0);
    }
    #[test]
    fn split_and_dissolve_edge() {
        let mut m = quad();
        let r = polybuild_split_at_cursor(&mut m, Some(Elem::Edge(0)), 0.25);
        assert_eq!(r.status, OperatorStatus::Finished);
        assert_eq!(m.verts[r.new_vert.unwrap()], Vec3([0.25, 0.0, 0.0]));
        assert_eq!(polybuild_split_at_cursor(&mut m, Some(Elem::Vert(0)), 0.5).status,
            OperatorStatus::Cancelled);
        // Two faces sharing an edge dissolve into one.
        let mut m2 = quad();
        m2.verts.push(Vec3([2.0, 0.0, 0.0])); m2.vert_selected.push(false); m2.vert_tag.push(false);
        m2.verts.push(Vec3([2.0, 1.0, 0.0])); m2.vert_selected.push(false); m2.vert_tag.push(false);
        m2.faces.push(vec![1, 4, 5, 2]); m2.face_selected.push(false);
        let r = polybuild_dissolve_at_cursor(&mut m2, Some(Elem::Edge(1)));
        assert_eq!(r.action, "join_faces");
        assert_eq!(m2.faces.len(), 1);
    }
    #[test]
    fn delete_face_and_transform() {
        let mut m = quad();
        assert_eq!(polybuild_transform_at_cursor(&mut m, Some(Elem::Face(0))).status,
            OperatorStatus::Finished);
        assert!(m.face_selected[0]);
        assert_eq!(polybuild_delete_at_cursor(&mut m, Some(Elem::Face(0))).action,
            "delete_faces");
        assert!(m.faces.is_empty());
    }
}
