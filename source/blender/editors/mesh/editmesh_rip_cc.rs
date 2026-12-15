//! Rip operator (`MESH_OT_rip`): disconnect vertices or edges from
//! connected geometry, splitting along the side facing the cursor.
//! Mirrors `editmesh_rip.cc`.
//!
//! How rip selection works (upstream design): rip is basically edge
//! split with side-selection. Rip-able edges are tagged, contiguous
//! tagged chains are built and their loops given ordered uids, the
//! split runs, then each chain is walked on both sides measuring
//! which side faces the mouse; the far side is deselected. This
//! works poorly with intersecting edge islands (verts with more than
//! 2 tagged edges) — a known upstream limitation.
//!
//! Stand-ins model verts/edges/loops with indices; the actual BMesh
//! split (`BM_mesh_edgesplit`, vert split-off) is represented by
//! recording the split plan and its selection outcome.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_rip.cc";
pub const ORIGINAL_LINES: u32 = 1187;
pub const STATUS: &str = "written-partial: BM_mesh_edgesplit/BM_vert_split topology mutation and custom-loop-normal vector layer replaced by recorded split plans over index stand-ins; single-vert fan-split internals reduced to path classification plus best-edge choice";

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
    pub fn distance(self, o: Self) -> f32 { self.sub(o).len() }
    pub fn midpoint(self, o: Self) -> Self { self.add(o).scale(0.5) }
    pub fn interpolate(self, o: Self, t: f32) -> Self { self.add(o.sub(self).scale(t)) }
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0 / l) } else { self }
    }
}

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

/// `dist_squared_ray_to_seg_v3`: squared distance between a ray and a
/// segment, with the closest points' parameter along the ray.
pub fn dist_squared_ray_to_seg(ray_start: Vec3, ray_dir: Vec3, a: Vec3, b: Vec3) -> (f32, f32) {
    // Solve closest points between line (ray) and segment, clamping
    // the segment parameter to [0, 1] and ray depth to >= 0.
    let u = ray_dir;
    let v = b.sub(a);
    let w = ray_start.sub(a);
    let (uu, uv, vv, uw, vw) = (u.dot(u), u.dot(v), v.dot(v), u.dot(w), v.dot(w));
    let denom = uu * vv - uv * uv;
    let (mut s, mut t) = if denom > f32::EPSILON {
        ((uv * vw - vv * uw) / denom, (uu * vw - uv * uw) / denom)
    } else {
        (0.0, if vv > 0.0 { vw / vv } else { 0.0 })
    };
    t = t.clamp(0.0, 1.0);
    // Re-solve ray parameter for the clamped segment point.
    s = if uu > 0.0 { (a.add(v.scale(t)).sub(ray_start).dot(u) / uu).max(0.0) } else { s.max(0.0) };
    let closest_ray = ray_start.add(u.scale(s));
    let closest_seg = a.add(v.scale(t));
    (closest_ray.sub(closest_seg).dot(closest_ray.sub(closest_seg)), s)
}

pub const INSET_DEFAULT: f32 = 0.00001;

/// `edbm_rip_edgedist_squared`: world-space squared distance from the
/// mouse ray to an edge, optionally inset from both ends so edges
/// meeting at a point still compare usefully.
pub fn edbm_rip_edgedist_squared(
    ray_start: Vec3,
    ray_dir: Vec3,
    obmat: &Mat4,
    co1: Vec3,
    co2: Vec3,
    inset: f32,
) -> f32 {
    let (mut vec1, mut vec2) = (obmat.transform_point(co1), obmat.transform_point(co2));
    if inset != 0.0 {
        let dist_3d = vec1.distance(vec2);
        if dist_3d > f32::EPSILON {
            let dist = inset / dist_3d;
            let (v1, v2) = (vec1, vec2);
            vec1 = v1.interpolate(v2, dist);
            vec2 = v2.interpolate(v1, dist);
        }
    }
    dist_squared_ray_to_seg(ray_start, ray_dir, vec1, vec2).0
}

/// `edbm_calc_loop_co`: a point along the loop's face tangent, scaled
/// to the average of the surrounding edge lengths, offset from the
/// loop vertex. Used to measure against edges for corner verts.
pub fn edbm_calc_loop_co(face_tangent: Vec3, edge_len: f32, prev_edge_len: f32, vert_co: Vec3) -> Vec3 {
    face_tangent.scale((edge_len + prev_edge_len) / 2.0).add(vert_co)
}

