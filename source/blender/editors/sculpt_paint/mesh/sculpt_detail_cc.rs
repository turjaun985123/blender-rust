//! Sculpt detail operators: detail flood fill (dyntopo), sample detail size
//! (dyntopo edge length / voxel size), and the modal detail-size edit gizmo
//! logic, plus the detail-size conversion formulas.
//! Stand-in: PBVH raycast and BMesh topology update are edge-length inputs;
//! GPU gizmo drawing is reduced to its line geometry; RNA/undo/notifiers
//! are recorded flags.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_detail.cc";
pub const ORIGINAL_LINES: u32 = 969;
pub const STATUS: &str = "written-partial: PBVH raycast/BMesh flood-fill iteration and GPU gizmo draw as inputs/geometry, polls/modal math/conversions real";
pub type Float3 = [f32; 3];

pub const DETAIL_SIZE_DELTA_SPEED: f32 = 0.08;
pub const DETAIL_SIZE_DELTA_ACCURATE_SPEED: f32 = 0.004;
pub const RELATIVE_SCALE_FACTOR: f32 = 0.4;
pub const EDGE_LENGTH_MIN_FACTOR: f32 = 0.4;

// Sculpt flags relevant to the polls (bit stand-ins).
pub const SCULPT_DYNTOPO_DETAIL_CONSTANT: u32 = 1 << 0;
pub const SCULPT_DYNTOPO_DETAIL_MANUAL: u32 = 1 << 1;
pub const SCULPT_DYNTOPO_DETAIL_BRUSH: u32 = 1 << 2;

pub fn sculpt_and_constant_or_manual_detail_poll(sculpt_mode: bool, has_bmesh: bool,
                                                 sculpt_flags: u32) -> bool {
    sculpt_mode && has_bmesh
        && sculpt_flags & (SCULPT_DYNTOPO_DETAIL_CONSTANT | SCULPT_DYNTOPO_DETAIL_MANUAL) != 0
}
pub fn sculpt_and_dynamic_topology_poll(sculpt_mode: bool, has_bmesh: bool) -> bool {
    sculpt_mode && has_bmesh
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }

