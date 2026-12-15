//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_mesh.cc`.
//! Write-only; local stand-ins replace BMesh/depsgraph/modifier machinery.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_mesh.cc";
pub const ORIGINAL_LINES: u32 = 2780;
pub const STATUS: &str = "written-partial: custom-data correction interpolation, crazy-space \
    deform matrices, partial-update BMesh internals and slide geometry are stand-ins";
pub mod t_flag { pub const T_EDIT: u32 = 1 << 0; pub const T_POINTS: u32 = 1 << 1;
    pub const T_PROP_EDIT: u32 = 1 << 4; pub const T_PROP_CONNECTED: u32 = 1 << 5;
    pub const T_PROP_EDIT_ALL: u32 = T_PROP_EDIT | T_PROP_CONNECTED; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const TD_MIRROR_X: u32 = 1 << 4;
pub const TD_MIRROR_Y: u32 = 1 << 5;
pub const TD_MIRROR_Z: u32 = 1 << 6;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const TRANSFORM_MAXDIST_MIRROR: f32 = 0.0001;
pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0],a[1]-b[1],a[2]-b[2]] }
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0],a[1]+b[1],a[2]+b[2]] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn length(a: Vec3) -> f32 { dot(a,a).sqrt() }
pub fn distance(a: Vec3, b: Vec3) -> f32 { length(sub(a,b)) }
pub fn normalize(a: Vec3) -> Vec3 { let l = length(a);
    if l <= f32::EPSILON { [0.0;3] } else { [a[0]/l,a[1]/l,a[2]/l] } }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
#[derive(Clone, Debug)]
pub struct BMVert { pub co: Vec3, pub no: Vec3, pub hidden: bool, pub selected: bool }
impl BMVert { pub fn new(co: Vec3, selected: bool) -> Self { Self { co,
    no:[0.0,0.0,1.0], hidden:false, selected } } }
#[derive(Clone, Copy, Debug)]
pub struct BMEdge { pub v1: usize, pub v2: usize, pub hidden: bool, pub selected: bool }
#[derive(Clone, Debug)]
pub struct BMFace { pub verts: Vec<usize>, pub hidden: bool, pub selected: bool }
#[derive(Clone, Debug, Default)]
pub struct BMesh { pub verts: Vec<BMVert>, pub edges: Vec<BMEdge>,
    pub faces: Vec<BMFace> }
impl BMesh {
    pub fn totvertsel(&self) -> usize {
        self.verts.iter().filter(|v| v.selected && !v.hidden).count() }
    pub fn adjacency(&self) -> Vec<Vec<usize>> {
        let mut adj = vec![Vec::new(); self.verts.len()];
        for e in &self.edges {
            if e.v1 < adj.len() && e.v2 < adj.len() {
                adj[e.v1].push(e.v2); adj[e.v2].push(e.v1); } }
        adj }
    pub fn vert_faces(&self, v: usize) -> Vec<usize> {
        self.faces.iter().enumerate()
            .filter(|(_,f)| f.verts.contains(&v)).map(|(i,_)| i).collect() }
}
/* ---- islands ---- */
#[derive(Clone, Debug, Default)]
pub struct TransIslandData { pub island_vert_map: Vec<i32>, pub island_tot: usize,
    pub centers: Vec<Vec3>, pub axismtx: Vec<Mat3> }
