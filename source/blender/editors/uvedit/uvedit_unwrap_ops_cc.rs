//! Rust equivalent of Blender UV unwrap/projection operators.
//!
//! Stand-in mesh with 3D positions and per-loop UVs. Projections (cube,
//! sphere, cylinder, view, reset), smart-project clustering, island
//! packing (shelf), average island scale, minimize-stretch relaxation
//! and option/tool-settings synchronisation are implemented locally.

use std::collections::{HashMap, HashSet, VecDeque};

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_unwrap_ops.cc";
pub const ORIGINAL_LINES: u32 = 4380;
pub const STATUS: &str = "written-partial: ABF/SLIM parametrization, exact concave island packer, job system/modal timers, BMesh/context/RNA runtime and subsurf data omitted; projections, smart project, shelf packing, relaxation and option sync implemented on stand-in types";

// DNA ToolSettings values (DNA_scene_types.h).
pub const UVCALC_UNWRAP_METHOD_ANGLE: i32 = 0;
pub const UVCALC_UNWRAP_METHOD_CONFORMAL: i32 = 1;
pub const UVCALC_UNWRAP_METHOD_MINIMUM_STRETCH: i32 = 2;
pub const UVCALC_FILLHOLES: u8 = 1 << 0;
pub const UVCALC_NO_ASPECT_CORRECT: u8 = 1 << 1;
pub const UVCALC_TRANSFORM_CORRECT_SLIDE: u8 = 1 << 2;
pub const UVCALC_USESUBSURF: u8 = 1 << 3;
pub const UVCALC_TRANSFORM_CORRECT: u8 = 1 << 4;
pub const UVCALC_TRANSFORM_CORRECT_KEEP_CONNECTED: u8 = 1 << 5;
pub const UVCALC_UNWRAP_NO_FLIP: u8 = 1 << 6;
pub const UVCALC_UNWRAP_USE_WEIGHTS: u8 = 1 << 7;
pub const UV_FLAG_SELECT_SYNC: u8 = 1 << 0;

// GEO_uv_pack.hh enums.
pub const ED_UVPACK_MARGIN_SCALED: i32 = 0;
pub const ED_UVPACK_MARGIN_ADD: i32 = 1;
pub const ED_UVPACK_MARGIN_FRACTION: i32 = 2;
pub const ED_UVPACK_ROTATION_NONE: i32 = 0;
pub const ED_UVPACK_ROTATION_AXIS_ALIGNED: i32 = 1;
pub const ED_UVPACK_ROTATION_AXIS_ALIGNED_X: i32 = 2;
pub const ED_UVPACK_ROTATION_AXIS_ALIGNED_Y: i32 = 3;
pub const ED_UVPACK_ROTATION_CARDINAL: i32 = 4;
pub const ED_UVPACK_ROTATION_ANY: i32 = 5;
pub const ED_UVPACK_SHAPE_AABB: i32 = 0;
pub const ED_UVPACK_SHAPE_CONVEX: i32 = 1;
pub const ED_UVPACK_SHAPE_CONCAVE: i32 = 2;
pub const ED_UVPACK_PIN_NONE: i32 = 0;
pub const ED_UVPACK_PIN_IGNORE: i32 = 1;
pub const ED_UVPACK_PIN_LOCK_ROTATION: i32 = 2;
pub const ED_UVPACK_PIN_LOCK_ROTATION_SCALE: i32 = 3;
pub const ED_UVPACK_PIN_LOCK_SCALE: i32 = 4;
pub const ED_UVPACK_PIN_LOCK_ALL: i32 = 5;

pub const PACK_UDIM_SRC_CLOSEST: i32 = 0;
pub const PACK_UDIM_SRC_ACTIVE: i32 = 1;
pub const PACK_ORIGINAL_AABB: i32 = 2;
pub const PACK_CUSTOM_REGION: i32 = 3;
pub const UNWRAP_ERROR_NONUNIFORM: u8 = 1 << 0;
pub const UNWRAP_ERROR_NEGATIVE: u8 = 1 << 1;
pub const SMART_UV_PROJECT_AREA_IGNORE: f32 = 1e-12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub name: &'static str, pub description: &'static str }
const fn ei(value: i32, identifier: &'static str, name: &'static str, description: &'static str) -> EnumItem {
    EnumItem { value, identifier, name, description }
}
pub const UNWRAP_METHOD_ITEMS: &[EnumItem] = &[
    ei(0, "ANGLE_BASED", "Angle Based", ""), ei(1, "CONFORMAL", "Conformal", ""),
    ei(2, "MINIMUM_STRETCH", "Minimum Stretch", ""),
];
pub const PACK_TARGET_ITEMS: &[EnumItem] = &[
    ei(0, "CLOSEST_UDIM", "Closest UDIM", "Pack islands to closest UDIM"),
    ei(1, "ACTIVE_UDIM", "Active UDIM", "Pack islands to active UDIM image tile or UDIM grid tile where 2D cursor is located"),
    ei(2, "ORIGINAL_AABB", "Original bounding box", "Pack to starting bounding box of islands"),
    ei(3, "CUSTOM_REGION", "Custom Region", "Pack islands to custom region"),
];
pub const PACK_MARGIN_METHOD_ITEMS: &[EnumItem] = &[
    ei(0, "SCALED", "Scaled", "Use scale of existing UVs to multiply margin"),
    ei(1, "ADD", "Add", "Just add the margin, ignoring any UV scale"),
    ei(2, "FRACTION", "Fraction", "Specify a precise fraction of final UV output"),
];
pub const PACK_ROTATE_METHOD_ITEMS: &[EnumItem] = &[
    ei(5, "ANY", "Any", "Any angle is allowed for rotation"),
    ei(4, "CARDINAL", "Cardinal", "Only 90 degree rotations are allowed"),
    ei(1, "AXIS_ALIGNED", "Axis-aligned", "Rotated to a minimal rectangle, either vertical or horizontal"),
    ei(2, "AXIS_ALIGNED_X", "Axis-aligned (Horizontal)", "Rotate islands to be aligned horizontally"),
    ei(3, "AXIS_ALIGNED_Y", "Axis-aligned (Vertical)", "Rotate islands to be aligned vertically"),
];
pub const PACK_SHAPE_METHOD_ITEMS: &[EnumItem] = &[
    ei(2, "CONCAVE", "Exact Shape (Concave)", "Uses exact geometry"),
    ei(1, "CONVEX", "Boundary Shape (Convex)", "Uses convex hull"),
    ei(0, "AABB", "Bounding Box", "Uses bounding boxes"),
];
pub const PINNED_ISLANDS_METHOD_ITEMS: &[EnumItem] = &[
    ei(4, "SCALE", "Scale", "Pinned islands won't rescale"),
    ei(2, "ROTATION", "Rotation", "Pinned islands won't rotate"),
    ei(3, "ROTATION_SCALE", "Rotation and Scale", "Pinned islands will translate only"),
    ei(5, "LOCKED", "All", "Pinned islands are locked in place"),
];