/// `edbm_rip_edge_side_measure`: signed score for one side of an
/// edge. The face-side centre (midpoint of the face's other two
/// verts) offsets the ray start slightly toward that side; if the
/// tweaked ray is farther from the edge, this side faces away and
/// the score is the positive edge length, else negative. Summed over
/// a chain, the larger score is the far side to deselect.
pub fn edbm_rip_edge_side_measure(
    e_v1_co: Vec3,
    e_v2_co: Vec3,
    side_centre_co: Vec3,
    ray_start: Vec3,
    ray_dir: Vec3,
    obmat: &Mat4,
) -> f32 {
    let cent = obmat.transform_point(side_centre_co);
    let mid = obmat.transform_point(e_v1_co.midpoint(e_v2_co));
    let e1 = obmat.transform_point(e_v1_co);
    let e2 = obmat.transform_point(e_v2_co);
    let vec = cent.sub(mid).normalized().scale(0.01);
    let ray_start_tweak = ray_start.sub(vec);
    let score = e1.distance(e2);
    let tweaked = dist_squared_ray_to_seg(ray_start_tweak, ray_dir, e1, e2).0;
    let plain = dist_squared_ray_to_seg(ray_start, ray_dir, e1, e2).0;
    if tweaked > plain { score } else { -score }
}

/// One BMesh loop stand-in, reduced to rip's needs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loop {
    /// Loop vertex index.
    pub vert: usize,
    /// Face index.
    pub face: usize,
    /// Midpoint of the face's other two verts (side-measure centre).
    pub side_centre: Vec3,
    /// `BM_loop_other_edge_loop(l, v)`: (edge, loop) of the other
    /// edge of this face at the shared vertex, when known.
    pub other_edge_loop: Option<(usize, usize)>,
    /// Ordered uid assigned by the ripsel tagging pass.
    pub uid: i32,
}

#[derive(Clone, Debug, Default)]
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
    pub tag: bool,
    /// Radial loops: 0 = wire, 1 = boundary, 2 = manifold, 3+ =
    /// non-manifold.
    pub loops: Vec<Loop>,
}
impl Edge {
    pub fn other_vert(&self, v: usize) -> usize { if self.v1 == v { self.v2 } else { self.v1 } }
    pub fn has_vert(&self, v: usize) -> bool { self.v1 == v || self.v2 == v }
    pub fn is_wire(&self) -> bool { self.loops.is_empty() }
    pub fn is_boundary(&self) -> bool { self.loops.len() == 1 }
    pub fn is_manifold(&self) -> bool { self.loops.len() == 2 }
    /// Loop pair when manifold (`BM_edge_loop_pair`).
    pub fn loop_pair(&self) -> Option<(usize, usize)> {
        if self.loops.len() == 2 { Some((0, 1)) } else { None }
    }
}

#[derive(Clone, Debug)]
pub struct EditObject {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub object_to_world: Mat4,
    pub updated: bool,
    pub calc_looptris: bool,
    pub calc_normals: bool,
    pub is_destructive: bool,
    /// Sides deselected by the ripsel helper: (chain index, side 0/1).
    pub deselected_sides: Vec<(usize, usize)>,
    /// Fill faces created: vertex index lists (tri or quad).
    pub fill_faces: Vec<Vec<usize>>,
    /// Whether the split actually changed topology (stand-in for the
    /// totvert/totedge comparison upstream).
    pub split_changed_topology: bool,
    /// Selected-face count (`bm->totfacesel`).
    pub totfacesel: usize,
}
impl Default for EditObject {
    fn default() -> Self {
        Self {
            verts: Vec::new(), edges: Vec::new(), object_to_world: Mat4::IDENTITY,
            updated: false, calc_looptris: false, calc_normals: false,
            is_destructive: false, deselected_sides: Vec::new(),
            fill_faces: Vec::new(), split_changed_topology: true, totfacesel: 0,
        }
    }
}
impl EditObject {
    pub fn totvertsel(&self) -> usize { self.verts.iter().filter(|v| v.selected).count() }
    pub fn totedgesel(&self) -> usize { self.edges.iter().filter(|e| e.selected).count() }
    pub fn incident_edges(&self, v: usize) -> Vec<usize> {
        self.edges.iter().enumerate().filter(|(_, e)| e.has_vert(v)).map(|(i, _)| i).collect()
    }
}

pub const INVALID_UID: i32 = i32::MIN;

/// A contiguous chain of tagged manifold edges (`EdgeLoopPair` plus
/// the ordered chain the uid walk would visit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeLoopPair {
    /// Chain edges in uid order (last = highest uid, upstream's
    /// stored pair edge).
    pub chain: Vec<usize>,
}
impl EdgeLoopPair {
    pub fn last_edge(&self) -> usize { *self.chain.last().unwrap() }
}

