//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_mesh_uv.cc`.
//! Write-only; local stand-ins replace BMesh loop/UV-layer machinery.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_mesh_uv.cc";
pub const ORIGINAL_LINES: u32 = 1150;
pub const STATUS: &str =
    "written-partial: sticky/shared-vertex grouping internals and slide geometry are stand-ins";
pub mod t_flag { pub const T_EDIT: u32 = 1 << 0; pub const T_POINTS: u32 = 1 << 1;
    pub const T_PROP_EDIT: u32 = 1 << 4; pub const T_PROP_CONNECTED: u32 = 1 << 5;
    pub const T_2D_EDIT: u32 = 1 << 8; pub const T_CLIP_UV: u32 = 1 << 12; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub type Vec2 = [f32; 2];
pub fn sub(a: Vec2, b: Vec2) -> Vec2 { [a[0]-b[0],a[1]-b[1]] }
pub fn dot(a: Vec2, b: Vec2) -> f32 { a[0]*b[0]+a[1]*b[1] }
pub fn length(a: Vec2) -> f32 { dot(a,a).sqrt() }
pub fn normalize(a: Vec2) -> Vec2 { let l = length(a);
    if l <= f32::EPSILON { [0.0;2] } else { [a[0]/l,a[1]/l] } }
pub fn orthogonal(a: Vec2) -> Vec2 { [-a[1], a[0]] }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvSelectMode { Vertex, Edge, Face, Island }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StickyMode { Disabled, SharedLocation, SharedVertex }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelRoundMode { Disabled, Corner, Center }
#[derive(Clone, Debug)]
pub struct BMLoop { pub vert: usize, pub face: usize, pub uv: Vec2,
    pub selected: bool }
#[derive(Clone, Debug)]
pub struct BMFace { pub loops: Vec<usize>, pub hidden: bool, pub selected: bool }
#[derive(Clone, Debug, Default)]
pub struct BMesh { pub loops: Vec<BMLoop>, pub faces: Vec<BMFace>,
    pub vert_hidden: Vec<bool> }
impl BMesh {
    pub fn loop_hidden(&self, l: usize) -> bool {
        let lp = &self.loops[l];
        self.faces[lp.face].hidden
            || self.vert_hidden.get(lp.vert).copied().unwrap_or(false) }
}
#[derive(Clone, Debug)]
pub struct IslandCenter { pub center: Vec2, pub loops: Vec<usize> }
#[derive(Clone, Debug, Default)]
pub struct UVGroups { pub groups: Vec<Vec<usize>> }
/// Group loops that must move together: same vertex (shared-vertex
/// sticky), same UV location (shared-location), or each loop alone.
pub fn mesh_uv_groups_get(bm: &BMesh, sticky: StickyMode) -> UVGroups {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, lp) in bm.loops.iter().enumerate() {
        if bm.loop_hidden(i) { continue; }
        let key_match = |g: &Vec<usize>| {
            let first = &bm.loops[g[0]];
            match sticky {
                StickyMode::Disabled => false,
                StickyMode::SharedVertex => first.vert == lp.vert,
                StickyMode::SharedLocation =>
                    (first.uv[0]-lp.uv[0]).abs() < 1e-6
                    && (first.uv[1]-lp.uv[1]).abs() < 1e-6,
            } };
        if let Some(g) = groups.iter_mut().find(|g| key_match(g)) {
            g.push(i);
        } else { groups.push(vec![i]); }
    }
    UVGroups { groups }
}
/// UV islands: connected faces through shared verts; centre per island.
pub fn uv_islands(bm: &BMesh) -> Vec<IslandCenter> {
    let mut face_island = vec![usize::MAX; bm.faces.len()];
    let mut islands: Vec<IslandCenter> = Vec::new();
    for start in 0..bm.faces.len() {
        if face_island[start] != usize::MAX || bm.faces[start].hidden { continue; }
        let id = islands.len();
        let mut stack = vec![start];
        face_island[start] = id;
        let mut loops = Vec::new();
        while let Some(f) = stack.pop() {
            loops.extend(bm.faces[f].loops.iter().copied());
            let verts: Vec<usize> = bm.faces[f].loops.iter()
                .map(|&l| bm.loops[l].vert).collect();
            for (g, face) in bm.faces.iter().enumerate() {
                if face_island[g] == usize::MAX && !face.hidden
                    && face.loops.iter().any(|&l| verts.contains(&bm.loops[l].vert)) {
                    face_island[g] = id; stack.push(g); } }
        }
        let mut center = [0.0;2];
        for &l in &loops { center[0] += bm.loops[l].uv[0];
                           center[1] += bm.loops[l].uv[1]; }
        if !loops.is_empty() { let n = loops.len() as f32;
            center = [center[0]/n, center[1]/n]; }
        islands.push(IslandCenter { center, loops });
    }
    islands
}
#[derive(Clone, Debug)]
pub struct TransData2D { pub loop_index: usize, pub loc: [f32;3],
    pub iloc: [f32;3], pub center: [f32;3], pub flag: u32, pub dist: f32 }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData2D>, pub aspect: Vec2,
    pub groups: UVGroups }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub state: TransState, pub aspect: Vec2,
    pub around_local_origins: bool, pub sticky: StickyMode,
    pub clip_uv: bool, pub pixel_round: PixelRoundMode,
    pub image_size: Vec2, pub live_unwrap: bool }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    state:TransState::Running, aspect:[1.0,1.0], around_local_origins:false,
    sticky: StickyMode::SharedLocation, clip_uv:false,
    pixel_round: PixelRoundMode::Disabled, image_size:[0.0;2],
    live_unwrap:false } } }
