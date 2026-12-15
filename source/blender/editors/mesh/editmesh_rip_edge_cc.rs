//! Extend Vertices operator (`MESH_OT_rip_edge`).
//! Mirrors `editmesh_rip_edge.cc`: based on mouse cursor position,
//! split each selected vertex along its closest edge, duplicating the
//! vertex so it can be grabbed/extended away from the mesh.
//!
//! Edge choice per vertex (`USE_TRICKY_EXTEND`): if exactly one
//! incident non-hidden edge is selected, split along that one; if
//! more than one is selected, do nothing for that vertex; if none is
//! selected, pick the incident edge whose world-space direction makes
//! the smallest angle with the direction from the vertex toward the
//! mouse ray. New vertices are tagged so they are not split again.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_rip_edge.cc";
pub const ORIGINAL_LINES: u32 = 256;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn add(self, o: Self) -> Self { Self([self.0[0] + o.0[0], self.0[1] + o.0[1], self.0[2] + o.0[2]]) }
    pub fn sub(self, o: Self) -> Self { Self([self.0[0] - o.0[0], self.0[1] - o.0[1], self.0[2] - o.0[2]]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0] * s, self.0[1] * s, self.0[2] * s]) }
    pub fn dot(self, o: Self) -> f32 { self.0.iter().zip(o.0).map(|(a, b)| a * b).sum() }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0 / l) } else { self }
    }
}

/// Row-major 4x4 object-to-world matrix stand-in.
#[derive(Clone, Copy, Debug)]
pub struct Mat4(pub [[f32; 4]; 4]);
impl Mat4 {
    pub const IDENTITY: Self = Self([
        [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
    ]);
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let m = &self.0;
        Vec3([
            m[0][0] * p.0[0] + m[0][1] * p.0[1] + m[0][2] * p.0[2] + m[0][3],
            m[1][0] * p.0[0] + m[1][1] * p.0[1] + m[1][2] * p.0[2] + m[1][3],
            m[2][0] * p.0[0] + m[2][1] * p.0[1] + m[2][2] * p.0[2] + m[2][3],
        ])
    }
}

/// `closest_to_line_v3`: closest point on the infinite line a..b to p.
pub fn closest_to_line(p: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    let ab = b.sub(a);
    let denom = ab.dot(ab);
    if denom == 0.0 { return a; }
    a.add(ab.scale(p.sub(a).dot(ab) / denom))
}

/// `angle_normalized_v3v3`.
pub fn angle_normalized(a: Vec3, b: Vec3) -> f32 { a.dot(b).clamp(-1.0, 1.0).acos() }

/// `project_plane_normalized_v3_v3v3`: project `v` onto the plane
/// through the origin with unit normal `n`.
pub fn project_plane_normalized(v: Vec3, n: Vec3) -> Vec3 { v.sub(n.scale(v.dot(n))) }