/// Connected selected-vert islands. Single isolated selected verts are
/// skipped unless `calc_single_islands`; centres are island averages.
pub fn transform_convert_mesh_islands_calc(bm: &BMesh, calc_single_islands: bool,
    calc_island_center: bool, calc_island_axismtx: bool) -> TransIslandData {
    let adj = bm.adjacency();
    let mut map = vec![-1i32; bm.verts.len()];
    let mut centers: Vec<Vec3> = Vec::new();
    let has_only_single = bm.edges.iter().all(|e| !e.selected)
        && bm.faces.iter().all(|f| !f.selected);
    if has_only_single && !calc_single_islands {
        return TransIslandData { island_vert_map: map, island_tot:0,
                                 centers: vec![], axismtx: vec![] };
    }
    for start in 0..bm.verts.len() {
        if map[start] != -1 || !bm.verts[start].selected || bm.verts[start].hidden {
            continue; }
        let island = centers.len() as i32;
        let mut stack = vec![start];
        let mut members = Vec::new();
        map[start] = island;
        while let Some(v) = stack.pop() {
            members.push(v);
            for &n in &adj[v] {
                if map[n] == -1 && bm.verts[n].selected && !bm.verts[n].hidden {
                    map[n] = island; stack.push(n); } }
        }
        if members.len() == 1 && !calc_single_islands {
            map[start] = -1; continue;
        }
        let mut center = [0.0;3];
        for &v in &members { center = add(center, bm.verts[v].co); }
        let n = members.len() as f32;
        centers.push([center[0]/n, center[1]/n, center[2]/n]);
    }
    let island_tot = centers.len();
    TransIslandData { island_vert_map: map, island_tot,
        centers: if calc_island_center { centers } else { Vec::new() },
        axismtx: if calc_island_axismtx { vec![IDENTITY3; island_tot] }
                 else { Vec::new() } }
}
pub fn mesh_transdata_center(islands: &TransIslandData, island_index: i32,
                             iloc: Vec3) -> Vec3 {
    if island_index >= 0 {
        if let Some(c) = islands.centers.get(island_index as usize) { return *c; } }
    iloc
}
/* ---- connectivity distance (proportional editing) ---- */
pub fn bmesh_test_loose_edge(bm: &BMesh, edge: &BMEdge) -> bool {
    !bm.faces.iter().any(|f| f.verts.contains(&edge.v1)
                              && f.verts.contains(&edge.v2)) }
/// Dijkstra distances from selected verts over edges; hidden verts and
/// (optionally) loose edges are not traversed. Unreached = f32::MAX.
pub fn transform_convert_mesh_connectivity_distance(bm: &BMesh,
    use_topology_distance: bool) -> Vec<f32> {
    let n = bm.verts.len();
    let mut dist = vec![f32::MAX; n];
    let mut done = vec![false; n];
    for (i, v) in bm.verts.iter().enumerate() {
        if v.selected && !v.hidden { dist[i] = 0.0; } }
    loop {
        let mut best: Option<usize> = None;
        for i in 0..n {
            if !done[i] && dist[i] < f32::MAX
                && best.map(|b| dist[i] < dist[b]).unwrap_or(true) { best = Some(i); } }
        let Some(v) = best else { break };
        done[v] = true;
        for e in &bm.edges {
            let other = if e.v1 == v { e.v2 } else if e.v2 == v { e.v1 }
                        else { continue };
            if bm.verts[other].hidden { continue; }
            if !use_topology_distance && bmesh_test_loose_edge(bm, e) { continue; }
            let w = distance(bm.verts[v].co, bm.verts[other].co);
            if dist[v] + w < dist[other] { dist[other] = dist[v] + w; }
        }
    }
    dist
}
/* ---- mirror data ---- */
#[derive(Clone, Copy, Debug, Default)]
pub struct MirrorVert { pub index: i32, pub flag: u32 }
#[derive(Clone, Debug, Default)]
pub struct TransMirrorData { pub vert_map: Vec<MirrorVert>, pub mirror_elem_len: usize }
pub fn is_in_quadrant(co: Vec3, quadrant: [i32;3], epsilon: f32) -> bool {
    (0..3).all(|a| quadrant[a] == 0 || co[a] * quadrant[a] as f32 >= -epsilon) }