#[derive(Clone, Debug, Default)]
pub struct UvLoop {
    pub uv: [f32; 2], pub vert: usize, pub edge: usize, pub face: usize,
    pub selected: bool, pub pinned: bool,
}
#[derive(Clone, Debug, Default)]
pub struct UvFace { pub loops: Vec<usize>, pub material: i32, pub hidden: bool, pub selected: bool }
#[derive(Clone, Debug, Default)]
pub struct UvEdge { pub verts: [usize; 2], pub seam: bool }
#[derive(Clone, Debug, Default)]
pub struct UvMesh {
    pub verts: Vec<[f32; 3]>, pub edges: Vec<UvEdge>,
    pub loops: Vec<UvLoop>, pub faces: Vec<UvFace>,
    pub has_uvs: bool, pub object_scale: [f32; 3],
}
impl UvMesh {
    pub fn ensure_uvs(&mut self) -> bool {
        if self.has_uvs { return true; }
        if self.faces.is_empty() { return false; }
        self.has_uvs = true;
        true
    }
    pub fn face_normal(&self, face: usize) -> [f32; 3] {
        let f = &self.faces[face];
        let mut n = [0.0f32; 3];
        for i in 0..f.loops.len() {
            let p = self.verts[self.loops[f.loops[i]].vert];
            let q = self.verts[self.loops[f.loops[(i + 1) % f.loops.len()]].vert];
            n[0] += (p[1] - q[1]) * (p[2] + q[2]);
            n[1] += (p[2] - q[2]) * (p[0] + q[0]);
            n[2] += (p[0] - q[0]) * (p[1] + q[1]);
        }
        let len = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt();
        if len > 0.0 { [n[0]/len, n[1]/len, n[2]/len] } else { [0.0, 0.0, 1.0] }
    }
    pub fn face_area_3d(&self, face: usize) -> f32 {
        let f = &self.faces[face];
        let mut n = [0.0f32; 3];
        for i in 0..f.loops.len() {
            let p = self.verts[self.loops[f.loops[i]].vert];
            let q = self.verts[self.loops[f.loops[(i + 1) % f.loops.len()]].vert];
            n[0] += (p[1] - q[1]) * (p[2] + q[2]);
            n[1] += (p[2] - q[2]) * (p[0] + q[0]);
            n[2] += (p[0] - q[0]) * (p[1] + q[1]);
        }
        0.5 * (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt()
    }
    pub fn face_uv_area(&self, face: usize) -> f32 {
        let f = &self.faces[face];
        let mut a = 0.0f32;
        for i in 0..f.loops.len() {
            let p = self.loops[f.loops[i]].uv;
            let q = self.loops[f.loops[(i + 1) % f.loops.len()]].uv;
            a += p[0] * q[1] - q[0] * p[1];
        }
        (a * 0.5).abs()
    }
    pub fn have_selection(&self) -> bool {
        self.faces.iter().any(|f| f.selected && !f.hidden)
            || self.loops.iter().any(|l| l.selected)
    }
    pub fn bounds_selected(&self) -> ([f32; 3], [f32; 3]) {
        let mut min = [f32::MAX; 3];
        let mut max = [f32::MIN; 3];
        for f in &self.faces {
            if !f.selected { continue; }
            for &l in &f.loops {
                let co = self.verts[self.loops[l].vert];
                for i in 0..3 { min[i] = min[i].min(co[i]); max[i] = max[i].max(co[i]); }
            }
        }
        if min[0] == f32::MAX { ([0.0; 3], [0.0; 3]) } else { (min, max) }
    }
    pub fn center_median_selected(&self) -> [f32; 3] {
        let (min, max) = self.bounds_selected();
        [(min[0]+max[0])*0.5, (min[1]+max[1])*0.5, (min[2]+max[2])*0.5]
    }
    pub fn pinned_indices(&self) -> Vec<usize> {
        self.loops.iter().enumerate().filter(|(_, l)| l.pinned).map(|(i, _)| i).collect()
    }
    pub fn scale_error_flags(&self) -> u8 {
        let s = self.object_scale;
        let mut flags = 0;
        if (s[0]-s[1]).abs() > 1e-6 || (s[1]-s[2]).abs() > 1e-6 { flags |= UNWRAP_ERROR_NONUNIFORM; }
        if s.iter().any(|&v| v < 0.0) { flags |= UNWRAP_ERROR_NEGATIVE; }
        flags
    }
}
pub fn have_selection_multi(meshes: &[UvMesh]) -> bool { meshes.iter().any(|m| m.have_selection()) }

#[derive(Clone, Debug)]
pub struct ToolSettingsUv {
    pub unwrapper: i32, pub uvcalc_flag: u8, pub uv_flag: u8,
    pub uvcalc_margin: f32, pub uvcalc_iterations: i32,
    pub uvcalc_weight_factor: f32, pub uvcalc_weight_group: String,
}
impl Default for ToolSettingsUv {
    fn default() -> Self {
        Self { unwrapper: UVCALC_UNWRAP_METHOD_CONFORMAL,
            uvcalc_flag: UVCALC_TRANSFORM_CORRECT_SLIDE, uv_flag: UV_FLAG_SELECT_SYNC,
            uvcalc_margin: 0.001, uvcalc_iterations: 10,
            uvcalc_weight_factor: 1.0, uvcalc_weight_group: "uv_importance".into() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ParamSlimOptions { pub iterations: i32, pub weight_influence: f32, pub no_flip: bool, pub skip_init: bool }

#[derive(Clone, Debug)]
pub struct UnwrapOptions {
    pub topology_from_uvs: bool, pub topology_from_uvs_use_seams: bool,
    pub only_selected_faces: bool, pub only_selected_uvs: bool,
    pub fill_holes: bool, pub correct_aspect: bool, pub pin_unselected: bool,
    pub method: i32, pub use_slim: bool, pub use_abf: bool,
    pub use_subsurf: bool, pub use_weights: bool, pub use_original_bounds: bool,
    pub slim: ParamSlimOptions, pub weight_group: String,
}
impl Default for UnwrapOptions {
    fn default() -> Self {
        Self { topology_from_uvs: false, topology_from_uvs_use_seams: false,
            only_selected_faces: false, only_selected_uvs: false, fill_holes: false,
            correct_aspect: true, pin_unselected: false,
            method: UVCALC_UNWRAP_METHOD_CONFORMAL, use_slim: false, use_abf: false,
            use_subsurf: false, use_weights: false, use_original_bounds: false,
            slim: ParamSlimOptions::default(), weight_group: String::new() }
    }
}
impl UnwrapOptions {
    pub fn from_tool_settings(ts: &ToolSettingsUv) -> Self {
        let mut o = Self::default();
        o.method = ts.unwrapper;
        o.correct_aspect = ts.uvcalc_flag & UVCALC_NO_ASPECT_CORRECT == 0;
        o.fill_holes = ts.uvcalc_flag & UVCALC_FILLHOLES != 0;
        o.use_subsurf = ts.uvcalc_flag & UVCALC_USESUBSURF != 0;
        o.use_weights = ts.uvcalc_flag & UVCALC_UNWRAP_USE_WEIGHTS != 0;
        o.weight_group = ts.uvcalc_weight_group.clone();
        o.slim.weight_influence = ts.uvcalc_weight_factor;
        o.slim.iterations = ts.uvcalc_iterations;
        o.slim.no_flip = ts.uvcalc_flag & UVCALC_UNWRAP_NO_FLIP != 0;
        o.finish();
        o
    }
    pub fn finish(&mut self) {
        if self.weight_group.is_empty() || !self.use_weights {
            self.slim.weight_influence = 0.0;
        }
        self.use_abf = self.method == UVCALC_UNWRAP_METHOD_ANGLE;
        self.use_slim = self.method == UVCALC_UNWRAP_METHOD_MINIMUM_STRETCH;
        if self.use_slim { self.fill_holes = true; }
    }
    pub fn sync_tool_settings(&self, ts: &mut ToolSettingsUv) {
        ts.unwrapper = self.method;
        let set = |flag: &mut u8, bit: u8, on: bool| {
            if on { *flag |= bit; } else { *flag &= !bit; }
        };
        set(&mut ts.uvcalc_flag, UVCALC_FILLHOLES, self.fill_holes);
        set(&mut ts.uvcalc_flag, UVCALC_USESUBSURF, self.use_subsurf);
        set(&mut ts.uvcalc_flag, UVCALC_UNWRAP_NO_FLIP, self.slim.no_flip);
        set(&mut ts.uvcalc_flag, UVCALC_UNWRAP_USE_WEIGHTS, self.use_weights);
        ts.uvcalc_iterations = self.slim.iterations;
        ts.uvcalc_weight_factor = self.slim.weight_influence;
        ts.uvcalc_weight_group = self.weight_group.clone();
    }
}
/// Subsurf data is used only when the modifier is first (or after mirror)
/// with a positive level; modelled here by the two booleans.
pub fn modifier_unwrap_state(use_subsurf: bool, modifier_in_place: bool, levels: i32) -> bool {
    use_subsurf && modifier_in_place && levels > 0
}
pub fn aspect_from_material(image_size: Option<(u32, u32)>) -> [f32; 2] {
    match image_size {
        Some((w, h)) if w > 0 && h > 0 => {
            let m = w.max(h) as f32;
            [w as f32 / m, h as f32 / m]
        }
        _ => [1.0, 1.0],
    }
}
pub fn aspect_y(aspect: [f32; 2]) -> f32 {
    if aspect[0] == 0.0 { 1.0 } else { aspect[1] / aspect[0] }
}
pub fn correct_aspect_uv(uv: [f32; 2], aspect: [f32; 2], correct: bool) -> [f32; 2] {
    if correct { [uv[0], uv[1] * aspect_y(aspect)] } else { uv }
}
pub fn udim_offset_from_tile(tile: [i32; 2]) -> [f32; 2] { [tile[0] as f32, tile[1] as f32] }

fn face_affected(mesh: &UvMesh, face: usize, options: &UnwrapOptions) -> bool {
    let f = &mesh.faces[face];
    if f.hidden { return false; }
    if options.only_selected_faces && !f.selected { return false; }
    if options.only_selected_uvs && !f.loops.iter().any(|&l| mesh.loops[l].selected) {
        return false;
    }
    true
}

/// Islands by face adjacency, split at seams (unless topology from UVs).
pub fn compute_islands(mesh: &UvMesh, options: &UnwrapOptions) -> Vec<Vec<usize>> {
    let mut edge_faces: HashMap<usize, Vec<usize>> = HashMap::new();
    for l in &mesh.loops { edge_faces.entry(l.edge).or_default().push(l.face); }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); mesh.faces.len()];
    for (edge, faces) in edge_faces {
        let seam = mesh.edges.get(edge).map(|e| e.seam).unwrap_or(false);
        if seam && (!options.topology_from_uvs || options.topology_from_uvs_use_seams) {
            continue;
        }
        for &a in &faces {
            for &b in &faces {
                if a != b && !adj[a].contains(&b) { adj[a].push(b); }
            }
        }
    }
    let mut seen = HashSet::new();
    let mut islands = Vec::new();
    for fi in 0..mesh.faces.len() {
        if seen.contains(&fi) || !face_affected(mesh, fi, options) { continue; }
        let mut island = Vec::new();
        let mut queue = VecDeque::from([fi]);
        seen.insert(fi);
        while let Some(f) = queue.pop_front() {
            island.push(f);
            for &n in &adj[f] {
                if face_affected(mesh, n, options) && seen.insert(n) { queue.push_back(n); }
            }
        }
        islands.push(island);
    }
    islands
}
fn island_loops(mesh: &UvMesh, island: &[usize]) -> Vec<usize> {
    island.iter().flat_map(|&f| mesh.faces[f].loops.iter().copied()).collect()
}
fn island_bounds(mesh: &UvMesh, island: &[usize]) -> ([f32; 2], [f32; 2]) {
    let mut min = [f32::MAX; 2];
    let mut max = [f32::MIN; 2];
    for l in island_loops(mesh, island) {
        let uv = mesh.loops[l].uv;
        min[0] = min[0].min(uv[0]); min[1] = min[1].min(uv[1]);
        max[0] = max[0].max(uv[0]); max[1] = max[1].max(uv[1]);
    }
    if min[0] == f32::MAX { ([0.0; 2], [0.0; 2]) } else { (min, max) }
}

#[derive(Clone, Debug)]
pub struct PackParams {
    pub udim_source: i32, pub rotate: bool, pub rotate_method: i32,
    pub scale: bool, pub merge_overlap: bool, pub margin_method: i32,
    pub margin: f32, pub pin: bool, pub pin_method: i32, pub shape_method: i32,
    pub custom_region: ([f32; 2], [f32; 2]), pub active_tile: [i32; 2],
}
impl Default for PackParams {
    fn default() -> Self {
        Self { udim_source: PACK_UDIM_SRC_CLOSEST, rotate: true,
            rotate_method: ED_UVPACK_ROTATION_ANY, scale: true, merge_overlap: false,
            margin_method: ED_UVPACK_MARGIN_SCALED, margin: 0.001, pin: false,
            pin_method: ED_UVPACK_PIN_LOCK_ALL, shape_method: ED_UVPACK_SHAPE_CONCAVE,
            custom_region: ([0.0, 0.0], [1.0, 1.0]), active_tile: [0, 0] }
    }
}
#[derive(Clone, Debug, Default)]
pub struct UvPackIslandsData {
    pub udim_source: i32, pub use_job: bool,
    pub params: PackParams, pub custom_region: ([f32; 2], [f32; 2]),
}

/// Shelf-pack islands into the target region, preserving relative scale
/// unless `scale` normalises the whole set to fill the region.
pub fn pack_islands(mesh: &mut UvMesh, params: &PackParams, options: &UnwrapOptions) -> usize {
    let islands = compute_islands(mesh, options);
    if islands.is_empty() { return 0; }
    let region = match params.udim_source {
        PACK_CUSTOM_REGION => params.custom_region,
        PACK_ACTIVE_UDIM => ([params.active_tile[0] as f32, params.active_tile[1] as f32],
                             [params.active_tile[0] as f32 + 1.0, params.active_tile[1] as f32 + 1.0]),
        PACK_ORIGINAL_AABB => {
            let mut min = [f32::MAX; 2];
            let mut max = [f32::MIN; 2];
            for island in &islands {
                let (a, b) = island_bounds(mesh, island);
                min[0] = min[0].min(a[0]); min[1] = min[1].min(a[1]);
                max[0] = max[0].max(b[0]); max[1] = max[1].max(b[1]);
            }
            (min, max)
        }
        _ => {
            // Closest UDIM to the island centroid.
            let mut c = [0.0f32; 2];
            let mut n = 0usize;
            for island in &islands {
                for l in island_loops(mesh, island) {
                    c[0] += mesh.loops[l].uv[0]; c[1] += mesh.loops[l].uv[1]; n += 1;
                }
            }
            if n > 0 { c[0] /= n as f32; c[1] /= n as f32; }
            let tile = [c[0].floor(), c[1].floor()];
            (tile, [tile[0] + 1.0, tile[1] + 1.0])
        }
    };
    let region_size = [(region.1[0] - region.0[0]).max(1e-6), (region.1[1] - region.0[1]).max(1e-6)];
    let margin = match params.margin_method {
        ED_UVPACK_MARGIN_FRACTION => params.margin * region_size[0],
        _ => params.margin,
    };
    // Optional cardinal rotation: turn tall islands sideways when allowed.
    let mut boxes: Vec<(usize, [f32; 2], [f32; 2], bool)> = Vec::new();
    for (idx, island) in islands.iter().enumerate() {
        let (min, max) = island_bounds(mesh, island);
        let size = [max[0] - min[0], max[1] - min[1]];
        let pinned = island_loops(mesh, island).iter().any(|&l| mesh.loops[l].pinned);
        let rotate = params.rotate && size[1] > size[0] * 1.5
            && !(params.pin && pinned && params.pin_method != ED_UVPACK_PIN_LOCK_SCALE);
        boxes.push((idx, min, size, rotate));
    }
    // Uniform scale so total shelf height fits, when scaling is enabled.
    let mut scale = 1.0f32;
    if params.scale {
        let total_area: f32 = boxes.iter().map(|(_, _, s, _)| (s[0] + margin) * (s[1] + margin)).sum();
        let region_area = region_size[0] * region_size[1];
        if total_area > 0.0 { scale = (region_area / total_area).sqrt().min(1.0); }
    }
    boxes.sort_by(|a, b| {
        let ha = if a.3 { a.2[0] } else { a.2[1] };
        let hb = if b.3 { b.2[0] } else { b.2[1] };
        hb.partial_cmp(&ha).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut cursor = [region.0[0] + margin, region.0[1] + margin];
    let mut shelf_height = 0.0f32;
    for (idx, min, size, rotate) in boxes {
        let placed_size = if rotate { [size[1] * scale, size[0] * scale] }
            else { [size[0] * scale, size[1] * scale] };
        if cursor[0] + placed_size[0] > region.1[0] - margin && cursor[0] > region.0[0] + margin {
            cursor[0] = region.0[0] + margin;
            cursor[1] += shelf_height + margin;
            shelf_height = 0.0;
        }
        let island = islands[idx].clone();
        for l in island_loops(mesh, &island) {
            let uv = mesh.loops[l].uv;
            let rel = [(uv[0] - min[0]) * scale, (uv[1] - min[1]) * scale];
            mesh.loops[l].uv = if rotate {
                [cursor[0] + rel[1], cursor[1] + rel[0]]
            } else {
                [cursor[0] + rel[0], cursor[1] + rel[1]]
            };
        }
        cursor[0] += placed_size[0] + margin;
        shelf_height = shelf_height.max(placed_size[1]);
    }
    islands.len()
}

/// Scale each island so UV area matches 3D area on average.
pub fn average_islands_scale(mesh: &mut UvMesh, scale_uv: bool, _shear: bool,
                             options: &UnwrapOptions) -> usize {
    let islands = compute_islands(mesh, options);
    let mut ratios = Vec::new();
    for island in &islands {
        let area_uv: f32 = island.iter().map(|&f| mesh.face_uv_area(f)).sum();
        let area_3d: f32 = island.iter().map(|&f| mesh.face_area_3d(f)).sum();
        if area_uv > 1e-12 && area_3d > 1e-12 { ratios.push((area_3d / area_uv).sqrt()); }
        else { ratios.push(1.0); }
    }
    if ratios.is_empty() { return 0; }
    let mean = ratios.iter().sum::<f32>() / ratios.len() as f32;
    for (island, ratio) in islands.iter().zip(&ratios) {
        if *ratio <= 0.0 { continue; }
        let factor = mean / ratio;
        let (min, max) = island_bounds(mesh, island);
        let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
        for l in island_loops(mesh, island) {
            let uv = mesh.loops[l].uv;
            mesh.loops[l].uv = if scale_uv {
                [center[0] + (uv[0] - center[0]) * factor, uv[1]]
            } else {
                [center[0] + (uv[0] - center[0]) * factor,
                 center[1] + (uv[1] - center[1]) * factor]
            };
        }
    }
    islands.len()
}

#[derive(Clone, Debug, Default)]
pub struct MinStretch { pub blend: f32, pub iterations: i32, pub current: i32, pub last_time: f64 }
/// Laplacian relaxation of UVs toward neighbour averages (pinned fixed).
pub fn minimize_stretch(mesh: &mut UvMesh, blend: f32, iterations: i32, fill_holes: bool) -> i32 {
    let _ = fill_holes;
    let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); mesh.loops.len()];
    for f in &mesh.faces {
        for i in 0..f.loops.len() {
            let (a, b) = (f.loops[i], f.loops[(i + 1) % f.loops.len()]);
            neighbors[a].push(b);
            neighbors[b].push(a);
        }
    }
    // Coincident loops (same vertex) pull toward each other too.
    let mut by_vert: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, l) in mesh.loops.iter().enumerate() { by_vert.entry(l.vert).or_default().push(i); }
    for group in by_vert.values() {
        for &a in group {
            for &b in group { if a != b { neighbors[a].push(b); } }
        }
    }
    let blend = blend.clamp(0.0, 1.0);
    let mut done = 0;
    for _ in 0..iterations.max(0) {
        let old: Vec<[f32; 2]> = mesh.loops.iter().map(|l| l.uv).collect();
        for i in 0..mesh.loops.len() {
            if mesh.loops[i].pinned || neighbors[i].is_empty() { continue; }
            let mut avg = [0.0f32; 2];
            for &n in &neighbors[i] { avg[0] += old[n][0]; avg[1] += old[n][1]; }
            avg[0] /= neighbors[i].len() as f32;
            avg[1] /= neighbors[i].len() as f32;
            mesh.loops[i].uv = [
                old[i][0] + (avg[0] - old[i][0]) * blend,
                old[i][1] + (avg[1] - old[i][1]) * blend,
            ];
        }
        done += 1;
    }
    done
}

#[derive(Clone, Debug, Default)]
pub struct LiveUnwrapData { pub handle_count: usize, pub timer_active: bool }
impl LiveUnwrapData {
    pub fn timer_check(&self, timer_active: bool) -> bool { self.timer_active == timer_active }
}

/// Planar unwrap fallback per island (dominant-axis projection), then pack.
/// Full ABF/SLIM parametrization is outside this stand-in.
pub fn unwrap(mesh: &mut UvMesh, options: &UnwrapOptions, pack: &PackParams) -> Result<usize, u8> {
    if !mesh.ensure_uvs() { return Ok(0); }
    let errors = mesh.scale_error_flags();
    let islands = compute_islands(mesh, options);
    for island in &islands {
        // Average normal picks the projection plane.
        let mut n = [0.0f32; 3];
        for &f in island {
            let fn_ = mesh.face_normal(f);
            n[0] += fn_[0]; n[1] += fn_[1]; n[2] += fn_[2];
        }
        let axis = (0..3).max_by(|&a, &b| {
            n[a].abs().partial_cmp(&n[b].abs()).unwrap_or(std::cmp::Ordering::Equal)
        }).unwrap_or(2);
        let (u_axis, v_axis) = match axis { 0 => (1, 2), 1 => (0, 2), _ => (0, 1) };
        for l in island_loops(mesh, island) {
            if mesh.loops[l].pinned && !options.pin_unselected { continue; }
            let co = mesh.verts[mesh.loops[l].vert];
            mesh.loops[l].uv = [co[u_axis], co[v_axis]];
        }
    }
    if options.use_original_bounds {
        // Islands already sit at original coordinates; skip packing.
        return if errors != 0 { Err(errors) } else { Ok(islands.len()) };
    }
    pack_islands(mesh, pack, options);
    if errors != 0 { Err(errors) } else { Ok(islands.len()) }
}

#[derive(Clone, Copy, Debug)]
pub struct ThickFace { pub area: f32, pub face: usize }
pub fn thick_face_cmp(a: &ThickFace, b: &ThickFace) -> std::cmp::Ordering {
    if !(a.area > SMART_UV_PROJECT_AREA_IGNORE || b.area > SMART_UV_PROJECT_AREA_IGNORE) {
        return std::cmp::Ordering::Equal;
    }
    b.area.partial_cmp(&a.area).unwrap_or(std::cmp::Ordering::Equal)
}

/// Cluster faces by normal angle, project each cluster planarly, pack.
pub fn smart_project(mesh: &mut UvMesh, angle_limit_rad: f32, island_margin: f32,
                     area_weight: f32, pack: &PackParams) -> usize {
    let mut thick: Vec<ThickFace> = (0..mesh.faces.len())
        .filter(|&f| mesh.faces[f].selected && !mesh.faces[f].hidden)
        .map(|f| ThickFace { area: mesh.face_area_3d(f), face: f })
        .filter(|t| t.area > SMART_UV_PROJECT_AREA_IGNORE)
        .collect();
    thick.sort_by(thick_face_cmp);
    let cos_limit = angle_limit_rad.cos();
    let mut assigned: HashSet<usize> = HashSet::new();
    let mut clusters: Vec<Vec<usize>> = Vec::new();
    // Face adjacency for flood fill within the angle limit.
    let mut edge_faces: HashMap<usize, Vec<usize>> = HashMap::new();
    for l in &mesh.loops { edge_faces.entry(l.edge).or_default().push(l.face); }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); mesh.faces.len()];
    for faces in edge_faces.values() {
        for &a in faces { for &b in faces { if a != b && !adj[a].contains(&b) { adj[a].push(b); } } }
    }
    for seed in &thick {
        if assigned.contains(&seed.face) { continue; }
        let seed_normal = mesh.face_normal(seed.face);
        let mut cluster = Vec::new();
        let mut queue = VecDeque::from([seed.face]);
        assigned.insert(seed.face);
        while let Some(f) = queue.pop_front() {
            cluster.push(f);
            for &n in &adj[f] {
                if assigned.contains(&n) || !mesh.faces[n].selected || mesh.faces[n].hidden {
                    continue;
                }
                let nn = mesh.face_normal(n);
                let dot = seed_normal[0]*nn[0] + seed_normal[1]*nn[1] + seed_normal[2]*nn[2];
                // Area weight biases the effective limit for large faces.
                let effective = cos_limit - area_weight * 0.1;
                if dot >= effective {
                    assigned.insert(n);
                    queue.push_back(n);
                }
            }
        }
        clusters.push(cluster);
    }
    for cluster in &clusters {
        let mut n = [0.0f32; 3];
        for &f in cluster {
            let fn_ = mesh.face_normal(f);
            n[0] += fn_[0]; n[1] += fn_[1]; n[2] += fn_[2];
        }
        let len = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt().max(1e-9);
        let n = [n[0]/len, n[1]/len, n[2]/len];
        let helper = if n[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        let u = normalize3(cross3(helper, n));
        let v = cross3(n, u);
        for l in island_loops(mesh, cluster) {
            let co = mesh.verts[mesh.loops[l].vert];
            mesh.loops[l].uv = [dot3(co, u), dot3(co, v)];
        }
    }
    let mut pack = pack.clone();
    pack.margin = island_margin;
    let options = UnwrapOptions { only_selected_faces: true, ..Default::default() };
    // Pack using cluster islands via seam-like separation: temporarily mark
    // inter-cluster edges as seams so compute_islands sees the clusters.
    let cluster_of: HashMap<usize, usize> = clusters.iter().enumerate()
        .flat_map(|(ci, c)| c.iter().map(move |&f| (f, ci))).collect();
    let saved_seams: Vec<bool> = mesh.edges.iter().map(|e| e.seam).collect();
    for (edge, faces) in &edge_faces {
        let distinct: HashSet<usize> = faces.iter().filter_map(|f| cluster_of.get(f)).copied().collect();
        if distinct.len() > 1 {
            if let Some(e) = mesh.edges.get_mut(*edge) { e.seam = true; }
        }
    }
    pack_islands(mesh, &pack, &options);
    for (e, seam) in mesh.edges.iter_mut().zip(saved_seams) { e.seam = seam; }
    clusters.len()
}
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn normalize3(a: [f32; 3]) -> [f32; 3] {
    let len = dot3(a, a).sqrt().max(1e-9);
    [a[0]/len, a[1]/len, a[2]/len]
}

