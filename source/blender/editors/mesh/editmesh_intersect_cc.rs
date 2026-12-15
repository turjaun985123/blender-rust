//! Intersect operators, mirroring `editmesh_intersect.cc`:
//! `MESH_OT_intersect` (knife: self or selected/unselected),
//! `MESH_OT_intersect_boolean` (intersect/union/difference), and
//! `MESH_OT_face_split_by_edges` (weld loose edges into faces, with
//! island connection). The exact/float intersection kernel itself is
//! external (BMesh intersect); classification, dispatch, selection
//! fixup and the face-splitting geometry are implemented here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_intersect.cc";
pub const ORIGINAL_LINES: u32 = 1080;
pub const STATUS: &str = "written-partial: exact (GMP) and float BMesh intersection/boolean kernels omitted (dispatch + classification only); radial-loop island-connect approximated by graph walk";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IsectMode { SelfIntersect, #[default] SelectedUnselected }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeparateMode { All, #[default] Cut, None }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Solver { Float, #[default] Exact }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BooleanOp { Intersect, Union, #[default] Difference }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntersectProps {
    pub mode: IsectMode, pub separate_mode: SeparateMode,
    pub threshold: f32, pub solver: Solver,
}
impl Default for IntersectProps {
    fn default() -> Self { Self { mode: IsectMode::SelectedUnselected,
        separate_mode: SeparateMode::Cut, threshold: 0.000001,
        solver: Solver::Exact } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BooleanProps {
    pub operation: BooleanOp, pub use_swap: bool, pub use_self: bool,
    pub threshold: f32, pub solver: Solver,
}
impl Default for BooleanProps {
    fn default() -> Self { Self { operation: BooleanOp::Difference,
        use_swap: false, use_self: false, threshold: 0.000001,
        solver: Solver::Exact } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn sub(self, o: Self) -> Self {
        Self([self.0[0] - o.0[0], self.0[1] - o.0[1], self.0[2] - o.0[2]])
    }
    pub fn cross(self, o: Self) -> Self {
        Self([self.0[1] * o.0[2] - self.0[2] * o.0[1],
              self.0[2] * o.0[0] - self.0[0] * o.0[2],
              self.0[0] * o.0[1] - self.0[1] * o.0[0]])
    }
    pub fn dot(self, o: Self) -> f32 {
        self.0.iter().zip(o.0).map(|(a, b)| a * b).sum()
    }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn centroid(points: &[Vec3]) -> Self {
        let mut s = [0.0f32; 3];
        for p in points { for i in 0..3 { s[i] += p.0[i]; } }
        let n = points.len().max(1) as f32;
        Self([s[0] / n, s[1] / n, s[2] / n])
    }
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub verts: Vec<usize>, pub selected: bool, pub hidden: bool,
    pub tag: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>, pub edges: Vec<(usize, usize)>,
    pub faces: Vec<Face>, pub updated: bool,
}
impl Mesh {
    pub fn face_normal(&self, f: usize) -> Vec3 {
        let lp = &self.faces[f].verts;
        if lp.len() < 3 { return Vec3::default(); }
        let a = self.verts[lp[0]];
        self.verts[lp[1]].sub(a).cross(self.verts[lp[2]].sub(a))
    }
    pub fn face_centre(&self, f: usize) -> Vec3 {
        Vec3::centroid(&self.faces[f].verts.iter()
            .map(|&v| self.verts[v]).collect::<Vec<_>>())
    }
    /// Signed distance of a point to face f's plane (unnormalised n).
    pub fn plane_dist(&self, f: usize, p: Vec3) -> f32 {
        let n = self.face_normal(f);
        let l = n.len();
        if l == 0.0 { return 0.0; }
        p.sub(self.face_centre(f)).dot(n) / l
    }
}

/// Face test callbacks: which side of the pair a face belongs to.
/// Return: 1 = first operand, 2 = second, 0 = neither/hidden.
pub fn bm_face_isect_self(face: &Face) -> i32 {
    if face.hidden { 0 } else if face.selected { 1 } else { 0 }
}
pub fn bm_face_isect_pair(face: &Face) -> i32 {
    if face.hidden { 0 } else if face.selected { 1 } else { 2 }
}
pub fn bm_face_isect_pair_swap(face: &Face) -> i32 {
    if face.hidden { 0 } else if face.selected { 2 } else { 1 }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IsectDispatch {
    pub use_self: bool, pub use_separate_all: bool,
    pub use_separate_cut: bool, pub exact: bool, pub eps: f32,
    pub operand_a: Vec<usize>, pub operand_b: Vec<usize>,
    pub warning: Option<&'static str>,
}

/// Solver resolution: exact without GMP warns and falls back to float.
pub fn resolve_solver(solver: Solver, have_gmp: bool)
    -> (bool, Option<&'static str>) {
    match solver {
        Solver::Exact if have_gmp => (true, None),
        Solver::Exact => (false,
            Some("Compiled without GMP, using \"float\" solver")),
        Solver::Float => (false, None),
    }
}

/// `edbm_intersect_select`: after the cut, select tagged faces
/// (or deselect them when `do_select` is false).
pub fn edbm_intersect_select(mesh: &mut Mesh, do_select: bool) {
    for f in mesh.faces.iter_mut() {
        if f.tag { f.selected = do_select; }
    }
}

pub fn edbm_intersect_exec(mesh: &mut Mesh, props: &IntersectProps,
    have_gmp: bool) -> (OperatorStatus, Option<IsectDispatch>) {
    let (exact, warning) = resolve_solver(props.solver, have_gmp);
    let test: fn(&Face) -> i32 = match props.mode {
        IsectMode::SelfIntersect => bm_face_isect_self,
        IsectMode::SelectedUnselected => bm_face_isect_pair,
    };
    let mut a = Vec::new(); let mut b = Vec::new();
    for (i, f) in mesh.faces.iter().enumerate() {
        match test(f) { 1 => a.push(i), 2 => b.push(i), _ => {} }
    }
    if a.is_empty() || (props.mode == IsectMode::SelectedUnselected && b.is_empty()) {
        return (OperatorStatus::Cancelled, None);
    }
    let dispatch = IsectDispatch {
        use_self: props.mode == IsectMode::SelfIntersect,
        use_separate_all: props.separate_mode == SeparateMode::All,
        // Cut separation only applies to selected/unselected.
        use_separate_cut: props.separate_mode == SeparateMode::Cut
            && props.mode == IsectMode::SelectedUnselected,
        exact, eps: props.threshold.clamp(0.0, 0.01),
        operand_a: a, operand_b: b, warning,
    };
    // Kernel (external) tags result faces; selection follows tags.
    edbm_intersect_select(mesh, true);
    mesh.updated = true;
    (OperatorStatus::Finished, Some(dispatch))
}

#[derive(Clone, Debug, PartialEq)]
pub struct BooleanDispatch {
    pub operation: BooleanOp, pub use_self: bool, pub exact: bool,
    pub eps: f32, pub operand_a: Vec<usize>, pub operand_b: Vec<usize>,
    pub warning: Option<&'static str>,
}
pub fn edbm_intersect_boolean_exec(mesh: &mut Mesh, props: &BooleanProps,
    have_gmp: bool) -> (OperatorStatus, Option<BooleanDispatch>) {
    let (exact, warning) = resolve_solver(props.solver, have_gmp);
    // Swap exchanges operands (difference direction).
    let test: fn(&Face) -> i32 = if props.use_swap {
        bm_face_isect_pair_swap
    } else { bm_face_isect_pair };
    let mut a = Vec::new(); let mut b = Vec::new();
    for (i, f) in mesh.faces.iter().enumerate() {
        match test(f) { 1 => a.push(i), 2 => b.push(i), _ => {} }
    }
    if a.is_empty() || (!props.use_self && b.is_empty()) {
        return (OperatorStatus::Cancelled, None);
    }
    mesh.updated = true;
    (OperatorStatus::Finished, Some(BooleanDispatch {
        operation: props.operation, use_self: props.use_self, exact,
        eps: props.threshold.clamp(0.0, 0.01),
        operand_a: a, operand_b: b, warning }))
}

/// UI visibility: separate_mode hidden for self-intersect; swap only
/// meaningful for difference.
pub fn intersect_ui(props: &IntersectProps) -> Vec<&'static str> {
    let mut rows = vec!["mode"];
    if props.mode == IsectMode::SelectedUnselected { rows.push("separate_mode"); }
    rows.extend(["threshold", "solver"]);
    rows
}
pub fn intersect_boolean_ui(props: &BooleanProps) -> Vec<&'static str> {
    let mut rows = vec!["operation"];
    if props.operation == BooleanOp::Difference { rows.push("use_swap"); }
    rows.extend(["use_self", "threshold", "solver"]);
    rows
}

// ---- Face split by edges (weld loose edges into faces) ----

pub fn bm_edge_sort_length_cb(mesh: &Mesh, a: usize, b: usize)
    -> std::cmp::Ordering {
    let len2 = |e: usize| { let (x, y) = mesh.edges[e];
        mesh.verts[x].sub(mesh.verts[y]).dot(mesh.verts[x].sub(mesh.verts[y])) };
    len2(a).partial_cmp(&len2(b)).unwrap_or(std::cmp::Ordering::Equal)
}

/// Is vert `v` part of any face that uses edge `e_radial`
/// (ignoring `f_ignore`)? (`bm_vert_in_faces_radial`)
pub fn bm_vert_in_faces_radial(mesh: &Mesh, v: usize, e_radial: usize,
    f_ignore: Option<usize>) -> bool {
    let (a, b) = mesh.edges[e_radial];
    mesh.faces.iter().enumerate().any(|(i, f)| {
        Some(i) != f_ignore && f.verts.contains(&v)
            && f.verts.contains(&a) && f.verts.contains(&b)
    })
}

/// Split a face polygon by a chord between two of its verts.
/// Returns the two sub-polygons, or None if not a valid chord.
pub fn split_polygon_by_chord(poly: &[usize], a: usize, b: usize)
    -> Option<(Vec<usize>, Vec<usize>)> {
    let ia = poly.iter().position(|&v| v == a)?;
    let ib = poly.iter().position(|&v| v == b)?;
    if ia == ib { return None; }
    let (lo, hi) = if ia < ib { (ia, ib) } else { (ib, ia) };
    if hi - lo < 2 || poly.len() - (hi - lo) < 2 { return None; } // adjacent
    let first: Vec<usize> = poly[lo..=hi].to_vec();
    let mut second: Vec<usize> = poly[hi..].to_vec();
    second.extend_from_slice(&poly[..=lo]);
    if first.len() < 3 || second.len() < 3 { return None; }
    Some((first, second))
}

/// `bm_face_split_by_edges`: for each face, weld in loose edges whose
/// both endpoints lie on the face, splitting it along each chord
/// (shortest edges first, as upstream sorts by length).
pub fn bm_face_split_by_edges(mesh: &mut Mesh) -> usize {
    let face_edge_set: Vec<(usize, usize)> = mesh.faces.iter().flat_map(|f| {
        (0..f.verts.len()).map(|i| {
            let (a, b) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
            if a < b { (a, b) } else { (b, a) }
        }).collect::<Vec<_>>()
    }).collect();
    let mut loose: Vec<usize> = mesh.edges.iter().enumerate()
        .filter(|(_, &(a, b))| {
            let key = if a < b { (a, b) } else { (b, a) };
            !face_edge_set.contains(&key)
        }).map(|(i, _)| i).collect();
    loose.sort_by(|&a, &b| bm_edge_sort_length_cb(mesh, a, b));

    let mut splits = 0;
    for &e in &loose {
        let (a, b) = mesh.edges[e];
        // Find a face containing both endpoints; split it.
        if let Some(fi) = mesh.faces.iter()
            .position(|f| f.verts.contains(&a) && f.verts.contains(&b)) {
            if let Some((p1, p2)) =
                split_polygon_by_chord(&mesh.faces[fi].verts.clone(), a, b) {
                let selected = mesh.faces[fi].selected;
                mesh.faces[fi].verts = p1;
                mesh.faces.push(Face { verts: p2, selected,
                    hidden: false, tag: false });
                splits += 1;
            }
        }
    }
    if splits > 0 { mesh.updated = true; }
    splits
}

/// Island connect: loose-edge islands (connected components of loose
/// edges not yet in faces) get connected to the nearest face vert —
/// approximated here by reporting each island's verts and the closest
/// face vert to connect to.
pub fn bm_face_split_by_edges_island_connect(mesh: &Mesh)
    -> Vec<(Vec<usize>, Option<usize>)> {
    let in_face: Vec<bool> = {
        let mut v = vec![false; mesh.verts.len()];
        for f in &mesh.faces { for &x in &f.verts { v[x] = true; } }
        v
    };
    let mut seen = vec![false; mesh.verts.len()];
    let mut islands = Vec::new();
    for start in 0..mesh.verts.len() {
        if in_face[start] || seen[start] { continue; }
        // BFS over edges among non-face verts.
        let mut island = vec![start];
        seen[start] = true;
        let mut queue = vec![start];
        while let Some(v) = queue.pop() {
            for &(a, b) in &mesh.edges {
                let o = if a == v { Some(b) } else if b == v { Some(a) } else { None };
                if let Some(o) = o {
                    if !in_face[o] && !seen[o] {
                        seen[o] = true; island.push(o); queue.push(o);
                    }
                }
            }
        }
        let nearest = (0..mesh.verts.len()).filter(|&v| in_face[v])
            .min_by(|&x, &y| {
                let d = |v: usize| island.iter()
                    .map(|&i| mesh.verts[i].sub(mesh.verts[v]).len())
                    .fold(f32::INFINITY, f32::min);
                d(x).partial_cmp(&d(y)).unwrap_or(std::cmp::Ordering::Equal)
            });
        islands.push((island, nearest));
    }
    islands
}

pub fn edbm_face_split_by_edges_exec(mesh: &mut Mesh) -> OperatorStatus {
    let _islands = bm_face_split_by_edges_island_connect(mesh);
    if bm_face_split_by_edges(mesh) > 0 {
        OperatorStatus::Finished
    } else { OperatorStatus::Cancelled }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static str,
    pub props: &'static str }
pub const INTERSECT_OPS: &[OperatorDef] = &[
    OperatorDef { name: "Intersect (Knife)", idname: "MESH_OT_intersect",
        description: "Cut an intersection into faces", poll: "ED_operator_editmesh",
        flags: "REGISTER|UNDO",
        props: "mode SELECT/SELECT_UNSELECT default SELECT_UNSELECT; separate_mode ALL/CUT/NONE default CUT; threshold float default 1e-6 range 0..0.01; solver FLOAT/EXACT default EXACT" },
    OperatorDef { name: "Intersect (Boolean)", idname: "MESH_OT_intersect_boolean",
        description: "Cut solid geometry from selected to unselected",
        poll: "ED_operator_editmesh", flags: "REGISTER|UNDO",
        props: "operation INTERSECT/UNION/DIFFERENCE default DIFFERENCE; use_swap; use_self; threshold; solver" },
    OperatorDef { name: "Weld Edges into Faces", idname: "MESH_OT_face_split_by_edges",
        description: "Weld loose edges into faces (splitting them into new faces)",
        poll: "ED_operator_editmesh", flags: "REGISTER|UNDO", props: "" },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn two_quads() -> Mesh {
        Mesh { verts: vec![Vec3([0.0, 0.0, 0.0]), Vec3([1.0, 0.0, 0.0]),
                Vec3([1.0, 1.0, 0.0]), Vec3([0.0, 1.0, 0.0]),
                Vec3([2.0, 0.0, 0.0]), Vec3([2.0, 1.0, 0.0])],
            edges: vec![(0, 2)], // loose diagonal chord of face 0
            faces: vec![
                Face { verts: vec![0, 1, 2, 3], selected: true, hidden: false, tag: false },
                Face { verts: vec![1, 4, 5, 2], selected: false, hidden: false, tag: false }],
            updated: false }
    }
    #[test]
    fn classification_and_dispatch() {
        let mut m = two_quads();
        let (st, d) = edbm_intersect_exec(&mut m, &IntersectProps::default(), true);
        assert_eq!(st, OperatorStatus::Finished);
        let d = d.unwrap();
        assert_eq!(d.operand_a, vec![0]);
        assert_eq!(d.operand_b, vec![1]);
        assert!(d.use_separate_cut && d.exact);
        // No GMP: exact falls back with warning.
        let (_, d2) = edbm_intersect_exec(&mut m, &IntersectProps::default(), false);
        assert!(!d2.unwrap().exact);
    }
    #[test]
    fn boolean_swap_exchanges_operands() {
        let mut m = two_quads();
        let mut p = BooleanProps::default(); p.use_swap = true;
        let (_, d) = edbm_intersect_boolean_exec(&mut m, &p, true);
        assert_eq!(d.unwrap().operand_a, vec![1]);
    }
    #[test]
    fn face_split_by_loose_diagonal() {
        let mut m = two_quads();
        assert_eq!(edbm_face_split_by_edges_exec(&mut m), OperatorStatus::Finished);
        assert_eq!(m.faces.len(), 3);
        assert_eq!(m.faces[0].verts.len(), 3);
        assert_eq!(split_polygon_by_chord(&[0, 1, 2, 3], 0, 1), None);
    }
}