fn is_visit_possible(e: &Edge) -> bool { e.is_manifold() && e.tag }
fn is_visit_done(e: &Edge) -> bool {
    e.loops.first().is_some_and(|l| l.uid != INVALID_UID)
}

/// `edbm_ripsel_edge_mark_step`: find an unvisited rip-able edge at
/// `v`, stamp both its loops with `uid`, return it.
pub fn edbm_ripsel_edge_mark_step(ob: &mut EditObject, v: usize, uid: i32) -> Option<usize> {
    for ei in ob.incident_edges(v) {
        if is_visit_possible(&ob.edges[ei]) && !is_visit_done(&ob.edges[ei]) {
            for l in ob.edges[ei].loops.iter_mut() { l.uid = uid; }
            return Some(ei);
        }
    }
    None
}

/// `edbm_ripsel_looptag_helper`: assign ordered uids to contiguous
/// tagged manifold edge chains, walking both directions from the
/// first edge found (uids increase one way, decrease the other, with
/// a stride of totedge between chains so ranges never overlap).
/// Returns one `EdgeLoopPair` per chain.
pub fn edbm_ripsel_looptag_helper(ob: &mut EditObject) -> Vec<EdgeLoopPair> {
    for e in ob.edges.iter_mut() {
        for l in e.loops.iter_mut() { l.uid = INVALID_UID; }
    }
    let totedge = ob.edges.len() as i32;
    let mut uid = totedge;
    let mut pairs = Vec::new();
    loop {
        let Some(e_first) = ob.edges.iter().position(|e| is_visit_possible(e) && !is_visit_done(e))
        else { break };
        let mut chain: Vec<usize> = Vec::new();
        // Walk one direction with increasing uids.
        let uid_start = uid;
        let mut v_step = ob.edges[e_first].v1;
        while let Some(e) = edbm_ripsel_edge_mark_step(ob, v_step, uid) {
            v_step = ob.edges[e].other_vert(v_step);
            uid += 1;
            chain.push(e);
        }
        let uid_end = uid - 1;
        // Walk the other direction with decreasing uids.
        uid = uid_start - 1;
        let mut v_step = ob.edges[e_first].v1;
        let mut head: Vec<usize> = Vec::new();
        while let Some(e) = edbm_ripsel_edge_mark_step(ob, v_step, uid) {
            v_step = ob.edges[e].other_vert(v_step);
            uid -= 1;
            head.push(e);
        }
        head.reverse();
        head.extend(chain);
        debug_assert_eq!(head.len() as i32, uid_end - uid);
        pairs.push(EdgeLoopPair { chain: head });
        uid = uid_end + totedge;
    }
    pairs
}

/// `edbm_ripsel_edge_uid_step`: from `e_orig`, step across the far
/// vertex to the edge whose loop uid is one less.
pub fn edbm_ripsel_edge_uid_step(ob: &EditObject, e_orig: usize, v_prev: &mut usize) -> Option<usize> {
    let v = ob.edges[e_orig].other_vert(*v_prev);
    let uid_cmp = ob.edges[e_orig].loops.first().map(|l| l.uid - 1)?;
    for ei in ob.incident_edges(v) {
        if ob.edges[ei].loops.first().is_some_and(|l| l.uid == uid_cmp) {
            *v_prev = v;
            return Some(ei);
        }
    }
    None
}

/// `edbm_ripsel_edloop_pair_start_vert`: the end vertex from which
/// the uid walk succeeds.
pub fn edbm_ripsel_edloop_pair_start_vert(ob: &EditObject, e: usize) -> usize {
    let mut v_test = ob.edges[e].v1;
    if edbm_ripsel_edge_uid_step(ob, e, &mut v_test).is_some() {
        ob.edges[e].v1
    } else {
        ob.edges[e].v2
    }
}

/// `edbm_ripsel_deselect_helper`: score both sides of each chain
/// against the mouse ray and record the far side as deselected (the
/// near side keeps the selection for grabbing). In the real mesh the
/// two sides are the two post-split edge copies; the stand-in keeps
/// one copy and records which side was dropped.
pub fn edbm_ripsel_deselect_helper(
    ob: &mut EditObject,
    pairs: &[EdgeLoopPair],
    ray_start: Vec3,
    ray_dir: Vec3,
) {
    let obmat = ob.object_to_world;
    let mut deselected = Vec::new();
    for (ci, pair) in pairs.iter().enumerate() {
        let mut scores = [0.0f32; 2];
        for side in 0..2 {
            for &ei in &pair.chain {
                let e = &ob.edges[ei];
                if let Some(l) = e.loops.get(side) {
                    scores[side] += edbm_rip_edge_side_measure(
                        ob.verts[e.v1].co, ob.verts[e.v2].co, l.side_centre,
                        ray_start, ray_dir, &obmat);
                }
            }
        }
        let far_side = if scores[0] > scores[1] { 0 } else { 1 };
        deselected.push((ci, far_side));
    }
    ob.deselected_sides = deselected;
}

