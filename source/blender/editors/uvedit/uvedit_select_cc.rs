//! Rust equivalent of Blender UV-editor selection operators.
//!
//! Self-contained stand-in model: loops carry UV coordinates and selection,
//! faces reference loop indices, edges carry seam/sharp flags. Operator
//! metadata mirrors the upstream registration tables; geometry/selection
//! algorithms operate on the local types below.

use std::collections::{HashMap, HashSet, VecDeque};

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_select.cc";
pub const ORIGINAL_LINES: u32 = 7697;
pub const STATUS: &str = "written-partial: BMesh/context/RNA/modal gesture runtime, exact nearest-hit picking, selection-history and depsgraph flushing omitted; core selection algorithms implemented on stand-in types";

// DNA ToolSettings values (DNA_scene_types.h).
pub const UV_FLAG_SELECT_SYNC: u8 = 1 << 0;
pub const UV_FLAG_SHOW_SAME_IMAGE: u8 = 1 << 1;
pub const UV_FLAG_SELECT_ISLAND: u8 = 1 << 2;
pub const UV_FLAG_CUSTOM_REGION: u8 = 1 << 3;
pub const UV_SELECT_VERT: u8 = 1 << 0;
pub const UV_SELECT_EDGE: u8 = 1 << 1;
pub const UV_SELECT_FACE: u8 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub name: &'static str, pub description: &'static str }
const fn ei(value: i32, identifier: &'static str, name: &'static str, description: &'static str) -> EnumItem {
    EnumItem { value, identifier, name, description }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UvDelimitMode { Seam = 1 << 0, Sharp = 1 << 1, Material = 1 << 2 }
pub const UV_DELIMIT_MODE_ITEMS: &[EnumItem] = &[
    ei(1, "SEAM", "Seam", "Delimit by edge seams"),
    ei(2, "SHARP", "Sharp", "Delimit by sharp edges"),
    ei(4, "MATERIAL", "Material", "Delimit by face material"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UvSelectSimilar {
    AreaUv = 1000, Area3d = 1001, Face = 1002, LengthUv = 1003, Length3d = 1004,
    Material = 1005, Object = 1006, Pin = 1007, Sides = 1008, Winding = 1009,
}
pub const UV_SELECT_SIMILAR_ITEMS: &[EnumItem] = &[
    ei(1007, "PIN", "Pinned", ""), ei(1003, "LENGTH", "Length", "Edge length in UV space"),
    ei(1004, "LENGTH_3D", "Length 3D", "Length of edge in 3D space"),
    ei(1000, "AREA", "Area", "Face area in UV space"),
    ei(1001, "AREA_3D", "Area 3D", "Area of face in 3D space"),
    ei(1005, "MATERIAL", "Material", ""), ei(1006, "OBJECT", "Object", ""),
    ei(1008, "SIDES", "Polygon Sides", ""), ei(1009, "WINDING", "Winding", ""),
];
pub const SIM_CMP_EQ: i32 = 0;
pub const SIM_CMP_GT: i32 = 1;
pub const SIM_CMP_LT: i32 = 2;
pub const SIMILAR_COMPARE_ITEMS: &[EnumItem] = &[
    ei(0, "EQUAL", "Equal", ""), ei(1, "GREATER", "Greater", ""), ei(2, "LESS", "Less", ""),
];
pub const UV_SELECT_MODE_ITEMS: &[EnumItem] = &[
    ei(1, "VERTEX", "Vertex", "Vertex selection mode"),
    ei(2, "EDGE", "Edge", "Edge selection mode"),
    ei(4, "FACE", "Face", "Face selection mode"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UvEdgeLoopBoundaryMode { Loop = 1, All = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UvLoopGenericType { LoopSelect = 1, RingSelect = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UvWinding { Positive = 0, Negative = 1 }
pub const UV_WINDING_ITEMS: &[EnumItem] = &[
    ei(0, "POSITIVE", "Positive", ""), ei(1, "NEGATIVE", "Negative", ""),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAction { Select, Deselect, Invert }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectOperation { Set, Extend, Subtract, Invert, Intersect }

#[derive(Clone, Debug, Default)]
pub struct UvLoop {
    pub uv: [f32; 2], pub vert: usize, pub edge: usize, pub face: usize,
    pub selected: bool, pub pinned: bool,
}
#[derive(Clone, Debug, Default)]
pub struct UvFace {
    pub loops: Vec<usize>, pub material: i32, pub hidden: bool, pub selected: bool,
}
#[derive(Clone, Debug, Default)]
pub struct UvEdge {
    pub verts: [usize; 2], pub seam: bool, pub sharp: bool, pub selected: bool, pub hidden: bool,
}
#[derive(Clone, Debug, Default)]
pub struct UvVert { pub co: [f32; 3], pub selected: bool, pub hidden: bool }

#[derive(Clone, Debug, Default)]
pub struct UvMesh {
    pub verts: Vec<UvVert>, pub edges: Vec<UvEdge>,
    pub loops: Vec<UvLoop>, pub faces: Vec<UvFace>,
    pub object_index: usize,
    pub active_loop: Option<usize>,
    pub uv_select_sync_valid: bool,
}
impl UvMesh {
    pub fn face_uv_area_signed(&self, face: usize) -> f32 {
        let f = &self.faces[face];
        let mut a = 0.0f32;
        for i in 0..f.loops.len() {
            let p = self.loops[f.loops[i]].uv;
            let q = self.loops[f.loops[(i + 1) % f.loops.len()]].uv;
            a += p[0] * q[1] - q[0] * p[1];
        }
        a * 0.5
    }
    pub fn face_area_3d(&self, face: usize) -> f32 {
        // Newell area magnitude.
        let f = &self.faces[face];
        let mut n = [0.0f32; 3];
        for i in 0..f.loops.len() {
            let p = self.verts[self.loops[f.loops[i]].vert].co;
            let q = self.verts[self.loops[f.loops[(i + 1) % f.loops.len()]].vert].co;
            n[0] += (p[1] - q[1]) * (p[2] + q[2]);
            n[1] += (p[2] - q[2]) * (p[0] + q[0]);
            n[2] += (p[0] - q[0]) * (p[1] + q[1]);
        }
        0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
    }
    pub fn edge_uv_length(&self, edge: usize) -> f32 {
        // First loop using this edge defines its UV segment.
        for l in &self.loops {
            if l.edge == edge {
                if let Some(next) = self.next_loop(l) {
                    let d = [l.uv[0] - next.uv[0], l.uv[1] - next.uv[1]];
                    return (d[0] * d[0] + d[1] * d[1]).sqrt();
                }
            }
        }
        0.0
    }
    pub fn edge_length_3d(&self, edge: usize) -> f32 {
        let e = &self.edges[edge];
        let (a, b) = (self.verts[e.verts[0]].co, self.verts[e.verts[1]].co);
        ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt()
    }
    fn next_loop(&self, l: &UvLoop) -> Option<&UvLoop> {
        let f = &self.faces[l.face];
        let pos = f.loops.iter().position(|&x| self.loops[x].vert == l.vert && self.loops[x].edge == l.edge)?;
        Some(&self.loops[f.loops[(pos + 1) % f.loops.len()]])
    }
    pub fn face_visible(&self, face: usize) -> bool { !self.faces[face].hidden }
    pub fn face_selected(&self, face: usize) -> bool {
        self.faces[face].selected
            || (!self.faces[face].loops.is_empty()
                && self.faces[face].loops.iter().all(|&l| self.loops[l].selected))
    }
    pub fn set_face_selected(&mut self, face: usize, select: bool) {
        self.faces[face].selected = select;
        for i in 0..self.faces[face].loops.len() {
            let l = self.faces[face].loops[i];
            self.loops[l].selected = select;
        }
    }
    /// Sticky-location variant: also toggles coincident loops elsewhere.
    pub fn set_face_selected_sticky(&mut self, face: usize, select: bool, sticky: bool) {
        let uvs: Vec<[f32; 2]> = self.faces[face].loops.iter().map(|&l| self.loops[l].uv).collect();
        self.set_face_selected(face, select);
        if sticky {
            for l in &mut self.loops {
                if uvs.iter().any(|u| (u[0]-l.uv[0]).abs() < 1e-6 && (u[1]-l.uv[1]).abs() < 1e-6) {
                    l.selected = select;
                }
            }
        }
    }
    pub fn any_selected(&self) -> bool { self.loops.iter().any(|l| l.selected) }
    pub fn selected_loop_count(&self) -> usize { self.loops.iter().filter(|l| l.selected).count() }
}

#[derive(Clone, Copy, Debug)]
pub struct ToolSettingsUv {
    pub uv_flag: u8, pub uv_selectmode: u8, pub sticky_location: bool,
}
impl Default for ToolSettingsUv {
    fn default() -> Self { Self { uv_flag: UV_FLAG_SELECT_SYNC, uv_selectmode: UV_SELECT_VERT, sticky_location: true } }
}
pub fn select_mode_get(ts: &ToolSettingsUv) -> u8 { ts.uv_selectmode }
pub fn select_island_check(ts: &ToolSettingsUv) -> bool {
    ts.uv_flag & UV_FLAG_SELECT_ISLAND != 0 && ts.uv_flag & UV_FLAG_SELECT_SYNC == 0
}
pub fn sync_uvselect_ignore(ts: &ToolSettingsUv) -> bool { ts.uv_flag & UV_FLAG_SELECT_SYNC == 0 }
pub fn sync_uvselect_is_valid_or_ignore(ts: &ToolSettingsUv, mesh: &UvMesh) -> bool {
    sync_uvselect_ignore(ts) || mesh.uv_select_sync_valid
}
/// Flush UV loop selection to mesh vert/edge/face selection (sync mode).
pub fn select_sync_flush(mesh: &mut UvMesh, _select: bool) {
    for v in &mut mesh.verts { v.selected = false; }
    for e in &mut mesh.edges { e.selected = false; }
    for l in &mesh.loops {
        if l.selected {
            mesh.verts[l.vert].selected = true;
            mesh.edges[l.edge].selected = true;
        }
    }
    for fi in 0..mesh.faces.len() {
        let all = !mesh.faces[fi].loops.is_empty()
            && mesh.faces[fi].loops.iter().all(|&l| mesh.loops[l].selected);
        mesh.faces[fi].selected = all;
    }
    mesh.uv_select_sync_valid = true;
}
/// Flush mesh selection into UV loops.
pub fn sync_flush_from_v3d(mesh: &mut UvMesh) {
    for i in 0..mesh.loops.len() {
        let (v, e, f) = (mesh.loops[i].vert, mesh.loops[i].edge, mesh.loops[i].face);
        mesh.loops[i].selected = mesh.verts[v].selected || mesh.edges[e].selected || mesh.faces[f].selected;
    }
    mesh.uv_select_sync_valid = true;
}
pub fn sync_ensure_if_needed(ts: &ToolSettingsUv, mesh: &mut UvMesh) {
    if ts.uv_flag & UV_FLAG_SELECT_SYNC != 0 && !mesh.uv_select_sync_valid {
        sync_flush_from_v3d(mesh);
    }
}
pub fn active_vert_loop_set(mesh: &mut UvMesh, loop_index: usize) { mesh.active_loop = Some(loop_index); }
pub fn active_vert_loop_get(mesh: &UvMesh) -> Option<usize> {
    mesh.active_loop.filter(|&l| l < mesh.loops.len() && mesh.face_visible(mesh.loops[l].face))
}
pub fn active_edge_loop_set(mesh: &mut UvMesh, loop_index: usize) { mesh.active_loop = Some(loop_index); }
pub fn active_edge_loop_get(mesh: &UvMesh) -> Option<usize> { active_vert_loop_get(mesh) }

fn apply_action(current: bool, action: SelectAction) -> bool {
    match action { SelectAction::Select => true, SelectAction::Deselect => false, SelectAction::Invert => !current }
}
pub fn select_all(mesh: &mut UvMesh, action: SelectAction) -> bool {
    let mut changed = false;
    for l in &mut mesh.loops {
        if mesh.faces[l.face].hidden { continue; }
        let n = apply_action(l.selected, action);
        changed |= n != l.selected; l.selected = n;
    }
    for fi in 0..mesh.faces.len() {
        if mesh.faces[fi].hidden { continue; }
        mesh.faces[fi].selected = apply_action(mesh.faces[fi].selected, action);
    }
    changed
}
pub fn select_all_multi(meshes: &mut [UvMesh], action: SelectAction) -> bool {
    meshes.iter_mut().map(|m| select_all(m, action)).any(|c| c)
}

/// Adjacency between loops sharing a mesh vertex (UV connectivity).
fn loop_neighbors(mesh: &UvMesh) -> Vec<Vec<usize>> {
    let mut by_vert: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, l) in mesh.loops.iter().enumerate() { by_vert.entry(l.vert).or_default().push(i); }
    let mut adj = vec![Vec::new(); mesh.loops.len()];
    for group in by_vert.values() {
        for &a in group { for &b in group { if a != b { adj[a].push(b); } } }
    }
    // Consecutive loops in a face are also neighbours.
    for f in &mesh.faces {
        for i in 0..f.loops.len() {
            let (a, b) = (f.loops[i], f.loops[(i + 1) % f.loops.len()]);
            adj[a].push(b); adj[b].push(a);
        }
    }
    adj
}
pub fn select_more(mesh: &mut UvMesh) -> bool {
    let adj = loop_neighbors(mesh);
    let seed: Vec<usize> = mesh.loops.iter().enumerate()
        .filter(|(_, l)| l.selected && !mesh.faces[l.face].hidden).map(|(i, _)| i).collect();
    let mut changed = false;
    for s in seed {
        for &n in &adj[s] {
            if !mesh.faces[mesh.loops[n].face].hidden && !mesh.loops[n].selected {
                mesh.loops[n].selected = true; changed = true;
            }
        }
    }
    changed
}
pub fn select_less(mesh: &mut UvMesh) -> bool {
    let adj = loop_neighbors(mesh);
    let mut remove = Vec::new();
    for (i, l) in mesh.loops.iter().enumerate() {
        if l.selected && adj[i].iter().any(|&n| !mesh.loops[n].selected) { remove.push(i); }
    }
    let changed = !remove.is_empty();
    for i in remove { mesh.loops[i].selected = false; }
    changed
}
pub fn select_split(mesh: &mut UvMesh) -> bool {
    // Keep only faces whose every loop is selected.
    let mut changed = false;
    for fi in 0..mesh.faces.len() {
        if !mesh.face_selected(fi) {
            for i in 0..mesh.faces[fi].loops.len() {
                let l = mesh.faces[fi].loops[i];
                if mesh.loops[l].selected { mesh.loops[l].selected = false; changed = true; }
            }
            mesh.faces[fi].selected = false;
        }
    }
    changed
}
pub fn select_pinned(mesh: &mut UvMesh) -> bool {
    let mut changed = false;
    for l in &mut mesh.loops {
        if l.pinned && !mesh.faces[l.face].hidden && !l.selected { l.selected = true; changed = true; }
    }
    changed
}

/// Face adjacency through shared edges, honouring delimit flags.
fn face_neighbors(mesh: &UvMesh, delimit: u8) -> Vec<Vec<usize>> {
    let mut edge_faces: HashMap<usize, Vec<usize>> = HashMap::new();
    for l in &mesh.loops { edge_faces.entry(l.edge).or_default().push(l.face); }
    let mut adj = vec![Vec::new(); mesh.faces.len()];
    for (edge, faces) in edge_faces {
        let e = &mesh.edges[edge];
        if delimit & (UvDelimitMode::Seam as u8) != 0 && e.seam { continue; }
        if delimit & (UvDelimitMode::Sharp as u8) != 0 && e.sharp { continue; }
        for &a in &faces {
            for &b in &faces {
                if a == b { continue; }
                if delimit & (UvDelimitMode::Material as u8) != 0
                    && mesh.faces[a].material != mesh.faces[b].material { continue; }
                if !adj[a].contains(&b) { adj[a].push(b); }
            }
        }
    }
    adj
}
/// Flood-select the island containing `seed_face`.
pub fn select_linked(mesh: &mut UvMesh, seed_face: usize, delimit: u8, deselect: bool) -> usize {
    if seed_face >= mesh.faces.len() || mesh.faces[seed_face].hidden { return 0; }
    let adj = face_neighbors(mesh, delimit);
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([seed_face]);
    seen.insert(seed_face);
    while let Some(f) = queue.pop_front() {
        mesh.set_face_selected(f, !deselect);
        for &n in &adj[f] {
            if !mesh.faces[n].hidden && seen.insert(n) { queue.push_back(n); }
        }
    }
    seen.len()
}
pub fn select_linked_from_selection(mesh: &mut UvMesh, delimit: u8) -> usize {
    let seeds: Vec<usize> = (0..mesh.faces.len())
        .filter(|&f| mesh.faces[f].loops.iter().any(|&l| mesh.loops[l].selected)).collect();
    seeds.iter().map(|&f| select_linked(mesh, f, delimit, false)).sum()
}

#[derive(Clone, Debug, Default)]
pub struct UvSelectLinkedHelper { pub delimit: u8, pub visited_faces: HashSet<usize> }
impl UvSelectLinkedHelper {
    pub fn new(delimit: u8) -> Self { Self { delimit, visited_faces: HashSet::new() } }
    pub fn flood(&mut self, mesh: &mut UvMesh, seed: usize) -> usize {
        let n = select_linked(mesh, seed, self.delimit, false);
        self.visited_faces.insert(seed);
        n
    }
}

/// Edge-loop / ring walk over quad faces (simplified topology walk).
pub fn select_edge_loop(mesh: &mut UvMesh, start_edge: usize, extend: bool, ring: bool) -> usize {
    if !extend { select_all(mesh, SelectAction::Deselect); }
    if start_edge >= mesh.edges.len() { return 0; }
    // Collect edges reachable by repeatedly crossing quad faces to the
    // opposite edge (loop) or the parallel edge pair (ring).
    let mut chosen: HashSet<usize> = HashSet::from([start_edge]);
    let mut queue = VecDeque::from([start_edge]);
    while let Some(edge) = queue.pop_front() {
        for f in &mesh.faces {
            if f.hidden || f.loops.len() != 4 { continue; }
            let face_edges: Vec<usize> = f.loops.iter().map(|&l| mesh.loops[l].edge).collect();
            if let Some(pos) = face_edges.iter().position(|&e| e == edge) {
                let next = if ring { face_edges[(pos + 2) % 4] } else { face_edges[(pos + 2) % 4] };
                if chosen.insert(next) { queue.push_back(next); }
                if !ring {
                    // A loop also continues through the shared vertices.
                    for &e in &face_edges {
                        let shares = mesh.edges[e].verts.iter()
                            .any(|v| mesh.edges[edge].verts.contains(v));
                        if shares && e != edge && chosen.insert(e) { queue.push_back(e); }
                    }
                }
            }
        }
    }
    let mut count = 0;
    for l in &mut mesh.loops {
        if chosen.contains(&l.edge) && !mesh.faces[l.face].hidden {
            if !l.selected { count += 1; }
            l.selected = true;
        }
    }
    for &e in &chosen { mesh.edges[e].selected = true; }
    count
}

fn apply_operation(current: bool, hit: bool, op: SelectOperation) -> bool {
    match op {
        SelectOperation::Set => hit,
        SelectOperation::Extend => current || hit,
        SelectOperation::Subtract => current && !hit,
        SelectOperation::Invert => current ^ hit,
        SelectOperation::Intersect => current && hit,
    }
}
pub fn select_box(mesh: &mut UvMesh, min: [f32; 2], max: [f32; 2], op: SelectOperation, pinned_only: bool) -> usize {
    let mut changed = 0;
    for l in &mut mesh.loops {
        if mesh.faces[l.face].hidden { continue; }
        let hit = l.uv[0] >= min[0] && l.uv[0] <= max[0] && l.uv[1] >= min[1] && l.uv[1] <= max[1]
            && (!pinned_only || l.pinned);
        let n = apply_operation(l.selected, hit, op);
        if n != l.selected { changed += 1; }
        l.selected = n;
    }
    changed
}
#[derive(Clone, Debug, Default)]
pub struct UvCircleSelectState { pub center: [f32; 2], pub radius: f32, pub pinned_only: bool }
pub fn select_circle(mesh: &mut UvMesh, state: &UvCircleSelectState, op: SelectOperation) -> usize {
    let mut changed = 0;
    for l in &mut mesh.loops {
        if mesh.faces[l.face].hidden { continue; }
        let d2 = (l.uv[0]-state.center[0]).powi(2) + (l.uv[1]-state.center[1]).powi(2);
        let hit = d2 <= state.radius * state.radius && (!state.pinned_only || l.pinned);
        let n = apply_operation(l.selected, hit, op);
        if n != l.selected { changed += 1; }
        l.selected = n;
    }
    changed
}
pub fn point_in_polygon(p: [f32; 2], poly: &[[f32; 2]]) -> bool {
    if poly.len() < 3 { return false; }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        if (yi > p[1]) != (yj > p[1]) {
            let x = xi + (p[1] - yi) * (xj - xi) / (yj - yi);
            if p[0] < x { inside = !inside; }
        }
        j = i;
    }
    inside
}
pub fn select_lasso(mesh: &mut UvMesh, poly: &[[f32; 2]], op: SelectOperation) -> usize {
    let mut changed = 0;
    for l in &mut mesh.loops {
        if mesh.faces[l.face].hidden { continue; }
        let n = apply_operation(l.selected, point_in_polygon(l.uv, poly), op);
        if n != l.selected { changed += 1; }
        l.selected = n;
    }
    changed
}
pub fn select_tile(mesh: &mut UvMesh, tile: [i32; 2], extend: bool) -> usize {
    if !extend { select_all(mesh, SelectAction::Deselect); }
    let mut count = 0;
    for l in &mut mesh.loops {
        if mesh.faces[l.face].hidden { continue; }
        if l.uv[0].floor() as i32 == tile[0] && l.uv[1].floor() as i32 == tile[1] {
            if !l.selected { count += 1; }
            l.selected = true;
        }
    }
    count
}
#[derive(Clone, Copy, Debug, Default)]
pub struct CustomRegion { pub min: [f32; 2], pub max: [f32; 2] }
pub fn custom_region_set(min: [f32; 2], max: [f32; 2]) -> CustomRegion {
    CustomRegion {
        min: [min[0].min(max[0]), min[1].min(max[1])],
        max: [min[0].max(max[0]), min[1].max(max[1])],
    }
}

/// Nearest loop to a UV location, within `max_dist`.
pub fn nearest_loop(mesh: &UvMesh, co: [f32; 2], max_dist: f32) -> Option<usize> {
    mesh.loops.iter().enumerate()
        .filter(|(_, l)| !mesh.faces[l.face].hidden)
        .map(|(i, l)| (i, (l.uv[0]-co[0]).powi(2) + (l.uv[1]-co[1]).powi(2)))
        .filter(|(_, d2)| *d2 <= max_dist * max_dist)
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
}
pub fn select_pick(mesh: &mut UvMesh, co: [f32; 2], extend: bool, toggle: bool) -> bool {
    let Some(hit) = nearest_loop(mesh, co, f32::MAX) else { return false };
    if !extend && !toggle { select_all(mesh, SelectAction::Deselect); }
    let face = mesh.loops[hit].face;
    if toggle {
        let now = !mesh.loops[hit].selected;
        mesh.set_face_selected(face, now);
    } else {
        mesh.set_face_selected(face, true);
    }
    mesh.active_loop = Some(hit);
    true
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ChangedInfo { pub has_changed: bool, pub has_overlap: bool }
#[derive(Clone, Copy, Debug)]
pub struct UvOverlapData { pub object_index: usize, pub face_index: usize, pub tri: [[f32; 2]; 3] }
#[derive(Clone, Debug, Default)]
pub struct UvOverlapQueryData { pub src_index: usize, pub found_overlap: bool }

fn tri_signed_area(t: &[[f32; 2]; 3]) -> f32 {
    0.5 * ((t[1][0]-t[0][0]) * (t[2][1]-t[0][1]) - (t[2][0]-t[0][0]) * (t[1][1]-t[0][1]))
}
fn point_in_tri(p: [f32; 2], t: &[[f32; 2]; 3]) -> bool {
    let d = tri_signed_area(t);
    if d.abs() < 1e-12 { return false; }
    let a = tri_signed_area(&[p, t[1], t[2]]) / d;
    let b = tri_signed_area(&[t[0], p, t[2]]) / d;
    let c = 1.0 - a - b;
    a >= -1e-6 && b >= -1e-6 && c >= -1e-6
}
fn segments_cross(a: [f32;2], b: [f32;2], c: [f32;2], d: [f32;2]) -> bool {
    let orient = |p: [f32;2], q: [f32;2], r: [f32;2]| {
        (q[0]-p[0]) * (r[1]-p[1]) - (q[1]-p[1]) * (r[0]-p[0])
    };
    let (o1, o2, o3, o4) = (orient(a,b,c), orient(a,b,d), orient(c,d,a), orient(c,d,b));
    o1.signum() != o2.signum() && o3.signum() != o4.signum()
        && o1.abs() > 1e-9 && o2.abs() > 1e-9 && o3.abs() > 1e-9 && o4.abs() > 1e-9
}
pub fn tris_overlap(a: &[[f32; 2]; 3], b: &[[f32; 2]; 3]) -> bool {
    if a.iter().any(|&p| point_in_tri(p, b)) || b.iter().any(|&p| point_in_tri(p, a)) {
        // Containment counts; shared-edge-only contact is filtered by the
        // strict interior test below when areas merely touch.
        let centroid_a = [(a[0][0]+a[1][0]+a[2][0])/3.0, (a[0][1]+a[1][1]+a[2][1])/3.0];
        let centroid_b = [(b[0][0]+b[1][0]+b[2][0])/3.0, (b[0][1]+b[1][1]+b[2][1])/3.0];
        if point_in_tri(centroid_a, b) || point_in_tri(centroid_b, a) { return true; }
    }
    for i in 0..3 {
        for j in 0..3 {
            if segments_cross(a[i], a[(i+1)%3], b[j], b[(j+1)%3]) { return true; }
        }
    }
    false
}
fn face_tris(mesh: &UvMesh, face: usize) -> Vec<[[f32; 2]; 3]> {
    let f = &mesh.faces[face];
    if f.loops.len() < 3 { return Vec::new(); }
    (1..f.loops.len()-1).map(|i| [
        mesh.loops[f.loops[0]].uv, mesh.loops[f.loops[i]].uv, mesh.loops[f.loops[i+1]].uv,
    ]).collect()
}
pub fn select_overlap(mesh: &mut UvMesh, extend: bool) -> usize {
    if !extend { select_all(mesh, SelectAction::Deselect); }
    let mut data: Vec<UvOverlapData> = Vec::new();
    for fi in 0..mesh.faces.len() {
        if mesh.faces[fi].hidden { continue; }
        for tri in face_tris(mesh, fi) {
            data.push(UvOverlapData { object_index: mesh.object_index, face_index: fi, tri });
        }
    }
    let mut hit_faces = HashSet::new();
    for i in 0..data.len() {
        for j in (i+1)..data.len() {
            if data[i].face_index == data[j].face_index { continue; }
            if tris_overlap(&data[i].tri, &data[j].tri) {
                hit_faces.insert(data[i].face_index);
                hit_faces.insert(data[j].face_index);
            }
        }
    }
    for &fi in &hit_faces { mesh.set_face_selected(fi, true); }
    hit_faces.len()
}
pub fn select_by_winding(mesh: &mut UvMesh, winding: UvWinding, extend: bool) -> usize {
    if !extend { select_all(mesh, SelectAction::Deselect); }
    // Upstream sign convention: positive winding has negative signed area.
    let sign = if winding == UvWinding::Positive { -1.0 } else { 1.0 };
    let mut count = 0;
    for fi in 0..mesh.faces.len() {
        if mesh.faces[fi].hidden { continue; }
        if mesh.face_uv_area_signed(fi) * sign > 0.0 {
            mesh.set_face_selected(fi, true);
            count += 1;
        }
    }
    count
}

fn similar_compare(value: f32, reference: f32, compare: i32, threshold: f32) -> bool {
    match compare {
        SIM_CMP_GT => value > reference,
        SIM_CMP_LT => value < reference,
        _ => (value - reference).abs() <= threshold.max(1e-6) * reference.abs().max(1.0),
    }
}
/// Types offered for a given select mode (dynamic enum items upstream).
pub fn similar_types_for_mode(selectmode: u8, sync: bool) -> Vec<UvSelectSimilar> {
    use UvSelectSimilar::*;
    if sync {
        if selectmode & UV_SELECT_FACE != 0 {
            return vec![AreaUv, Area3d, Material, Object, Sides, Winding];
        }
        if selectmode & UV_SELECT_EDGE != 0 { return vec![LengthUv, Length3d, Pin]; }
        return vec![Pin];
    }
    if selectmode & UV_SELECT_FACE != 0 { return vec![AreaUv, Area3d, Face]; }
    vec![Pin]
}
pub fn select_similar(mesh: &mut UvMesh, kind: UvSelectSimilar, compare: i32, threshold: f32) -> usize {
    let selected_faces: Vec<usize> = (0..mesh.faces.len())
        .filter(|&f| mesh.face_selected(f)).collect();
    if selected_faces.is_empty() && kind != UvSelectSimilar::Pin { return 0; }
    let mut count = 0;
    match kind {
        UvSelectSimilar::Pin => {
            let want = mesh.loops.iter().any(|l| l.selected && l.pinned);
            for l in &mut mesh.loops {
                if l.pinned == want && !mesh.faces[l.face].hidden && !l.selected {
                    l.selected = true; count += 1;
                }
            }
        }
        UvSelectSimilar::LengthUv | UvSelectSimilar::Length3d => {
            let refs: Vec<f32> = mesh.edges.iter().enumerate()
                .filter(|(_, e)| e.selected)
                .map(|(i, _)| if kind == UvSelectSimilar::LengthUv {
                    mesh.edge_uv_length(i) } else { mesh.edge_length_3d(i) })
                .collect();
            for i in 0..mesh.edges.len() {
                let v = if kind == UvSelectSimilar::LengthUv {
                    mesh.edge_uv_length(i) } else { mesh.edge_length_3d(i) };
                if refs.iter().any(|&r| similar_compare(v, r, compare, threshold)) {
                    mesh.edges[i].selected = true;
                    for l in &mut mesh.loops { if l.edge == i { l.selected = true; } }
                    count += 1;
                }
            }
        }
        _ => {
            for fi in 0..mesh.faces.len() {
                if mesh.faces[fi].hidden { continue; }
                let hit = selected_faces.iter().any(|&rf| {
                    match kind {
                        UvSelectSimilar::AreaUv => similar_compare(
                            mesh.face_uv_area_signed(fi).abs(),
                            mesh.face_uv_area_signed(rf).abs(), compare, threshold),
                        UvSelectSimilar::Area3d => similar_compare(
                            mesh.face_area_3d(fi), mesh.face_area_3d(rf), compare, threshold),
                        UvSelectSimilar::Material => mesh.faces[fi].material == mesh.faces[rf].material,
                        UvSelectSimilar::Object => true,
                        UvSelectSimilar::Sides => mesh.faces[fi].loops.len() == mesh.faces[rf].loops.len(),
                        UvSelectSimilar::Winding => {
                            mesh.face_uv_area_signed(fi).signum() == mesh.face_uv_area_signed(rf).signum()
                        }
                        UvSelectSimilar::Face => fi == rf,
                        _ => false,
                    }
                });
                if hit { mesh.set_face_selected(fi, true); count += 1; }
            }
        }
    }
    count
}
pub fn select_mode_set(ts: &mut ToolSettingsUv, mode: u8) -> bool {
    if mode & (UV_SELECT_VERT | UV_SELECT_EDGE | UV_SELECT_FACE) == 0 { return false; }
    ts.uv_selectmode = mode;
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub register: bool, pub undo: bool, pub poll: &'static str,
    pub properties: &'static [&'static str],
}
const fn op(idname: &'static str, name: &'static str, description: &'static str,
            register: bool, poll: &'static str, properties: &'static [&'static str]) -> OperatorDef {
    OperatorDef { idname, name, description, register, undo: true, poll, properties }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("UV_OT_select_more", "Select More", "Select more UV vertices connected to initial selection", true, "ED_operator_uvedit_space_image", &[]),
    op("UV_OT_select_less", "Select Less", "Deselect UV vertices at the boundary of each selection region", true, "ED_operator_uvedit_space_image", &[]),
    op("UV_OT_select_all", "(De)select All", "Change selection of all UV vertices", true, "ED_operator_uvedit", &["action"]),
    op("UV_OT_select", "Select", "Select UV vertices", false, "ED_operator_uvedit", &["extend", "deselect", "toggle", "deselect_all", "select_passthrough", "location"]),
    op("UV_OT_select_loop", "Loop Select", "Select a loop of connected UV vertices", false, "ED_operator_uvedit", &["extend", "location"]),
    op("UV_OT_select_edge_ring", "Edge Ring Select", "Select an edge ring of connected UV vertices", false, "ED_operator_uvedit", &["extend", "location"]),
    op("UV_OT_select_linked", "Select Linked", "Select all UV vertices linked to the active UV map", true, "ED_operator_uvedit", &["delimit"]),
    op("UV_OT_select_linked_pick", "Select Linked Pick", "Select all UV vertices linked under the mouse", true, "ED_operator_uvedit", &["extend", "deselect", "delimit", "location"]),
    op("UV_OT_select_split", "Select Split", "Select only entirely selected faces", true, "ED_operator_uvedit", &[]),
    op("UV_OT_select_box", "Box Select", "Select UV vertices using box selection", false, "ED_operator_uvedit_space_image", &["pinned", "mode", "xmin", "xmax", "ymin", "ymax", "wait_for_input"]),
    op("UV_OT_select_circle", "Circle Select", "Select UV vertices using circle selection", false, "ED_operator_uvedit_space_image", &["mode", "radius", "x", "y", "wait_for_input"]),
    op("UV_OT_select_lasso", "Lasso Select UV", "Select UVs using lasso selection", false, "ED_operator_uvedit_space_image", &["mode", "path"]),
    op("UV_OT_select_pinned", "Selected Pinned", "Select all pinned UV vertices", true, "ED_operator_uvedit", &[]),
    op("UV_OT_select_overlap", "Select Overlap", "Select all UV faces which overlap each other", true, "ED_operator_uvedit", &["extend"]),
    op("UV_OT_select_by_winding", "Select by Winding", "Select UV faces by their winding", true, "ED_operator_uvedit", &["winding", "extend"]),
    op("UV_OT_select_similar", "Select Similar", "Select similar UVs by property types", true, "ED_operator_uvedit_space_image", &["type", "compare", "threshold"]),
    op("UV_OT_select_mode", "UV Select Mode", "Change UV selection mode", true, "ED_operator_uvedit_space_image", &["type"]),
    op("UV_OT_select_tile", "Select Tile", "Select UVs in specified tile", true, "ED_operator_uvedit", &["extend", "tile"]),
    op("UV_OT_custom_region_set", "Set User Region", "Set the boundaries of the user region", true, "ED_operator_uvedit_space_image", &["xmin", "xmax", "ymin", "ymax", "wait_for_input"]),
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> UvMesh {
        // Two quads sharing an edge (verts 1-2), second quad offset in UV.
        let mut m = UvMesh::default();
        for co in [[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],[2.,0.,0.],[2.,1.,0.]] {
            m.verts.push(UvVert { co, selected: false, hidden: false });
        }
        for (a, b) in [(0,1),(1,2),(2,3),(3,0),(1,4),(4,5),(5,2)] {
            m.edges.push(UvEdge { verts: [a,b], ..Default::default() });
        }
        let face_loops = [[0,1,2,3],[1,4,5,2]];
        let face_edges = [[0,1,2,3],[4,5,6,1]];
        let uvs = [[[0.,0.],[1.,0.],[1.,1.],[0.,1.]], [[1.,0.],[2.,0.],[2.,1.],[1.,1.]]];
        for fi in 0..2 {
            let mut loops = Vec::new();
            for i in 0..4 {
                loops.push(m.loops.len());
                m.loops.push(UvLoop { uv: uvs[fi][i], vert: face_loops[fi][i],
                    edge: face_edges[fi][i], face: fi, selected: false, pinned: i == 0 });
            }
            m.faces.push(UvFace { loops, material: 0, hidden: false, selected: false });
        }
        m
    }
    #[test]
    fn operators_registered() {
        assert_eq!(OPERATORS.len(), 19);
        assert!(operator_by_idname("UV_OT_select_linked").is_some());
        assert_eq!(UV_DELIMIT_MODE_ITEMS[0].value, 1);
        assert_eq!(UvSelectSimilar::AreaUv as i32, 1000);
    }
    #[test]
    fn all_more_less() {
        let mut m = quad_mesh();
        m.loops[0].selected = true;
        assert!(select_more(&mut m));
        assert!(m.selected_loop_count() > 1);
        assert!(select_less(&mut m));
        assert!(select_all(&mut m, SelectAction::Select));
        assert_eq!(m.selected_loop_count(), 8);
        assert!(select_all(&mut m, SelectAction::Invert));
        assert_eq!(m.selected_loop_count(), 0);
    }
    #[test]
    fn linked_and_delimit() {
        let mut m = quad_mesh();
        assert_eq!(select_linked(&mut m, 0, 0, false), 2);
        let mut m = quad_mesh();
        m.edges[1].seam = true;
        assert_eq!(select_linked(&mut m, 0, UvDelimitMode::Seam as u8, false), 1);
    }
    #[test]
    fn box_circle_lasso_tile() {
        let mut m = quad_mesh();
        select_box(&mut m, [-0.1,-0.1], [0.5,0.5], SelectOperation::Set, false);
        assert_eq!(m.selected_loop_count(), 1);
        let state = UvCircleSelectState { center: [0.0,0.0], radius: 0.1, pinned_only: false };
        select_circle(&mut m, &state, SelectOperation::Set);
        assert_eq!(m.selected_loop_count(), 1);
        select_lasso(&mut m, &[[-0.1,-0.1],[0.5,-0.1],[0.5,0.5],[-0.1,0.5]], SelectOperation::Set);
        assert_eq!(m.selected_loop_count(), 1);
        assert!(select_tile(&mut m, [1,0], false) >= 2);
    }
    #[test]
    fn winding_overlap_pinned_split() {
        let mut m = quad_mesh();
        // Both quads have positive signed area => Negative winding upstream.
        assert_eq!(select_by_winding(&mut m, UvWinding::Negative, false), 2);
        assert_eq!(select_overlap(&mut m, false), 0);
        let mut m = quad_mesh();
        assert!(select_pinned(&mut m));
        assert!(select_split(&mut m));
        assert_eq!(m.selected_loop_count(), 0);
    }
    #[test]
    fn similar_and_mode() {
        let mut m = quad_mesh();
        m.set_face_selected(0, true);
        assert_eq!(select_similar(&mut m, UvSelectSimilar::Sides, SIM_CMP_EQ, 0.01), 2);
        let mut ts = ToolSettingsUv::default();
        assert!(select_mode_set(&mut ts, UV_SELECT_FACE));
        assert!(!select_mode_set(&mut ts, 0));
        assert_eq!(similar_types_for_mode(UV_SELECT_EDGE, true).len(), 3);
    }
    #[test]
    fn sync_flush() {
        let mut m = quad_mesh();
        m.loops[0].selected = true;
        select_sync_flush(&mut m, true);
        assert!(m.verts[0].selected && m.uv_select_sync_valid);
    }
}
