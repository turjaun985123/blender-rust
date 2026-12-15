//! Edit-mesh utilities: redo state, BMesh-operator call recording,
//! selection flushing/growing, flag helpers, UV checks, mirror cache,
//! hide/reveal, stats and smoothing over stand-in edit meshes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_utils.cc";
pub const ORIGINAL_LINES: u32 = 2179;
pub const STATUS: &str = "written-partial: BMesh internals, BMOperator slot system, depsgraph tagging, view3d/BVH picking and custom-data layer plumbing omitted; selection, flag, stats, mirror-cache and redo-state logic implemented over stand-ins";

pub const SELECT_VERT: u8 = 1;
pub const SELECT_EDGE: u8 = 2;
pub const SELECT_FACE: u8 = 4;
pub const FLAG_SELECT: u8 = 1;
pub const FLAG_HIDDEN: u8 = 2;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditVert { pub co: [f32; 3], pub flag: u8 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditEdge { pub v: [usize; 2], pub flag: u8 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditFace { pub verts: Vec<usize>, pub flag: u8 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditMesh {
    pub verts: Vec<EditVert>,
    pub edges: Vec<EditEdge>,
    pub faces: Vec<EditFace>,
    pub select_mode: u8,
    pub shapenr: i32,
}
impl EditMesh {
    pub fn vert_selected(&self, i: usize) -> bool { self.verts[i].flag & FLAG_SELECT != 0 }
}

/// Redo state: enough of the edit mesh to restore selection + shape
/// after an operator redo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RedoState {
    pub vert_flags: Vec<u8>,
    pub edge_flags: Vec<u8>,
    pub face_flags: Vec<u8>,
    pub select_mode: u8,
    pub shapenr: i32,
}
pub fn edbm_redo_state_store(em: &EditMesh) -> RedoState {
    RedoState {
        vert_flags: em.verts.iter().map(|v| v.flag).collect(),
        edge_flags: em.edges.iter().map(|e| e.flag).collect(),
        face_flags: em.faces.iter().map(|f| f.flag).collect(),
        select_mode: em.select_mode, shapenr: em.shapenr,
    }
}
/// Restore flags; element counts must match or nothing is applied.
pub fn edbm_redo_state_restore(em: &mut EditMesh, state: &RedoState) -> bool {
    if em.verts.len() != state.vert_flags.len()
        || em.edges.len() != state.edge_flags.len()
        || em.faces.len() != state.face_flags.len() { return false; }
    for (v, f) in em.verts.iter_mut().zip(&state.vert_flags) { v.flag = *f; }
    for (e, f) in em.edges.iter_mut().zip(&state.edge_flags) { e.flag = *f; }
    for (f, fl) in em.faces.iter_mut().zip(&state.face_flags) { f.flag = *fl; }
    em.select_mode = state.select_mode; em.shapenr = state.shapenr;
    true
}

/// Recorded BMesh-operator call (name + typed slots), the stand-in for
/// the original's format-string driven EDBM_op_callf family.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotValue { Bool(bool), Int(i32), Float(f32), Verts(Vec<usize>), Edges(Vec<usize>), Faces(Vec<usize>) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BmOpCall { pub name: String, pub slots: Vec<(String, SlotValue)>, pub select_result: bool }
impl BmOpCall {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), slots: Vec::new(), select_result: false } }
    pub fn slot(mut self, name: &str, value: SlotValue) -> Self { self.slots.push((name.to_string(), value)); self }
    pub fn get_bool(&self, name: &str, default: bool) -> bool {
        self.slots.iter().find(|(n, _)| n == name)
            .and_then(|(_, v)| if let SlotValue::Bool(b) = v { Some(*b) } else { None }).unwrap_or(default)
    }
    pub fn get_float(&self, name: &str, default: f32) -> f32 {
        self.slots.iter().find(|(n, _)| n == name)
            .and_then(|(_, v)| if let SlotValue::Float(f) = v { Some(*f) } else { None }).unwrap_or(default)
    }
}
/// Validate a call against known slot names for common operators.
pub fn edbm_op_validate(call: &BmOpCall) -> Result<(), String> {
    let known: &[&str] = match call.name.as_str() {
        "subdivide_edges" => &["edges", "cuts", "smooth", "quad_corner_type"],
        "dissolve_faces" => &["faces", "use_verts"],
        "extrude_face_region" => &["faces", "edges"],
        "delete" => &["geom", "context"],
        _ => return Ok(()),
    };
    for (name, _) in &call.slots {
        if !known.contains(&name.as_str()) {
            return Err(format!("unknown slot {name} for {}", call.name));
        }
    }
    Ok(())
}