/// One loop of an edge, reduced to what the UV-sync fixup needs: this
/// loop's UV selection, the neighbouring loop-edge's UV selection, and
/// whether that neighbour is the loop's `next` (vs `prev`) edge.
#[derive(Clone, Copy, Debug, Default)]
pub struct LoopUv {
    pub uv_selected: bool,
    pub neighbour_uv_selected: bool,
    pub neighbour_is_next: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vert {
    pub co: Vec3,
    pub selected: bool,
    pub tag: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub v1: usize,
    pub v2: usize,
    pub selected: bool,
    pub hidden: bool,
    pub loops: Vec<LoopUv>,
}
impl Edge {
    pub fn other_vert(&self, v: usize) -> usize { if self.v1 == v { self.v2 } else { self.v1 } }
    pub fn has_vert(&self, v: usize) -> bool { self.v1 == v || self.v2 == v }
}

#[derive(Clone, Debug)]
pub struct EditObject {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub object_to_world: Mat4,
    pub uv_select_sync_valid: bool,
    /// Records of the post-change update: selection history cleared,
    /// select mode flushed, `EDBM_update` with these params.
    pub select_history_cleared: bool,
    pub select_mode_flushed: bool,
    pub updated: bool,
    pub calc_looptris: bool,
    pub calc_normals: bool,
    pub is_destructive: bool,
}
impl Default for EditObject {
    fn default() -> Self {
        Self {
            verts: Vec::new(), edges: Vec::new(), object_to_world: Mat4::IDENTITY,
            uv_select_sync_valid: false, select_history_cleared: false,
            select_mode_flushed: false, updated: false, calc_looptris: false,
            calc_normals: false, is_destructive: false,
        }
    }
}
impl EditObject {
    pub fn totvertsel(&self) -> usize { self.verts.iter().filter(|v| v.selected).count() }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RipEdgeProps {
    /// World-space ray origin (hidden, skip-save).
    pub location: Vec3,
    /// World-space ray direction (hidden, skip-save).
    pub direction: Vec3,
}

/// Choose the edge to split for vertex `v`, or `None` to leave it.
/// Implements the `USE_TRICKY_EXTEND` selection shortcut, then the
/// smallest-angle-to-mouse-ray search.
pub fn choose_edge(ob: &EditObject, v: usize, ray_loc: Vec3, ray_dir: Vec3) -> Option<usize> {
    let incident: Vec<usize> = ob.edges.iter().enumerate()
        .filter(|(_, e)| e.has_vert(v) && !e.hidden)
        .map(|(i, _)| i).collect();
    let selected: Vec<usize> = incident.iter().copied()
        .filter(|&i| ob.edges[i].selected).collect();
    match selected.len() {
        1 => return Some(selected[0]),
        0 => {}
        _ => return None, // selection not 0 or 1: do nothing
    }
    let v_world = ob.object_to_world.transform_point(ob.verts[v].co);
    let projected = closest_to_line(v_world, ray_loc, ray_loc.add(ray_dir));
    let v_ray_dir = projected.sub(v_world).normalized();
    let mut best: Option<usize> = None;
    let mut angle_best = f32::MAX;
    for i in incident {
        let other = ob.edges[i].other_vert(v);
        let other_world = ob.object_to_world.transform_point(ob.verts[other].co);
        let edge_dir = other_world.sub(v_world).normalized();
        let angle = angle_normalized(v_ray_dir, edge_dir);
        if angle < angle_best {
            angle_best = angle;
            best = Some(i);
        }
    }
    best
}

/// Transfer UV selection from the new loops back to the existing ones
/// (upstream: with UV sync select, the existing loops hold the
/// selection and the new ones should). Mutates loop flags in place.
pub fn transfer_uv_selection(loops: &mut [LoopUv]) {
    for l in loops.iter_mut() {
        // Whether the neighbour is `next` or `prev`, upstream clears
        // the neighbour's UV selection if set and selects this loop.
        if l.neighbour_uv_selected {
            l.neighbour_uv_selected = false;
            l.uv_selected = true;
        }
    }
}

/// `BM_edge_split(bm, e_best, v, &e_new, 0.0)` stand-in: duplicate `v`
/// at the same position, rewire `e_best` onto the duplicate, and add
/// the new edge joining original and duplicate. Returns
/// `(v_new, e_new)`.
pub fn edge_split_at_vert(ob: &mut EditObject, e_best: usize, v: usize) -> (usize, usize) {
    let v_new = ob.verts.len();
    let mut dup = ob.verts[v];
    dup.selected = false;
    dup.tag = false;
    ob.verts.push(dup);
    if ob.edges[e_best].v1 == v { ob.edges[e_best].v1 = v_new; } else { ob.edges[e_best].v2 = v_new; }
    let e_new = ob.edges.len();
    ob.edges.push(Edge { v1: v, v2: v_new, selected: false, hidden: false, loops: Vec::new() });
    (v_new, e_new)
}

/// `edbm_rip_edge_exec`. Always finishes upstream, even with no
/// selected vertices.
pub fn edbm_rip_edge_exec(objects: &mut [EditObject], props: RipEdgeProps) -> OperatorStatus {
    let ray_loc = props.location;
    let ray_dir = props.direction.normalized();
    for ob in objects.iter_mut() {
        if ob.totvertsel() == 0 { continue; }
        for v in ob.verts.iter_mut() { v.tag = false; }
        let mut changed = false;
        // Index loop: splitting appends verts, which are tagged and
        // therefore skipped, exactly as upstream iteration sees them.
        let mut vi = 0;
        while vi < ob.verts.len() {
            let v = vi;
            vi += 1;
            if !ob.verts[v].selected || ob.verts[v].tag { continue; }
            let Some(e_best) = choose_edge(ob, v, ray_loc, ray_dir) else { continue };
            let e_select = ob.edges[e_best].selected;
            let (v_new, e_new) = edge_split_at_vert(ob, e_best, v);
            ob.verts[v].selected = false;
            ob.edges[e_new].selected = false;
            ob.verts[v_new].selected = true;
            if e_select { ob.edges[e_best].selected = true; }
            ob.verts[v_new].tag = true; // prevent further splitting
            if ob.uv_select_sync_valid && !ob.edges[e_best].loops.is_empty() {
                let mut loops = std::mem::take(&mut ob.edges[e_best].loops);
                transfer_uv_selection(&mut loops);
                ob.edges[e_best].loops = loops;
            }
            changed = true;
        }
        if changed {
            ob.select_history_cleared = true;
            ob.select_mode_flushed = true;
            ob.calc_looptris = true;
            ob.calc_normals = false;
            ob.is_destructive = true;
            ob.updated = true;
        }
    }
    OperatorStatus::Finished
}

/// `edbm_rip_edge_invoke`: turn the mouse position into a world ray
/// (`ED_view3d_win_to_ray`, supplied by the caller), project the ray
/// start onto the plane normal to the ray to avoid precision issues
/// in orthographic views, store both in the properties, then exec.
pub fn edbm_rip_edge_invoke(
    objects: &mut [EditObject],
    props: &mut RipEdgeProps,
    mval: [f32; 2],
    win_to_ray: impl Fn([f32; 2]) -> (Vec3, Vec3),
) -> OperatorStatus {
    let (ray_start, ray_dir) = win_to_ray(mval);
    let ray_dir = ray_dir.normalized();
    props.location = project_plane_normalized(ray_start, ray_dir);
    props.direction = ray_dir;
    edbm_rip_edge_exec(objects, *props)
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub poll: &'static str,
    pub invoke: &'static str,
    pub exec: &'static str,
    pub props: &'static [(&'static str, &'static str, &'static str, &'static str)],
}

/// `MESH_OT_rip_edge`.
pub const MESH_OT_RIP_EDGE: OperatorDef = OperatorDef {
    idname: "MESH_OT_rip_edge",
    name: "Extend Vertices",
    description: "Extend vertices along the edge closest to the cursor",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_DEPENDS_ON_CURSOR"],
    poll: "EDBM_view3d_poll",
    invoke: "edbm_rip_edge_invoke",
    exec: "edbm_rip_edge_exec",
    props: &[
        ("location", "Location", "World-space ray origin for extending vertices",
         "float[3] PROP_XYZ, hidden, skip_save, soft -1..=1"),
        ("direction", "Direction", "World-space direction vector for extending vertices",
         "float[3] PROP_XYZ, hidden, skip_save, soft -1..=1"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn vert(x: f32, y: f32, selected: bool) -> Vert {
        Vert { co: Vec3([x, y, 0.0]), selected, tag: false }
    }
    fn edge(v1: usize, v2: usize, selected: bool) -> Edge {
        Edge { v1, v2, selected, hidden: false, loops: Vec::new() }
    }
    /// Corner vertex 0 with edges along +X (e0) and +Y (e1).
    fn corner() -> EditObject {
        EditObject {
            verts: vec![vert(0.0, 0.0, true), vert(1.0, 0.0, false), vert(0.0, 1.0, false)],
            edges: vec![edge(0, 1, false), edge(0, 2, false)],
            ..Default::default()
        }
    }
    #[test]
    fn angle_picks_edge_toward_cursor() {
        // Ray passing near (2, 0.1): direction from origin is ~+X.
        let ob = corner();
        let picked = choose_edge(&ob, 0, Vec3([2.0, 0.1, 5.0]), Vec3([0.0, 0.0, -1.0]));
        assert_eq!(picked, Some(0));
        let picked = choose_edge(&ob, 0, Vec3([0.1, 2.0, 5.0]), Vec3([0.0, 0.0, -1.0]));
        assert_eq!(picked, Some(1));
    }
    #[test]
    fn tricky_extend_selection_rules() {
        let mut ob = corner();
        ob.edges[1].selected = true;
        // One selected edge wins regardless of cursor.
        assert_eq!(choose_edge(&ob, 0, Vec3([2.0, 0.0, 5.0]), Vec3([0.0, 0.0, -1.0])), Some(1));
        ob.edges[0].selected = true;
        // Two selected: do nothing.
        assert_eq!(choose_edge(&ob, 0, Vec3([2.0, 0.0, 5.0]), Vec3([0.0, 0.0, -1.0])), None);
    }
    #[test]
    fn exec_splits_tags_and_reselects() {
        let mut objects = vec![corner()];
        objects[0].edges[0].selected = true;
        let props = RipEdgeProps { location: Vec3([2.0, 0.0, 5.0]), direction: Vec3([0.0, 0.0, -1.0]) };
        assert_eq!(edbm_rip_edge_exec(&mut objects, props), OperatorStatus::Finished);
        let ob = &objects[0];
        assert_eq!(ob.verts.len(), 4);
        assert!(!ob.verts[0].selected && ob.verts[3].selected && ob.verts[3].tag);
        assert!(ob.edges[0].selected && ob.edges[0].has_vert(3));
        assert!(!ob.edges[2].selected && ob.edges[2].has_vert(0) && ob.edges[2].has_vert(3));
        assert!(ob.updated && ob.is_destructive && ob.calc_looptris && !ob.calc_normals);
    }
    #[test]
    fn no_selection_is_noop_but_finished() {
        let mut objects = vec![corner()];
        objects[0].verts[0].selected = false;
        assert_eq!(edbm_rip_edge_exec(&mut objects, RipEdgeProps::default()), OperatorStatus::Finished);
        assert_eq!(objects[0].verts.len(), 3);
        assert!(!objects[0].updated);
    }
    #[test]
    fn invoke_projects_ray_start() {
        let mut objects = vec![corner()];
        let mut props = RipEdgeProps::default();
        edbm_rip_edge_invoke(&mut objects, &mut props, [10.0, 20.0],
            |_| (Vec3([1.0, 2.0, 100.0]), Vec3([0.0, 0.0, -2.0])));
        assert_eq!(props.location, Vec3([1.0, 2.0, 0.0]));
        assert_eq!(props.direction, Vec3([0.0, 0.0, -1.0]));
    }
    #[test]
    fn uv_transfer_moves_selection_to_existing_loop() {
        let mut loops = [LoopUv { uv_selected: false, neighbour_uv_selected: true, neighbour_is_next: true },
                         LoopUv { uv_selected: true, neighbour_uv_selected: false, neighbour_is_next: false }];
        transfer_uv_selection(&mut loops);
        assert!(loops[0].uv_selected && !loops[0].neighbour_uv_selected);
        assert!(loops[1].uv_selected);
    }
}
