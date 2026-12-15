//! UV editor interface: operator/macro/keymap registration, UV
//! selection state and sync-select rules (face/edge/UV tests, sticky
//! modes, flush), foreach/minmax/center over UVs, active image
//! assignment, nearest UV, islands, aspect, live unwrap, UDIM tests,
//! and simple-UV creation. Mesh/loop data is a stand-in table;
//! selection, island and geometry logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_uvedit.hh";
pub const ORIGINAL_LINES: u32 = 433;
pub const STATUS: &str = "written-partial: BMesh/image execution recorded via stand-in tables";

#[derive(Clone, Debug, PartialEq)]
pub enum UvAction {
    RegisterOperator(&'static str),
    RegisterMacro(&'static str),
    RegisterKeymap(&'static str),
    RegisterButtons,
    AssignActiveImage { object: u64, material: i32, image: Option<u64> },
    LiveUnwrapBegin { object: u64 },
    LiveUnwrapResolve,
    LiveUnwrapEnd { cancel: bool },
    AddSimpleUvs { object: u64 },
    DrawCursor { cursor: [f32; 2] },
}

pub const UVEDIT_OPERATORS: &[&str] = &[
    "UV_OT_select", "UV_OT_select_all", "UV_OT_select_box",
    "UV_OT_select_circle", "UV_OT_select_lasso", "UV_OT_select_loop",
    "UV_OT_select_linked", "UV_OT_select_linked_pick",
    "UV_OT_select_more", "UV_OT_select_less", "UV_OT_select_pinned",
    "UV_OT_select_split", "UV_OT_select_similar", "UV_OT_cursor_set",
    "UV_OT_translate", "UV_OT_rotate", "UV_OT_resize", "UV_OT_snap_cursor",
    "UV_OT_snap_selected", "UV_OT_align", "UV_OT_average_islands_scale",
    "UV_OT_pack_islands", "UV_OT_minimize_stretch", "UV_OT_stitch",
    "UV_OT_weld", "UV_OT_pin", "UV_OT_unpin", "UV_OT_hide",
    "UV_OT_reveal", "UV_OT_unwrap", "UV_OT_smart_project",
    "UV_OT_cube_project", "UV_OT_cylinder_project", "UV_OT_sphere_project",
    "UV_OT_project_from_view", "UV_OT_follow_active_quads",
    "UV_OT_lightmap_pack", "UV_OT_reset", "UV_OT_remove_doubles",
    "UV_OT_copy", "UV_OT_paste", "UV_OT_mirror", "UV_OT_randomize",
    "UV_OT_seams_from_islands", "UV_OT_mark_seam", "UV_OT_clear_seam",
    "UV_OT_island_margin", "UV_OT_udim_grid_fill",
];
pub const UVEDIT_MACROS: &[&str] = &["UV_OT_duplicate_move", "UV_OT_extrude_move"];
pub fn operatortypes_uvedit() -> Vec<UvAction> {
    UVEDIT_OPERATORS.iter().map(|id| UvAction::RegisterOperator(id)).collect()
}
pub fn operatormacros_uvedit() -> Vec<UvAction> {
    UVEDIT_MACROS.iter().map(|id| UvAction::RegisterMacro(id)).collect()
}
pub fn keymap_uvedit() -> Vec<UvAction> {
    vec![UvAction::RegisterKeymap("UV Editor"),
        UvAction::RegisterKeymap("UV Editor Tool: Uv Select Box")]
}
pub fn uvedit_buttons_register() -> UvAction { UvAction::RegisterButtons }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvSelectMode { Vertex, Edge, Face, Island }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StickyMode { Disabled, SharedVertex, SharedLocation }

#[derive(Clone, Copy, Debug)]
pub struct ToolSettings {
    pub uv_select_mode: UvSelectMode,
    pub sync_select: bool,
    pub sticky: StickyMode,
    pub live_unwrap: bool,
}
impl Default for ToolSettings {
    fn default() -> Self {
        Self { uv_select_mode: UvSelectMode::Vertex, sync_select: false,
            sticky: StickyMode::SharedVertex, live_unwrap: false }
    }
}

/// One mesh corner (loop) with its UV.
#[derive(Clone, Copy, Debug)]
pub struct UvLoop {
    pub vert: usize,
    pub edge: usize,
    pub face: usize,
    pub uv: [f32; 2],
    pub uv_selected: bool,
    pub vert_selected: bool,
    pub edge_selected: bool,
    pub face_selected: bool,
    pub face_hidden: bool,
    pub pinned: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MeshUvState {
    pub loops: Vec<UvLoop>,
    pub active_vert_loop: Option<usize>,
    pub active_edge_loop: Option<usize>,
    pub has_uv_layer: bool,
}

pub fn uvedit_sync_uvselect_ignore(ts: &ToolSettings) -> bool { !ts.sync_select }
pub fn uvedit_sync_uvselect_is_valid_or_ignore(ts: &ToolSettings, has_uv: bool) -> bool {
    uvedit_sync_uvselect_ignore(ts) || has_uv
}
/// Ensure sync-select consistency: UV selection mirrors mesh selection.
pub fn uvedit_sync_uvselect_ensure(ts: &ToolSettings, state: &mut MeshUvState) -> usize {
    if uvedit_sync_uvselect_ignore(ts) { return 0; }
    let mut changed = 0;
    for l in &mut state.loops {
        let want = match ts.uv_select_mode {
            UvSelectMode::Vertex | UvSelectMode::Island => l.vert_selected,
            UvSelectMode::Edge => l.edge_selected,
            UvSelectMode::Face => l.face_selected,
        };
        if l.uv_selected != want { l.uv_selected = want; changed += 1; }
    }
    changed
}

pub fn face_visible_test(l: &UvLoop) -> bool { !l.face_hidden }
pub fn face_select_test(ts: &ToolSettings, l: &UvLoop) -> bool {
    face_visible_test(l)
        && if ts.sync_select { l.face_selected } else { l.uv_selected }
}
pub fn edge_select_test(ts: &ToolSettings, l: &UvLoop) -> bool {
    face_visible_test(l)
        && if ts.sync_select { l.edge_selected } else { l.uv_selected }
}
pub fn uv_select_test(ts: &ToolSettings, l: &UvLoop) -> bool {
    face_visible_test(l)
        && if ts.sync_select { l.vert_selected } else { l.uv_selected }
}
pub fn loop_vert_select_get(ts: &ToolSettings, l: &UvLoop) -> bool {
    uv_select_test(ts, l)
}
pub fn loop_edge_select_get(ts: &ToolSettings, l: &UvLoop) -> bool {
    edge_select_test(ts, l)
}

fn set_loops(state: &mut MeshUvState, pred: impl Fn(&UvLoop) -> bool,
             select: bool, ts: &ToolSettings) -> usize {
    let mut changed = 0;
    for l in &mut state.loops {
        if pred(l) {
            if ts.sync_select {
                if l.vert_selected != select { changed += 1; }
                l.vert_selected = select;
                l.edge_selected = select;
                l.face_selected = select;
            }
            if l.uv_selected != select { changed += 1; }
            l.uv_selected = select;
        }
    }
    changed
}
pub fn face_select_set(ts: &ToolSettings, state: &mut MeshUvState,
                       face: usize, select: bool) -> usize {
    set_loops(state, |l| l.face == face, select, ts)
}
pub fn edge_select_set(ts: &ToolSettings, state: &mut MeshUvState,
                       edge: usize, select: bool) -> usize {
    set_loops(state, |l| l.edge == edge, select, ts)
}
pub fn uv_select_set(ts: &ToolSettings, state: &mut MeshUvState,
                     loop_index: usize, select: bool) -> usize {
    let Some(l) = state.loops.get_mut(loop_index) else { return 0 };
    let mut changed = 0;
    if ts.sync_select {
        if l.vert_selected != select { changed += 1; }
        l.vert_selected = select;
        l.edge_selected = select;
        l.face_selected = select;
    }
    if l.uv_selected != select { changed += 1; }
    l.uv_selected = select;
    changed
}

/// Sticky selection: also select loops sharing the vertex (or the
/// exact UV location) with the target loop.
pub fn uv_select_set_with_sticky(ts: &ToolSettings, state: &mut MeshUvState,
                                 loop_index: usize, select: bool) -> usize {
    let Some(target) = state.loops.get(loop_index).copied() else { return 0 };
    match ts.sticky {
        StickyMode::Disabled => {
            let mut changed = 0;
            if let Some(l) = state.loops.get_mut(loop_index) {
                if l.uv_selected != select { changed = 1; }
                l.uv_selected = select;
            }
            changed
        }
        StickyMode::SharedVertex =>
            set_loops(state, |l| l.vert == target.vert, select, ts),
        StickyMode::SharedLocation =>
            set_loops(state, |l| l.uv == target.uv, select, ts),
    }
}
pub fn face_select_shared_vert(ts: &ToolSettings, state: &mut MeshUvState,
                               face: usize, select: bool) -> usize {
    let verts: Vec<usize> = state.loops.iter()
        .filter(|l| l.face == face).map(|l| l.vert).collect();
    set_loops(state, |l| verts.contains(&l.vert), select, ts)
}

/// Flush UV selection to mesh selection (sync mode) or clear mesh
/// selection bits that UV mode does not use.
pub fn selectmode_flush(ts: &ToolSettings, state: &mut MeshUvState) {
    if ts.sync_select {
        uvedit_sync_uvselect_ensure(ts, state);
    }
}
pub fn select_flush_from_verts(state: &mut MeshUvState, select: bool) {
    // A face/edge counts selected only when all its verts are.
    let faces: Vec<usize> = state.loops.iter().map(|l| l.face).collect();
    for face in faces {
        let all = state.loops.iter()
            .filter(|l| l.face == face)
            .all(|l| l.vert_selected == select);
        if all {
            for l in state.loops.iter_mut().filter(|l| l.face == face) {
                l.face_selected = select;
            }
        }
    }
}
pub fn selectmode_clean(ts: &ToolSettings, state: &mut MeshUvState) {
    // In UV (non-sync) mode, hidden faces lose UV selection.
    if !ts.sync_select {
        for l in &mut state.loops {
            if l.face_hidden { l.uv_selected = false; }
        }
    }
}
pub fn sticky_selectmode_update(ts: &mut ToolSettings) {
    if ts.sync_select { ts.sticky = StickyMode::Disabled; }
}
pub fn select_island_check(ts: &ToolSettings) -> bool {
    ts.uv_select_mode == UvSelectMode::Island
}
pub fn deselect_all(ts: &ToolSettings, state: &mut MeshUvState, action: i32) -> usize {
    // action: 0 deselect, 1 select, 2 invert (SEL_* convention)
    let mut changed = 0;
    for l in &mut state.loops {
        if l.face_hidden { continue; }
        let want = match action { 1 => true, 2 => !l.uv_selected, _ => false };
        if l.uv_selected != want { changed += 1; }
        l.uv_selected = want;
        if ts.sync_select {
            l.vert_selected = want;
            l.edge_selected = want;
            l.face_selected = want;
        }
    }
    changed
}
pub fn select_all(ts: &ToolSettings, state: &mut MeshUvState) -> usize {
    deselect_all(ts, state, 1)
}

/// Visit selected (or all visible) UVs.
pub fn foreach_uv(state: &MeshUvState, selected_only: bool,
                  mut f: impl FnMut([f32; 2])) {
    for l in &state.loops {
        if l.face_hidden { continue; }
        if selected_only && !l.uv_selected { continue; }
        f(l.uv);
    }
}
pub fn minmax(state: &MeshUvState, selected_only: bool)
              -> Option<([f32; 2], [f32; 2])> {
    let mut result: Option<([f32; 2], [f32; 2])> = None;
    foreach_uv(state, selected_only, |uv| {
        match &mut result {
            None => result = Some((uv, uv)),
            Some((lo, hi)) => {
                lo[0] = lo[0].min(uv[0]); lo[1] = lo[1].min(uv[1]);
                hi[0] = hi[0].max(uv[0]); hi[1] = hi[1].max(uv[1]);
            }
        }
    });
    result
}
pub fn center(state: &MeshUvState, selected_only: bool) -> Option<[f32; 2]> {
    let (lo, hi) = minmax(state, selected_only)?;
    Some([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0])
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvPivot { BoundingBox, Cursor, IndividualOrigins, Median }
pub fn center_from_pivot(state: &MeshUvState, pivot: UvPivot,
                         cursor: [f32; 2]) -> Option<[f32; 2]> {
    match pivot {
        UvPivot::Cursor => Some(cursor),
        UvPivot::Median | UvPivot::IndividualOrigins => {
            let mut sum = [0.0f32; 2];
            let mut count = 0usize;
            foreach_uv(state, true, |uv| {
                sum[0] += uv[0]; sum[1] += uv[1]; count += 1;
            });
            (count > 0).then(|| [sum[0] / count as f32, sum[1] / count as f32])
        }
        UvPivot::BoundingBox => center(state, true),
    }
}

pub fn uvedit_test(has_uv_layer: bool, is_mesh_edit: bool) -> bool {
    is_mesh_edit && has_uv_layer
}

#[derive(Clone, Debug, Default)]
pub struct MaterialImages {
    pub object: u64,
    pub slots: Vec<Option<u64>>,
    pub active_material: i32,
}
pub fn object_get_active_image(mats: &MaterialImages) -> Option<(u64, i32)> {
    let slot = mats.active_material.max(0) as usize;
    mats.slots.get(slot).copied().flatten().map(|img| (img, slot as i32))
}
pub fn object_assign_active_image(mats: &mut MaterialImages, mat_nr: i32,
                                  image: Option<u64>) -> UvAction {
    let slot = mat_nr.max(0) as usize;
    if slot >= mats.slots.len() { mats.slots.resize(slot + 1, None); }
    mats.slots[slot] = image;
    UvAction::AssignActiveImage { object: mats.object, material: mat_nr, image }
}

/// Nearest UV loop to a point within `radius` (aspect-corrected).
pub fn nearest_uv(state: &MeshUvState, point: [f32; 2], radius: f32,
                  aspect_y: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, l) in state.loops.iter().enumerate() {
        if l.face_hidden { continue; }
        let dx = l.uv[0] - point[0];
        let dy = (l.uv[1] - point[1]) * aspect_y.max(0.001);
        let dist_sq = dx * dx + dy * dy;
        if dist_sq <= radius * radius
            && best.map(|(_, d)| dist_sq < d).unwrap_or(true) {
            best = Some((i, dist_sq));
        }
    }
    best.map(|(i, _)| i)
}
pub fn active_vert_loop_set(state: &mut MeshUvState, loop_index: usize) {
    if loop_index < state.loops.len() {
        state.active_vert_loop = Some(loop_index);
    }
}
pub fn active_edge_loop_set(state: &mut MeshUvState, loop_index: usize) {
    if loop_index < state.loops.len() {
        state.active_edge_loop = Some(loop_index);
    }
}

pub fn get_aspect(image_size: Option<(i32, i32)>) -> (f32, f32) {
    match image_size {
        Some((w, h)) if w > 0 && h > 0 => {
            if w >= h { (1.0, h as f32 / w as f32) }
            else { (w as f32 / h as f32, 1.0) }
        }
        _ => (1.0, 1.0),
    }
}
pub fn get_aspect_y(image_size: Option<(i32, i32)>) -> f32 {
    get_aspect(image_size).1
}

#[derive(Clone, Debug, Default)]
pub struct LiveUnwrap {
    pub active: bool,
    pub object: Option<u64>,
    pub solves: u64,
}
impl LiveUnwrap {
    pub fn begin(&mut self, object: u64) -> UvAction {
        self.active = true;
        self.object = Some(object);
        UvAction::LiveUnwrapBegin { object }
    }
    pub fn timer_check(&self, timer_matches: bool) -> bool {
        self.active && timer_matches
    }
    pub fn re_solve(&mut self) -> Option<UvAction> {
        if !self.active { return None; }
        self.solves += 1;
        Some(UvAction::LiveUnwrapResolve)
    }
    pub fn end(&mut self, cancel: bool) -> UvAction {
        self.active = false;
        self.object = None;
        UvAction::LiveUnwrapEnd { cancel }
    }
}
pub fn add_simple_uvs(object: u64, has_uv_layer: bool) -> Option<UvAction> {
    (!has_uv_layer).then_some(UvAction::AddSimpleUvs { object })
}
pub fn image_draw_cursor(cursor: [f32; 2]) -> UvAction {
    UvAction::DrawCursor { cursor }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FaceIsland {
    pub faces: Vec<usize>,
    pub loops: Vec<usize>,
    pub bounds_min: [f32; 2],
    pub bounds_max: [f32; 2],
}
/// UV islands: faces connected through shared UV locations.
pub fn calc_uv_islands(state: &MeshUvState) -> Vec<FaceIsland> {
    let faces: Vec<usize> = {
        let mut f: Vec<usize> = state.loops.iter()
            .filter(|l| !l.face_hidden).map(|l| l.face).collect();
        f.sort_unstable();
        f.dedup();
        f
    };
    let mut visited: Vec<usize> = Vec::new();
    let mut islands = Vec::new();
    for &start in &faces {
        if visited.contains(&start) { continue; }
        let mut stack = vec![start];
        let mut island_faces = Vec::new();
        while let Some(face) = stack.pop() {
            if visited.contains(&face) { continue; }
            visited.push(face);
            island_faces.push(face);
            // Neighbours share an exact UV location with this face.
            let uvs: Vec<[f32; 2]> = state.loops.iter()
                .filter(|l| l.face == face).map(|l| l.uv).collect();
            for &other in &faces {
                if visited.contains(&other) || other == face { continue; }
                let shares = state.loops.iter()
                    .filter(|l| l.face == other)
                    .any(|l| uvs.contains(&l.uv));
                if shares { stack.push(other); }
            }
        }
        let loops: Vec<usize> = state.loops.iter().enumerate()
            .filter(|(_, l)| island_faces.contains(&l.face))
            .map(|(i, _)| i).collect();
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        for &i in &loops {
            let uv = state.loops[i].uv;
            lo[0] = lo[0].min(uv[0]); lo[1] = lo[1].min(uv[1]);
            hi[0] = hi[0].max(uv[0]); hi[1] = hi[1].max(uv[1]);
        }
        islands.push(FaceIsland { faces: island_faces, loops,
            bounds_min: lo, bounds_max: hi });
    }
    islands
}

/// UDIM tile test: coordinates fall in the given tile of the grid.
pub fn uv_coords_isect_udim(udim_grid: [i32; 2], coords: [f32; 2]) -> bool {
    coords[0] >= udim_grid[0] as f32 && coords[0] < (udim_grid[0] + 1) as f32
        && coords[1] >= udim_grid[1] as f32 && coords[1] < (udim_grid[1] + 1) as f32
}
pub fn udim_tile_of(coords: [f32; 2]) -> i32 {
    // UDIM numbering starts at 1001 for tile (0,0).
    1001 + coords[0].floor() as i32 + coords[1].floor() as i32 * 10
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad(face: usize, offset: f32) -> Vec<UvLoop> {
        (0..4).map(|i| UvLoop {
            vert: face * 4 + i, edge: face * 4 + i, face,
            uv: [offset + (i % 2) as f32, (i / 2) as f32],
            uv_selected: false, vert_selected: false, edge_selected: false,
            face_selected: false, face_hidden: false, pinned: false,
        }).collect()
    }
    #[test]
    fn selection_and_islands() {
        let ts = ToolSettings::default();
        let mut state = MeshUvState { loops: [quad(0, 0.0), quad(1, 2.0)].concat(),
            has_uv_layer: true, ..Default::default() };
        assert_eq!(face_select_set(&ts, &mut state, 0, true), 4);
        assert_eq!(center(&state, true), Some([0.5, 0.5]));
        assert_eq!(calc_uv_islands(&state).len(), 2);
        assert_eq!(nearest_uv(&state, [2.1, 0.1], 0.5, 1.0), Some(4));
        assert_eq!(deselect_all(&ts, &mut state, 0), 4);
    }
    #[test]
    fn sync_and_udim() {
        let mut ts = ToolSettings { sync_select: true, ..Default::default() };
        sticky_selectmode_update(&mut ts);
        assert_eq!(ts.sticky, StickyMode::Disabled);
        assert!(uv_coords_isect_udim([1, 0], [1.5, 0.5]));
        assert_eq!(udim_tile_of([1.5, 0.5]), 1002);
        assert_eq!(get_aspect(Some((2048, 1024))), (1.0, 0.5));
    }
}