/// For each vert, find the vert nearest its mirror image across enabled
/// axes, within TRANSFORM_MAXDIST_MIRROR.
pub fn transform_convert_mesh_mirrordata_calc(bm: &BMesh, use_select: bool,
    mirror_axis: [bool;3]) -> TransMirrorData {
    let mut vert_map = vec![MirrorVert { index:-1, flag:0 }; bm.verts.len()];
    let mut count = 0;
    for (i, v) in bm.verts.iter().enumerate() {
        if v.hidden || (use_select && !v.selected) { continue; }
        let mut mirrored = v.co;
        let mut flag = 0;
        for a in 0..3 { if mirror_axis[a] { mirrored[a] = -mirrored[a];
            flag |= [TD_MIRROR_X, TD_MIRROR_Y, TD_MIRROR_Z][a]; } }
        let mut best: Option<(usize, f32)> = None;
        for (j, o) in bm.verts.iter().enumerate() {
            if j == i || o.hidden { continue; }
            let d = distance(mirrored, o.co);
            if d <= TRANSFORM_MAXDIST_MIRROR
                && best.map(|(_,bd)| d < bd).unwrap_or(true) { best = Some((j,d)); } }
        if let Some((j,_)) = best {
            vert_map[i] = MirrorVert { index: j as i32, flag }; count += 1; }
    }
    TransMirrorData { vert_map, mirror_elem_len: count }
}
/* ---- custom-data correction ---- */
#[derive(Clone, Debug, Default)]
pub struct TransCustomDataMergeGroup { pub verts: Vec<usize> }
#[derive(Clone, Debug, Default)]
pub struct TransCustomDataLayer { pub orig_cos: Vec<Vec3>,
    pub face_substitute: Vec<i32>, pub merge_groups: Vec<TransCustomDataMergeGroup>,
    pub use_face_substitute: bool }
impl TransCustomDataLayer {
    pub fn mesh_vert_orig_co_get(&self, v: usize) -> Option<Vec3> {
        self.orig_cos.get(v).copied() }
    pub fn face_substitute_set(&mut self, face: usize, substitute: i32) {
        if face >= self.face_substitute.len() {
            self.face_substitute.resize(face+1, -1); }
        self.face_substitute[face] = substitute; }
    pub fn face_substitute_get(&self, face: usize) -> i32 {
        self.face_substitute.get(face).copied().unwrap_or(-1) }
}
/// Best substitute face for a vert whose faces are all selected: the
/// adjacent face with most unselected verts (stand-in scoring).
pub fn mesh_customdatacorrect_find_best_face_substitute(bm: &BMesh, vert: usize)
    -> Option<usize> {
    bm.vert_faces(vert).into_iter().max_by_key(|&f|
        bm.faces[f].verts.iter()
            .filter(|&&v| !bm.verts[v].selected).count())
}
pub fn mesh_customdatacorrect_create(bm: &BMesh, use_merge_group: bool)
    -> TransCustomDataLayer {
    let mut layer = TransCustomDataLayer {
        orig_cos: bm.verts.iter().map(|v| v.co).collect(),
        face_substitute: vec![-1; bm.faces.len()],
        merge_groups: Vec::new(), use_face_substitute: true };
    if use_merge_group {
        // Merge groups: connected selected verts sharing a face.
        let islands = transform_convert_mesh_islands_calc(bm, true, false, false);
        for island in 0..islands.island_tot {
            let verts: Vec<usize> = islands.island_vert_map.iter().enumerate()
                .filter(|(_, &m)| m == island as i32).map(|(i,_)| i).collect();
            if verts.len() > 1 {
                layer.merge_groups.push(TransCustomDataMergeGroup { verts }); } }
    }
    layer
}
/// Apply correction: verts in a merge group move by the group average
/// delta from original positions (stand-in interpolation).
pub fn mesh_customdatacorrect_apply(layer: &TransCustomDataLayer, bm: &mut BMesh,
                                    is_final: bool) {
    let _ = is_final;
    for group in &layer.merge_groups {
        if group.verts.is_empty() { continue; }
        let mut avg = [0.0;3];
        for &v in &group.verts {
            if let Some(orig) = layer.mesh_vert_orig_co_get(v) {
                avg = add(avg, sub(bm.verts[v].co, orig)); } }
        let n = group.verts.len() as f32;
        avg = [avg[0]/n, avg[1]/n, avg[2]/n];
        for &v in &group.verts {
            if let Some(orig) = layer.mesh_vert_orig_co_get(v) {
                bm.verts[v].co = add(orig, avg); } }
    }
}
pub fn mesh_customdatacorrect_restore(layer: &TransCustomDataLayer, bm: &mut BMesh) {
    for (i, v) in bm.verts.iter_mut().enumerate() {
        if let Some(orig) = layer.mesh_vert_orig_co_get(i) { v.co = orig; } }
}
/* ---- partial update ---- */
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartialType { None = -1, Group = 0, All = 1 }
#[derive(Clone, Copy, Debug)]
pub struct PartialTypeState { pub for_looptris: PartialType,
    pub for_normals: PartialType }