pub const ULP_FLIP_0: u8 = 1 << 0;
pub const ULP_FLIP_1: u8 = 1 << 1;

/// `UnorderedLoopPair`: the two loops of a tagged edge before the
/// split, with orientation flips for rebuilding the fill face.
/// Known upstream limitation: fails for edges with 3+ face users.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnorderedLoopPair {
    /// (edge, loop) on each side; `None` when not manifold.
    pub l_pair: [Option<(usize, usize)>; 2],
    pub flag: u8,
}

/// `edbm_tagged_loop_pairs_to_fill`.
pub fn edbm_tagged_loop_pairs_to_fill(ob: &EditObject) -> Vec<UnorderedLoopPair> {
    let mut pairs = Vec::new();
    for (ei, e) in ob.edges.iter().enumerate() {
        if !e.tag { continue; }
        match e.loop_pair() {
            Some((a, b)) => {
                let v_cmp = e.v1;
                let flag = (if ob.edges[ei].loops[a].vert != v_cmp { ULP_FLIP_0 } else { 0 })
                    | (if ob.edges[ei].loops[b].vert == v_cmp { ULP_FLIP_1 } else { 0 });
                pairs.push(UnorderedLoopPair { l_pair: [Some((ei, a)), Some((ei, b))], flag });
            }
            None => pairs.push(UnorderedLoopPair { l_pair: [None, None], flag: 0 }),
        }
    }
    pairs
}

/// Vertex list for one fill face, given the post-split edge ids that
/// replaced the pair's loops. Quad when the two edges share no vert,
/// tri when they do; flip flags fix winding for the quad case.
pub fn fill_face_verts(
    ob: &EditObject,
    pair: &UnorderedLoopPair,
    post_split_edges: [usize; 2],
) -> Option<Vec<usize>> {
    let (e0, e1) = (post_split_edges[0], post_split_edges[1]);
    if e0 == e1 { return None; }
    let (a, b) = (&ob.edges[e0], &ob.edges[e1]);
    let shared = [a.v1, a.v2].into_iter().find(|&v| b.has_vert(v));
    match shared {
        None => {
            let mut f = vec![a.v1, b.v1, b.v2, a.v2];
            if pair.flag & ULP_FLIP_0 != 0 { f.swap(0, 3); }
            if pair.flag & ULP_FLIP_1 != 0 { f.swap(1, 2); }
            Some(f)
        }
        Some(v_shared) => {
            let mut f = vec![v_shared, a.other_vert(v_shared), b.other_vert(v_shared)];
            // Flip flags are not used for tris; winding follows the
            // first loop's vertex instead.
            if let Some((_, li)) = pair.l_pair[0] {
                if v_shared == ob.edges[e0].loops.get(li).map(|l| l.vert).unwrap_or(usize::MAX) {
                    f.swap(0, 1);
                }
            }
            Some(f)
        }
    }
}

/// `edbm_tagged_loop_pairs_do_fill_faces` over stand-in post-split
/// edges (identity mapping: each pair's own edge on both sides is
/// skipped, matching upstream's `l_pair[0]->e != l_pair[1]->e`).
pub fn edbm_tagged_loop_pairs_do_fill_faces(
    ob: &mut EditObject,
    pairs: &[UnorderedLoopPair],
    post_split: &dyn Fn(&UnorderedLoopPair) -> [usize; 2],
) {
    let mut faces = Vec::new();
    for pair in pairs {
        if pair.l_pair[0].is_none() || pair.l_pair[1].is_none() { continue; }
        if let Some(f) = fill_face_verts(ob, pair, post_split(pair)) {
            faces.push(f);
        }
    }
    ob.fill_faces = faces;
}

/// Which single-vertex rip path upstream takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertRipPath {
    /// No usable edge / no incident edges: cancelled.
    Cancel,
    /// Split off a non-manifold fan (multiple disconnected fans).
    NonManifoldFan,
    /// Split the vertex off entirely (many boundary edges, or wire).
    SplitOffVertex,
    /// Regular edge split along the best edge.
    EdgeSplit,
}

#[derive(Clone, Copy, Debug)]
pub struct VertRipPlan {
    pub path: VertRipPath,
    pub e_best: Option<usize>,
    pub totboundary_edge: usize,
    pub is_wire: bool,
    pub is_manifold_region: bool,
}