/// Flush selection from verts to edges/faces per select mode: an edge
/// is selected iff both verts are, a face iff all its verts are.
pub fn edbm_selectmode_flush(em: &mut EditMesh) {
    if em.select_mode & SELECT_VERT != 0 {
        for e in &mut em.edges {
            let sel = em.verts[e.v[0]].flag & FLAG_SELECT != 0 && em.verts[e.v[1]].flag & FLAG_SELECT != 0;
            e.flag = if sel { e.flag | FLAG_SELECT } else { e.flag & !FLAG_SELECT };
        }
        for f in &mut em.faces {
            let sel = f.verts.iter().all(|&i| em.verts[i].flag & FLAG_SELECT != 0);
            f.flag = if sel { f.flag | FLAG_SELECT } else { f.flag & !FLAG_SELECT };
        }
    } else if em.select_mode & SELECT_EDGE != 0 {
        for v in &mut em.verts { v.flag &= !FLAG_SELECT; }
        for e in &em.edges {
            if e.flag & FLAG_SELECT != 0 {
                em.verts[e.v[0]].flag |= FLAG_SELECT;
                em.verts[e.v[1]].flag |= FLAG_SELECT;
            }
        }
    } else if em.select_mode & SELECT_FACE != 0 {
        for v in &mut em.verts { v.flag &= !FLAG_SELECT; }
        for f in &em.faces {
            if f.flag & FLAG_SELECT != 0 {
                for &i in &f.verts { em.verts[i].flag |= FLAG_SELECT; }
            }
        }
    }
}
fn adjacency(em: &EditMesh) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); em.verts.len()];
    for e in &em.edges { adj[e.v[0]].push(e.v[1]); adj[e.v[1]].push(e.v[0]); }
    adj
}
/// Grow selection by one ring (select more).
pub fn edbm_select_more(em: &mut EditMesh) -> usize {
    let adj = adjacency(em);
    let mut add = Vec::new();
    for i in 0..em.verts.len() {
        if em.verts[i].flag & FLAG_SELECT == 0 && em.verts[i].flag & FLAG_HIDDEN == 0
            && adj[i].iter().any(|&j| em.verts[j].flag & FLAG_SELECT != 0) { add.push(i); }
    }
    for i in &add { em.verts[*i].flag |= FLAG_SELECT; }
    edbm_selectmode_flush(em);
    add.len()
}
/// Shrink selection by one ring (select less): deselect selected verts
/// touching an unselected vert.
pub fn edbm_select_less(em: &mut EditMesh) -> usize {
    let adj = adjacency(em);
    let mut remove = Vec::new();
    for i in 0..em.verts.len() {
        if em.verts[i].flag & FLAG_SELECT != 0
            && adj[i].iter().any(|&j| em.verts[j].flag & FLAG_SELECT == 0) { remove.push(i); }
    }
    for i in &remove { em.verts[*i].flag &= !FLAG_SELECT; }
    edbm_selectmode_flush(em);
    remove.len()
}
pub fn edbm_flag_enable_all(em: &mut EditMesh, flag: u8) {
    for v in &mut em.verts { v.flag |= flag; }
    for e in &mut em.edges { e.flag |= flag; }
    for f in &mut em.faces { f.flag |= flag; }
}
pub fn edbm_flag_disable_all(em: &mut EditMesh, flag: u8) {
    for v in &mut em.verts { v.flag &= !flag; }
    for e in &mut em.edges { e.flag &= !flag; }
    for f in &mut em.faces { f.flag &= !flag; }
}
/// UV check: every face loop has a UV and UVs are finite.
pub fn edbm_uv_check(face_loop_uvs: &[Vec<[f32; 2]>], face_count: usize) -> bool {
    face_loop_uvs.len() == face_count
        && face_loop_uvs.iter().all(|loops| loops.len() >= 3
            && loops.iter().all(|uv| uv[0].is_finite() && uv[1].is_finite()))
}