/// Detail flood fill: repeatedly refine/collapse until topology is stable.
/// Modelled over edge lengths: split edges longer than detail, collapse
/// edges shorter than detail * EDGE_LENGTH_MIN_FACTOR, iterate to fixpoint.
#[derive(Clone, Debug, Default)]
pub struct FloodFillResult {
    pub edge_lengths: Vec<f32>,
    pub iterations: usize,
    pub undo_pushed: bool,
    pub pbvh_freed: bool,
    pub geometry_tagged: bool,
    pub notifier_sent: bool,
}
pub fn sculpt_detail_flood_fill_exec(visible: bool, node_count: usize,
    constant_detail: f32, object_scale: f32, edge_lengths: &[f32]) -> Option<FloodFillResult> {
    if !visible || node_count == 0 { return None; }
    let detail = 1.0 / (constant_detail * object_scale);
    let mut edges: Vec<f32> = edge_lengths.to_vec();
    let mut iterations = 0usize;
    loop {
        iterations += 1;
        let mut changed = false;
        let mut next: Vec<f32> = Vec::with_capacity(edges.len());
        for &e in &edges {
            if e > detail { next.push(e * 0.5); next.push(e * 0.5); changed = true; }
            else if e < detail * EDGE_LENGTH_MIN_FACTOR && e > 0.0 {
                changed = true; // collapsed away
            } else { next.push(e); }
        }
        edges = next;
        if !changed || iterations > 64 { break; }
    }
    Some(FloodFillResult {
        edge_lengths: edges, iterations,
        undo_pushed: true, pbvh_freed: true,
        geometry_tagged: true, notifier_sent: true,
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum SampleDetailModeType { Dyntopo = 0, Voxel = 1 }
pub const SAMPLE_DETAIL_MODE_ITEMS: [(i32, &str, &str); 2] = [
    (0, "DYNTOPO", "Sample dyntopo detail"),
    (1, "VOXEL", "Sample mesh voxel size"),
];

/// Raycast hit data for detail sampling.
#[derive(Clone, Copy, Debug, Default)]
pub struct SculptDetailRaycastData {
    pub hit: bool,
    pub edge_length: f32,
    pub distance: f32,
}
/// Voxel sampling: average neighbor distance around the hit vertex becomes
/// the new voxel size (stand-in for neighbor walk over the base mesh).
pub fn sample_detail_voxel(hit_vert: Option<usize>, positions: &[Float3],
                           neighbors: &[Vec<i32>]) -> Option<f32> {
    let vert = hit_vert?;
    let center = *positions.get(vert)?;
    let neigh = neighbors.get(vert)?;
    if neigh.is_empty() { return None; }
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &nb in neigh {
        if nb < 0 { continue; }
        if let Some(p) = positions.get(nb as usize) {
            sum += dist(center, *p);
            n += 1;
        }
    }
    if n == 0 { None } else { Some(sum / n as f32) }
}
/// Dyntopo sampling: a hit with positive edge length sets constant detail
/// to the reciprocal edge length.
pub fn sample_detail_dyntopo(data: &SculptDetailRaycastData) -> Option<f32> {
    if data.hit && data.edge_length > 0.0 { Some(1.0 / data.edge_length) } else { None }
}
fn dist(a: Float3, b: Float3) -> f32 {
    ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt()
}

/// Sample dispatch with the upstream guard conditions.
pub fn sample_detail(mode: SampleDetailModeType, has_region: bool, has_object: bool,
    has_pbvh: bool, base_visible: bool, pbvh_is_bmesh: bool, pbvh_is_mesh: bool,
    raycast: &SculptDetailRaycastData, voxel_size: Option<f32>) -> Option<f32> {
    if !has_region || !has_object || !has_pbvh || !base_visible { return None; }
    match mode {
        SampleDetailModeType::Dyntopo => {
            if !pbvh_is_bmesh { return None; }
            sample_detail_dyntopo(raycast)
        }
        SampleDetailModeType::Voxel => {
            if !pbvh_is_mesh { return None; }
            voxel_size
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum DyntopoDetailingMode {
    Resolution = 0,
    BrushPercent = 1,
    DetailSize = 2,
}

/// Modal detail-size edit state (draw handle/object pointers omitted).
#[derive(Clone, Debug)]
pub struct DyntopoDetailSizeEditCustomData {
    pub mode: DyntopoDetailingMode,
    pub init_mval: [f32; 2],
    pub accurate_mval: [f32; 2],
    pub outline_col: [f32; 4],
    pub accurate_mode: bool,
    pub sample_mode: bool,
    pub init_value: f32,
    pub accurate_value: f32,
    pub current_value: f32,
    pub radius: f32,
    pub brush_radius: f32,
    pub pixel_radius: f32,
    pub min_value: f32,
    pub max_value: f32,
    pub preview_tri: [Float3; 3],
}
impl Default for DyntopoDetailSizeEditCustomData {
    fn default() -> Self {
        Self {
            mode: DyntopoDetailingMode::Resolution,
            init_mval: [0.0; 2], accurate_mval: [0.0; 2],
            outline_col: [1.0, 1.0, 1.0, 1.0],
            accurate_mode: false, sample_mode: false,
            init_value: 0.0, accurate_value: 0.0, current_value: 0.0,
            radius: 0.0, brush_radius: 0.0, pixel_radius: 0.0,
            min_value: 0.0, max_value: 0.0,
            preview_tri: [[0.0; 3]; 3],
        }
    }
}
/// Value bounds per mode (resolution is clamped wide, percents/sizes tight).
pub fn dyntopo_detail_size_bounds(cd: &mut DyntopoDetailSizeEditCustomData) {
    match cd.mode {
        DyntopoDetailingMode::Resolution => { cd.min_value = 1.0; cd.max_value = 1000.0; }
        DyntopoDetailingMode::BrushPercent => { cd.min_value = 0.1; cd.max_value = 100.0; }
        DyntopoDetailingMode::DetailSize => { cd.min_value = 0.001; cd.max_value = 10.0; }
    }
}
/// Sampled surface value converted into the current mode's units, clamped.
pub fn dyntopo_detail_size_sample_from_surface(cd: &mut DyntopoDetailSizeEditCustomData,
                                               sampled_detail_size: f32) {
    let sampled_value = match cd.mode {
        DyntopoDetailingMode::Resolution => {
            if sampled_detail_size > 0.0 { 1.0 / sampled_detail_size } else { cd.current_value }
        }
        DyntopoDetailingMode::BrushPercent => {
            if cd.brush_radius > 0.0 { sampled_detail_size / cd.brush_radius * 100.0 }
            else { cd.current_value }
        }
        DyntopoDetailingMode::DetailSize => sampled_detail_size,
    };
    cd.current_value = sampled_value.clamp(cd.min_value, cd.max_value);
}
/// Mouse-delta update: resolution grows with +x, other modes invert; shift
/// (accurate) uses the slow speed from the accurate anchor.
pub fn dyntopo_detail_size_update_from_mouse_delta(cd: &mut DyntopoDetailSizeEditCustomData,
                                                   mval: [f32; 2], shift: bool) {
    let invert = if cd.mode == DyntopoDetailingMode::Resolution { 1.0 } else { -1.0 };
    if shift {
        if !cd.accurate_mode {
            cd.accurate_mode = true;
            cd.accurate_mval = mval;
            cd.accurate_value = cd.current_value;
        }
        let delta = mval[0] - cd.accurate_mval[0];
        cd.current_value = cd.accurate_value
            + delta * DETAIL_SIZE_DELTA_ACCURATE_SPEED * invert * cd.init_value.max(1.0);
    } else {
        cd.accurate_mode = false;
        let delta = mval[0] - cd.init_mval[0];
        cd.current_value = cd.init_value
            + delta * DETAIL_SIZE_DELTA_SPEED * invert * cd.init_value.max(1.0) / 10.0;
    }
    cd.current_value = cd.current_value.clamp(cd.min_value, cd.max_value);
}
pub fn dyntopo_detail_size_header(cd: &DyntopoDetailSizeEditCustomData) -> String {
    let label = match cd.mode {
        DyntopoDetailingMode::Resolution => "Resolution",
        DyntopoDetailingMode::BrushPercent => "Brush Percent",
        DyntopoDetailingMode::DetailSize => "Detail Size",
    };
    format!("{}: {:.3}  SHIFT: precision mode, CTRL: sample detail size", label, cd.current_value)
}
/// Initial value from sculpt settings per mode.
pub fn dyntopo_detail_size_initial_value(mode: DyntopoDetailingMode, constant_detail: f32,
                                         brush_detail_percent: f32, detail_size: f32) -> f32 {
    match mode {
        DyntopoDetailingMode::Resolution => constant_detail,
        DyntopoDetailingMode::BrushPercent => brush_detail_percent,
        DyntopoDetailingMode::DetailSize => detail_size,
    }
}
/// Mode chosen at invoke from sculpt flags.
pub fn dyntopo_detail_size_mode_from_flags(sculpt_flags: u32) -> DyntopoDetailingMode {
    if sculpt_flags & (SCULPT_DYNTOPO_DETAIL_CONSTANT | SCULPT_DYNTOPO_DETAIL_MANUAL) != 0 {
        DyntopoDetailingMode::Resolution
    } else if sculpt_flags & SCULPT_DYNTOPO_DETAIL_BRUSH != 0 {
        DyntopoDetailingMode::BrushPercent
    } else {
        DyntopoDetailingMode::DetailSize
    }
}
/// Parallel preview lines geometry: `count` lines spaced by detail size
/// across the preview triangle's first edge direction.
pub fn dyntopo_detail_size_parallel_lines(cd: &DyntopoDetailSizeEditCustomData,
                                          detail_size: f32) -> Vec<(Float3, Float3)> {
    if detail_size <= 0.0 { return Vec::new(); }
    let origin = cd.preview_tri[0];
    let edge = sub(cd.preview_tri[1], origin);
    let side = sub(cd.preview_tri[2], origin);
    let edge_len = dist(cd.preview_tri[1], origin);
    let count = ((edge_len / detail_size) as usize).min(512);
    let mut lines = Vec::new();
    for i in 0..=count {
        let t = if edge_len > 0.0 { (i as f32 * detail_size) / edge_len } else { 0.0 };
        if t > 1.0 { break; }
        let a = add(origin, scale(edge, t));
        lines.push((a, add(a, side)));
    }
    lines
}
fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }

/// Operator definitions as data.
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str }
pub fn sculpt_ot_detail_flood_fill() -> OperatorDef {
    OperatorDef { idname: "SCULPT_OT_detail_flood_fill", name: "Detail Flood Fill" }
}
pub fn sculpt_ot_sample_detail_size() -> OperatorDef {
    OperatorDef { idname: "SCULPT_OT_sample_detail_size", name: "Sample Detail Size" }
}
pub fn sculpt_ot_dyntopo_detail_size_edit() -> OperatorDef {
    OperatorDef { idname: "SCULPT_OT_dyntopo_detail_size_edit", name: "Detail Size Edit" }
}

pub mod detail_size {
    use super::RELATIVE_SCALE_FACTOR;
    pub fn constant_to_detail_size(constant_detail: f32, object_scale: f32) -> f32 {
        1.0 / (constant_detail * object_scale)
    }
    pub fn brush_to_detail_size(brush_percent: f32, brush_radius: f32) -> f32 {
        brush_radius * brush_percent / 100.0
    }
    pub fn relative_to_detail_size(relative_detail: f32, brush_radius: f32,
                                   pixel_radius: f32, pixel_size: f32) -> f32 {
        (brush_radius / pixel_radius) * (relative_detail * pixel_size) / RELATIVE_SCALE_FACTOR
    }
    pub fn constant_to_brush_detail(constant_detail: f32, brush_radius: f32,
                                    object_scale: f32) -> f32 {
        100.0 / (constant_detail * brush_radius * object_scale)
    }
    pub fn constant_to_relative_detail(constant_detail: f32, brush_radius: f32,
        pixel_radius: f32, pixel_size: f32, object_scale: f32) -> f32 {
        (pixel_radius / brush_radius) * (RELATIVE_SCALE_FACTOR / pixel_size)
            * (1.0 / (constant_detail * object_scale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn polls() {
        assert!(sculpt_and_constant_or_manual_detail_poll(true, true, SCULPT_DYNTOPO_DETAIL_CONSTANT));
        assert!(!sculpt_and_constant_or_manual_detail_poll(true, true, SCULPT_DYNTOPO_DETAIL_BRUSH));
        assert!(sculpt_and_dynamic_topology_poll(true, true));
        assert!(!sculpt_and_dynamic_topology_poll(true, false));
    }
    #[test]
    fn flood_fill_converges() {
        let r = sculpt_detail_flood_fill_exec(true, 3, 10.0, 1.0, &[0.8, 0.05, 0.01]).unwrap();
        assert!(r.edge_lengths.iter().all(|&e| e <= 0.1 && e >= 0.04));
        assert!(sculpt_detail_flood_fill_exec(false, 3, 10.0, 1.0, &[]).is_none());
        assert!(sculpt_detail_flood_fill_exec(true, 0, 10.0, 1.0, &[]).is_none());
    }
    #[test]
    fn sampling_and_modes() {
        let hit = SculptDetailRaycastData { hit: true, edge_length: 0.02, distance: 1.0 };
        assert_eq!(sample_detail_dyntopo(&hit), Some(50.0));
        assert_eq!(dyntopo_detail_size_mode_from_flags(SCULPT_DYNTOPO_DETAIL_BRUSH),
                   DyntopoDetailingMode::BrushPercent);
        let mut cd = DyntopoDetailSizeEditCustomData {
            mode: DyntopoDetailingMode::Resolution, init_value: 50.0,
            current_value: 50.0, ..Default::default() };
        dyntopo_detail_size_bounds(&mut cd);
        dyntopo_detail_size_update_from_mouse_delta(&mut cd, [10.0, 0.0], false);
        assert!(cd.current_value > 50.0);
    }
    #[test]
    fn conversions_round_trip() {
        let d = detail_size::constant_to_detail_size(50.0, 1.0);
        let pct = detail_size::constant_to_brush_detail(50.0, 0.5, 1.0);
        assert!((detail_size::brush_to_detail_size(pct, 0.5) - d).abs() < 1e-6);
        let rel = detail_size::constant_to_relative_detail(50.0, 0.5, 200.0, 100.0, 1.0);
        assert!((detail_size::relative_to_detail_size(rel, 0.5, 200.0, 100.0) - d).abs() < 1e-6);
    }
}
