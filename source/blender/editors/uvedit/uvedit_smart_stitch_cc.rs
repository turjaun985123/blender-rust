//! Rust equivalent of Blender's UV smart-stitch operator.
//!
//! Stand-in model: loops with UVs/island ids, edges with seam flags.
//! Stitchability, averaging, island snapping (translation + rotation),
//! preview generation and the operator table are implemented locally.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_smart_stitch.cc";
pub const ORIGINAL_LINES: u32 = 2874;
pub const STATUS: &str = "written-partial: BMesh/UvElementMap/context/modal key handling, GPU preview drawing and RNA selection storage omitted; stitchability, averaging, island snap and preview data implemented on stand-in types";

pub const STITCH_SELECTED: u8 = 1;
pub const STITCH_STITCHABLE: u8 = 2;
pub const STITCH_PROCESSED: u8 = 4;
pub const STITCH_BOUNDARY: u8 = 8;
pub const STITCH_STITCHABLE_CANDIDATE: u8 = 16;
pub const STITCH_NO_PREVIEW: i32 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StitchMode { Vertex = 0, Edge = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub name: &'static str }
pub const STITCH_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "VERTEX", name: "Vertex" },
    EnumItem { value: 1, identifier: "EDGE", name: "Edge" },
];

#[derive(Clone, Debug, Default)]
pub struct StitchLoop {
    pub uv: [f32; 2], pub vert: usize, pub edge: usize, pub face: usize,
    pub island: usize, pub selected: bool, pub flag: u8,
}
#[derive(Clone, Debug, Default)]
pub struct StitchEdge { pub verts: [usize; 2], pub seam: bool, pub boundary: bool }
#[derive(Clone, Debug, Default)]
pub struct StitchFace { pub loops: Vec<usize>, pub hidden: bool }
#[derive(Clone, Debug, Default)]
pub struct StitchMesh {
    pub loops: Vec<StitchLoop>, pub edges: Vec<StitchEdge>, pub faces: Vec<StitchFace>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct UvElementId { pub face_index: i32, pub element_index: i32 }
#[derive(Clone, Debug, Default)]
pub struct StitchStateInit {
    pub objects_selection_count: Vec<i32>,
    pub selected_uvs: Vec<UvElementId>,
}
impl StitchStateInit {
    pub fn free(&mut self) {
        self.objects_selection_count.clear();
        self.selected_uvs.clear();
    }
    pub fn slice_for_object(&self, object: usize) -> &[UvElementId] {
        let start: usize = self.objects_selection_count.iter().take(object)
            .map(|&c| c.max(0) as usize).sum();
        let len = self.objects_selection_count.get(object).copied().unwrap_or(0).max(0) as usize;
        let end = (start + len).min(self.selected_uvs.len());
        if start >= end { &[] } else { &self.selected_uvs[start..end] }
    }
}

#[derive(Clone, Debug, Default)]
pub struct UvVertAverage { pub uv: [f32; 2], pub count: u16 }
impl UvVertAverage {
    pub fn add(&mut self, uv: [f32; 2]) {
        self.uv[0] += uv[0]; self.uv[1] += uv[1]; self.count += 1;
    }
    pub fn average(&self) -> Option<[f32; 2]> {
        if self.count == 0 { None }
        else { Some([self.uv[0] / self.count as f32, self.uv[1] / self.count as f32]) }
    }
}

#[derive(Clone, Debug, Default)]
pub struct UvEdge {
    pub uv1: u32, pub uv2: u32, pub flag: u8,
    pub element_face: usize, pub element_loop: usize,
    pub next: Option<usize>, pub first: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct IslandStitchData {
    pub rotation: f32, pub rotation_neg: f32, pub translation: [f32; 2],
    pub median_point: [f32; 2], pub num_elements: i32,
    pub num_rot_elements: i32, pub num_rot_elements_neg: i32,
    pub added_for_preview: bool, pub stitchable_candidate: bool,
    pub use_edge_rotation: bool, pub all_boundaries_are_seams: bool,
}

#[derive(Clone, Debug, Default)]
pub struct StitchPreviewer {
    pub preview_polys: Vec<f32>, pub uvs_per_polygon: Vec<u32>,
    pub preview_stitchable: Vec<f32>, pub preview_unstitchable: Vec<f32>,
    pub static_tris: Vec<f32>,
}
impl StitchPreviewer {
    pub fn new() -> Self { Self::default() }
    pub fn num_polys(&self) -> usize { self.uvs_per_polygon.len() }
    pub fn num_stitchable(&self) -> usize { self.preview_stitchable.len() / 2 }
    pub fn num_unstitchable(&self) -> usize { self.preview_unstitchable.len() / 2 }
    pub fn num_static_tris(&self) -> usize { self.static_tris.len() / 6 }
    pub fn clear(&mut self) { *self = Self::default(); }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PreviewPosition { pub data_position: i32, pub polycount_position: i32 }

#[derive(Clone, Debug, Default)]
pub struct StitchStateOrigBounds { pub island_has_selected: Vec<bool> }

#[derive(Clone, Debug)]
pub struct StitchState {
    pub aspect: f32,
    pub mesh: StitchMesh,
    pub uvedges: Vec<UvEdge>,
    /// Representative loop index for each coincident-UV group.
    pub uvs: Vec<usize>,
    /// Loop index -> group representative position in `uvs`.
    pub map: Vec<i32>,
    pub normals: Vec<[f32; 2]>,
    pub island_is_stitchable: Vec<bool>,
    pub orig_bounds: Option<StitchStateOrigBounds>,
    pub total_separate_edges: i32,
    pub total_separate_uvs: i32,
    pub selection_stack: Vec<usize>,
    pub tris_per_island: Vec<u32>,
    pub stitch_preview: StitchPreviewer,
}
impl StitchState {
    pub fn new(mesh: StitchMesh, aspect: f32) -> Self {
        let mut state = Self {
            aspect: if aspect == 0.0 { 1.0 } else { aspect },
            mesh, uvedges: Vec::new(), uvs: Vec::new(), map: Vec::new(),
            normals: Vec::new(), island_is_stitchable: Vec::new(),
            orig_bounds: None, total_separate_edges: 0, total_separate_uvs: 0,
            selection_stack: Vec::new(), tris_per_island: Vec::new(),
            stitch_preview: StitchPreviewer::new(),
        };
        state.build_element_map();
        state
    }
    fn build_element_map(&mut self) {
        // Group loops by (vertex, coincident UV).
        let mut groups: HashMap<(usize, i64, i64), usize> = HashMap::new();
        self.map = vec![-1; self.mesh.loops.len()];
        for (i, l) in self.mesh.loops.iter().enumerate() {
            let key = (l.vert, (l.uv[0] * 1e6).round() as i64, (l.uv[1] * 1e6).round() as i64);
            let rep = *groups.entry(key).or_insert_with(|| {
                self.uvs.push(i);
                self.uvs.len() - 1
            });
            self.map[i] = rep as i32;
        }
        self.total_separate_uvs = self.uvs.len() as i32;
        // UV edges from face loop pairs.
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        for f in &self.mesh.faces {
            for i in 0..f.loops.len() {
                let (a, b) = (f.loops[i], f.loops[(i + 1) % f.loops.len()]);
                let edge = self.mesh.loops[a].edge;
                if seen.insert((a.min(b), a.max(b))) {
                    let boundary = self.mesh.edges.get(edge).map(|e| e.boundary).unwrap_or(false);
                    self.uvedges.push(UvEdge {
                        uv1: a as u32, uv2: b as u32,
                        flag: if boundary { STITCH_BOUNDARY } else { 0 },
                        element_face: self.mesh.loops[a].face, element_loop: a,
                        next: None, first: None,
                    });
                }
            }
        }
        self.total_separate_edges = self.uvedges.len() as i32;
        // 2D normals: averaged perpendicular of incident UV edges.
        self.normals = vec![[0.0, 0.0]; self.mesh.loops.len()];
        for e in &self.uvedges {
            let (a, b) = (self.mesh.loops[e.uv1 as usize].uv, self.mesh.loops[e.uv2 as usize].uv);
            let d = [b[0] - a[0], b[1] - a[1]];
            let n = [-d[1], d[0]];
            for idx in [e.uv1 as usize, e.uv2 as usize] {
                self.normals[idx][0] += n[0];
                self.normals[idx][1] += n[1];
            }
        }
        for n in &mut self.normals {
            let len = (n[0] * n[0] + n[1] * n[1]).sqrt();
            if len > 0.0 { n[0] /= len; n[1] /= len; }
        }
        let island_count = self.mesh.loops.iter().map(|l| l.island + 1).max().unwrap_or(0);
        self.island_is_stitchable = vec![false; island_count];
        self.tris_per_island = vec![0; island_count];
        for f in &self.mesh.faces {
            if let Some(&first) = f.loops.first() {
                let island = self.mesh.loops[first].island;
                self.tris_per_island[island] += f.loops.len().saturating_sub(2) as u32;
            }
        }
        self.selection_stack = self.mesh.loops.iter().enumerate()
            .filter(|(_, l)| l.selected).map(|(i, _)| i).collect();
    }
    pub fn island_count(&self) -> usize { self.island_is_stitchable.len() }
}

#[derive(Clone, Debug)]
pub struct StitchStateContainer {
    pub clear_seams: bool, pub use_limit: bool, pub limit_dist: f32,
    pub snap_islands: bool, pub midpoints: bool, pub mode: StitchMode,
    pub static_island: i32, pub states: Vec<StitchState>,
    pub active_object_index: i32, pub ignore_seam_boundary: bool,
    pub only_selected_uvs: bool,
}
impl Default for StitchStateContainer {
    fn default() -> Self {
        Self { clear_seams: true, use_limit: false, limit_dist: 0.01,
            snap_islands: true, midpoints: false, mode: StitchMode::Vertex,
            static_island: STITCH_NO_PREVIEW, states: Vec::new(),
            active_object_index: 0, ignore_seam_boundary: false, only_selected_uvs: true }
    }
}
impl StitchStateContainer {
    pub fn objects_len(&self) -> usize { self.states.len() }
    pub fn delete_all(&mut self) { self.states.clear(); }
}

pub fn stitch_header(container: &StitchStateContainer, stitchable: usize, total: usize) -> String {
    format!(
        "Stitch: {} of {} elements stitchable | Mode: {} | Limit: {} | Snap Islands: {} | Midpoint: {}",
        stitchable, total,
        if container.mode == StitchMode::Edge { "Edge" } else { "Vertex" },
        if container.use_limit { format!("{:.4}", container.limit_dist) } else { "off".into() },
        if container.snap_islands { "on" } else { "off" },
        if container.midpoints { "on" } else { "off" },
    )
}
pub fn stitch_uv_rotate(uv: [f32; 2], center: [f32; 2], angle: f32, aspect: f32) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    let d = [(uv[0] - center[0]) * aspect, uv[1] - center[1]];
    [center[0] + (d[0] * c - d[1] * s) / aspect, center[1] + d[0] * s + d[1] * c]
}
fn dist(a: [f32; 2], b: [f32; 2], aspect: f32) -> f32 {
    (((a[0] - b[0]) * aspect).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Two UVs can stitch when they share a mesh vertex, sit on different
/// islands (or separated UV groups), and respect the distance limit.
pub fn check_uvs_stitchable(state: &StitchState, a: usize, b: usize,
                            use_limit: bool, limit: f32) -> bool {
    let (la, lb) = (&state.mesh.loops[a], &state.mesh.loops[b]);
    if la.vert != lb.vert || a == b { return false; }
    if state.map[a] == state.map[b] { return false; }
    if use_limit && dist(la.uv, lb.uv, state.aspect) > limit { return false; }
    true
}
/// Edges stitch when they are the same mesh edge seen from two islands
/// with matching endpoints (either orientation).
pub fn check_edges_stitchable(state: &StitchState, ea: usize, eb: usize,
                              use_limit: bool, limit: f32) -> bool {
    let (a, b) = (&state.uvedges[ea], &state.uvedges[eb]);
    let la = &state.mesh.loops[a.uv1 as usize];
    let lb = &state.mesh.loops[b.uv1 as usize];
    if la.edge != lb.edge { return false; }
    let same = state.mesh.loops[a.uv1 as usize].vert == state.mesh.loops[b.uv1 as usize].vert
        && state.mesh.loops[a.uv2 as usize].vert == state.mesh.loops[b.uv2 as usize].vert;
    let flipped = state.mesh.loops[a.uv1 as usize].vert == state.mesh.loops[b.uv2 as usize].vert
        && state.mesh.loops[a.uv2 as usize].vert == state.mesh.loops[b.uv1 as usize].vert;
    if !same && !flipped { return false; }
    if use_limit {
        let d1 = dist(state.mesh.loops[a.uv1 as usize].uv,
                      state.mesh.loops[b.uv1 as usize].uv, state.aspect);
        if d1 > limit { return false; }
    }
    true
}
pub fn determine_uv_stitchability(state: &mut StitchState, use_limit: bool, limit: f32,
                                  only_selected: bool) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    let mut by_vert: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, l) in state.mesh.loops.iter().enumerate() {
        if only_selected && !l.selected { continue; }
        by_vert.entry(l.vert).or_default().push(i);
    }
    for group in by_vert.values() {
        for i in 0..group.len() {
            for j in (i + 1)..group.len() {
                if check_uvs_stitchable(state, group[i], group[j], use_limit, limit) {
                    pairs.push((group[i], group[j]));
                    state.mesh.loops[group[i]].flag |= STITCH_STITCHABLE;
                    state.mesh.loops[group[j]].flag |= STITCH_STITCHABLE;
                    let (ia, ib) = (state.mesh.loops[group[i]].island, state.mesh.loops[group[j]].island);
                    if ia < state.island_is_stitchable.len() { state.island_is_stitchable[ia] = true; }
                    if ib < state.island_is_stitchable.len() { state.island_is_stitchable[ib] = true; }
                }
            }
        }
    }
    pairs
}
pub fn determine_uv_edge_stitchability(state: &StitchState, use_limit: bool, limit: f32)
    -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for i in 0..state.uvedges.len() {
        for j in (i + 1)..state.uvedges.len() {
            if check_edges_stitchable(state, i, j, use_limit, limit) { pairs.push((i, j)); }
        }
    }
    pairs
}
pub fn island_pair_excluded(static_island: i32, island_a: usize, island_b: usize) -> bool {
    static_island >= 0 && island_a != static_island as usize && island_b != static_island as usize
        && island_a == island_b
}

/// Mean translation/rotation that would snap `island` onto its stitch
/// partners, from the supplied stitch pairs.
pub fn calculate_island_snapping(state: &StitchState, island: usize,
                                 pairs: &[(usize, usize)]) -> IslandStitchData {
    let mut data = IslandStitchData::default();
    let mut avg = UvVertAverage::default();
    let mut median = UvVertAverage::default();
    for &(a, b) in pairs {
        let (la, lb) = (&state.mesh.loops[a], &state.mesh.loops[b]);
        let (from, to) = if la.island == island && lb.island != island {
            (la.uv, lb.uv)
        } else if lb.island == island && la.island != island {
            (lb.uv, la.uv)
        } else { continue };
        avg.add([to[0] - from[0], to[1] - from[1]]);
        median.add(from);
        data.num_elements += 1;
    }
    if let Some(t) = avg.average() { data.translation = t; }
    if let Some(m) = median.average() { data.median_point = m; }
    data.stitchable_candidate = data.num_elements > 0;
    data.all_boundaries_are_seams = state.mesh.loops.iter()
        .filter(|l| l.island == island)
        .all(|l| state.mesh.edges.get(l.edge).map(|e| !e.boundary || e.seam).unwrap_or(true));
    data
}
/// Rotation aligning an island edge direction with its partner edge.
pub fn island_calculate_edge_rotation(state: &StitchState, ea: usize, eb: usize) -> f32 {
    let dir = |e: &UvEdge| {
        let a = state.mesh.loops[e.uv1 as usize].uv;
        let b = state.mesh.loops[e.uv2 as usize].uv;
        [(b[0] - a[0]) * state.aspect, b[1] - a[1]]
    };
    let (da, db) = (dir(&state.uvedges[ea]), dir(&state.uvedges[eb]));
    let cross = da[0] * db[1] - da[1] * db[0];
    let dot = da[0] * db[0] + da[1] * db[1];
    if cross == 0.0 && dot == 0.0 { 0.0 } else { cross.atan2(dot) }
}
/// Rotation from averaged 2D normals at stitch vertices.
pub fn island_calculate_vert_rotation(state: &StitchState, pairs: &[(usize, usize)],
                                      island: usize) -> f32 {
    let mut cross_sum = 0.0f32;
    let mut dot_sum = 0.0f32;
    for &(a, b) in pairs {
        let (from, to) = if state.mesh.loops[a].island == island { (a, b) }
            else if state.mesh.loops[b].island == island { (b, a) } else { continue };
        let (na, nb) = (state.normals[from], state.normals[to]);
        cross_sum += na[0] * nb[1] - na[1] * nb[0];
        dot_sum += na[0] * nb[0] + na[1] * nb[1];
    }
    if cross_sum == 0.0 && dot_sum == 0.0 { 0.0 } else { cross_sum.atan2(dot_sum) }
}

/// Linked UV edges: groups of uvedges sharing the same mesh edge.
pub fn uv_edge_generate_linked_edges(state: &mut StitchState) {
    let mut by_edge: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, e) in state.uvedges.iter().enumerate() {
        by_edge.entry(state.mesh.loops[e.uv1 as usize].edge).or_default().push(i);
    }
    for group in by_edge.values() {
        for (pos, &idx) in group.iter().enumerate() {
            state.uvedges[idx].first = group.first().copied();
            state.uvedges[idx].next = group.get(pos + 1).copied();
        }
    }
}