/// Project from a view: `view_matrix` rows are camera right/up/forward.
pub fn project_from_view(mesh: &mut UvMesh, view_right: [f32; 3], view_up: [f32; 3],
                         orthographic: bool, camera_bounds: bool, camera_pos: [f32; 3]) -> usize {
    let mut count = 0;
    let mut projected: Vec<(usize, [f32; 2])> = Vec::new();
    for (i, l) in mesh.loops.iter().enumerate() {
        if !mesh.faces[l.face].selected || mesh.faces[l.face].hidden { continue; }
        let co = mesh.verts[l.vert];
        let rel = [co[0]-camera_pos[0], co[1]-camera_pos[1], co[2]-camera_pos[2]];
        let depth = if orthographic { 1.0 } else { (-rel[2]).max(1e-6) };
        projected.push((i, [dot3(rel, view_right) / depth, dot3(rel, view_up) / depth]));
        count += 1;
    }
    if camera_bounds && !projected.is_empty() {
        let mut min = [f32::MAX; 2];
        let mut max = [f32::MIN; 2];
        for (_, uv) in &projected {
            min[0] = min[0].min(uv[0]); min[1] = min[1].min(uv[1]);
            max[0] = max[0].max(uv[0]); max[1] = max[1].max(uv[1]);
        }
        let size = [(max[0]-min[0]).max(1e-9), (max[1]-min[1]).max(1e-9)];
        for (i, uv) in projected {
            mesh.loops[i].uv = [(uv[0]-min[0]) / size[0], (uv[1]-min[1]) / size[1]];
        }
    } else {
        for (i, uv) in projected { mesh.loops[i].uv = uv; }
    }
    count
}
pub fn reset_uvs(mesh: &mut UvMesh) -> usize {
    let mut count = 0;
    for fi in 0..mesh.faces.len() {
        if !mesh.faces[fi].selected || mesh.faces[fi].hidden { continue; }
        let n = mesh.faces[fi].loops.len();
        for (i, &l) in mesh.faces[fi].loops.clone().iter().enumerate() {
            // Unit square corners in loop order (extra loops wrap).
            mesh.loops[l].uv = match i % 4 {
                0 => [0.0, 0.0], 1 => [1.0, 0.0], 2 => [1.0, 1.0], _ => [0.0, 1.0],
            };
            let _ = n;
            count += 1;
        }
    }
    count
}