/// Mirror cache: for each vert, the index of its X-mirrored partner
/// (nearest vert to the mirrored position within tolerance), or -1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MirrorCache { pub partner: Vec<i32>, pub axis: usize }
pub fn edbm_verts_mirror_cache_begin(em: &EditMesh, axis: usize, tolerance: f32) -> MirrorCache {
    let mut partner = vec![-1i32; em.verts.len()];
    for i in 0..em.verts.len() {
        let mut want = em.verts[i].co; want[axis] = -want[axis];
        let mut best: Option<(usize, f32)> = None;
        for j in 0..em.verts.len() {
            let c = em.verts[j].co;
            let d = (c[0]-want[0]).powi(2) + (c[1]-want[1]).powi(2) + (c[2]-want[2]).powi(2);
            if d <= tolerance * tolerance && best.map(|(_, bd)| d < bd).unwrap_or(true) { best = Some((j, d)); }
        }
        if let Some((j, _)) = best { partner[i] = j as i32; }
    }
    MirrorCache { partner, axis }
}
/// Apply mirrored positions from selected verts to their partners.
pub fn edbm_verts_mirror_apply(em: &mut EditMesh, cache: &MirrorCache) -> usize {
    let orig: Vec<[f32; 3]> = em.verts.iter().map(|v| v.co).collect();
    let mut n = 0;
    for i in 0..em.verts.len() {
        if em.verts[i].flag & FLAG_SELECT != 0 && cache.partner[i] >= 0 {
            let j = cache.partner[i] as usize;
            if j != i {
                let mut co = orig[i]; co[cache.axis] = -co[cache.axis];
                em.verts[j].co = co; n += 1;
            }
        }
    }
    n
}