/// One loop to transform data; UV scaled by aspect for correct rotation.
pub fn uvs_to_trans_data(aspect: Vec2, loop_index: usize, uv: Vec2,
                         center: Option<Vec2>, selected: bool, dist: f32)
    -> TransData2D {
    let loc = [uv[0]*aspect[0], uv[1]*aspect[1], 0.0];
    let c = center.unwrap_or([loc[0],loc[1]]);
    TransData2D { loop_index, loc, iloc: loc, center: [c[0],c[1],0.0],
        flag: if selected { TD_SELECTED } else { 0 }, dist }
}
/// Connectivity distances over UV loops sharing a vertex/face, from
/// selected loops (aspect-scaled edge lengths).
pub fn uv_set_connectivity_distance(bm: &BMesh, aspect: Vec2) -> Vec<f32> {
    let n = bm.loops.len();
    let mut dist = vec![f32::MAX; n];
    let mut done = vec![false; n];
    for (i, lp) in bm.loops.iter().enumerate() {
        if lp.selected && !bm.loop_hidden(i) { dist[i] = 0.0; } }
    loop {
        let mut best: Option<usize> = None;
        for i in 0..n {
            if !done[i] && dist[i] < f32::MAX
                && best.map(|b| dist[i] < dist[b]).unwrap_or(true) { best = Some(i); } }
        let Some(v) = best else { break };
        done[v] = true;
        for (j, lp) in bm.loops.iter().enumerate() {
            if j == v || bm.loop_hidden(j) { continue; }
            let connected = lp.vert == bm.loops[v].vert
                || lp.face == bm.loops[v].face;
            if !connected { continue; }
            let d = sub([lp.uv[0]*aspect[0], lp.uv[1]*aspect[1]],
                        [bm.loops[v].uv[0]*aspect[0], bm.loops[v].uv[1]*aspect[1]]);
            let w = length(d);
            if dist[v] + w < dist[j] { dist[j] = dist[v] + w; }
        }
    }
    dist
}
pub fn create_trans_uvs(t: &TransInfo, bm: &BMesh) -> TransDataContainer {
    let prop = t.flag & t_flag::T_PROP_EDIT != 0;
    let connected = t.flag & t_flag::T_PROP_CONNECTED != 0;
    let any_selected = bm.loops.iter().enumerate()
        .any(|(i,l)| l.selected && !bm.loop_hidden(i));
    let mut tc = TransDataContainer { aspect: t.aspect,
        groups: mesh_uv_groups_get(bm, t.sticky), ..Default::default() };
    if !any_selected && !prop { return tc; }
    if connected && !any_selected { return tc; }
    let islands = if t.around_local_origins { uv_islands(bm) } else { Vec::new() };
    let center_of = |loop_index: usize| -> Option<Vec2> {
        islands.iter().find(|is| is.loops.contains(&loop_index))
            .map(|is| [is.center[0]*t.aspect[0], is.center[1]*t.aspect[1]]) };
    let dists = if connected { uv_set_connectivity_distance(bm, t.aspect) }
                else { vec![0.0; bm.loops.len()] };
    for (i, lp) in bm.loops.iter().enumerate() {
        if bm.loop_hidden(i) { continue; }
        if !prop && !lp.selected { continue; }
        tc.data.push(uvs_to_trans_data(t.aspect, i, lp.uv, center_of(i),
                                       lp.selected,
                                       dists.get(i).copied().unwrap_or(0.0)));
    }
    tc
}
pub fn pixel_round(uv: Vec2, mode: PixelRoundMode, image_size: Vec2) -> Vec2 {
    if mode == PixelRoundMode::Disabled
        || image_size[0] <= 0.0 || image_size[1] <= 0.0 { return uv; }
    let round_axis = |v: f32, size: f32| {
        let px = v * size;
        let r = match mode { PixelRoundMode::Corner => px.round(),
                             PixelRoundMode::Center => (px-0.5).round()+0.5,
                             PixelRoundMode::Disabled => px };
        r / size };
    [round_axis(uv[0], image_size[0]), round_axis(uv[1], image_size[1])]
}
/// Flush edited locations back to loop UVs: undo aspect, clip to 0..1
/// when requested, pixel-round when enabled. Group members share the
/// first member's result under sticky modes.
pub fn flush_trans_uvs(t: &TransInfo, tc: &TransDataContainer, bm: &mut BMesh,
                      edited: &[(usize, [f32;3])]) {
    let inv = [if t.aspect[0] != 0.0 { 1.0/t.aspect[0] } else { 0.0 },
               if t.aspect[1] != 0.0 { 1.0/t.aspect[1] } else { 0.0 }];
    let mut results: std::collections::HashMap<usize, Vec2> =
        std::collections::HashMap::new();
    for &(loop_index, loc) in edited {
        let mut uv = [loc[0]*inv[0], loc[1]*inv[1]];
        if t.clip_uv || t.flag & t_flag::T_CLIP_UV != 0 {
            uv = [uv[0].clamp(0.0,1.0), uv[1].clamp(0.0,1.0)]; }
        uv = pixel_round(uv, t.pixel_round, t.image_size);
        results.insert(loop_index, uv);
    }
    // Sticky groups: propagate first edited member to whole group.
    for group in &tc.groups.groups {
        if let Some(first) = group.iter().find(|i| results.contains_key(i)) {
            let uv = results[first];
            for &i in group { results.entry(i).or_insert(uv); } }
    }
    for (i, uv) in results {
        if let Some(lp) = bm.loops.get_mut(i) { lp.uv = uv; } }
}
#[derive(Clone, Debug, Default)]
pub struct RecalcEffects { pub tag_geometry: bool, pub live_unwrap: bool }
pub fn recalc_data_uv(t: &TransInfo, tc: &TransDataContainer, bm: &mut BMesh,
                      edited: &[(usize, [f32;3])]) -> RecalcEffects {
    if t.state == TransState::Cancel {
        let orig: Vec<(usize,[f32;3])> = tc.data.iter()
            .map(|d| (d.loop_index, d.iloc)).collect();
        flush_trans_uvs(t, tc, bm, &orig);
    } else {
        flush_trans_uvs(t, tc, bm, edited);
    }
    RecalcEffects { tag_geometry: !tc.data.is_empty(),
                    live_unwrap: t.live_unwrap && t.state != TransState::Cancel }
}
/* ---- slide data ---- */
#[derive(Clone, Debug)]
pub struct TransDataVertSlideVert { pub loop_index: usize, pub dir: Vec2,
    pub edge_len: f32 }
