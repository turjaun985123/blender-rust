//! Mesh selection operators and helpers (`editmesh_select.cc`).
//! The largest editor file: select mode handling, loop/ring/boundary
//! walking, linked/more/less, checker deselect, sharp/flat/non-
//! manifold/loose/mirror/random/axis/region selection, interior
//! faces, select-by-attribute, and the `EDBM_*` selection utilities
//! other editors call.
//!
//! Stand-ins model a mesh as indexed verts/edges/faces with explicit
//! selection flags; adjacency is derived from face vertex lists and
//! edge endpoints. View3D picking (z-buffer, raycast, mouse loop
//! picking) is reduced to nearest-element queries over positions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_select.cc";
pub const ORIGINAL_LINES: u32 = 6868;
pub const STATUS: &str = "written-partial: unified_findnearest z-buffer/raycast picking, mouse loop/ring pick, UV-sync selection, topology mirror lookup, and BMesh walker delimit internals replaced by position/adjacency stand-ins; checker-deselect chain ordering approximated by BFS";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

pub const SCE_SELECT_VERTEX: u8 = 1 << 0;
pub const SCE_SELECT_EDGE: u8 = 1 << 1;
pub const SCE_SELECT_FACE: u8 = 1 << 2;

/// `eElemCountType`.
pub const ELEM_COUNT_LESS: i32 = 0;
pub const ELEM_COUNT_EQUAL: i32 = 1;
pub const ELEM_COUNT_GREATER: i32 = 2;
pub const ELEM_COUNT_NOT_EQUAL: i32 = 3;

#[derive(Clone, Copy, Debug)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const ELEM_COUNT_COMPARE_ITEMS: &[EnumItem] = &[
    EnumItem { value: ELEM_COUNT_LESS, identifier: "LESS", name: "Less Than", description: "" },
    EnumItem { value: ELEM_COUNT_EQUAL, identifier: "EQUAL", name: "Equal To", description: "" },
    EnumItem { value: ELEM_COUNT_GREATER, identifier: "GREATER", name: "Greater Than", description: "" },
    EnumItem { value: ELEM_COUNT_NOT_EQUAL, identifier: "NOTEQUAL", name: "Not Equal To", description: "" },
];

/// `is_count_a_match`.
pub fn is_count_a_match(ty: i32, value_test: i32, value_reference: i32) -> bool {
    match ty {
        ELEM_COUNT_LESS => value_test < value_reference,
        ELEM_COUNT_EQUAL => value_test == value_reference,
        ELEM_COUNT_GREATER => value_test > value_reference,
        ELEM_COUNT_NOT_EQUAL => value_test != value_reference,
        _ => false,
    }
}

/// Delimit flags for linked selection (`BMO_DELIM_*` names).
pub const DELIM_NORMAL: u32 = 1 << 0;
pub const DELIM_MATERIAL: u32 = 1 << 1;
pub const DELIM_SEAM: u32 = 1 << 2;
pub const DELIM_SHARP: u32 = 1 << 3;
pub const DELIM_UV: u32 = 1 << 4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn sub(self, o: Self) -> Self { Self([self.0[0] - o.0[0], self.0[1] - o.0[1], self.0[2] - o.0[2]]) }
    pub fn dot(self, o: Self) -> f32 { self.0.iter().zip(o.0).map(|(a, b)| a * b).sum() }
    pub fn len_sq(self) -> f32 { self.dot(self) }
    pub fn normalized(self) -> Self {
        let l = self.len_sq().sqrt();
        if l > 0.0 { Self([self.0[0] / l, self.0[1] / l, self.0[2] / l]) } else { self }
    }
    pub fn angle_to(self, o: Self) -> f32 {
        self.normalized().dot(o.normalized()).clamp(-1.0, 1.0).acos()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElemRef { Vert(usize), Edge(usize), Face(usize) }

#[derive(Clone, Debug, Default)]
pub struct Vert {
    pub co: Vec3,
    pub selected: bool,
    pub hidden: bool,
    /// In any vertex group with weight > 0.
    pub grouped: bool,
    /// Active boolean attribute value (select-by-attribute).
    pub attribute: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub v1: usize,
    pub v2: usize,
    pub selected: bool,
    pub hidden: bool,
    pub seam: bool,
    pub sharp: bool,
    /// Faces around the edge point in alternate directions.
    pub non_contiguous: bool,
    pub attribute: bool,
}
impl Edge {
    pub fn has_vert(&self, v: usize) -> bool { self.v1 == v || self.v2 == v }
    pub fn other_vert(&self, v: usize) -> usize { if self.v1 == v { self.v2 } else { self.v1 } }
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub verts: Vec<usize>,
    pub selected: bool,
    pub hidden: bool,
    pub material: i32,
    pub normal: Vec3,
    pub smooth: bool,
    pub attribute: bool,
}

#[derive(Clone, Debug)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
    pub selectmode: u8,
    pub active: Option<ElemRef>,
    pub notified_select: bool,
    pub uvselect_cleared: bool,
}
impl Default for Mesh {
    fn default() -> Self {
        Self {
            verts: Vec::new(), edges: Vec::new(), faces: Vec::new(),
            selectmode: SCE_SELECT_VERTEX, active: None,
            notified_select: false, uvselect_cleared: false,
        }
    }
}
impl Mesh {
    pub fn totvertsel(&self) -> usize { self.verts.iter().filter(|v| v.selected).count() }
    pub fn totedgesel(&self) -> usize { self.edges.iter().filter(|e| e.selected).count() }
    pub fn totfacesel(&self) -> usize { self.faces.iter().filter(|f| f.selected).count() }

    pub fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges.iter().enumerate().filter(|(_, e)| e.has_vert(v)).map(|(i, _)| i).collect()
    }
    pub fn vert_faces(&self, v: usize) -> Vec<usize> {
        self.faces.iter().enumerate().filter(|(_, f)| f.verts.contains(&v)).map(|(i, _)| i).collect()
    }
    pub fn edge_faces(&self, e: usize) -> Vec<usize> {
        let (a, b) = (self.edges[e].v1, self.edges[e].v2);
        self.faces.iter().enumerate()
            .filter(|(_, f)| f.verts.contains(&a) && f.verts.contains(&b)
                && face_has_edge(f, a, b))
            .map(|(i, _)| i).collect()
    }
    pub fn face_edges(&self, f: usize) -> Vec<usize> {
        let fv = &self.faces[f].verts;
        (0..fv.len()).filter_map(|i| {
            let (a, b) = (fv[i], fv[(i + 1) % fv.len()]);
            self.edges.iter().position(|e| (e.v1 == a && e.v2 == b) || (e.v1 == b && e.v2 == a))
        }).collect()
    }
    /// Derive edge/face selection from verts (both/all selected).
    pub fn flush_from_verts(&mut self) {
        for e in self.edges.iter_mut() {
            e.selected = self.verts[e.v1].selected && self.verts[e.v2].selected;
        }
        let face_sel: Vec<bool> = self.faces.iter()
            .map(|f| !f.verts.is_empty() && f.verts.iter().all(|&v| self.verts[v].selected))
            .collect();
        for (f, s) in self.faces.iter_mut().zip(face_sel) { f.selected = s; }
    }
    /// Derive vert/face selection from edges.
    pub fn flush_from_edges(&mut self) {
        for v in self.verts.iter_mut() { v.selected = false; }
        let ends: Vec<(usize, usize)> = self.edges.iter()
            .filter(|e| e.selected).map(|e| (e.v1, e.v2)).collect();
        for (a, b) in ends {
            self.verts[a].selected = true;
            self.verts[b].selected = true;
        }
        let face_edges: Vec<Vec<usize>> = (0..self.faces.len()).map(|f| self.face_edges(f)).collect();
        for (fi, fes) in face_edges.iter().enumerate() {
            self.faces[fi].selected = !fes.is_empty() && fes.iter().all(|&e| self.edges[e].selected);
        }
    }
    /// Derive vert/edge selection from faces.
    pub fn flush_from_faces(&mut self) {
        for v in self.verts.iter_mut() { v.selected = false; }
        for e in self.edges.iter_mut() { e.selected = false; }
        let sel_faces: Vec<usize> = self.faces.iter().enumerate()
            .filter(|(_, f)| f.selected).map(|(i, _)| i).collect();
        for fi in sel_faces {
            for &v in &self.faces[fi].verts.clone() { self.verts[v].selected = true; }
            for ei in self.face_edges(fi) { self.edges[ei].selected = true; }
        }
    }
    /// `BM_mesh_select_mode_flush`: flush from the active mode(s),
    /// most-derived first (face > edge > vert upstream order varies;
    /// here the highest mode present wins).
    pub fn select_mode_flush(&mut self) {
        if self.selectmode & SCE_SELECT_FACE != 0 {
            // Keep face selection, derive the rest, but preserve
            // explicitly selected edges/verts by OR-ing.
            let (vs, es): (Vec<bool>, Vec<bool>) = (
                self.verts.iter().map(|v| v.selected).collect(),
                self.edges.iter().map(|e| e.selected).collect());
            self.flush_from_faces();
            for (v, s) in self.verts.iter_mut().zip(vs) { v.selected |= s; }
            for (e, s) in self.edges.iter_mut().zip(es) { e.selected |= s; }
        } else if self.selectmode & SCE_SELECT_EDGE != 0 {
            let vs: Vec<bool> = self.verts.iter().map(|v| v.selected).collect();
            self.flush_from_edges();
            for (v, s) in self.verts.iter_mut().zip(vs) { v.selected |= s; }
        } else {
            self.flush_from_verts();
        }
    }
    pub fn deselect_all(&mut self) {
        for v in self.verts.iter_mut() { v.selected = false; }
        for e in self.edges.iter_mut() { e.selected = false; }
        for f in self.faces.iter_mut() { f.selected = false; }
        self.active = None;
    }
}