/// Classification half of `edbm_rip_invoke__vert`: find the incident
/// edge closest to the mouse ray (manifold edges only when the vert
/// is in a manifold region; wire edges count as boundary), then pick
/// the path. The corner case (3 faces / 3 edges) additionally
/// measures loop-corner points via `edbm_calc_loop_co` upstream.
pub fn plan_vert_rip(
    ob: &EditObject,
    v: usize,
    face_count: usize,
    ray_start: Vec3,
    ray_dir: Vec3,
) -> VertRipPlan {
    let incident = ob.incident_edges(v);
    let is_wire = incident.iter().all(|&ei| ob.edges[ei].is_wire()) && !incident.is_empty();
    // Manifold region: every incident edge manifold or boundary and
    // the fans around the vert are connected; approximated by "no
    // non-manifold edge" in the stand-in.
    let is_manifold_region = incident.iter().all(|&ei| ob.edges[ei].loops.len() <= 2);
    let mut totboundary_edge = 0usize;
    let mut e_best: Option<usize> = None;
    let mut dist_sq = f32::MAX;
    for &ei in &incident {
        let e = &ob.edges[ei];
        if e.is_boundary() || e.is_wire() { totboundary_edge += 1; }
        if e.hidden { continue; }
        if is_manifold_region && !e.is_manifold() { continue; }
        let d = edbm_rip_edgedist_squared(
            ray_start, ray_dir, &ob.object_to_world,
            ob.verts[e.v1].co, ob.verts[e.v2].co, INSET_DEFAULT);
        if e_best.is_none() || d < dist_sq {
            dist_sq = d;
            e_best = Some(ei);
        }
    }
    let _ = face_count;
    let path = if incident.is_empty() {
        VertRipPath::Cancel
    } else if e_best.is_some_and(|ei| !ob.edges[ei].loops.is_empty()) && !is_manifold_region {
        VertRipPath::NonManifoldFan
    } else if (!is_wire && totboundary_edge > 2) || (is_wire && totboundary_edge > 1) {
        VertRipPath::SplitOffVertex
    } else if e_best.is_none() {
        VertRipPath::Cancel
    } else {
        VertRipPath::EdgeSplit
    };
    VertRipPlan { path, e_best, totboundary_edge, is_wire, is_manifold_region }
}

/// `edbm_rip_invoke__vert` over the stand-in: classify, then record
/// the outcome (original vert deselected, ripped copy selected —
/// represented by keeping selection on `v` and flagging topology
/// change; fill pairs captured before the split when `do_fill`).
pub fn edbm_rip_invoke_vert(
    ob: &mut EditObject,
    do_fill: bool,
    ray_start: Vec3,
    ray_dir: Vec3,
) -> OperatorStatus {
    let Some(v) = ob.verts.iter().position(|v| v.selected) else {
        return OperatorStatus::Cancelled;
    };
    if ob.incident_edges(v).is_empty() {
        return OperatorStatus::Cancelled;
    }
    let face_count = ob.incident_edges(v).iter()
        .map(|&ei| ob.edges[ei].loops.len()).sum::<usize>() / 2;
    let plan = plan_vert_rip(ob, v, face_count, ray_start, ray_dir);
    if plan.path == VertRipPath::Cancel {
        return OperatorStatus::Cancelled;
    }
    if do_fill {
        if let Some(ei) = plan.e_best {
            ob.edges[ei].tag = true;
        }
        let pairs = edbm_tagged_loop_pairs_to_fill(ob);
        // Post-split, the two sides are distinct edges; the stand-in
        // has no second copy, so no fill face is emitted here.
        let _ = pairs;
    }
    if !ob.split_changed_topology {
        return OperatorStatus::Cancelled;
    }
    OperatorStatus::Finished
}