impl Default for PartialTypeState { fn default() -> Self { Self {
    for_looptris: PartialType::None, for_normals: PartialType::None } } }
#[derive(Clone, Debug, Default)]
pub struct TransCustomDataPartialUpdate { pub dirty_verts: Vec<usize> }
#[derive(Clone, Debug, Default)]
pub struct TransCustomDataMesh { pub partial: [TransCustomDataPartialUpdate;2],
    pub partial_state_prev: PartialTypeState,
    pub layer: Option<TransCustomDataLayer> }
pub fn mesh_customdata_ensure(tc: &mut TransDataContainer) -> &mut TransCustomDataMesh {
    if tc.custom.is_none() { tc.custom = Some(TransCustomDataMesh::default()); }
    tc.custom.as_mut().unwrap()
}
/// Decide partial update scope from what changed.
pub fn mesh_partial_types_calc(any_selected: bool, topology_changed: bool,
    normals_dirty: bool, prev: PartialTypeState) -> PartialTypeState {
    let mut state = PartialTypeState::default();
    if any_selected {
        state.for_looptris = PartialType::Group;
        state.for_normals = if normals_dirty { PartialType::All }
                            else { PartialType::Group };
    }
    if topology_changed {
        state.for_looptris = PartialType::All;
        state.for_normals = PartialType::All;
    }
    // Promote based on previous state so updates never shrink mid-drag.
    state.for_looptris = state.for_looptris.max(prev.for_looptris);
    state.for_normals = state.for_normals.max(prev.for_normals);
    state
}
/* ---- crazy space ---- */
#[derive(Clone, Debug, Default)]
pub struct TransMeshDataCrazySpace { pub defmats: Vec<Mat3>, pub quats: Vec<[f32;4]> }
pub fn transform_convert_mesh_crazyspace_detect(has_deform_modifiers: bool,
    vert_count: usize) -> TransMeshDataCrazySpace {
    if has_deform_modifiers {
        TransMeshDataCrazySpace { defmats: vec![IDENTITY3; vert_count],
                                  quats: vec![[1.0,0.0,0.0,0.0]; vert_count] }
    } else { TransMeshDataCrazySpace::default() }
}
pub fn transform_convert_mesh_crazyspace_transdata_set(crazy: &TransMeshDataCrazySpace,
    vert: usize, mtx: &mut Mat3, smtx: &mut Mat3) {
    if let Some(defmat) = crazy.defmats.get(vert) {
        *mtx = *defmat;
        // Inverse-transpose stand-in via adjugate inverse.
        let (a,b,c,d,e,f,g,h,i) = (defmat[0][0],defmat[0][1],defmat[0][2],
            defmat[1][0],defmat[1][1],defmat[1][2],
            defmat[2][0],defmat[2][1],defmat[2][2]);
        let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
        if det.abs() > 1e-12 { let s = 1.0/det;
            *smtx = [[(e*i-f*h)*s,(c*h-b*i)*s,(b*f-c*e)*s],
                     [(f*g-d*i)*s,(a*i-c*g)*s,(c*d-a*f)*s],
                     [(d*h-e*g)*s,(b*g-a*h)*s,(a*e-b*d)*s]]; }
    }
}
/* ---- main create/recalc ---- */
#[derive(Clone, Debug)]
pub struct TransData { pub vert_index: usize, pub iloc: Vec3, pub center: Vec3,
    pub flag: u32, pub dist: f32, pub mtx: Mat3, pub smtx: Mat3 }