/// Build preview buffers: stitchable/unstitchable points and static tris.
pub fn build_preview(state: &mut StitchState, pairs: &[(usize, usize)], static_island: i32) {
    let preview = &mut state.stitch_preview;
    preview.clear();
    let stitchable: HashSet<usize> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
    for (i, l) in state.mesh.loops.iter().enumerate() {
        if !l.selected { continue; }
        if stitchable.contains(&i) {
            preview.preview_stitchable.extend_from_slice(&l.uv);
        } else {
            preview.preview_unstitchable.extend_from_slice(&l.uv);
        }
    }
    for f in &state.mesh.faces {
        if f.hidden || f.loops.len() < 3 { continue; }
        preview.uvs_per_polygon.push(f.loops.len() as u32);
        for &l in &f.loops {
            preview.preview_polys.extend_from_slice(&state.mesh.loops[l].uv);
        }
        let island = state.mesh.loops[f.loops[0]].island;
        if static_island >= 0 && island == static_island as usize {
            for i in 1..f.loops.len() - 1 {
                for &l in &[f.loops[0], f.loops[i], f.loops[i + 1]] {
                    preview.static_tris.extend_from_slice(&state.mesh.loops[l].uv);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StitchResult { pub stitched_pairs: usize, pub moved_loops: usize, pub cleared_seams: usize }

/// Perform stitching. With `snap_islands`, whole non-static islands are
/// translated (and optionally rotated in edge mode) before welding;
/// otherwise only the stitch vertices move, to the midpoint or to the
/// static island's position.
pub fn stitch_exec(container: &mut StitchStateContainer) -> StitchResult {
    let mut total = StitchResult::default();
    for state in &mut container.states {
        let pairs = determine_uv_stitchability(
            state, container.use_limit, container.limit_dist, container.only_selected_uvs);
        total.stitched_pairs += pairs.len();
        if pairs.is_empty() { continue; }

        if container.snap_islands {
            let islands: HashSet<usize> = pairs.iter()
                .flat_map(|&(a, b)| [state.mesh.loops[a].island, state.mesh.loops[b].island])
                .collect();
            for island in islands {
                if container.static_island >= 0 && island == container.static_island as usize {
                    continue;
                }
                // Only move an island if it stitches to a different island;
                // when no static island is set, move the higher index.
                let partner_islands: HashSet<usize> = pairs.iter().filter_map(|&(a, b)| {
                    let (ia, ib) = (state.mesh.loops[a].island, state.mesh.loops[b].island);
                    if ia == island && ib != island { Some(ib) }
                    else if ib == island && ia != island { Some(ia) } else { None }
                }).collect();
                if partner_islands.is_empty() { continue; }
                if container.static_island < 0
                    && partner_islands.iter().all(|&p| p > island) { continue; }
                let snap = calculate_island_snapping(state, island, &pairs);
                let rotation = if container.mode == StitchMode::Edge {
                    island_calculate_vert_rotation(state, &pairs, island)
                } else { 0.0 };
                for l in &mut state.mesh.loops {
                    if l.island == island {
                        if rotation != 0.0 {
                            l.uv = stitch_uv_rotate(l.uv, snap.median_point, rotation, state.aspect);
                        }
                        l.uv[0] += snap.translation[0];
                        l.uv[1] += snap.translation[1];
                        total.moved_loops += 1;
                    }
                }
            }
        }
        // Weld each pair to a common position.
        for &(a, b) in &pairs {
            let (ua, ub) = (state.mesh.loops[a].uv, state.mesh.loops[b].uv);
            let target = if container.midpoints {
                [(ua[0] + ub[0]) * 0.5, (ua[1] + ub[1]) * 0.5]
            } else if container.static_island >= 0
                && state.mesh.loops[b].island == container.static_island as usize {
                ub
            } else { ua };
            // Move every coincident loop of both groups.
            for idx in [a, b] {
                let rep = state.map[idx];
                for i in 0..state.mesh.loops.len() {
                    if state.map[i] == rep && state.mesh.loops[i].uv != target {
                        state.mesh.loops[i].uv = target;
                        total.moved_loops += 1;
                    }
                }
            }
            if container.clear_seams {
                for idx in [a, b] {
                    let edge = state.mesh.loops[idx].edge;
                    if let Some(e) = state.mesh.edges.get_mut(edge) {
                        if e.seam { e.seam = false; total.cleared_seams += 1; }
                    }
                }
            }
        }
    }
    total
}

/// Original-bounds helper: mark islands containing selected faces.
pub fn orig_bounds_init(state: &mut StitchState) {
    let mut flags = vec![false; state.island_count()];
    for l in &state.mesh.loops {
        if l.selected && l.island < flags.len() { flags[l.island] = true; }
    }
    state.orig_bounds = Some(StitchStateOrigBounds { island_has_selected: flags });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub register: bool, pub undo: bool, pub poll: &'static str,
    pub properties: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[OperatorDef {
    idname: "UV_OT_stitch", name: "Stitch",
    description: "Stitch selected UV vertices by proximity",
    register: true, undo: true, poll: "ED_operator_uvedit",
    properties: &["use_limit", "snap_islands", "limit", "static_island",
        "active_object_index", "midpoint_snap", "clear_seams", "mode",
        "stored_mode", "selection", "objects_selection_count"],
}];
/// Property defaults from the upstream registration.
pub fn stitch_defaults() -> StitchStateContainer { StitchStateContainer::default() }

#[cfg(test)]
mod tests {
    use super::*;
    fn two_islands() -> StitchState {
        // Two quads sharing verts 1,2 in 3D but split in UV.
        let mut mesh = StitchMesh::default();
        for i in 0..7 { mesh.edges.push(StitchEdge { verts: [i, i + 1], seam: i == 1, boundary: i == 1 }); }
        let verts = [[0,1,2,3],[1,4,5,2]];
        let edges = [[0,1,2,3],[4,5,6,1]];
        let uvs = [[[0.,0.],[0.5,0.],[0.5,0.5],[0.,0.5]],
                   [[0.6,0.],[1.,0.],[1.,0.5],[0.6,0.5]]];
        for fi in 0..2 {
            let mut loops = Vec::new();
            for i in 0..4 {
                loops.push(mesh.loops.len());
                mesh.loops.push(StitchLoop { uv: uvs[fi][i], vert: verts[fi][i],
                    edge: edges[fi][i], face: fi, island: fi, selected: true, flag: 0 });
            }
            mesh.faces.push(StitchFace { loops, hidden: false });
        }
        StitchState::new(mesh, 1.0)
    }
    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS[0].idname, "UV_OT_stitch");
        assert_eq!(STITCH_MODE_ITEMS[1].identifier, "EDGE");
        assert_eq!(stitch_defaults().limit_dist, 0.01);
        assert!(stitch_defaults().snap_islands && stitch_defaults().clear_seams);
    }
    #[test]
    fn stitchability_and_limit() {
        let mut s = two_islands();
        let pairs = determine_uv_stitchability(&mut s, false, 0.0, true);
        assert_eq!(pairs.len(), 2);
        let mut s = two_islands();
        assert!(determine_uv_stitchability(&mut s, true, 0.01, true).is_empty());
        assert!(check_uvs_stitchable(&s, 1, 4, true, 0.2));
    }
    #[test]
    fn stitch_welds_and_clears_seam() {
        let mut c = StitchStateContainer::default();
        c.states.push(two_islands());
        let r = stitch_exec(&mut c);
        assert_eq!(r.stitched_pairs, 2);
        let s = &c.states[0];
        assert_eq!(s.mesh.loops[1].uv, s.mesh.loops[4].uv);
        assert_eq!(s.mesh.loops[2].uv, s.mesh.loops[7].uv);
        assert!(!s.mesh.edges[1].seam);
    }
    #[test]
    fn midpoint_snap() {
        let mut c = StitchStateContainer { snap_islands: false, midpoints: true, ..Default::default() };
        c.states.push(two_islands());
        stitch_exec(&mut c);
        assert!((c.states[0].mesh.loops[1].uv[0] - 0.55).abs() < 1e-6);
    }
    #[test]
    fn preview_and_header() {
        let mut s = two_islands();
        let pairs = determine_uv_stitchability(&mut s, false, 0.0, true);
        build_preview(&mut s, &pairs, 0);
        assert_eq!(s.stitch_preview.num_polys(), 2);
        assert_eq!(s.stitch_preview.num_stitchable(), 4);
        assert_eq!(s.stitch_preview.num_static_tris(), 2);
        let c = StitchStateContainer::default();
        assert!(stitch_header(&c, 4, 8).contains("4 of 8"));
    }
    #[test]
    fn rotation_and_average() {
        let uv = stitch_uv_rotate([1.0, 0.0], [0.0, 0.0], std::f32::consts::FRAC_PI_2, 1.0);
        assert!(uv[0].abs() < 1e-6 && (uv[1] - 1.0).abs() < 1e-6);
        let mut avg = UvVertAverage::default();
        avg.add([0.0, 0.0]); avg.add([1.0, 1.0]);
        assert_eq!(avg.average(), Some([0.5, 0.5]));
    }
    #[test]
    fn state_init_slicing() {
        let init = StitchStateInit {
            objects_selection_count: vec![2, 1],
            selected_uvs: vec![UvElementId::default(); 3],
        };
        assert_eq!(init.slice_for_object(1).len(), 1);
        assert!(init.slice_for_object(5).is_empty());
    }
}