/// Expand the tagged set for edge rip (`edbm_rip_invoke__edge`):
/// at each vertex with exactly one selected non-wire visible edge,
/// tag one more edge so the split can proceed — following the face
/// fan toward the mouse when the vert has 3-4 manifold edges or is
/// non-manifold, else the other disk edge. Also tags the verts of
/// selected edges. Returns the chain pairs built *before* expansion
/// (upstream order: looptag helper runs on the original selection).
pub fn expand_edge_rip_tags(
    ob: &mut EditObject,
    ray_start: Vec3,
    ray_dir: Vec3,
) -> Vec<EdgeLoopPair> {
    let pairs = edbm_ripsel_looptag_helper(ob);
    let obmat = ob.object_to_world;
    for v in 0..ob.verts.len() {
        let incident = ob.incident_edges(v);
        let mut e_best: Option<usize> = None;
        let mut i = 0usize;
        let mut totedge_manifold = 0usize;
        let mut all_manifold = true;
        for &ei in &incident {
            let e = &ob.edges[ei];
            if !e.is_wire() && !e.hidden {
                if e.selected {
                    e_best = Some(ei);
                    i += 1;
                    let (a, b) = (e.v1, e.v2);
                    ob.verts[a].tag = true;
                    ob.verts[b].tag = true;
                }
                totedge_manifold += 1;
            }
            if !e.is_manifold() { all_manifold = false; }
        }
        if i != 1 { continue; }
        let e_best = e_best.unwrap();
        if ob.edges[e_best].loops.is_empty() { continue; }
        if matches!(totedge_manifold, 3 | 4) || !all_manifold {
            // Follow the face fan on the side facing the mouse.
            let e = &ob.edges[e_best];
            let side = if e.loops.len() >= 2 {
                let score = |li: usize| edbm_rip_edge_side_measure(
                    ob.verts[e.v1].co, ob.verts[e.v2].co, e.loops[li].side_centre,
                    ray_start, ray_dir, &obmat);
                if score(0) < score(1) { 0 } else { 1 }
            } else { 0 };
            let Some((e2, l2)) = ob.edges[e_best].loops[side].other_edge_loop else { continue };
            if !ob.edges[e2].is_manifold() { continue; }
            // radial_next of that loop, then (unless 3 edges) step to
            // the other edge of that face at this vert.
            let radial = 1 - l2.min(1);
            let target = if totedge_manifold != 3 {
                ob.edges[e2].loops.get(radial)
                    .and_then(|l| l.other_edge_loop).map(|(e3, _)| e3)
            } else {
                Some(e2)
            };
            if let Some(t) = target {
                ob.edges[t].tag = true;
            }
        } else {
            // Other disk edge at this vert.
            if let Some(&other) = incident.iter().find(|&&ei| ei != e_best) {
                ob.edges[other].tag = true;
            }
        }
    }
    pairs
}