pub fn mesh_uv_group_is_inner(bm: &BMesh, group: &[usize]) -> bool {
    group.iter().all(|&l| !bm.loop_hidden(l)) && !group.is_empty() }
pub fn transform_mesh_uv_vert_slide_data_create(bm: &BMesh,
    tc: &TransDataContainer) -> Vec<TransDataVertSlideVert> {
    tc.data.iter().map(|td| {
        let lp = &bm.loops[td.loop_index];
        let mut dir = [0.0;2]; let mut len = 0.0f32;
        for (j, other) in bm.loops.iter().enumerate() {
            if j == td.loop_index || other.face != lp.face { continue; }
            let d = sub(other.uv, lp.uv);
            let n = normalize(d);
            dir = [dir[0]+n[0], dir[1]+n[1]];
            len = len.max(length(d));
        }
        TransDataVertSlideVert { loop_index: td.loop_index,
                                 dir: normalize(dir), edge_len: len }
    }).collect()
}
/// Opposite UV coordinate across a face edge (slide destination helper).
pub fn bm_loop_uv_calc_opposite_co(bm: &BMesh, loop_index: usize) -> Option<Vec2> {
    let lp = bm.loops.get(loop_index)?;
    let face = bm.faces.get(lp.face)?;
    let pos = face.loops.iter().position(|&l| l == loop_index)?;
    let n = face.loops.len();
    if n < 3 { return None; }
    let prev = bm.loops[face.loops[(pos+n-1)%n]].uv;
    let next = bm.loops[face.loops[(pos+1)%n]].uv;
    Some([(prev[0]+next[0])*0.5, (prev[1]+next[1])*0.5])
}
pub fn isect_face_dst(bm: &BMesh, loop_index: usize, aspect: Vec2) -> Vec2 {
    let lp = &bm.loops[loop_index];
    let opposite = bm_loop_uv_calc_opposite_co(bm, loop_index).unwrap_or(lp.uv);
    let ray = orthogonal([(opposite[0]-lp.uv[0])*aspect[0],
                          (opposite[1]-lp.uv[1])*aspect[1]]);
    let n = normalize(ray);
    [lp.uv[0]+n[0], lp.uv[1]+n[1]]
}
#[derive(Clone, Debug)]
pub struct TransDataEdgeSlideVert { pub loop_index: usize, pub dir_side: [Vec2;2],
    pub edge_len: f32 }