#[derive(Clone, Debug)]
pub struct TransDataMirror { pub vert_index: usize, pub src_index: usize, pub flag: u32 }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData>,
    pub data_mirror: Vec<TransDataMirror>, pub custom: Option<TransCustomDataMesh>,
    pub islands: TransIslandData }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { Dummy, Translation, ShrinkFatten, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub mode: TransMode, pub state: TransState,
    pub around_local_origins: bool, pub use_mirror_axis: [bool;3],
    pub shape_key_locked: bool }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    mode:TransMode::Translation, state:TransState::Running,
    around_local_origins:false, use_mirror_axis:[false;3], shape_key_locked:false } } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeshError { LockedShapeKey }
/// Create edit-vert transform data. Proportional editing includes all
/// visible verts with connectivity distances; mirror entries added for
/// mirrored counterparts.
pub fn create_trans_edit_verts(t: &TransInfo, bm: &BMesh)
    -> Result<TransDataContainer, MeshError> {
    if t.mode != TransMode::Dummy && t.shape_key_locked {
        return Err(MeshError::LockedShapeKey); }
    let prop = t.flag & t_flag::T_PROP_EDIT != 0;
    let connected = t.flag & t_flag::T_PROP_CONNECTED != 0;
    let mut tc = TransDataContainer::default();
    if (!prop || connected) && bm.totvertsel() == 0 { return Ok(tc); }
    tc.islands = transform_convert_mesh_islands_calc(bm, connected,
        t.around_local_origins, t.around_local_origins);
    let dists = if connected {
        transform_convert_mesh_connectivity_distance(bm, true)
    } else { vec![0.0; bm.verts.len()] };
    for (i, v) in bm.verts.iter().enumerate() {
        if v.hidden { continue; }
        if !prop && !v.selected { continue; }
        let island_index = tc.islands.island_vert_map.get(i).copied().unwrap_or(-1);
        tc.data.push(TransData { vert_index: i, iloc: v.co,
            center: mesh_transdata_center(&tc.islands, island_index, v.co),
            flag: if v.selected { TD_SELECTED } else { 0 },
            dist: dists.get(i).copied().unwrap_or(0.0),
            mtx: IDENTITY3, smtx: IDENTITY3 });
    }
    if t.use_mirror_axis.iter().any(|b| *b) {
        let mirror = transform_convert_mesh_mirrordata_calc(bm, !prop,
                                                             t.use_mirror_axis);
        for td in &tc.data {
            let mv = mirror.vert_map[td.vert_index];
            if mv.index >= 0 {
                tc.data_mirror.push(TransDataMirror { vert_index: mv.index as usize,
                    src_index: td.vert_index, flag: mv.flag }); } }
    }
    Ok(tc)
}
pub fn mesh_transdata_mirror_apply(tc: &TransDataContainer, bm: &mut BMesh,
                                   edited: &[(usize, Vec3)]) {
    let edited_map: std::collections::HashMap<usize, Vec3> =
        edited.iter().copied().collect();
    for md in &tc.data_mirror {
        if let Some(src_co) = edited_map.get(&md.src_index) {
            let mut co = *src_co;
            if md.flag & TD_MIRROR_X != 0 { co[0] = -co[0]; }
            if md.flag & TD_MIRROR_Y != 0 { co[1] = -co[1]; }
            if md.flag & TD_MIRROR_Z != 0 { co[2] = -co[2]; }
            if let Some(v) = bm.verts.get_mut(md.vert_index) { v.co = co; } }
    }
}
#[derive(Clone, Debug, Default)]
pub struct RecalcEffects { pub tag_geometry: bool, pub partial: PartialTypeState }
pub fn recalc_data_mesh(t: &TransInfo, tc: &mut TransDataContainer, bm: &mut BMesh,
                        edited: &[(usize, Vec3)]) -> RecalcEffects {
    if t.state == TransState::Cancel {
        for td in &tc.data { bm.verts[td.vert_index].co = td.iloc; }
    } else {
        for &(i, co) in edited { if let Some(v) = bm.verts.get_mut(i) { v.co = co; } }
        mesh_transdata_mirror_apply(tc, bm, edited);
        if let Some(custom) = &tc.custom {
            if let Some(layer) = &custom.layer {
                mesh_customdatacorrect_apply(layer, bm, false); } }
    }
    let prev = tc.custom.as_ref().map(|c| c.partial_state_prev)
        .unwrap_or_default();
    let partial = mesh_partial_types_calc(!tc.data.is_empty(), false, false, prev);
    if let Some(custom) = &mut tc.custom { custom.partial_state_prev = partial; }
    RecalcEffects { tag_geometry: !tc.data.is_empty(), partial }
}
pub fn special_aftertrans_update_mesh(tc: &TransDataContainer) -> bool {
    !tc.data.is_empty() }