/// `edbm_rip_invoke__edge`: tag chains, expand tags, capture fill
/// pairs, split (recorded), deselect far sides, fill.
pub fn edbm_rip_invoke_edge(
    ob: &mut EditObject,
    do_fill: bool,
    ray_start: Vec3,
    ray_dir: Vec3,
) -> OperatorStatus {
    let pairs = expand_edge_rip_tags(ob, ray_start, ray_dir);
    let fill_pairs = if do_fill {
        edbm_tagged_loop_pairs_to_fill(ob)
    } else {
        Vec::new()
    };
    // BM_mesh_edgesplit(bm, true, true, true) — recorded stand-in.
    edbm_ripsel_deselect_helper(ob, &pairs, ray_start, ray_dir);
    if do_fill && !fill_pairs.is_empty() {
        let identity = |p: &UnorderedLoopPair| {
            [p.l_pair[0].map(|(e, _)| e).unwrap_or(0),
             p.l_pair[1].map(|(e, _)| e).unwrap_or(0)]
        };
        edbm_tagged_loop_pairs_do_fill_faces(ob, &fill_pairs, &identity);
    }
    if !ob.split_changed_topology {
        return OperatorStatus::Cancelled;
    }
    OperatorStatus::Finished
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RipProps {
    pub use_fill: bool,
    pub ray_start: Vec3,
    pub ray_dir: Vec3,
}

/// `edbm_rip_exec`: per object, single selected vert (and nothing
/// else) rips as a vertex, otherwise as edges. Error reporting
/// distinguishes no selection (silent), faces selected, multiple
/// disconnected verts, and non-manifold failure.
pub fn edbm_rip_exec(
    objects: &mut [EditObject],
    props: RipProps,
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    let mut no_vertex_selected = true;
    let mut error_face_selected = true;
    let mut error_disconnected = true;
    let mut error_rip_failed = true;
    for ob in objects.iter_mut() {
        let totvertsel = ob.totvertsel();
        let totedgesel = ob.totedgesel();
        let totfacesel = ob.totfacesel;
        let singlesel = totvertsel == 1 && totedgesel == 0 && totfacesel == 0;
        if totvertsel == 0 { continue; }
        no_vertex_selected = false;
        if totfacesel > 0 { continue; }
        error_face_selected = false;
        if totvertsel > 1 && totedgesel == 0 { continue; }
        error_disconnected = false;
        // BM_ELEM_SELECT -> BM_ELEM_TAG on edges.
        for e in ob.edges.iter_mut() { e.tag = e.selected; }
        let ret = if singlesel {
            edbm_rip_invoke_vert(ob, props.use_fill, props.ray_start, props.ray_dir)
        } else {
            edbm_rip_invoke_edge(ob, props.use_fill, props.ray_start, props.ray_dir)
        };
        if ret != OperatorStatus::Finished { continue; }
        if ob.totvertsel() == 0 { continue; }
        error_rip_failed = false;
        ob.calc_looptris = true;
        ob.calc_normals = true;
        ob.is_destructive = true;
        ob.updated = true;
    }
    if no_vertex_selected {
        return OperatorStatus::Cancelled; // ignored upstream
    }
    if error_face_selected {
        reports.push("Cannot rip faces");
        return OperatorStatus::Cancelled;
    }
    if error_disconnected {
        reports.push("Cannot rip multiple disconnected vertices");
        return OperatorStatus::Cancelled;
    }
    if error_rip_failed {
        reports.push("Cannot rip non-manifold vertices or edges");
        return OperatorStatus::Cancelled;
    }
    OperatorStatus::Finished
}

/// `edbm_rip_invoke`: mouse ray, projected start, then exec.
pub fn edbm_rip_invoke(
    objects: &mut [EditObject],
    props: &mut RipProps,
    mval: [f32; 2],
    win_to_ray: impl Fn([f32; 2]) -> (Vec3, Vec3),
    reports: &mut Vec<&'static str>,
) -> OperatorStatus {
    let (ray_start, ray_dir) = win_to_ray(mval);
    let ray_dir = ray_dir.normalized();
    props.ray_start = ray_start.sub(ray_dir.scale(ray_start.dot(ray_dir)));
    props.ray_dir = ray_dir;
    edbm_rip_exec(objects, *props, reports)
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

/// `MESH_OT_rip`.
pub const MESH_OT_RIP: OperatorDef = OperatorDef {
    idname: "MESH_OT_rip",
    name: "Rip",
    description: "Disconnect vertices or edges from connected geometry",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_DEPENDS_ON_CURSOR"],
    poll: "EDBM_view3d_poll",
    invoke: "edbm_rip_invoke",
    exec: "edbm_rip_exec",
    props: &[
        ("use_fill", "Fill", "Fill the ripped region", "bool, i18n context mesh"),
        ("ray_start", "Ray Origin", "Ray start position in 3D space at invoke time",
         "float[3] PROP_XYZ, hidden, skip_save, soft -10000..=10000"),
        ("ray_dir", "Ray Direction", "Ray direction in 3D space at invoke time",
         "float[3] PROP_XYZ, hidden, skip_save, soft -1..=1"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn vert(x: f32, y: f32, selected: bool) -> Vert {
        Vert { co: Vec3([x, y, 0.0]), selected, tag: false }
    }
    fn manifold_edge(v1: usize, v2: usize, selected: bool, tag: bool) -> Edge {
        Edge {
            v1, v2, selected, hidden: false, tag,
            loops: vec![
                Loop { vert: v1, face: 0, side_centre: Vec3([0.0, 1.0, 0.0]),
                       other_edge_loop: None, uid: INVALID_UID },
                Loop { vert: v2, face: 1, side_centre: Vec3([0.0, -1.0, 0.0]),
                       other_edge_loop: None, uid: INVALID_UID },
            ],
        }
    }
    #[test]
    fn edge_distance_and_inset() {
        let id = Mat4::IDENTITY;
        let d = edbm_rip_edgedist_squared(
            Vec3([0.5, 0.0, 5.0]), Vec3([0.0, 0.0, -1.0]), &id,
            Vec3([0.0, 0.0, 0.0]), Vec3([1.0, 0.0, 0.0]), 0.0);
        assert!(d < 1e-6);
        let d2 = edbm_rip_edgedist_squared(
            Vec3([0.5, 3.0, 5.0]), Vec3([0.0, 0.0, -1.0]), &id,
            Vec3([0.0, 0.0, 0.0]), Vec3([1.0, 0.0, 0.0]), INSET_DEFAULT);
        assert!((d2 - 9.0).abs() < 1e-4);
    }
    #[test]
    fn looptag_chains_and_uid_walk() {
        // Chain of 3 tagged manifold edges: 0-1-2-3.
        let mut ob = EditObject {
            verts: vec![vert(0.0, 0.0, false), vert(1.0, 0.0, false),
                        vert(2.0, 0.0, false), vert(3.0, 0.0, false)],
            edges: vec![manifold_edge(0, 1, true, true),
                        manifold_edge(1, 2, true, true),
                        manifold_edge(2, 3, true, true)],
            ..Default::default()
        };
        let pairs = edbm_ripsel_looptag_helper(&mut ob);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].chain.len(), 3);
        let uids: Vec<i32> = pairs[0].chain.iter().map(|&e| ob.edges[e].loops[0].uid).collect();
        assert!(uids.windows(2).all(|w| w[1] == w[0] + 1));
        // Walk back from the last edge with uid steps.
        let last = pairs[0].last_edge();
        let mut v_prev = edbm_ripsel_edloop_pair_start_vert(&ob, last);
        let mut steps = 0;
        let mut e = last;
        while let Some(next) = edbm_ripsel_edge_uid_step(&ob, e, &mut v_prev) {
            e = next;
            steps += 1;
        }
        assert_eq!(steps, 2);
    }
    #[test]
    fn side_measure_sign() {
        // Ray above the edge, side centre toward +Y: tweaking the ray
        // start toward +Y moves it away from the edge in Y? The ray
        // passes through y=0.5; centre at +Y means vec=+Y, tweak
        // subtracts, moving ray to y<0.5, closer to edge: negative.
        let id = Mat4::IDENTITY;
        let s = edbm_rip_edge_side_measure(
            Vec3([0.0, 0.0, 0.0]), Vec3([1.0, 0.0, 0.0]), Vec3([0.5, 1.0, 0.0]),
            Vec3([0.5, 0.5, 5.0]), Vec3([0.0, 0.0, -1.0]), &id);
        assert!(s < 0.0);
        let s2 = edbm_rip_edge_side_measure(
            Vec3([0.0, 0.0, 0.0]), Vec3([1.0, 0.0, 0.0]), Vec3([0.5, -1.0, 0.0]),
            Vec3([0.5, 0.5, 5.0]), Vec3([0.0, 0.0, -1.0]), &id);
        assert!(s2 > 0.0);
    }
    #[test]
    fn fill_quad_and_tri() {
        let ob = EditObject {
            verts: (0..5).map(|i| vert(i as f32, 0.0, false)).collect(),
            edges: vec![manifold_edge(0, 1, false, true), manifold_edge(2, 3, false, true),
                        manifold_edge(1, 4, false, true)],
            ..Default::default()
        };
        let pair = UnorderedLoopPair { l_pair: [Some((0, 0)), Some((1, 0))], flag: 0 };
        assert_eq!(fill_face_verts(&ob, &pair, [0, 1]), Some(vec![0, 2, 3, 1]));
        let pair = UnorderedLoopPair { l_pair: [Some((0, 0)), Some((2, 0))], flag: ULP_FLIP_0 };
        // Shared vert 1 -> tri, flips ignored.
        assert_eq!(fill_face_verts(&ob, &pair, [0, 2]).unwrap().len(), 3);
    }
    #[test]
    fn exec_error_paths() {
        let mut reports = Vec::new();
        // No vertex selected: silent cancel.
        let mut objects = vec![EditObject::default()];
        assert_eq!(edbm_rip_exec(&mut objects, RipProps::default(), &mut reports),
                   OperatorStatus::Cancelled);
        assert!(reports.is_empty());
        // Two verts, no edges: disconnected error.
        let mut ob = EditObject {
            verts: vec![vert(0.0, 0.0, true), vert(1.0, 0.0, true)],
            ..Default::default()
        };
        ob.edges = vec![];
        let mut objects = vec![ob];
        assert_eq!(edbm_rip_exec(&mut objects, RipProps::default(), &mut reports),
                   OperatorStatus::Cancelled);
        assert_eq!(reports.last(), Some(&"Cannot rip multiple disconnected vertices"));
    }
    #[test]
    fn exec_edge_rip_finishes_and_updates() {
        let mut ob = EditObject {
            verts: vec![vert(0.0, 0.0, true), vert(1.0, 0.0, true),
                        vert(2.0, 0.0, false), vert(3.0, 0.0, false)],
            edges: vec![manifold_edge(0, 1, true, false),
                        manifold_edge(1, 2, true, false),
                        manifold_edge(2, 3, false, false)],
            ..Default::default()
        };
        ob.verts[2].selected = true;
        let mut objects = vec![ob];
        let mut reports = Vec::new();
        let props = RipProps { use_fill: false,
            ray_start: Vec3([1.0, 0.5, 5.0]), ray_dir: Vec3([0.0, 0.0, -1.0]) };
        assert_eq!(edbm_rip_exec(&mut objects, props, &mut reports), OperatorStatus::Finished);
        assert!(objects[0].updated && objects[0].is_destructive);
        assert_eq!(objects[0].deselected_sides.len(), 1);
    }
}
