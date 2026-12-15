//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_paint.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Paint/sculpt settings access, palettes, paint curves, brush
//! selection, symmetry areas, stroke tracking and SculptSession.
//! Omissions: DNA Paint/Brush/Palette storage, BMesh/SubdivCCG/PBVH
//! payloads, asset-system brush lookup; records + logic are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_paint.hh";
pub const ORIGINAL_LINES: u32 = 656;
pub const STATUS: &str = "written-partial";


pub const PAINT_SYMM_AREA_DEFAULT: u8 = 0;
pub const PAINT_SYMM_AREA_X: u8 = 1 << 0;
pub const PAINT_SYMM_AREA_Y: u8 = 1 << 1;
pub const PAINT_SYMM_AREA_Z: u8 = 1 << 2;
pub const PAINT_SYMM_AREAS: usize = 8;
/// Which of the 8 symmetry areas a position falls into.
pub fn paint_symmetry_area(co: [f32; 3]) -> u8 {
    let mut area = PAINT_SYMM_AREA_DEFAULT;
    if co[0] < 0.0 { area |= PAINT_SYMM_AREA_X; }
    if co[1] < 0.0 { area |= PAINT_SYMM_AREA_Y; }
    if co[2] < 0.0 { area |= PAINT_SYMM_AREA_Z; }
    area
}
pub fn paint_symmetry_mirror(co: [f32; 3], area: u8) -> [f32; 3] {
    [if area & PAINT_SYMM_AREA_X != 0 { -co[0] } else { co[0] },
     if area & PAINT_SYMM_AREA_Y != 0 { -co[1] } else { co[1] },
     if area & PAINT_SYMM_AREA_Z != 0 { -co[2] } else { co[2] }]
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaletteColor { pub rgb: [f32; 3], pub weight: f32 }
#[derive(Clone, Debug, Default)]
pub struct Palette { pub name: String, pub colors: Vec<PaletteColor>, pub active_index: i32 }
impl Palette {
    pub fn add(name: &str) -> Self { Self { name: name.into(), colors: Vec::new(), active_index: -1 } }
    pub fn color_add(&mut self, rgb: [f32; 3]) -> usize {
        self.colors.push(PaletteColor { rgb, weight: 1.0 });
        self.active_index = self.colors.len() as i32 - 1;
        self.colors.len() - 1
    }
    pub fn color_remove(&mut self, index: usize) {
        if index < self.colors.len() {
            self.colors.remove(index);
            if self.active_index as usize >= self.colors.len() && !self.colors.is_empty() {
                self.active_index = self.colors.len() as i32 - 1;
            }
        }
    }
    pub fn clear(&mut self) { self.colors.clear(); self.active_index = -1; }
    pub fn color_set(&mut self, index: usize, rgb: [f32; 3]) {
        if let Some(c) = self.colors.get_mut(index) { c.rgb = rgb; }
    }
    pub fn active_color(&self) -> Option<PaletteColor> {
        self.colors.get(self.active_index.max(0) as usize).copied()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PaintCurvePoint { pub bezier: [[f32; 3]; 3], pub pressure: f32 }
#[derive(Clone, Debug, Default)]
pub struct PaintCurve { pub name: String, pub points: Vec<PaintCurvePoint> }
impl PaintCurve {
    pub fn add(name: &str) -> Self { Self { name: name.into(), points: Vec::new() } }
    /// Clamp an endpoint-add index into the valid insertion range.
    pub fn clamp_endpoint_add_index(&self, index: i32) -> usize {
        index.clamp(0, self.points.len() as i32) as usize
    }
}

#[derive(Clone, Debug, Default)]
pub struct PaintSettings {
    pub brush_name: Option<String>,
    pub palette_name: Option<String>,
    pub paint_curve_name: Option<String>,
    pub symmetry_flags: u8,
    pub flags: u32,
    pub previous_asset_reference: Option<String>,
}
impl PaintSettings {
    pub fn ensure() -> Self { Self::default() }
    pub fn brush(&self) -> Option<&str> { self.brush_name.as_deref() }
    pub fn brush_set(&mut self, name: Option<&str>) {
        self.brush_name = name.map(|s| s.to_string());
    }
    pub fn can_use_brush(&self, brush_mode_mask: u32, paint_mode: u32) -> bool {
        brush_mode_mask & (1 << paint_mode) != 0
    }
    pub fn palette_set(&mut self, name: Option<&str>) {
        self.palette_name = name.map(|s| s.to_string());
    }
    pub fn previous_asset_reference_set(&mut self, reference: &str) {
        self.previous_asset_reference = Some(reference.into());
    }
    pub fn previous_asset_reference_clear(&mut self) { self.previous_asset_reference = None; }
    pub fn supports_symmetry_tiling(&self) -> bool { self.symmetry_flags != 0 }
}

/// Cavity curve presets: (position, value) control points.
pub fn paint_cavity_curve_preset(preset: i32) -> Vec<[f32; 2]> {
    match preset {
        1 => vec![[0.0, 0.0], [0.5, 0.5], [1.0, 1.0]],          // linear
        2 => vec![[0.0, 1.0], [0.5, 0.5], [1.0, 0.0]],          // inverted
        _ => vec![[0.0, 0.0], [0.25, 0.1], [0.75, 0.9], [1.0, 1.0]], // smooth
    }
}
pub fn paint_default_curve() -> Vec<[f32; 2]> {
    vec![[0.0, 1.0], [0.5, 0.75], [1.0, 0.0]]
}
pub fn paint_default_curve_inverted() -> Vec<[f32; 2]> {
    paint_default_curve().iter().map(|p| [p[0], 1.0 - p[1]]).collect()
}
/// Evaluate a piecewise-linear curve at x in [0,1].
pub fn curve_eval(points: &[[f32; 2]], x: f32) -> f32 {
    if points.is_empty() { return 0.0; }
    if x <= points[0][0] { return points[0][1]; }
    for w in points.windows(2) {
        if x <= w[1][0] {
            let t = (x - w[0][0]) / (w[1][0] - w[0][0]).max(1e-9);
            return w[0][1] + t * (w[1][1] - w[0][1]);
        }
    }
    points[points.len() - 1][1]
}

/// Element selection tests used by paint modes.
pub fn paint_select_face_test(hide: bool, select: bool) -> bool { !hide && select }
pub fn paint_select_vert_test(hide: bool, select: bool) -> bool { !hide && select }
pub fn paint_always_hide_test(_hide: bool) -> bool { true }
pub fn paint_is_grid_face_hidden(hidden_grids: &[bool], grid_index: usize) -> bool {
    hidden_grids.get(grid_index).copied().unwrap_or(false)
}
/// Face-set overlay colour from an id (deterministic hash colour).
pub fn paint_face_set_overlay_color_get(face_set_id: i32) -> [f32; 4] {
    let mut h = (face_set_id as u32).wrapping_mul(0x9e3779b9);
    let mut channel = || { h ^= h << 13; h ^= h >> 17; h ^= h << 5;
                           (h % 1000) as f32 / 1000.0 };
    [channel(), channel(), channel(), 1.0]
}
/// Rake rotation from stroke direction.
pub fn paint_calculate_rake_rotation(prev: [f32; 2], cur: [f32; 2]) -> f32 {
    (cur[1] - prev[1]).atan2(cur[0] - prev[0])
}
/// Deterministic HSV jitter from a seed (upstream uses RNG).
pub fn paint_seed_hsv_jitter(seed: u32, jitter: [f32; 3]) -> [f32; 3] {
    let mut h = seed.wrapping_add(0x9e3779b9);
    let mut next = || { h = h.wrapping_mul(1664525).wrapping_add(1013904223);
                        (h >> 8) as f32 / 16_777_216.0 - 0.5 };
    [next() * jitter[0], next() * jitter[1], next() * jitter[2]]
}
pub fn paint_randomize_color(color: [f32; 3], seed: u32, factor: f32) -> [f32; 3] {
    let j = paint_seed_hsv_jitter(seed, [factor, factor, factor]);
    [(color[0] + j[0]).clamp(0.0, 1.0), (color[1] + j[1]).clamp(0.0, 1.0),
     (color[2] + j[2]).clamp(0.0, 1.0)]
}

/// Stroke location averaging (upstream stroke cache helpers).
#[derive(Clone, Debug, Default)]
pub struct StrokeTracker {
    pub accum: [f32; 3], pub counter: i32, pub last_location: [f32; 3], pub valid: bool,
}
impl StrokeTracker {
    pub fn reset_location(&mut self) { *self = Self::default(); }
    pub fn track_location(&mut self, loc: [f32; 3]) {
        for i in 0..3 { self.accum[i] += loc[i]; }
        self.counter += 1; self.last_location = loc; self.valid = true;
    }
    pub fn set_location(&mut self, loc: [f32; 3]) {
        self.accum = loc; self.counter = 1; self.last_location = loc; self.valid = true;
    }
    pub fn average(&self) -> Option<[f32; 3]> {
        if self.counter == 0 { None } else {
            let n = self.counter as f32;
            Some([self.accum[0]/n, self.accum[1]/n, self.accum[2]/n])
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SculptPoseIkChainPreview {
    pub initial_orig_coords: Vec<[f32; 3]>,
    pub initial_head_coords: Vec<[f32; 3]>,
}
#[derive(Clone, Debug, Default)]
pub struct SculptBoundaryInfoCache {
    pub verts: Vec<bool>,
    pub edges: Vec<(i32, i32)>,
}
#[derive(Clone, Debug, Default)]
pub struct SculptBoundaryPreview {
    pub edges: Vec<([f32; 3], [f32; 3])>,
    pub pivot_position: [f32; 3],
    pub initial_vert_position: [f32; 3],
}
#[derive(Clone, Debug, Default)]
pub struct SculptFakeNeighbors {
    pub current_max_distance: f32,
    pub fake_neighbor_index: Vec<i32>,
}
#[derive(Clone, Debug, Default)]
pub struct SculptTopologyIslandCache { pub vert_island_ids: Vec<u8> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveVert { None, MeshVert(i32), BMeshVert(i32) }
#[derive(Clone, Debug, Default)]
pub struct PersistentMultiresData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub displacements: Vec<f32>,
}

#[derive(Default)]
pub struct SculptSession {
    pub has_shapekey_active: bool,
    pub edge_to_face_offsets: Vec<i32>,
    pub edge_to_face_indices: Vec<i32>,
    pub vert_to_edge_offsets: Vec<i32>,
    pub vert_to_edge_indices: Vec<i32>,
    pub has_bmesh: bool,
    pub has_bm_log: bool,
    pub has_multires_modifier: bool,
    pub has_subdiv_ccg: bool,
    pub has_pbvh: bool,
    pub deform_positions: Vec<[f32; 3]>,
    pub active_vert: ActiveVert,
    pub last_active_vert: ActiveVert,
    pub boundary_info: Option<SculptBoundaryInfoCache>,
    pub fake_neighbors: Option<SculptFakeNeighbors>,
    pub topology_islands: Option<SculptTopologyIslandCache>,
    pub persistent_multires: Option<PersistentMultiresData>,
    pub grid_size: i32,
    pub mask_layers_ensured: bool,
}
impl Default for ActiveVert { fn default() -> Self { Self::None } }
impl SculptSession {
    pub fn new() -> Self { Self::default() }
    pub fn active_vert_index(&self) -> Option<i32> {
        match self.active_vert { ActiveVert::MeshVert(i) | ActiveVert::BMeshVert(i) => Some(i),
                                 ActiveVert::None => None }
    }
    pub fn set_active_vert(&mut self, vert: ActiveVert) {
        self.last_active_vert = self.active_vert; self.active_vert = vert;
    }
    pub fn clear_active_elements(&mut self) {
        self.active_vert = ActiveVert::None; self.last_active_vert = ActiveVert::None;
    }
    pub fn free_pbvh(&mut self) { self.has_pbvh = false; }
    pub fn pbvh_ensure(&mut self) { self.has_pbvh = true; }
    pub fn pbvh_get(&self) -> bool { self.has_pbvh }
    pub fn deform_positions_set(&mut self, positions: Vec<[f32; 3]>) {
        self.deform_positions = positions;
    }
    pub fn deform_positions_for_write(&mut self) -> &mut Vec<[f32; 3]> {
        &mut self.deform_positions
    }
    pub fn free_deform_mats(&mut self) { self.deform_positions.clear(); }
    pub fn multires_active(&self) -> bool { self.has_multires_modifier && self.has_subdiv_ccg }
    pub fn grid_num_verts(&self) -> i32 { self.grid_size * self.grid_size }
    pub fn grid_num_faces(&self) -> i32 {
        if self.grid_size <= 1 { 0 } else { (self.grid_size - 1) * (self.grid_size - 1) }
    }
    pub fn mask_layers_ensure(&mut self) { self.mask_layers_ensured = true; }
    pub fn use_dyntopo(&self) -> bool { self.has_bmesh }
}
/// Canvas image key from object/mode names.
pub fn paint_canvas_key_get(object_name: &str, mode: &str) -> String {
    format!("{object_name}:{mode}")
}
#[cfg(test)]
mod tests { use super::*; #[test] fn paint_helpers() {
    assert_eq!(paint_symmetry_area([-1.0, 1.0, -1.0]), PAINT_SYMM_AREA_X | PAINT_SYMM_AREA_Z);
    assert_eq!(paint_symmetry_mirror([1.0, 2.0, 3.0], PAINT_SYMM_AREA_Y), [1.0, -2.0, 3.0]);
    let mut pal = Palette::add("P"); pal.color_add([1.0, 0.0, 0.0]);
    assert_eq!(pal.active_color().unwrap().rgb, [1.0, 0.0, 0.0]);
    assert!((curve_eval(&paint_default_curve(), 0.0) - 1.0).abs() < 1e-6);
    let mut s = SculptSession::new(); s.grid_size = 5;
    assert_eq!(s.grid_num_faces(), 16);
} }