pub fn face_has_edge(f: &Face, a: usize, b: usize) -> bool {
    let n = f.verts.len();
    (0..n).any(|i| {
        let (x, y) = (f.verts[i], f.verts[(i + 1) % n]);
        (x == a && y == b) || (x == b && y == a)
    })
}

/// `edbm_vert_or_edge_select_mode_poll`.
pub fn edbm_vert_or_edge_select_mode_poll(mesh: Option<&Mesh>) -> Result<(), &'static str> {
    match mesh {
        Some(m) if m.selectmode & (SCE_SELECT_VERTEX | SCE_SELECT_EDGE) != 0 => Ok(()),
        _ => Err("An edit-mesh with vertex or edge selection mode is required"),
    }
}

/// Nearest visible vertex to a point (`EDBM_vert_find_nearest`
/// stand-in; upstream projects to screen space / z-buffer).
pub fn vert_find_nearest(mesh: &Mesh, point: Vec3) -> Option<(usize, f32)> {
    mesh.verts.iter().enumerate().filter(|(_, v)| !v.hidden)
        .map(|(i, v)| (i, v.co.sub(point).len_sq()))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Nearest visible edge by midpoint distance (`EDBM_edge_find_nearest`).
pub fn edge_find_nearest(mesh: &Mesh, point: Vec3) -> Option<(usize, f32)> {
    mesh.edges.iter().enumerate().filter(|(_, e)| !e.hidden)
        .map(|(i, e)| {
            let mid = Vec3([
                (mesh.verts[e.v1].co.0[0] + mesh.verts[e.v2].co.0[0]) / 2.0,
                (mesh.verts[e.v1].co.0[1] + mesh.verts[e.v2].co.0[1]) / 2.0,
                (mesh.verts[e.v1].co.0[2] + mesh.verts[e.v2].co.0[2]) / 2.0,
            ]);
            (i, mid.sub(point).len_sq())
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Nearest visible face by centre distance (`EDBM_face_find_nearest`).
pub fn face_find_nearest(mesh: &Mesh, point: Vec3) -> Option<(usize, f32)> {
    mesh.faces.iter().enumerate().filter(|(_, f)| !f.hidden && !f.verts.is_empty())
        .map(|(i, f)| {
            let mut c = [0.0f32; 3];
            for &v in &f.verts {
                for k in 0..3 { c[k] += mesh.verts[v].co.0[k]; }
            }
            let n = f.verts.len() as f32;
            (i, Vec3([c[0] / n, c[1] / n, c[2] / n]).sub(point).len_sq())
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// `EDBM_unified_findnearest` stand-in: nearest element of the types
/// enabled by the select mode, by the same distance measure.
pub fn unified_findnearest(mesh: &Mesh, point: Vec3) -> Option<ElemRef> {
    let mut best: Option<(ElemRef, f32)> = None;
    let mut consider = |elem: ElemRef, d: f32| {
        if best.is_none_or(|(_, bd)| d < bd) { best = Some((elem, d)); }
    };
    if mesh.selectmode & SCE_SELECT_VERTEX != 0 {
        if let Some((i, d)) = vert_find_nearest(mesh, point) { consider(ElemRef::Vert(i), d); }
    }
    if mesh.selectmode & SCE_SELECT_EDGE != 0 {
        if let Some((i, d)) = edge_find_nearest(mesh, point) { consider(ElemRef::Edge(i), d); }
    }
    if mesh.selectmode & SCE_SELECT_FACE != 0 {
        if let Some((i, d)) = face_find_nearest(mesh, point) { consider(ElemRef::Face(i), d); }
    }
    best.map(|(e, _)| e)
}

/// Select-all actions (`WM_operator_properties_select_all`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAllAction { Toggle, Select, Deselect, Invert }

/// `edbm_select_all_exec`: acts on the element type(s) of the select
/// mode; hidden elements are never selected. Toggle selects all
/// unless everything visible is already selected.
pub fn edbm_select_all_exec(mesh: &mut Mesh, action: SelectAllAction) -> OperatorStatus {
    fn apply(flags: &mut [bool], hidden: &[bool], action: SelectAllAction) {
        let all_sel = flags.iter().zip(hidden).all(|(s, h)| *s || *h);
        for (s, h) in flags.iter_mut().zip(hidden) {
            if *h { continue; }
            *s = match action {
                SelectAllAction::Select => true,
                SelectAllAction::Deselect => false,
                SelectAllAction::Invert => !*s,
                SelectAllAction::Toggle => !all_sel,
            };
        }
    }
    if mesh.selectmode & SCE_SELECT_VERTEX != 0 {
        let hidden: Vec<bool> = mesh.verts.iter().map(|v| v.hidden).collect();
        let mut flags: Vec<bool> = mesh.verts.iter().map(|v| v.selected).collect();
        apply(&mut flags, &hidden, action);
        for (v, s) in mesh.verts.iter_mut().zip(flags) { v.selected = s; }
    }
    if mesh.selectmode & SCE_SELECT_EDGE != 0 {
        let hidden: Vec<bool> = mesh.edges.iter().map(|e| e.hidden).collect();
        let mut flags: Vec<bool> = mesh.edges.iter().map(|e| e.selected).collect();
        apply(&mut flags, &hidden, action);
        for (e, s) in mesh.edges.iter_mut().zip(flags) { e.selected = s; }
    }
    if mesh.selectmode & SCE_SELECT_FACE != 0 {
        let hidden: Vec<bool> = mesh.faces.iter().map(|f| f.hidden).collect();
        let mut flags: Vec<bool> = mesh.faces.iter().map(|f| f.selected).collect();
        apply(&mut flags, &hidden, action);
        for (f, s) in mesh.faces.iter_mut().zip(flags) { f.selected = s; }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `EDBM_selectmode_convert`: convert selection between modes.
/// Contracting (face->edge->vert) keeps only fully-selected
/// sub-elements' parents derivable; expanding derives sub-elements.
pub fn edbm_selectmode_convert(mesh: &mut Mesh, old: u8, new: u8) {
    if old == new { return; }
    // Snapshot the richest available selection.
    let (vs, es, fs): (Vec<bool>, Vec<bool>, Vec<bool>) = (
        mesh.verts.iter().map(|v| v.selected).collect(),
        mesh.edges.iter().map(|e| e.selected).collect(),
        mesh.faces.iter().map(|f| f.selected).collect());
    if new & SCE_SELECT_FACE != 0 && old & SCE_SELECT_FACE == 0 {
        // Face selected iff all its verts (vert mode) or all its
        // edges (edge mode) were selected.
        for fi in 0..mesh.faces.len() {
            mesh.faces[fi].selected = if old & SCE_SELECT_EDGE != 0 {
                let fes = mesh.face_edges(fi);
                !fes.is_empty() && fes.iter().all(|&e| es[e])
            } else {
                !mesh.faces[fi].verts.is_empty()
                    && mesh.faces[fi].verts.iter().all(|&v| vs[v])
            };
        }
    }
    if new & SCE_SELECT_EDGE != 0 && old & SCE_SELECT_EDGE == 0 {
        for ei in 0..mesh.edges.len() {
            mesh.edges[ei].selected = if old & SCE_SELECT_FACE != 0 {
                mesh.edge_faces(ei).iter().any(|&f| fs[f])
            } else {
                vs[mesh.edges[ei].v1] && vs[mesh.edges[ei].v2]
            };
        }
    }
    if new & SCE_SELECT_VERTEX != 0 && old & SCE_SELECT_VERTEX == 0 {
        for v in mesh.verts.iter_mut() { v.selected = false; }
        if old & SCE_SELECT_FACE != 0 {
            for fi in 0..mesh.faces.len() {
                if fs[fi] {
                    for &v in &mesh.faces[fi].verts.clone() { mesh.verts[v].selected = true; }
                }
            }
        } else {
            for ei in 0..mesh.edges.len() {
                if es[ei] {
                    mesh.verts[mesh.edges[ei].v1].selected = true;
                    mesh.verts[mesh.edges[ei].v2].selected = true;
                }
            }
        }
    }
    mesh.selectmode = new;
    mesh.select_mode_flush();
}

/// Select-mode action items.
pub const SELECT_MODE_ACTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "DISABLE", name: "Disable", description: "Disable the selection mode" },
    EnumItem { value: 1, identifier: "ENABLE", name: "Enable", description: "Enable the selection mode" },
    EnumItem { value: 2, identifier: "TOGGLE", name: "Toggle", description: "Toggle the selection mode" },
];

/// `EDBM_selectmode_toggle_multi` core for one mesh: shift (`extend`)
/// toggles the mode in/out of the set, ctrl (`expand`) converts with
/// expansion/contraction, plain click sets exactly that mode.
/// Returns false when the result would be empty (cancelled upstream).
pub fn edbm_selectmode_toggle(
    mesh: &mut Mesh,
    ty: u8,
    action: i32,
    use_extend: bool,
    use_expand: bool,
) -> bool {
    let old = mesh.selectmode;
    let new = match action {
        0 => old & !ty,                       // DISABLE
        1 => if use_extend { old | ty } else { ty }, // ENABLE
        _ => {                                // TOGGLE
            if use_extend {
                if old & ty != 0 && old != ty { old & !ty } else { old | ty }
            } else {
                ty
            }
        }
    };
    if new == 0 { return false; }
    if use_expand && new != old {
        // Ctrl-click: expand when moving to a finer mode, contract
        // when moving coarser — modelled as select-more/less after
        // conversion.
        edbm_selectmode_convert(mesh, old, new);
        if ty < old.trailing_zeros() as u8 + 1 && ty & SCE_SELECT_VERTEX != 0 {
            // finer: nothing extra; conversion already derived
        }
    } else {
        edbm_selectmode_convert(mesh, old, new);
    }
    mesh.notified_select = true;
    true
}

/// `edbm_select_mode_get_description`: specialised text only when
/// just `type` is set (button/menu invocation).
pub fn edbm_select_mode_get_description(ty: u8, only_type_set: bool) -> &'static str {
    if !only_type_set { return ""; }
    match ty {
        SCE_SELECT_VERTEX => "Vertex select - Shift-Click for multiple modes, Ctrl-Click contracts selection",
        SCE_SELECT_EDGE => "Edge select - Shift-Click for multiple modes, Ctrl-Click expands/contracts selection depending on the current mode",
        SCE_SELECT_FACE => "Face select - Shift-Click for multiple modes, Ctrl-Click expands selection",
        _ => "",
    }
}

/// `EDBM_select_mirrored`: select mirror counterparts of selected
/// elements across the given axis flags (X=1, Y=2, Z=4), matching by
/// mirrored position within tolerance. Returns (mirrored, failed).
pub fn edbm_select_mirrored(mesh: &mut Mesh, axis: u32, extend: bool, tol: f32) -> (usize, usize) {
    let src: Vec<usize> = mesh.verts.iter().enumerate()
        .filter(|(_, v)| v.selected).map(|(i, _)| i).collect();
    if !extend {
        for v in mesh.verts.iter_mut() { v.selected = false; }
    }
    let (mut mirrored, mut failed) = (0usize, 0usize);
    for &i in &src {
        let mut target = mesh.verts[i].co;
        for k in 0..3 {
            if axis & (1 << k) != 0 { target.0[k] = -target.0[k]; }
        }
        match mesh.verts.iter().position(|v| v.co.sub(target).len_sq() <= tol * tol) {
            Some(j) => { mesh.verts[j].selected = true; mirrored += 1; }
            None => failed += 1,
        }
    }
    mesh.select_mode_flush();
    (mirrored, failed)
}

/// Opposite edge of `e` in a quad face, if any (edge-loop step).
fn quad_opposite_edge(mesh: &Mesh, e: usize, face: usize) -> Option<usize> {
    let fes = mesh.face_edges(face);
    if fes.len() != 4 { return None; }
    let pos = fes.iter().position(|&x| x == e)?;
    Some(fes[(pos + 2) % 4])
}

/// Walk an edge loop through quads from `start` in both directions
/// (walker stand-in; delimit flags stop at ngons when requested via
/// `delimit_ngons`, matching the default delimit set).
pub fn walk_edge_loop(mesh: &Mesh, start: usize, delimit_ngons: bool) -> Vec<usize> {
    let mut loop_edges = vec![start];
    // Step across each endpoint: loop continues via the face on the
    // other side of the endpoint vert in quad topology — modelled
    // as: at vert v, among incident edges sharing a quad face with
    // the current edge, take the one not in that face... The classic
    // grid case is handled by quad-opposite stepping below.
    for &end in &[mesh.edges[start].v1, mesh.edges[start].v2] {
        let mut current = start;
        let mut at_vert = end;
        loop {
            // Next loop edge shares `at_vert` and is opposite across
            // a quad from an edge incident at at_vert in the loop's
            // strip; use the face containing `current` and pick the
            // edge at at_vert belonging to the adjacent quad.
            let mut next: Option<usize> = None;
            for &cand in &mesh.vert_edges(at_vert) {
                if cand == current || loop_edges.contains(&cand) { continue; }
                // Candidate continues the loop if it shares a face
                // with an edge parallel-ish: check quad strip via
                // common face with current's opposite.
                let shares_face = mesh.edge_faces(cand).iter()
                    .any(|&f| mesh.edge_faces(current).contains(&f));
                if shares_face { continue; }
                // Must connect through a quad whose opposite edge is
                // `current`'s continuation: candidate's far vert
                // links back to current's other vert by an edge.
                let far = mesh.edges[cand].other_vert(at_vert);
                let back = mesh.edges[current].other_vert(at_vert);
                let linked = mesh.edges.iter().any(|e| e.has_vert(far) && e.has_vert(back));
                if linked {
                    if delimit_ngons
                        && mesh.edge_faces(cand).iter().any(|&f| mesh.faces[f].verts.len() != 4)
                        && mesh.edge_faces(cand).len() > 1
                    {
                        continue;
                    }
                    next = Some(cand);
                    break;
                }
            }
            let Some(n) = next else { break };
            loop_edges.push(n);
            at_vert = mesh.edges[n].other_vert(at_vert);
            current = n;
            if loop_edges.len() > mesh.edges.len() { break; }
        }
    }
    loop_edges
}

/// Walk an edge ring: parallel edges across quad faces.
pub fn walk_edge_ring(mesh: &Mesh, start: usize) -> Vec<usize> {
    let mut ring = vec![start];
    let mut frontier = vec![start];
    while let Some(e) = frontier.pop() {
        for f in mesh.edge_faces(e) {
            if let Some(opp) = quad_opposite_edge(mesh, e, f) {
                if !ring.contains(&opp) {
                    ring.push(opp);
                    frontier.push(opp);
                }
            }
        }
    }
    ring
}

/// Walk a boundary loop from a boundary edge.
pub fn walk_boundary_loop(mesh: &Mesh, start: usize) -> Vec<usize> {
    let is_boundary = |mesh: &Mesh, e: usize| mesh.edge_faces(e).len() == 1;
    let mut out = vec![start];
    if !is_boundary(mesh, start) { return out; }
    for &end in &[mesh.edges[start].v1, mesh.edges[start].v2] {
        let (mut current, mut at_vert) = (start, end);
        loop {
            let next = mesh.vert_edges(at_vert).into_iter()
                .find(|&c| c != current && !out.contains(&c) && is_boundary(mesh, c));
            let Some(n) = next else { break };
            out.push(n);
            at_vert = mesh.edges[n].other_vert(at_vert);
            current = n;
        }
    }
    out
}

/// `walker_select_count`: (unselected, selected) counts along a walk,
/// (-1, -1) when mixed (early exit upstream).
pub fn walker_select_count(mesh: &Mesh, walked: &[usize]) -> (i32, i32) {
    let (mut unsel, mut sel) = (0i32, 0i32);
    for &e in walked {
        if mesh.edges[e].selected { sel += 1; } else { unsel += 1; }
        if unsel > 0 && sel > 0 { return (-1, -1); }
    }
    (unsel, sel)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultiSelectKind { EdgeLoop, EdgeRing, BoundaryLoop }

/// `edbm_edge_loop_multiselect_exec` / ring / boundary variants:
/// from each selected edge, select its whole loop/ring/boundary.
/// Boundary variant honours `extend` (deselect others first if off).
pub fn edbm_multi_select_exec(
    mesh: &mut Mesh,
    kind: MultiSelectKind,
    extend: bool,
) -> OperatorStatus {
    let seeds: Vec<usize> = mesh.edges.iter().enumerate()
        .filter(|(_, e)| e.selected).map(|(i, _)| i).collect();
    if kind == MultiSelectKind::BoundaryLoop && !extend {
        for e in mesh.edges.iter_mut() { e.selected = false; }
    }
    let mut changed = false;
    for seed in seeds {
        let walked = match kind {
            MultiSelectKind::EdgeLoop => walk_edge_loop(mesh, seed, true),
            MultiSelectKind::EdgeRing => walk_edge_ring(mesh, seed),
            MultiSelectKind::BoundaryLoop => walk_boundary_loop(mesh, seed),
        };
        for ei in walked {
            if !mesh.edges[ei].selected {
                mesh.edges[ei].selected = true;
                changed = true;
            }
        }
    }
    if changed || kind == MultiSelectKind::BoundaryLoop {
        mesh.select_mode_flush();
        mesh.notified_select = true;
    }
    OperatorStatus::Finished
}

/// Loop/ring select from a picked edge (`edbm_select_loop_exec` /
/// `edbm_select_ring_exec` exec half; invoke does the mouse pick).
/// `extend` adds, `deselect` removes, `toggle` flips based on
/// whether the walked set is fully selected.
pub fn edbm_select_loop_or_ring_exec(
    mesh: &mut Mesh,
    picked_edge: usize,
    ring: bool,
    extend: bool,
    deselect: bool,
    toggle: bool,
) -> OperatorStatus {
    let walked = if ring {
        walk_edge_ring(mesh, picked_edge)
    } else {
        walk_edge_loop(mesh, picked_edge, true)
    };
    let all_sel = walked.iter().all(|&e| mesh.edges[e].selected);
    if !extend && !deselect && !toggle {
        for e in mesh.edges.iter_mut() { e.selected = false; }
    }
    let target = if deselect { false } else if toggle { !all_sel } else { true };
    for ei in walked { mesh.edges[ei].selected = target; }
    mesh.active = Some(ElemRef::Edge(picked_edge));
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// Face groups of selected faces (`BM_mesh_calc_face_groups`):
/// connected components via shared verts.
pub fn calc_face_groups(mesh: &Mesh) -> Vec<Vec<usize>> {
    let mut seen = vec![false; mesh.faces.len()];
    let mut groups = Vec::new();
    for start in 0..mesh.faces.len() {
        if seen[start] || !mesh.faces[start].selected { continue; }
        let mut group = Vec::new();
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(f) = stack.pop() {
            group.push(f);
            for &v in &mesh.faces[f].verts {
                for nf in mesh.vert_faces(v) {
                    if !seen[nf] && mesh.faces[nf].selected {
                        seen[nf] = true;
                        stack.push(nf);
                    }
                }
            }
        }
        groups.push(group);
    }
    groups
}

/// `edbm_select_similar_region_exec`: select unselected face regions
/// whose signature (face count + sorted side counts) matches a
/// selected region. Needs at least 2 selected faces.
pub fn edbm_select_similar_region_exec(
    mesh: &mut Mesh,
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    if mesh.totfacesel() < 2 {
        reports.push("No face regions selected");
        return OperatorStatus::Cancelled;
    }
    let signature = |mesh: &Mesh, group: &[usize]| {
        let mut sides: Vec<usize> = group.iter().map(|&f| mesh.faces[f].verts.len()).collect();
        sides.sort_unstable();
        sides
    };
    let selected_groups = calc_face_groups(mesh);
    let signatures: Vec<Vec<usize>> = selected_groups.iter().map(|g| signature(mesh, g)).collect();
    // Candidate regions: connected components of unselected faces.
    let mut seen = vec![false; mesh.faces.len()];
    let mut changed = false;
    for start in 0..mesh.faces.len() {
        if seen[start] || mesh.faces[start].selected { continue; }
        let mut group = Vec::new();
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(f) = stack.pop() {
            group.push(f);
            for ei in mesh.face_edges(f) {
                for nf in mesh.edge_faces(ei) {
                    if !seen[nf] && !mesh.faces[nf].selected {
                        seen[nf] = true;
                        stack.push(nf);
                    }
                }
            }
        }
        if signatures.contains(&signature(mesh, &group)) {
            for f in group { mesh.faces[f].selected = true; }
            changed = true;
        }
    }
    if changed {
        mesh.uvselect_cleared = true;
        mesh.select_mode_flush();
        mesh.notified_select = true;
    } else {
        reports.push("No matching face regions found");
    }
    OperatorStatus::Finished
}

/// Whether crossing edge `e` between faces is blocked by delimiters.
fn delimit_blocks(mesh: &Mesh, e: usize, delimit: u32, from_face: Option<usize>) -> bool {
    let edge = &mesh.edges[e];
    if delimit & DELIM_SEAM != 0 && edge.seam { return true; }
    if delimit & DELIM_SHARP != 0 && edge.sharp { return true; }
    if let Some(f) = from_face {
        if delimit & DELIM_MATERIAL != 0 {
            let m = mesh.faces[f].material;
            if mesh.edge_faces(e).iter().any(|&nf| nf != f && mesh.faces[nf].material != m) {
                return true;
            }
        }
        if delimit & DELIM_NORMAL != 0 {
            let n = mesh.faces[f].normal;
            if mesh.edge_faces(e).iter()
                .any(|&nf| nf != f && mesh.faces[nf].normal.angle_to(n) > 0.01)
            {
                return true;
            }
        }
    }
    false
}

/// Linked component (verts) from seed verts, respecting delimiters
/// on crossed edges. Shared by select-linked and linked-pick.
pub fn linked_verts(mesh: &Mesh, seeds: &[usize], delimit: u32) -> Vec<bool> {
    let mut seen = vec![false; mesh.verts.len()];
    let mut stack: Vec<usize> = Vec::new();
    for &s in seeds {
        if !seen[s] { seen[s] = true; stack.push(s); }
    }
    while let Some(v) = stack.pop() {
        for ei in mesh.vert_edges(v) {
            if mesh.edges[ei].hidden { continue; }
            if delimit_blocks(mesh, ei, delimit, None) { continue; }
            let other = mesh.edges[ei].other_vert(v);
            if !seen[other] {
                seen[other] = true;
                stack.push(other);
            }
        }
    }
    seen
}

/// `edbm_select_linked_exec`: select everything linked to the
/// current selection (delimit default: seam).
pub fn edbm_select_linked_exec(mesh: &mut Mesh, delimit: u32) -> OperatorStatus {
    let seeds: Vec<usize> = mesh.verts.iter().enumerate()
        .filter(|(_, v)| v.selected).map(|(i, _)| i).collect();
    let linked = linked_verts(mesh, &seeds, delimit);
    for (v, s) in mesh.verts.iter_mut().zip(&linked) {
        if *s { v.selected = true; }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_linked_pick_exec`: (de)select the linked component
/// containing the picked element.
pub fn edbm_select_linked_pick_exec(
    mesh: &mut Mesh,
    picked: ElemRef,
    deselect: bool,
    delimit: u32,
) -> OperatorStatus {
    let seeds: Vec<usize> = match picked {
        ElemRef::Vert(v) => vec![v],
        ElemRef::Edge(e) => vec![mesh.edges[e].v1, mesh.edges[e].v2],
        ElemRef::Face(f) => mesh.faces[f].verts.clone(),
    };
    let linked = linked_verts(mesh, &seeds, delimit);
    for (v, s) in mesh.verts.iter_mut().zip(&linked) {
        if *s { v.selected = !deselect; }
    }
    mesh.active = Some(picked);
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_by_pole_count_exec`: verts whose connected-edge
/// count matches the comparison (default: not equal to 4), optionally
/// excluding non-manifold poles. In edge/face mode the connected
/// geometry is selected via flush.
pub fn edbm_select_by_pole_count_exec(
    mesh: &mut Mesh,
    pole_count: i32,
    ty: i32,
    extend: bool,
    exclude_nonmanifold: bool,
) -> OperatorStatus {
    if !extend {
        mesh.deselect_all();
    }
    for v in 0..mesh.verts.len() {
        if mesh.verts[v].hidden { continue; }
        let incident = mesh.vert_edges(v);
        let count = incident.len() as i32;
        if !is_count_a_match(ty, count, pole_count) { continue; }
        if exclude_nonmanifold
            && incident.iter().any(|&ei| mesh.edge_faces(ei).len() > 2)
        {
            continue;
        }
        mesh.verts[v].selected = true;
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_face_by_sides_exec`: faces (and in vert mode their
/// verts) whose side count matches.
pub fn edbm_select_face_by_sides_exec(
    mesh: &mut Mesh,
    number: i32,
    ty: i32,
    extend: bool,
) -> OperatorStatus {
    if !extend {
        mesh.deselect_all();
    }
    for f in 0..mesh.faces.len() {
        if mesh.faces[f].hidden { continue; }
        if is_count_a_match(ty, mesh.faces[f].verts.len() as i32, number) {
            mesh.faces[f].selected = true;
            if mesh.selectmode & SCE_SELECT_VERTEX != 0 {
                for &v in &mesh.faces[f].verts.clone() { mesh.verts[v].selected = true; }
            }
        }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_loose_exec`: verts with no edges, edges with no
/// faces, or faces... per select mode (loose = unconnected).
pub fn edbm_select_loose_exec(mesh: &mut Mesh, extend: bool) -> OperatorStatus {
    if !extend {
        mesh.deselect_all();
    }
    if mesh.selectmode & SCE_SELECT_VERTEX != 0 {
        for v in 0..mesh.verts.len() {
            if mesh.vert_edges(v).is_empty() { mesh.verts[v].selected = true; }
        }
    }
    if mesh.selectmode & SCE_SELECT_EDGE != 0 {
        for e in 0..mesh.edges.len() {
            if mesh.edge_faces(e).is_empty() { mesh.edges[e].selected = true; }
        }
    }
    if mesh.selectmode & SCE_SELECT_FACE != 0 {
        // Faces are never loose in the same sense; upstream selects
        // faces whose edges are all boundary in face mode via the
        // loose-vert path — approximated as isolated faces.
        for f in 0..mesh.faces.len() {
            let isolated = mesh.face_edges(f).iter()
                .all(|&ei| mesh.edge_faces(ei).len() <= 1);
            if isolated { mesh.faces[f].selected = true; }
        }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_mirror_exec`.
pub fn edbm_select_mirror_exec(mesh: &mut Mesh, axis: u32, extend: bool) -> OperatorStatus {
    edbm_select_mirrored(mesh, axis, extend, 0.0001);
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_more_exec`: grow selection by one ring. With
/// `use_face_step`, face mode grows across edges to adjacent faces;
/// otherwise growth is vert-based.
pub fn edbm_select_more_exec(mesh: &mut Mesh, use_face_step: bool) -> OperatorStatus {
    if use_face_step && mesh.selectmode & SCE_SELECT_FACE != 0 {
        let seeds: Vec<usize> = mesh.faces.iter().enumerate()
            .filter(|(_, f)| f.selected).map(|(i, _)| i).collect();
        for f in seeds {
            for ei in mesh.face_edges(f) {
                for nf in mesh.edge_faces(ei) { mesh.faces[nf].selected = true; }
            }
        }
    } else {
        let seeds: Vec<usize> = mesh.verts.iter().enumerate()
            .filter(|(_, v)| v.selected).map(|(i, _)| i).collect();
        for v in seeds {
            for ei in mesh.vert_edges(v) {
                let other = mesh.edges[ei].other_vert(v);
                mesh.verts[other].selected = true;
            }
        }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_less_exec`: shrink selection by one ring (deselect
/// boundary elements of each region).
pub fn edbm_select_less_exec(mesh: &mut Mesh, use_face_step: bool) -> OperatorStatus {
    if use_face_step && mesh.selectmode & SCE_SELECT_FACE != 0 {
        let boundary: Vec<usize> = mesh.faces.iter().enumerate()
            .filter(|(_, f)| f.selected)
            .filter(|(fi, _)| {
                mesh.face_edges(*fi).iter().any(|&ei| {
                    mesh.edge_faces(ei).iter().any(|&nf| !mesh.faces[nf].selected)
                        || mesh.edge_faces(ei).len() < 2
                })
            })
            .map(|(i, _)| i).collect();
        for f in boundary { mesh.faces[f].selected = false; }
    } else {
        let boundary: Vec<usize> = mesh.verts.iter().enumerate()
            .filter(|(_, v)| v.selected)
            .filter(|(vi, _)| {
                mesh.vert_edges(*vi).iter()
                    .any(|&ei| !mesh.verts[mesh.edges[ei].other_vert(*vi)].selected)
            })
            .map(|(i, _)| i).collect();
        for v in boundary { mesh.verts[v].selected = false; }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// Checker interval parameters (`WM_operator_properties_checker_interval`).
#[derive(Clone, Copy, Debug)]
pub struct CheckerIntervalParams {
    /// Deselect every (skip + 1)-th element.
    pub skip: i32,
    pub offset: i32,
}
impl Default for CheckerIntervalParams {
    fn default() -> Self { Self { skip: 1, offset: 0 } }
}

/// `edbm_select_nth_exec` (Checker Deselect): order selected
/// elements by BFS from the active element (upstream walks chains;
/// BFS order is the stand-in) and deselect every Nth.
pub fn edbm_select_nth_exec(mesh: &mut Mesh, params: CheckerIntervalParams) -> OperatorStatus {
    let period = (params.skip + 1).max(1);
    let deselect_at = |index: i32| (index + params.offset).rem_euclid(period) == params.skip;
    // Vert ordering.
    let start = match mesh.active {
        Some(ElemRef::Vert(v)) => Some(v),
        _ => mesh.verts.iter().position(|v| v.selected),
    };
    if let Some(start) = start {
        let mut order: Vec<usize> = Vec::new();
        let mut seen = vec![false; mesh.verts.len()];
        let mut queue = std::collections::VecDeque::from([start]);
        seen[start] = true;
        while let Some(v) = queue.pop_front() {
            if mesh.verts[v].selected { order.push(v); }
            for ei in mesh.vert_edges(v) {
                let other = mesh.edges[ei].other_vert(v);
                if !seen[other] {
                    seen[other] = true;
                    queue.push_back(other);
                }
            }
        }
        // Selected verts unreachable from active keep index order.
        for v in 0..mesh.verts.len() {
            if mesh.verts[v].selected && !order.contains(&v) { order.push(v); }
        }
        for (i, v) in order.into_iter().enumerate() {
            if deselect_at(i as i32) { mesh.verts[v].selected = false; }
        }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_sharp_edges_exec`: edges whose face angle is at
/// least `sharpness` (radians). Boundary/wire edges are skipped
/// upstream unless they have two faces.
pub fn edbm_select_sharp_edges_exec(mesh: &mut Mesh, sharpness: f32) -> OperatorStatus {
    let limit_cos = sharpness.cos();
    for e in 0..mesh.edges.len() {
        let faces = mesh.edge_faces(e);
        if faces.len() != 2 { continue; }
        let angle_cos = mesh.faces[faces[0]].normal.normalized()
            .dot(mesh.faces[faces[1]].normal.normalized());
        if angle_cos <= limit_cos {
            mesh.edges[e].selected = true;
        }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_linked_flat_faces_exec`: grow from selected faces
/// across edges whose face angle is below `sharpness`.
pub fn edbm_select_linked_flat_faces_exec(mesh: &mut Mesh, sharpness: f32) -> OperatorStatus {
    let limit_cos = sharpness.cos();
    let mut stack: Vec<usize> = mesh.faces.iter().enumerate()
        .filter(|(_, f)| f.selected).map(|(i, _)| i).collect();
    let mut seen = vec![false; mesh.faces.len()];
    for &f in &stack { seen[f] = true; }
    while let Some(f) = stack.pop() {
        for ei in mesh.face_edges(f) {
            for nf in mesh.edge_faces(ei) {
                if seen[nf] { continue; }
                let angle_cos = mesh.faces[f].normal.normalized()
                    .dot(mesh.faces[nf].normal.normalized());
                if angle_cos >= limit_cos {
                    seen[nf] = true;
                    mesh.faces[nf].selected = true;
                    stack.push(nf);
                }
            }
        }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

#[derive(Clone, Copy, Debug)]
pub struct NonManifoldProps {
    pub extend: bool,
    pub use_wire: bool,
    pub use_boundary: bool,
    pub use_multi_face: bool,
    pub use_non_contiguous: bool,
    pub use_verts: bool,
}
impl Default for NonManifoldProps {
    fn default() -> Self {
        Self { extend: true, use_wire: true, use_boundary: true,
               use_multi_face: true, use_non_contiguous: true, use_verts: true }
    }
}

/// `edbm_select_non_manifold_exec` (vert/edge mode poll).
pub fn edbm_select_non_manifold_exec(mesh: &mut Mesh, props: NonManifoldProps) -> OperatorStatus {
    if !props.extend {
        mesh.deselect_all();
    }
    for e in 0..mesh.edges.len() {
        if mesh.edges[e].hidden { continue; }
        let face_users = mesh.edge_faces(e).len();
        let hit = (props.use_wire && face_users == 0)
            || (props.use_boundary && face_users == 1)
            || (props.use_multi_face && face_users > 2)
            || (props.use_non_contiguous && mesh.edges[e].non_contiguous);
        if hit { mesh.edges[e].selected = true; }
    }
    if props.use_verts {
        // Verts connecting multiple face regions: incident faces form
        // more than one fan around the vert (approximated by: vert
        // has both boundary and manifold edges, or non-manifold edge).
        for v in 0..mesh.verts.len() {
            let incident = mesh.vert_edges(v);
            let has_multi = incident.iter().any(|&ei| mesh.edge_faces(ei).len() > 2);
            let fans = {
                let faces = mesh.vert_faces(v);
                let mut seen = vec![false; mesh.faces.len()];
                let mut components = 0;
                for &f in &faces {
                    if seen[f] { continue; }
                    components += 1;
                    let mut stack = vec![f];
                    seen[f] = true;
                    while let Some(cf) = stack.pop() {
                        for ei in mesh.face_edges(cf) {
                            if !mesh.edges[ei].has_vert(v) { continue; }
                            for nf in mesh.edge_faces(ei) {
                                if faces.contains(&nf) && !seen[nf] {
                                    seen[nf] = true;
                                    stack.push(nf);
                                }
                            }
                        }
                    }
                }
                components
            };
            if has_multi || fans > 1 {
                mesh.verts[v].selected = true;
            }
        }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// Deterministic RNG stand-in for `BLI_rand` (xorshift32).
#[derive(Clone, Debug)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self { Self(if seed == 0 { 0x9e37_79b9 } else { seed }) }
    pub fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandomAction { Select, Deselect }

/// `edbm_select_random_exec`: each visible element of the select
/// mode is (de)selected with probability `ratio`.
pub fn edbm_select_random_exec(
    mesh: &mut Mesh,
    ratio: f32,
    seed: u32,
    action: RandomAction,
) -> OperatorStatus {
    let mut rng = Rng::new(seed);
    let target = action == RandomAction::Select;
    if mesh.selectmode & SCE_SELECT_VERTEX != 0 {
        for v in mesh.verts.iter_mut() {
            if !v.hidden && rng.next_f32() < ratio { v.selected = target; }
        }
    }
    if mesh.selectmode & SCE_SELECT_EDGE != 0 {
        for e in mesh.edges.iter_mut() {
            if !e.hidden && rng.next_f32() < ratio { e.selected = target; }
        }
    }
    if mesh.selectmode & SCE_SELECT_FACE != 0 {
        for f in mesh.faces.iter_mut() {
            if !f.hidden && rng.next_f32() < ratio { f.selected = target; }
        }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_select_ungrouped_poll` + exec: verts in no vertex group.
pub fn edbm_select_ungrouped_exec(mesh: &mut Mesh, extend: bool) -> OperatorStatus {
    if !extend {
        mesh.deselect_all();
    }
    for v in mesh.verts.iter_mut() {
        if !v.grouped && !v.hidden { v.selected = true; }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

pub const SELECT_AXIS_POS: i32 = 0;
pub const SELECT_AXIS_NEG: i32 = 1;
pub const SELECT_AXIS_ALIGN: i32 = 2;

pub const AXIS_SIGN_ITEMS: &[EnumItem] = &[
    EnumItem { value: SELECT_AXIS_POS, identifier: "POS", name: "Positive Axis", description: "" },
    EnumItem { value: SELECT_AXIS_NEG, identifier: "NEG", name: "Negative Axis", description: "" },
    EnumItem { value: SELECT_AXIS_ALIGN, identifier: "ALIGN", name: "Aligned Axis", description: "" },
];

/// `edbm_select_axis_exec`: verts on the positive/negative side of
/// an axis, or aligned with it within `threshold` (other coordinates
/// near zero). Orientation transform is the caller's stand-in input:
/// coordinates are already in the chosen orientation space.
pub fn edbm_select_axis_exec(
    mesh: &mut Mesh,
    axis: usize,
    sign: i32,
    threshold: f32,
) -> OperatorStatus {
    for v in mesh.verts.iter_mut() {
        if v.hidden { continue; }
        let c = v.co.0[axis.min(2)];
        let hit = match sign {
            SELECT_AXIS_POS => c > threshold,
            SELECT_AXIS_NEG => c < -threshold,
            SELECT_AXIS_ALIGN => (0..3).filter(|&k| k != axis.min(2))
                .all(|k| v.co.0[k].abs() <= threshold),
            _ => false,
        };
        if hit { v.selected = true; }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_region_to_loop_exec`: boundary edges around selected faces
/// (edges with exactly one selected face user), replacing selection.
pub fn edbm_region_to_loop_exec(mesh: &mut Mesh) -> OperatorStatus {
    let boundary: Vec<usize> = (0..mesh.edges.len()).filter(|&e| {
        let users = mesh.edge_faces(e);
        users.iter().filter(|&&f| mesh.faces[f].selected).count() == 1
            && users.len() >= 1
    }).collect();
    mesh.deselect_all();
    for e in boundary {
        mesh.edges[e].selected = true;
        mesh.verts[mesh.edges[e].v1].selected = true;
        mesh.verts[mesh.edges[e].v2].selected = true;
    }
    mesh.selectmode = SCE_SELECT_EDGE;
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `edbm_loop_to_region_exec`: faces inside a selected edge loop —
/// the smaller face region separated by selected edges (or the
/// bigger one with `select_bigger`).
pub fn edbm_loop_to_region_exec(mesh: &mut Mesh, select_bigger: bool) -> OperatorStatus {
    // Face components without crossing selected edges.
    let mut seen = vec![false; mesh.faces.len()];
    let mut regions: Vec<Vec<usize>> = Vec::new();
    for start in 0..mesh.faces.len() {
        if seen[start] { continue; }
        let mut region = Vec::new();
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(f) = stack.pop() {
            region.push(f);
            for ei in mesh.face_edges(f) {
                if mesh.edges[ei].selected { continue; }
                for nf in mesh.edge_faces(ei) {
                    if !seen[nf] {
                        seen[nf] = true;
                        stack.push(nf);
                    }
                }
            }
        }
        regions.push(region);
    }
    if regions.len() < 2 {
        return OperatorStatus::Cancelled;
    }
    regions.sort_by_key(|r| r.len());
    let chosen = if select_bigger { regions.last().unwrap() } else { &regions[0] };
    let chosen = chosen.clone();
    mesh.deselect_all();
    for f in chosen { mesh.faces[f].selected = true; }
    mesh.selectmode = SCE_SELECT_FACE;
    mesh.flush_from_faces();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `EDBM_select_interior_faces`: faces where all edges have more
/// than 2 face users (the operator description); upstream's full
/// version also handles manifold-except-face-index cases.
pub fn edbm_select_interior_faces(mesh: &mut Mesh) -> bool {
    let mut changed = false;
    for f in 0..mesh.faces.len() {
        let fes = mesh.face_edges(f);
        if !fes.is_empty() && fes.iter().all(|&ei| mesh.edge_faces(ei).len() > 2) {
            if !mesh.faces[f].selected { changed = true; }
            mesh.faces[f].selected = true;
        }
    }
    if changed {
        mesh.flush_from_faces();
        mesh.notified_select = true;
    }
    changed
}

/// `edbm_faces_select_interior_exec`.
pub fn edbm_faces_select_interior_exec(mesh: &mut Mesh) -> OperatorStatus {
    edbm_select_interior_faces(mesh);
    OperatorStatus::Finished
}

/// `edbm_select_by_attribute_exec`: select elements whose active
/// boolean attribute is true, per select mode.
pub fn edbm_select_by_attribute_exec(mesh: &mut Mesh) -> OperatorStatus {
    if mesh.selectmode & SCE_SELECT_VERTEX != 0 {
        for v in mesh.verts.iter_mut() { if v.attribute { v.selected = true; } }
    }
    if mesh.selectmode & SCE_SELECT_EDGE != 0 {
        for e in mesh.edges.iter_mut() { if e.attribute { e.selected = true; } }
    }
    if mesh.selectmode & SCE_SELECT_FACE != 0 {
        for f in mesh.faces.iter_mut() { if f.attribute { f.selected = true; } }
    }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    OperatorStatus::Finished
}

/// `EDBM_deselect_by_material`: (de)select faces with material
/// `index`; returns whether anything changed.
pub fn edbm_deselect_by_material(mesh: &mut Mesh, index: i32, select: bool) -> bool {
    let mut changed = false;
    for f in mesh.faces.iter_mut() {
        if f.material == index && f.selected != select {
            f.selected = select;
            changed = true;
        }
    }
    if changed { mesh.flush_from_faces(); }
    changed
}

/// `EDBM_select_toggle_all` (exported for UV).
pub fn edbm_select_toggle_all(mesh: &mut Mesh) {
    let all = mesh.verts.iter().all(|v| v.selected || v.hidden);
    for v in mesh.verts.iter_mut() {
        if !v.hidden { v.selected = !all; }
    }
    mesh.flush_from_verts();
}

/// `EDBM_select_swap` (exported for UV): invert selection in mode.
pub fn edbm_select_swap(mesh: &mut Mesh, selectmode: u8) {
    if selectmode & SCE_SELECT_VERTEX != 0 {
        for v in mesh.verts.iter_mut() { if !v.hidden { v.selected = !v.selected; } }
    }
    if selectmode & SCE_SELECT_EDGE != 0 {
        for e in mesh.edges.iter_mut() { if !e.hidden { e.selected = !e.selected; } }
    }
    if selectmode & SCE_SELECT_FACE != 0 {
        for f in mesh.faces.iter_mut() { if !f.hidden { f.selected = !f.selected; } }
    }
    mesh.select_mode_flush();
}

/// Selection operation for picking (`eSelectOp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectOp { Add, Sub, Set, And, Xor }

/// `EDBM_select_pick` stand-in: apply a pick of `picked` under
/// `sel_op`, making it active when selected.
pub fn edbm_select_pick(mesh: &mut Mesh, picked: ElemRef, sel_op: SelectOp) -> bool {
    let was = match picked {
        ElemRef::Vert(v) => mesh.verts[v].selected,
        ElemRef::Edge(e) => mesh.edges[e].selected,
        ElemRef::Face(f) => mesh.faces[f].selected,
    };
    if sel_op == SelectOp::Set {
        mesh.deselect_all();
    }
    let target = match sel_op {
        SelectOp::Add | SelectOp::Set => true,
        SelectOp::Sub => false,
        SelectOp::Xor => !was,
        SelectOp::And => was,
    };
    match picked {
        ElemRef::Vert(v) => mesh.verts[v].selected = target,
        ElemRef::Edge(e) => mesh.edges[e].selected = target,
        ElemRef::Face(f) => mesh.faces[f].selected = target,
    }
    if target { mesh.active = Some(picked); }
    mesh.select_mode_flush();
    mesh.notified_select = true;
    true
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub poll: &'static str,
    pub exec: &'static str,
    pub props: &'static str,
}

const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];
const REG_UNDO_CURSOR: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_DEPENDS_ON_CURSOR"];
const POLL_EDITMESH: &str = "ED_operator_editmesh";

/// All operators defined in `editmesh_select.cc`, in file order.
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "MESH_OT_select_similar_region", name: "Select Similar Regions",
        description: "Select similar face regions to the current selection",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_similar_region_exec", props: "" },
    OperatorDef { idname: "MESH_OT_select_mode", name: "Select Mode",
        description: "Change selection mode",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_mode_exec (+invoke)",
        props: "use_extend/use_expand bool hidden skip_save; type enum mesh select mode hidden skip_save; action enum DISABLE|ENABLE|TOGGLE default TOGGLE hidden" },
    OperatorDef { idname: "MESH_OT_select_edge_loop_multi", name: "Multi Select Edge Loops",
        description: "Select loops of connected edges from each selected edge",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_edge_loop_multiselect_exec",
        props: "delimit_edge_loop enum_flag default OUTER_CORNERS|NGONS" },
    OperatorDef { idname: "MESH_OT_select_edge_ring_multi", name: "Multi Select Edge Rings",
        description: "Select rings of connected edges from each selected edge",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_edge_ring_multiselect_exec",
        props: "delimit_edge_ring enum_flag default NGONS" },
    OperatorDef { idname: "MESH_OT_select_boundary_loop_multi", name: "Multi Select Boundary Loops",
        description: "Select entire boundary loop of each selected boundary edge",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_boundary_loop_multiselect_exec",
        props: "extend bool default true; delimit_edge_loop enum_flag default NONE" },
    OperatorDef { idname: "MESH_OT_loop_select", name: "Loop Select",
        description: "Select a loop of connected edges",
        flags: REG_UNDO_CURSOR, poll: "ED_operator_editmesh_region_view3d",
        exec: "edbm_select_loop_exec (+invoke, poll_property)",
        props: "extend/deselect/toggle bool; object_index/edge_index/vert_index/face_index int hidden; delimit_edge_loop default OUTER_CORNERS|NGONS; delimit_face_loop" },
    OperatorDef { idname: "MESH_OT_edgering_select", name: "Edge Ring Select",
        description: "Select an edge ring",
        flags: REG_UNDO_CURSOR, poll: "ED_operator_editmesh_region_view3d",
        exec: "edbm_select_ring_exec (+invoke, poll_property)",
        props: "extend/deselect/toggle bool; indices int hidden; delimit_edge_ring default NGONS; delimit_face_loop" },
    OperatorDef { idname: "MESH_OT_select_all", name: "(De)select All",
        description: "(De)select all vertices, edges or faces",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_all_exec",
        props: "action enum (WM select-all props)" },
    OperatorDef { idname: "MESH_OT_select_interior_faces", name: "Select Interior Faces",
        description: "Select faces where all edges have more than 2 face users",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_faces_select_interior_exec", props: "" },
    OperatorDef { idname: "MESH_OT_select_linked", name: "Select Linked All",
        description: "Select all vertices connected to the current selection",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_linked_exec",
        props: "delimit enum_flag default SEAM" },
    OperatorDef { idname: "MESH_OT_select_linked_pick", name: "Select Linked",
        description: "(De)select all vertices linked to the edge under the mouse cursor",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_linked_pick_exec (+invoke)",
        props: "deselect bool; delimit enum_flag default SEAM; object_index/index int default -1 hidden" },
    OperatorDef { idname: "MESH_OT_select_by_pole_count", name: "Select By Pole Count",
        description: "Select vertices at poles by the number of connected edges. In edge and face mode the geometry connected to the vertices is selected",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_by_pole_count_exec",
        props: "pole_count int default 4 range 0..; type elem-count enum default NOTEQUAL; extend bool; exclude_nonmanifold bool default true" },
    OperatorDef { idname: "MESH_OT_select_face_by_sides", name: "Select Faces by Sides",
        description: "Select vertices or faces by the number of face sides",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_face_by_sides_exec",
        props: "number int default 4 range 3..; type elem-count enum default EQUAL; extend bool default true" },
    OperatorDef { idname: "MESH_OT_select_loose", name: "Select Loose Geometry",
        description: "Select loose geometry based on the selection mode",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_loose_exec",
        props: "extend bool" },
    OperatorDef { idname: "MESH_OT_select_mirror", name: "Select Mirror",
        description: "Select mesh items at mirrored locations",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_mirror_exec",
        props: "axis enum_flag XYZ default X; extend bool" },
    OperatorDef { idname: "MESH_OT_select_more", name: "Select More",
        description: "Select more vertices, edges or faces connected to initial selection",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_more_exec",
        props: "use_face_step bool" },
    OperatorDef { idname: "MESH_OT_select_less", name: "Select Less",
        description: "Deselect vertices, edges or faces at the boundary of each selection region",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_less_exec",
        props: "use_face_step bool" },
    OperatorDef { idname: "MESH_OT_select_nth", name: "Checker Deselect",
        description: "Deselect every Nth element starting from the active vertex, edge or face",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_nth_exec",
        props: "checker interval (skip/offset)" },
    OperatorDef { idname: "MESH_OT_edges_select_sharp", name: "Select Sharp Edges",
        description: "Select all sharp enough edges",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_sharp_edges_exec",
        props: "sharpness angle default 30deg range 0.01..=180deg soft 1..=180deg" },
    OperatorDef { idname: "MESH_OT_faces_select_linked_flat", name: "Select Linked Flat Faces",
        description: "Select linked faces by angle",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_linked_flat_faces_exec",
        props: "sharpness angle default 1deg range 0.01..=180deg soft 1..=180deg" },
    OperatorDef { idname: "MESH_OT_select_non_manifold", name: "Select Non-Manifold",
        description: "Select all non-manifold vertices or edges",
        flags: REG_UNDO, poll: "edbm_vert_or_edge_select_mode_poll",
        exec: "edbm_select_non_manifold_exec",
        props: "extend/use_wire/use_boundary/use_multi_face/use_non_contiguous/use_verts bool all default true" },
    OperatorDef { idname: "MESH_OT_select_random", name: "Select Random",
        description: "Randomly select vertices",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_random_exec",
        props: "WM select-random props (ratio/seed/action)" },
    OperatorDef { idname: "MESH_OT_select_ungrouped", name: "Select Ungrouped",
        description: "Select vertices without a group",
        flags: REG_UNDO, poll: "edbm_select_ungrouped_poll",
        exec: "edbm_select_ungrouped_exec", props: "extend bool" },
    OperatorDef { idname: "MESH_OT_select_axis", name: "Select Axis",
        description: "Select all data in the mesh on a single axis",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_select_axis_exec",
        props: "orientation enum default LOCAL; sign POS|NEG|ALIGN default POS; axis XYZ; threshold float default 0.0001 range 1e-6..=50" },
    OperatorDef { idname: "MESH_OT_region_to_loop", name: "Select Boundary of Selected",
        description: "Select boundary edges around the selected faces",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_region_to_loop_exec", props: "" },
    OperatorDef { idname: "MESH_OT_loop_to_region", name: "Select Loop Inner-Region",
        description: "Select region of faces inside of a selected loop of edges",
        flags: REG_UNDO, poll: POLL_EDITMESH, exec: "edbm_loop_to_region_exec",
        props: "select_bigger bool" },
    OperatorDef { idname: "MESH_OT_select_by_attribute", name: "Select by Attribute",
        description: "Select elements based on the active boolean attribute",
        flags: REG_UNDO, poll: "edbm_select_by_attribute_poll",
        exec: "edbm_select_by_attribute_exec", props: "" },
];

#[cfg(test)]
mod tests {
    use super::*;
    /// 3x3 vert grid, 4 quad faces, edges between neighbours.
    fn grid() -> Mesh {
        let mut mesh = Mesh::default();
        for y in 0..3 {
            for x in 0..3 {
                mesh.verts.push(Vert { co: Vec3([x as f32, y as f32, 0.0]), ..Default::default() });
            }
        }
        let idx = |x: usize, y: usize| y * 3 + x;
        for y in 0..3 {
            for x in 0..3 {
                if x < 2 { mesh.edges.push(Edge { v1: idx(x, y), v2: idx(x + 1, y), ..Default::default() }); }
                if y < 2 { mesh.edges.push(Edge { v1: idx(x, y), v2: idx(x, y + 1), ..Default::default() }); }
            }
        }
        for y in 0..2 {
            for x in 0..2 {
                mesh.faces.push(Face {
                    verts: vec![idx(x, y), idx(x + 1, y), idx(x + 1, y + 1), idx(x, y + 1)],
                    normal: Vec3([0.0, 0.0, 1.0]),
                    ..Default::default()
                });
            }
        }
        mesh
    }
    #[test]
    fn select_all_toggle_and_invert() {
        let mut mesh = grid();
        edbm_select_all_exec(&mut mesh, SelectAllAction::Toggle);
        assert_eq!(mesh.totvertsel(), 9);
        assert_eq!(mesh.totfacesel(), 4);
        edbm_select_all_exec(&mut mesh, SelectAllAction::Toggle);
        assert_eq!(mesh.totvertsel(), 0);
        mesh.verts[0].selected = true;
        edbm_select_all_exec(&mut mesh, SelectAllAction::Invert);
        assert!(!mesh.verts[0].selected && mesh.totvertsel() == 8);
    }
    #[test]
    fn mode_convert_vert_to_face() {
        let mut mesh = grid();
        for v in [0, 1, 4, 3] { mesh.verts[v].selected = true; }
        edbm_selectmode_convert(&mut mesh, SCE_SELECT_VERTEX, SCE_SELECT_FACE);
        assert!(mesh.faces[0].selected && mesh.totfacesel() == 1);
        edbm_selectmode_convert(&mut mesh, SCE_SELECT_FACE, SCE_SELECT_VERTEX);
        assert_eq!(mesh.totvertsel(), 4);
    }
    #[test]
    fn more_less_and_linked() {
        let mut mesh = grid();
        mesh.verts[4].selected = true;
        edbm_select_more_exec(&mut mesh, false);
        assert_eq!(mesh.totvertsel(), 5);
        edbm_select_less_exec(&mut mesh, false);
        assert_eq!(mesh.totvertsel(), 1);
        assert!(mesh.verts[4].selected);
        edbm_select_linked_exec(&mut mesh, DELIM_SEAM);
        assert_eq!(mesh.totvertsel(), 9);
    }
    #[test]
    fn linked_delimit_seam_blocks() {
        let mut mesh = grid();
        // Seam on both edges into vert 1's column crossing.
        for e in mesh.edges.iter_mut() {
            if (e.v1 == 0 && e.v2 == 1) || (e.v1 == 3 && e.v2 == 4) || (e.v1 == 6 && e.v2 == 7) {
                e.seam = true;
            }
        }
        mesh.verts[0].selected = true;
        edbm_select_linked_exec(&mut mesh, DELIM_SEAM);
        assert_eq!(mesh.totvertsel(), 3);
    }
    #[test]
    fn edge_ring_and_boundary_walk() {
        let mesh = grid();
        // Horizontal edge 0-1 is edges[0]; ring = vertical parallels?
        // Ring steps across quads to opposite edge.
        let ring = walk_edge_ring(&mesh, 0);
        assert!(ring.len() >= 2);
        let boundary = walk_boundary_loop(&mesh, 0);
        assert_eq!(boundary.len(), 8);
    }
    #[test]
    fn pole_count_and_sides_and_loose() {
        let mut mesh = grid();
        edbm_select_by_pole_count_exec(&mut mesh, 4, ELEM_COUNT_NOT_EQUAL, false, true);
        // Corners (2 edges) + edge-midpoints (3) = 8, centre has 4.
        assert_eq!(mesh.totvertsel(), 8);
        let mut mesh = grid();
        mesh.selectmode = SCE_SELECT_FACE;
        edbm_select_face_by_sides_exec(&mut mesh, 4, ELEM_COUNT_EQUAL, false);
        assert_eq!(mesh.totfacesel(), 4);
        mesh.verts.push(Vert::default());
        mesh.selectmode = SCE_SELECT_VERTEX;
        edbm_select_loose_exec(&mut mesh, false);
        assert_eq!(mesh.totvertsel(), 1);
    }
    #[test]
    fn region_to_loop_and_loop_to_region() {
        let mut mesh = grid();
        mesh.selectmode = SCE_SELECT_FACE;
        mesh.faces[0].selected = true;
        mesh.flush_from_faces();
        edbm_region_to_loop_exec(&mut mesh);
        assert_eq!(mesh.totedgesel(), 4);
        // Loop = boundary of whole grid: inner region is all faces.
        let mut mesh = grid();
        for ei in walk_boundary_loop(&mesh, 0) { mesh.edges[ei].selected = true; }
        assert_eq!(edbm_loop_to_region_exec(&mut mesh, false), OperatorStatus::Cancelled);
    }
    #[test]
    fn checker_deselect_and_random_deterministic() {
        let mut mesh = grid();
        for v in mesh.verts.iter_mut() { v.selected = true; }
        mesh.active = Some(ElemRef::Vert(0));
        edbm_select_nth_exec(&mut mesh, CheckerIntervalParams::default());
        assert!(mesh.totvertsel() < 9 && mesh.totvertsel() >= 4);
        let mut a = grid();
        let mut b = grid();
        edbm_select_random_exec(&mut a, 0.5, 42, RandomAction::Select);
        edbm_select_random_exec(&mut b, 0.5, 42, RandomAction::Select);
        assert_eq!(a.totvertsel(), b.totvertsel());
    }
    #[test]
    fn non_manifold_boundary_and_axis_and_mirror() {
        let mut mesh = grid();
        mesh.selectmode = SCE_SELECT_EDGE;
        edbm_select_non_manifold_exec(&mut mesh, NonManifoldProps::default());
        assert_eq!(mesh.totedgesel(), 8); // boundary edges
        let mut mesh = grid();
        edbm_select_axis_exec(&mut mesh, 0, SELECT_AXIS_POS, 0.5);
        assert_eq!(mesh.totvertsel(), 6);
        // Mirror across X: grid x in 0..2 has no negative side.
        let mut mesh = grid();
        for v in mesh.verts.iter_mut() { v.co.0[0] -= 1.0; }
        mesh.verts[0].selected = true; // (-1, 0)
        let (mirrored, failed) = edbm_select_mirrored(&mut mesh, 1, false, 0.001);
        assert_eq!((mirrored, failed), (1, 0));
        assert!(mesh.verts[2].selected);
    }
    #[test]
    fn operator_table_complete() {
        assert_eq!(OPERATORS.len(), 27);
        assert!(OPERATORS.iter().all(|o| o.idname.starts_with("MESH_OT_")));
    }
    #[test]
    fn poll_and_pick() {
        let mut mesh = grid();
        mesh.selectmode = SCE_SELECT_FACE;
        assert!(edbm_vert_or_edge_select_mode_poll(Some(&mesh)).is_err());
        mesh.selectmode = SCE_SELECT_VERTEX;
        assert!(edbm_vert_or_edge_select_mode_poll(Some(&mesh)).is_ok());
        edbm_select_pick(&mut mesh, ElemRef::Vert(4), SelectOp::Set);
        assert_eq!(mesh.totvertsel(), 1);
        assert_eq!(mesh.active, Some(ElemRef::Vert(4)));
    }
}