/// Shell factor: shrink/fatten distance scale per vert from normal
/// alignment with connected edges (stand-in: 1/(1-mean |dot|)).
pub fn transform_convert_mesh_shell_factor_calc(bm: &BMesh, tc: &TransDataContainer)
    -> Vec<f32> {
    tc.data.iter().map(|td| {
        let v = &bm.verts[td.vert_index];
        let mut sum = 0.0f32; let mut n = 0usize;
        for e in &bm.edges {
            let other = if e.v1 == td.vert_index { e.v2 }
                        else if e.v2 == td.vert_index { e.v1 } else { continue };
            let dir = normalize(sub(bm.verts[other].co, v.co));
            sum += dot(dir, v.no).abs(); n += 1;
        }
        if n == 0 { 1.0 } else { 1.0 / (1.0 - (sum/n as f32).min(0.999)) }
    }).collect()
}
/* ---- slide data ---- */
#[derive(Clone, Debug)]
pub struct TransDataVertSlideVert { pub vert_index: usize, pub dir: Vec3,
    pub edge_len: f32 }
pub fn mesh_vert_is_inner(bm: &BMesh, vert: usize) -> bool {
    let faces = bm.vert_faces(vert);
    !faces.is_empty() && faces.iter().all(|&f| !bm.faces[f].hidden) }
pub fn transform_mesh_vert_slide_data_create(bm: &BMesh, tc: &TransDataContainer)
    -> Vec<TransDataVertSlideVert> {
    tc.data.iter().map(|td| {
        let mut dir = [0.0;3]; let mut len = 0.0f32;
        for e in &bm.edges {
            let other = if e.v1 == td.vert_index { e.v2 }
                        else if e.v2 == td.vert_index { e.v1 } else { continue };
            let d = sub(bm.verts[other].co, td.iloc);
            dir = add(dir, normalize(d)); len = len.max(length(d));
        }
        TransDataVertSlideVert { vert_index: td.vert_index,
                                 dir: normalize(dir), edge_len: len }
    }).collect()
}
#[derive(Clone, Debug)]
pub struct TransDataEdgeSlideVert { pub vert_index: usize, pub dir_side: [Vec3;2],
    pub edge_len: f32 }