#[derive(Clone, Copy, Debug)]
pub struct UvFaceBranch { pub face: usize, pub branch: f32 }
pub const VIEW_ON_EQUATOR: i32 = 0;
pub const VIEW_ON_POLES: i32 = 1;
pub const ALIGN_TO_OBJECT: i32 = 2;
pub const POLAR_ZX: i32 = 0;
pub const POLAR_ZY: i32 = 1;
pub const PINCH: i32 = 0;
pub const FAN: i32 = 1;

pub fn sphere_project(mesh: &mut UvMesh, center: [f32; 3], fan: bool) -> f32 {
    let mut max_u = 0.0f32;
    for i in 0..mesh.loops.len() {
        let face = mesh.loops[i].face;
        if !mesh.faces[face].selected || mesh.faces[face].hidden { continue; }
        let co = mesh.verts[mesh.loops[i].vert];
        let d = normalize3([co[0]-center[0], co[1]-center[1], co[2]-center[2]]);
        let mut u = 0.5 + d[1].atan2(d[0]) / (2.0 * std::f32::consts::PI);
        let v = 0.5 - d[2].clamp(-1.0, 1.0).asin() / std::f32::consts::PI;
        if fan && (v < 1e-6 || v > 1.0 - 1e-6) {
            // Fan pole vertices around the face centroid direction.
            u = 0.5;
        }
        mesh.loops[i].uv = [u, v];
        max_u = max_u.max(u);
    }
    max_u
}
pub fn cylinder_project(mesh: &mut UvMesh, center: [f32; 3], radius: f32) -> usize {
    let mut count = 0;
    let (min, max) = mesh.bounds_selected();
    let height = (max[2] - min[2]).max(1e-9);
    for i in 0..mesh.loops.len() {
        let face = mesh.loops[i].face;
        if !mesh.faces[face].selected || mesh.faces[face].hidden { continue; }
        let co = mesh.verts[mesh.loops[i].vert];
        let angle = (co[1]-center[1]).atan2(co[0]-center[0]);
        let u = 0.5 + angle / (2.0 * std::f32::consts::PI);
        let v = if radius > 0.0 { (co[2] - min[2]) / height } else { 0.5 };
        mesh.loops[i].uv = [u, v];
        count += 1;
    }
    count
}
pub fn cube_project(mesh: &mut UvMesh, cube_size: f32) -> usize {
    let center = mesh.center_median_selected();
    let size = if cube_size == 0.0 { 1.0 } else { cube_size };
    let mut count = 0;
    for fi in 0..mesh.faces.len() {
        if !mesh.faces[fi].selected || mesh.faces[fi].hidden { continue; }
        let n = mesh.face_normal(fi);
        let axis = (0..3).max_by(|&a, &b| {
            n[a].abs().partial_cmp(&n[b].abs()).unwrap_or(std::cmp::Ordering::Equal)
        }).unwrap_or(2);
        let (u_axis, v_axis) = match axis { 0 => (1, 2), 1 => (0, 2), _ => (0, 1) };
        for &l in &mesh.faces[fi].loops.clone() {
            let co = mesh.verts[mesh.loops[l].vert];
            mesh.loops[l].uv = [
                0.5 + (co[u_axis] - center[u_axis]) / size,
                0.5 + (co[v_axis] - center[v_axis]) / size,
            ];
            count += 1;
        }
    }
    count
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub register: bool, pub undo: bool, pub poll: &'static str,
    pub properties: &'static [&'static str],
}
const fn op(idname: &'static str, name: &'static str, description: &'static str,
            poll: &'static str, properties: &'static [&'static str]) -> OperatorDef {
    OperatorDef { idname, name, description, register: true, undo: true, poll, properties }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("UV_OT_minimize_stretch", "Minimize Stretch", "Reduce UV stretching by relaxing angles",
        "ED_operator_uvedit", &["fill_holes", "blend", "iterations"]),
    op("UV_OT_pack_islands", "Pack Islands",
        "Transform all islands so that they fill up the UV/UDIM space as much as possible",
        "ED_operator_uvedit",
        &["udim_source", "rotate", "rotate_method", "scale", "merge_overlap",
          "margin_method", "margin", "pin", "pin_method", "shape_method"]),
    op("UV_OT_average_islands_scale", "Average Islands Scale",
        "Average the size of separate UV islands, based on their area in 3D space",
        "ED_operator_uvedit", &["scale_uv", "shear"]),
    op("UV_OT_unwrap", "Unwrap", "Unwrap the mesh of the object being edited",
        "ED_operator_uvmap",
        &["method", "fill_holes", "use_subsurf_data",
          "use_original_bounds", "margin_method", "margin", "no_flip",
          "iterations", "use_weights", "weight_group", "weight_factor"]),
    op("UV_OT_smart_project", "Smart UV Project",
        "Projection unwraps the selected faces of mesh objects", "ED_operator_uvmap",
        &["angle_limit", "margin_method", "rotate_method", "island_margin", "area_weight",
          "correct_aspect", "scale_to_bounds"]),
    op("UV_OT_project_from_view", "Project from View",
        "Project the UV vertices of the mesh as seen in current 3D view",
        "uv_from_view_poll", &["orthographic", "camera_bounds", "correct_aspect", "scale_to_bounds"]),
    op("UV_OT_reset", "Reset", "Reset UV projection", "ED_operator_uvmap", &[]),
    op("UV_OT_sphere_project", "Sphere Projection",
        "Project the UV vertices of the mesh over the curved surface of a sphere",
        "ED_operator_uvmap",
        &["direction", "align", "pole", "seam", "correct_aspect", "clip_to_bounds", "scale_to_bounds"]),
    op("UV_OT_cylinder_project", "Cylinder Projection",
        "Project the UV vertices of the mesh over the curved wall of a cylinder",
        "ED_operator_uvmap",
        &["direction", "align", "pole", "seam", "radius", "correct_aspect", "clip_to_bounds", "scale_to_bounds"]),
    op("UV_OT_cube_project", "Cube Projection",
        "Project the UV vertices of the mesh over the six faces of a cube",
        "ED_operator_uvmap", &["cube_size", "correct_aspect", "clip_to_bounds", "scale_to_bounds"]),
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn two_quads() -> UvMesh {
        let mut m = UvMesh { has_uvs: true, object_scale: [1.0, 1.0, 1.0], ..Default::default() };
        m.verts = vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],
                       [2.,0.,0.],[3.,0.,0.],[3.,1.,0.],[2.,1.,0.]];
        for i in 0..8 { m.edges.push(UvEdge { verts: [i, (i + 1) % 8], seam: false }); }
        for fi in 0..2 {
            let base = fi * 4;
            let mut loops = Vec::new();
            for i in 0..4 {
                loops.push(m.loops.len());
                m.loops.push(UvLoop {
                    uv: [(base + i) as f32 * 0.1, 0.0], vert: base + i,
                    edge: base + i, face: fi, selected: true, pinned: false,
                });
            }
            m.faces.push(UvFace { loops, material: 0, hidden: false, selected: true });
        }
        m
    }
    #[test]
    fn operator_table_and_dna() {
        assert_eq!(OPERATORS.len(), 10);
        assert!(operator_by_idname("UV_OT_smart_project").is_some());
        assert_eq!(UNWRAP_METHOD_ITEMS[1].identifier, "CONFORMAL");
        assert_eq!(ED_UVPACK_ROTATION_ANY, 5);
        assert_eq!(ToolSettingsUv::default().uvcalc_iterations, 10);
    }
    #[test]
    fn options_sync_roundtrip() {
        let mut ts = ToolSettingsUv::default();
        ts.uvcalc_flag |= UVCALC_FILLHOLES | UVCALC_UNWRAP_NO_FLIP;
        let o = UnwrapOptions::from_tool_settings(&ts);
        assert!(o.fill_holes && o.slim.no_flip && o.correct_aspect);
        let mut ts2 = ToolSettingsUv::default();
        o.sync_tool_settings(&mut ts2);
        assert!(ts2.uvcalc_flag & UVCALC_FILLHOLES != 0);
        let mut slim = UnwrapOptions { method: UVCALC_UNWRAP_METHOD_MINIMUM_STRETCH, ..Default::default() };
        slim.finish();
        assert!(slim.use_slim && slim.fill_holes);
    }
    #[test]
    fn unwrap_and_pack_stay_in_bounds() {
        let mut m = two_quads();
        let options = UnwrapOptions { only_selected_faces: true, ..Default::default() };
        assert_eq!(unwrap(&mut m, &options, &PackParams::default()).unwrap(), 2);
        for l in &m.loops {
            assert!(l.uv[0] >= -0.01 && l.uv[0] <= 1.01, "{:?}", l.uv);
            assert!(l.uv[1] >= -0.01 && l.uv[1] <= 1.01, "{:?}", l.uv);
        }
    }
    #[test]
    fn projections() {
        let mut m = two_quads();
        assert_eq!(cube_project(&mut m, 2.0), 8);
        sphere_project(&mut m, [0.5, 0.5, 0.0], false);
        for l in &m.loops { assert!((0.0..=1.0).contains(&l.uv[0])); }
        assert_eq!(cylinder_project(&mut m, [0.5, 0.5, 0.0], 1.0), 8);
        assert_eq!(reset_uvs(&mut m), 8);
        assert_eq!(m.loops[2].uv, [1.0, 1.0]);
        project_from_view(&mut m, [1.,0.,0.], [0.,1.,0.], true, true, [0.,0.,5.]);
        for l in &m.loops { assert!((0.0..=1.0).contains(&l.uv[0])); }
    }
    #[test]
    fn smart_project_clusters() {
        let mut m = two_quads();
        let n = smart_project(&mut m, 66.0f32.to_radians(), 0.001, 0.0, &PackParams::default());
        assert_eq!(n, 2);
    }
    #[test]
    fn average_scale_and_relax() {
        let mut m = two_quads();
        let options = UnwrapOptions { only_selected_faces: true, ..Default::default() };
        unwrap(&mut m, &options, &PackParams::default()).unwrap();
        assert_eq!(average_islands_scale(&mut m, false, false, &options), 2);
        m.loops[0].pinned = true;
        let pinned_uv = m.loops[0].uv;
        assert_eq!(minimize_stretch(&mut m, 0.5, 3, true), 3);
        assert_eq!(m.loops[0].uv, pinned_uv);
    }
    #[test]
    fn aspect_and_errors() {
        assert_eq!(aspect_from_material(Some((1024, 512))), [1.0, 0.5]);
        assert_eq!(aspect_y([1.0, 0.5]), 0.5);
        let mut m = two_quads();
        m.object_scale = [1.0, -2.0, 1.0];
        assert_eq!(m.scale_error_flags(), UNWRAP_ERROR_NONUNIFORM | UNWRAP_ERROR_NEGATIVE);
        assert!(modifier_unwrap_state(true, true, 1));
        assert!(!modifier_unwrap_state(true, true, 0));
    }
}