pub fn edbm_mesh_hide(em: &mut EditMesh, unselected: bool) -> usize {
    let mut n = 0;
    for v in &mut em.verts {
        let sel = v.flag & FLAG_SELECT != 0;
        if sel != unselected && v.flag & FLAG_HIDDEN == 0 { v.flag |= FLAG_HIDDEN; n += 1; }
    }
    for e in &mut em.edges {
        if em.verts[e.v[0]].flag & FLAG_HIDDEN != 0 || em.verts[e.v[1]].flag & FLAG_HIDDEN != 0 { e.flag |= FLAG_HIDDEN; }
    }
    for f in &mut em.faces {
        if f.verts.iter().any(|&i| em.verts[i].flag & FLAG_HIDDEN != 0) { f.flag |= FLAG_HIDDEN; }
    }
    n
}
pub fn edbm_mesh_reveal(em: &mut EditMesh, select: bool) -> usize {
    let mut n = 0;
    for v in &mut em.verts {
        if v.flag & FLAG_HIDDEN != 0 { v.flag &= !FLAG_HIDDEN; if select { v.flag |= FLAG_SELECT; } n += 1; }
    }
    for e in &mut em.edges { e.flag &= !FLAG_HIDDEN; }
    for f in &mut em.faces { f.flag &= !FLAG_HIDDEN; }
    n
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshStats {
    pub verts: usize, pub edges: usize, pub faces: usize, pub tris: usize,
    pub verts_sel: usize, pub edges_sel: usize, pub faces_sel: usize,
}
pub fn edbm_stats_update(em: &EditMesh) -> MeshStats {
    MeshStats {
        verts: em.verts.len(), edges: em.edges.len(), faces: em.faces.len(),
        tris: em.faces.iter().map(|f| f.verts.len().saturating_sub(2)).sum(),
        verts_sel: em.verts.iter().filter(|v| v.flag & FLAG_SELECT != 0).count(),
        edges_sel: em.edges.iter().filter(|e| e.flag & FLAG_SELECT != 0).count(),
        faces_sel: em.faces.iter().filter(|f| f.flag & FLAG_SELECT != 0).count(),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElemKind { Vert, Edge, Face }
/// Flat index of an element across kinds (verts, then edges, then faces).
pub fn edbm_elem_to_index_any(em: &EditMesh, kind: ElemKind, index: usize) -> Option<usize> {
    match kind {
        ElemKind::Vert => (index < em.verts.len()).then_some(index),
        ElemKind::Edge => (index < em.edges.len()).then_some(em.verts.len() + index),
        ElemKind::Face => (index < em.faces.len()).then_some(em.verts.len() + em.edges.len() + index),
    }
}
/// Smooth one vert toward its neighbors (EDBM_smooth_vert).
pub fn edbm_smooth_vert(em: &mut EditMesh, index: usize, factor: f32) -> bool {
    let adj = adjacency(em);
    if index >= em.verts.len() || adj[index].is_empty() { return false; }
    let mut avg = [0.0f32; 3];
    for &j in &adj[index] { for k in 0..3 { avg[k] += em.verts[j].co[k]; } }
    for k in 0..3 {
        avg[k] /= adj[index].len() as f32;
        em.verts[index].co[k] += (avg[k] - em.verts[index].co[k]) * factor;
    }
    true
}
/// Project selected verts onto a plane (snap projection stand-in).
pub fn edbm_project_snap_verts(em: &mut EditMesh, plane_point: [f32; 3], plane_normal: [f32; 3]) -> usize {
    let len = (plane_normal[0].powi(2) + plane_normal[1].powi(2) + plane_normal[2].powi(2)).sqrt();
    if len < 1e-12 { return 0; }
    let n = [plane_normal[0]/len, plane_normal[1]/len, plane_normal[2]/len];
    let mut count = 0;
    for v in &mut em.verts {
        if v.flag & FLAG_SELECT != 0 {
            let d = (v.co[0]-plane_point[0])*n[0] + (v.co[1]-plane_point[1])*n[1] + (v.co[2]-plane_point[2])*n[2];
            for k in 0..3 { v.co[k] -= d * n[k]; }
            count += 1;
        }
    }
    count
}
/// Poll for edit-mesh operators in the 3D view.
pub fn edbm_view3d_poll(has_edit_object: bool, object_is_mesh: bool, space_is_view3d: bool) -> bool {
    has_edit_object && object_is_mesh && space_is_view3d
}

#[cfg(test)]
mod tests {
    use super::*;
    fn strip() -> EditMesh {
        EditMesh {
            verts: (0..4).map(|i| EditVert { co: [i as f32, 0.0, 0.0], flag: if i == 0 { FLAG_SELECT } else { 0 } }).collect(),
            edges: vec![[0,1],[1,2],[2,3]].into_iter().map(|v| EditEdge { v, flag: 0 }).collect(),
            faces: vec![], select_mode: SELECT_VERT, shapenr: 0,
        }
    }
    #[test] fn select_more_less() {
        let mut em = strip();
        assert_eq!(edbm_select_more(&mut em), 1);
        assert!(em.vert_selected(1));
        assert_eq!(edbm_select_less(&mut em), 1);
        assert!(!em.vert_selected(1));
    }
    #[test] fn redo_roundtrip() {
        let em = strip();
        let state = edbm_redo_state_store(&em);
        let mut em2 = strip(); em2.verts[0].flag = 0;
        assert!(edbm_redo_state_restore(&mut em2, &state));
        assert!(em2.vert_selected(0));
    }
    #[test] fn stats_and_index() {
        let em = strip();
        assert_eq!(edbm_stats_update(&em).verts_sel, 1);
        assert_eq!(edbm_elem_to_index_any(&em, ElemKind::Edge, 0), Some(4));
        assert_eq!(edbm_elem_to_index_any(&em, ElemKind::Face, 0), None);
    }
}