pub fn transform_mesh_edge_slide_data_create(bm: &BMesh, tc: &TransDataContainer)
    -> Vec<TransDataEdgeSlideVert> {
    tc.data.iter().map(|td| {
        let mut sides: Vec<Vec3> = Vec::new();
        for e in &bm.edges {
            let other = if e.v1 == td.vert_index { e.v2 }
                        else if e.v2 == td.vert_index { e.v1 } else { continue };
            if bm.verts[other].selected { continue; }
            sides.push(bm.verts[other].co);
            if sides.len() == 2 { break; }
        }
        while sides.len() < 2 { sides.push(td.iloc); }
        TransDataEdgeSlideVert { vert_index: td.vert_index,
            dir_side: [sides[0], sides[1]],
            edge_len: distance(sides[0], sides[1]) }
    }).collect()
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_MESH: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_EDIT | t_flag::T_POINTS, create_trans_data: "createTransEditVerts",
    recalc_data: "recalcData_mesh",
    special_aftertrans_update: Some("special_aftertrans_update__mesh") };
#[cfg(test)]
mod tests { use super::*;
    fn bm() -> BMesh { BMesh {
        verts: vec![BMVert::new([0.0;3], true), BMVert::new([1.0,0.0,0.0], true),
                    BMVert::new([2.0,0.0,0.0], false),
                    BMVert::new([-1.0,0.0,0.0], false)],
        edges: vec![BMEdge { v1:0,v2:1,hidden:false,selected:true },
                    BMEdge { v1:1,v2:2,hidden:false,selected:false }],
        faces: vec![BMFace { verts: vec![0,1,2], hidden:false, selected:false }] } }
    #[test] fn selected_only_and_island_center() {
        let t = TransInfo { around_local_origins:true, ..Default::default() };
        let tc = create_trans_edit_verts(&t, &bm()).unwrap();
        assert_eq!(tc.data.len(), 2);
        assert_eq!(tc.data[0].center, [0.5,0.0,0.0]); }
    #[test] fn prop_connected_distances() {
        let t = TransInfo { flag: t_flag::T_PROP_EDIT | t_flag::T_PROP_CONNECTED,
                            ..Default::default() };
        let tc = create_trans_edit_verts(&t, &bm()).unwrap();
        assert_eq!(tc.data.len(), 4);
        let d2 = tc.data.iter().find(|d| d.vert_index == 2).unwrap().dist;
        assert_eq!(d2, 1.0); }
    #[test] fn mirror_entry_and_apply() {
        let t = TransInfo { use_mirror_axis:[true,false,false],
                            ..Default::default() };
        let mut m = bm();
        let tc = create_trans_edit_verts(&t, &m).unwrap();
        assert_eq!(tc.data_mirror.len(), 1);
        assert_eq!(tc.data_mirror[0].vert_index, 3);
        recalc_data_mesh(&t, &mut { tc.clone() }, &mut m, &[(1,[2.0,0.0,0.0])]);
        assert_eq!(m.verts[3].co, [-2.0,0.0,0.0]); }
    #[test] fn cancel_restores() {
        let mut m = bm();
        let t = TransInfo::default();
        let mut tc = create_trans_edit_verts(&t, &m).unwrap();
        m.verts[0].co = [9.0;3];
        let t = TransInfo { state: TransState::Cancel, ..Default::default() };
        recalc_data_mesh(&t, &mut tc, &mut m, &[]);
        assert_eq!(m.verts[0].co, [0.0;3]); }
    #[test] fn partial_types_promote() {
        let prev = PartialTypeState { for_looptris: PartialType::All,
                                      for_normals: PartialType::None };
        let s = mesh_partial_types_calc(true, false, false, prev);
        assert_eq!(s.for_looptris, PartialType::All);
        assert_eq!(s.for_normals, PartialType::Group); }
    #[test] fn locked_shape_key_rejected() {
        let t = TransInfo { shape_key_locked:true, ..Default::default() };
        assert_eq!(create_trans_edit_verts(&t, &bm()).unwrap_err(),
                   MeshError::LockedShapeKey); }
    impl Clone for TransDataContainer {
        fn clone(&self) -> Self { Self { data: self.data.clone(),
            data_mirror: self.data_mirror.clone(), custom: None,
            islands: self.islands.clone() } } }
}