pub fn transform_mesh_uv_edge_slide_data_create(bm: &BMesh,
    tc: &TransDataContainer) -> Vec<TransDataEdgeSlideVert> {
    tc.data.iter().map(|td| {
        let lp = &bm.loops[td.loop_index];
        let mut sides: Vec<Vec2> = bm.loops.iter().enumerate()
            .filter(|(j,o)| *j != td.loop_index && o.face == lp.face
                            && !o.selected)
            .map(|(_,o)| o.uv).take(2).collect();
        while sides.len() < 2 { sides.push(lp.uv); }
        TransDataEdgeSlideVert { loop_index: td.loop_index,
            dir_side: [sides[0], sides[1]],
            edge_len: length(sub(sides[0], sides[1])) }
    }).collect()
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_MESH_UV: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_EDIT | t_flag::T_POINTS | t_flag::T_2D_EDIT,
    create_trans_data: "createTransUVs", recalc_data: "recalcData_uv",
    special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn bm() -> BMesh { BMesh { vert_hidden: vec![false;3],
        loops: vec![
            BMLoop { vert:0, face:0, uv:[0.0,0.0], selected:true },
            BMLoop { vert:1, face:0, uv:[1.0,0.0], selected:false },
            BMLoop { vert:2, face:0, uv:[0.0,1.0], selected:false },
            BMLoop { vert:0, face:1, uv:[0.0,0.0], selected:false } ],
        faces: vec![BMFace { loops: vec![0,1,2], hidden:false, selected:false },
                    BMFace { loops: vec![3], hidden:false, selected:false }] } }
    #[test] fn selected_only_aspect_scaled() {
        let t = TransInfo { aspect:[2.0,1.0], ..Default::default() };
        let mut m = bm(); m.loops[0].uv = [0.5,0.5];
        let tc = create_trans_uvs(&t, &m);
        assert_eq!(tc.data.len(), 1);
        assert_eq!(tc.data[0].loc, [1.0,0.5,0.0]); }
    #[test] fn prop_connected_distances() {
        let t = TransInfo { flag: t_flag::T_PROP_EDIT | t_flag::T_PROP_CONNECTED,
                            ..Default::default() };
        let tc = create_trans_uvs(&t, &bm());
        assert_eq!(tc.data.len(), 4);
        let d1 = tc.data.iter().find(|d| d.loop_index == 1).unwrap().dist;
        assert_eq!(d1, 1.0); }
    #[test] fn flush_clip_and_sticky_group() {
        let mut m = bm();
        let t = TransInfo { clip_uv:true, ..Default::default() };
        let tc = create_trans_uvs(&t, &m);
        flush_trans_uvs(&t, &tc, &mut m, &[(0,[1.5,0.5,0.0])]);
        assert_eq!(m.loops[0].uv, [1.0,0.5]);
        // Shared-location group includes loop 3 at same UV.
        assert_eq!(m.loops[3].uv, [1.0,0.5]); }
    #[test] fn pixel_round_modes() {
        assert_eq!(pixel_round([0.26,0.24], PixelRoundMode::Corner, [10.0,10.0]),
                   [0.3,0.2]);
        assert_eq!(pixel_round([0.26,0.24], PixelRoundMode::Disabled, [10.0,10.0]),
                   [0.26,0.24]); }
    #[test] fn cancel_restores_uv() {
        let mut m = bm();
        let t = TransInfo::default();
        let tc = create_trans_uvs(&t, &m);
        m.loops[0].uv = [0.9,0.9];
        let t = TransInfo { state: TransState::Cancel, ..Default::default() };
        recalc_data_uv(&t, &tc, &mut m, &[(0,[0.9,0.9,0.0])]);
        assert_eq!(m.loops[0].uv, [0.0,0.0]); }
    #[test] fn island_center() {
        let islands = uv_islands(&bm());
        assert_eq!(islands.len(), 1);
        assert!((islands[0].center[0] - 0.25).abs() < 1e-6); }
}
