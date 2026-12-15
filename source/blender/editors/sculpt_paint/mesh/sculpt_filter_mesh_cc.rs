//! Mesh filter operator (smooth/scale/inflate/sphere/random/relax/...).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_filter_mesh.cc";
pub const ORIGINAL_LINES: u32 = 2714;
pub const STATUS: &str = "written-partial: PBVH node tasks, limit-surface/multires positions, cloth and automasking caches, modal event history and undo replaced by adjacency-list kernels over stand-in positions";
pub type Float3 = [f32; 3];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum MeshFilterType {
    #[default] Smooth = 0, Scale = 1, Inflate = 2, Sphere = 3, Random = 4,
    Relax = 5, RelaxFaceSets = 6, SurfaceSmooth = 7, Sharpen = 8,
    EnhanceDetails = 9, EraseDisplacement = 10,
}
impl MeshFilterType {
    pub fn identifier(self) -> &'static str {
        match self {
            MeshFilterType::Smooth => "SMOOTH", MeshFilterType::Scale => "SCALE",
            MeshFilterType::Inflate => "INFLATE", MeshFilterType::Sphere => "SPHERE",
            MeshFilterType::Random => "RANDOM", MeshFilterType::Relax => "RELAX",
            MeshFilterType::RelaxFaceSets => "RELAX_FACE_SETS",
            MeshFilterType::SurfaceSmooth => "SURFACE_SMOOTH",
            MeshFilterType::Sharpen => "SHARPEN",
            MeshFilterType::EnhanceDetails => "ENHANCE_DETAILS",
            MeshFilterType::EraseDisplacement => "ERASE_DISPLACEMENT",
        }
    }
}
pub const MESH_FILTER_DEFORM_X: i32 = 1 << 0;
pub const MESH_FILTER_DEFORM_Y: i32 = 1 << 1;
pub const MESH_FILTER_DEFORM_Z: i32 = 1 << 2;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum FilterOrientation { #[default] Local = 0, World = 1, View = 2 }
#[derive(Clone, Debug)]
pub struct LocalData {
    pub orig_positions: Vec<Float3>,
    pub orig_normals: Vec<Float3>,
}
#[derive(Clone, Debug)]
pub struct FilterCache {
    pub enabled_axis: [bool; 3],
    pub random_seed: i32,
    pub iteration_count: i32,
    pub orientation: FilterOrientation,
    pub surface_smooth_shape_preservation: f32,
    pub surface_smooth_current_vertex: f32,
    pub sharpen_smooth_ratio: f32,
    pub sharpen_intensify_detail_strength: f32,
    pub sharpen_curvature_smooth_iterations: i32,
    pub limit_surface_co: Vec<Float3>,
    pub start_filter_strength: f32,
    pub has_dragged: bool,
}
impl Default for FilterCache {
    fn default() -> Self {
        Self { enabled_axis: [true; 3], random_seed: 0, iteration_count: 0,
            orientation: FilterOrientation::Local,
            surface_smooth_shape_preservation: 0.5, surface_smooth_current_vertex: 0.5,
            sharpen_smooth_ratio: 0.35, sharpen_intensify_detail_strength: 0.0,
            sharpen_curvature_smooth_iterations: 0, limit_surface_co: Vec::new(),
            start_filter_strength: 1.0, has_dragged: false }
    }
}
pub fn cache_init(start_strength: f32, deform_axis: i32,
    orientation: FilterOrientation) -> FilterCache {
    FilterCache {
        enabled_axis: [deform_axis & MESH_FILTER_DEFORM_X != 0,
            deform_axis & MESH_FILTER_DEFORM_Y != 0,
            deform_axis & MESH_FILTER_DEFORM_Z != 0],
        orientation, start_filter_strength: start_strength,
        ..FilterCache::default()
    }
}
pub fn zero_disabled_axis_components(cache: &FilterCache, vectors: &mut [Float3]) {
    for v in vectors.iter_mut() {
        for axis in 0..3 {
            if !cache.enabled_axis[axis] { v[axis] = 0.0; }
        }
    }
}
/// Filters needing the neighbor map (pmap) upstream.
pub fn sculpt_mesh_filter_needs_pmap(filter: MeshFilterType) -> bool {
    matches!(filter, MeshFilterType::Smooth | MeshFilterType::Relax
        | MeshFilterType::RelaxFaceSets | MeshFilterType::SurfaceSmooth
        | MeshFilterType::Sharpen | MeshFilterType::EnhanceDetails)
}
/// Continuous filters re-apply incrementally during modal drag.
pub fn sculpt_mesh_filter_is_continuous(filter: MeshFilterType) -> bool {
    matches!(filter, MeshFilterType::Smooth | MeshFilterType::SurfaceSmooth
        | MeshFilterType::Sharpen | MeshFilterType::EnhanceDetails)
}
fn avg(positions: &[Float3], neighbors: &[Vec<usize>], i: usize) -> Float3 {
    match neighbors.get(i) {
        Some(ns) if !ns.is_empty() => {
            let mut sum = [0.0f32; 3];
            for &n in ns {
                if let Some(p) = positions.get(n) {
                    for a in 0..3 { sum[a] += p[a]; }
                }
            }
            sum.map(|s| s / ns.len() as f32)
        }
        _ => positions.get(i).copied().unwrap_or([0.0; 3]),
    }
}
fn sub(a: Float3, b: Float3) -> Float3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(v: Float3, s: f32) -> Float3 { v.map(|c| c * s) }
fn centroid(positions: &[Float3]) -> Float3 {
    if positions.is_empty() { return [0.0; 3]; }
    let mut sum = [0.0f32; 3];
    for p in positions { for a in 0..3 { sum[a] += p[a]; } }
    sum.map(|s| s / positions.len() as f32)
}
fn hash01(seed: i32, i: usize, axis: usize) -> f32 {
    let mut h = (seed as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (i as u64).wrapping_mul(0xBF58476D1CE4E5B9)
        ^ (axis as u64).wrapping_mul(0x94D049BB133111EB);
    h ^= h >> 29;
    (h >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
}
/// Translation kernels: each returns per-vert translations for `strength`.
pub struct KernelInput<'a> {
    pub positions: &'a [Float3],
    pub normals: &'a [Float3],
    pub neighbors: &'a [Vec<usize>],
    pub face_sets: &'a [i32],
    pub limit_surface_co: &'a [Float3],
    pub cache: &'a FilterCache,
}
fn translations(filter: MeshFilterType, input: &KernelInput, strength: f32) -> Vec<Float3> {
    let pos = input.positions;
    let center = centroid(pos);
    let mean_radius = if pos.is_empty() { 0.0 } else {
        pos.iter().map(|p| {
            let d = sub(*p, center);
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        }).sum::<f32>() / pos.len() as f32
    };
    (0..pos.len()).map(|i| {
        let neighbor_avg = avg(pos, input.neighbors, i);
        let normal = input.normals.get(i).copied().unwrap_or([0.0; 3]);
        let t = match filter {
            MeshFilterType::Smooth | MeshFilterType::Relax => {
                scale(sub(neighbor_avg, pos[i]), strength)
            }
            MeshFilterType::RelaxFaceSets => {
                // Every 3rd iteration relaxes the whole mesh; otherwise only
                // verts whose neighbors share the face set move fully.
                let same_set = input.neighbors.get(i).map_or(true, |ns| {
                    ns.iter().all(|&n| {
                        input.face_sets.get(n) == input.face_sets.get(i)
                    })
                });
                let factor = if same_set || input.cache.iteration_count % 3 == 2 {
                    strength
                } else { strength * 0.25 };
                scale(sub(neighbor_avg, pos[i]), factor)
            }
            MeshFilterType::Scale => scale(sub(pos[i], center), strength),
            MeshFilterType::Inflate => scale(normal, strength),
            MeshFilterType::Sphere => {
                let d = sub(pos[i], center);
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if len == 0.0 { [0.0; 3] } else {
                    let target = [center[0] + d[0] / len * mean_radius,
                        center[1] + d[1] / len * mean_radius,
                        center[2] + d[2] / len * mean_radius];
                    scale(sub(target, pos[i]), strength)
                }
            }
            MeshFilterType::Random => [
                hash01(input.cache.random_seed, i, 0) * strength,
                hash01(input.cache.random_seed, i, 1) * strength,
                hash01(input.cache.random_seed, i, 2) * strength,
            ],
            MeshFilterType::SurfaceSmooth => {
                // HC-style: blend laplacian displacement with shape preservation.
                let lap = sub(neighbor_avg, pos[i]);
                let preserve = input.cache.surface_smooth_shape_preservation;
                let current = input.cache.surface_smooth_current_vertex;
                scale(lap, strength * (preserve + (1.0 - preserve) * current))
            }
            MeshFilterType::Sharpen => {
                let detail = sub(pos[i], neighbor_avg);
                let ratio = input.cache.sharpen_smooth_ratio;
                let mut t = scale(detail, strength * (1.0 - ratio));
                let intensify = input.cache.sharpen_intensify_detail_strength;
                if intensify > 0.0 {
                    let extra = scale(detail, -intensify);
                    for a in 0..3 { t[a] += extra[a]; }
                }
                t
            }
            MeshFilterType::EnhanceDetails => {
                // Negative-strength smooth direction amplifies detail.
                scale(sub(pos[i], neighbor_avg), strength.abs())
            }
            MeshFilterType::EraseDisplacement => {
                match input.limit_surface_co.get(i) {
                    Some(limit) => scale(sub(*limit, pos[i]), strength),
                    None => [0.0; 3],
                }
            }
        };
        t
    }).collect()
}
macro_rules! calc_kernels {
    ($($name:ident => $filter:expr),* $(,)?) => {$(
        pub fn $name(input: &KernelInput, strength: f32) -> Vec<Float3> {
            translations($filter, input, strength)
        }
    )*};
}
calc_kernels! {
    calc_smooth_filter => MeshFilterType::Smooth,
    calc_inflate_filter => MeshFilterType::Inflate,
    calc_scale_filter => MeshFilterType::Scale,
    calc_sphere_filter => MeshFilterType::Sphere,
    calc_random_filter => MeshFilterType::Random,
    calc_relax_filter => MeshFilterType::Relax,
    calc_relax_face_sets_filter => MeshFilterType::RelaxFaceSets,
    calc_surface_smooth_filter => MeshFilterType::SurfaceSmooth,
    calc_sharpen_filter => MeshFilterType::Sharpen,
    calc_enhance_details_filter => MeshFilterType::EnhanceDetails,
    calc_erase_displacement_filter => MeshFilterType::EraseDisplacement,
}
pub fn mesh_filter_surface_smooth_init(cache: &mut FilterCache,
    shape_preservation: f32, current_vertex: f32) {
    cache.surface_smooth_shape_preservation = shape_preservation;
    cache.surface_smooth_current_vertex = current_vertex;
}
pub fn mesh_filter_sharpen_init(cache: &mut FilterCache, smooth_ratio: f32,
    intensify_detail_strength: f32, curvature_smooth_iterations: i32) {
    cache.sharpen_smooth_ratio = smooth_ratio;
    cache.sharpen_intensify_detail_strength = intensify_detail_strength;
    cache.sharpen_curvature_smooth_iterations = curvature_smooth_iterations;
}
/// Limit-surface positions stand-in: neighbor-averaged positions.
pub fn calc_limit_surface_positions(positions: &[Float3],
    neighbors: &[Vec<usize>]) -> Vec<Float3> {
    (0..positions.len()).map(|i| avg(positions, neighbors, i)).collect()
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext { pub sculpt_mode: bool, pub has_object: bool }
pub fn poll(ctx: &PollContext) -> bool { ctx.sculpt_mode && ctx.has_object }
/// Apply one filter pass in place, honoring mask/hide factors and axes.
pub fn sculpt_mesh_filter_apply(filter: MeshFilterType, cache: &mut FilterCache,
    positions: &mut [Float3], normals: &[Float3], neighbors: &[Vec<usize>],
    face_sets: &[i32], factors: &[f32], strength: f32) {
    let orig_positions = positions.to_vec();
    let limit_surface_co = cache.limit_surface_co.clone();
    let input = KernelInput {
        positions: &orig_positions, normals, neighbors, face_sets,
        limit_surface_co: &limit_surface_co, cache,
    };
    let mut delta = translations(filter, &input, strength);
    zero_disabled_axis_components(cache, &mut delta);
    for (i, p) in positions.iter_mut().enumerate() {
        let factor = factors.get(i).copied().unwrap_or(1.0);
        for a in 0..3 { p[a] += delta[i][a] * factor; }
    }
    cache.iteration_count += 1;
}
pub fn sculpt_mesh_filter_exec(filter: MeshFilterType, deform_axis: i32,
    orientation: FilterOrientation, strength: f32, iteration_count: i32,
    positions: &mut [Float3], normals: &[Float3], neighbors: &[Vec<usize>],
    face_sets: &[i32], factors: &[f32]) -> bool {
    if deform_axis == 0 { return false; }
    let mut cache = cache_init(strength, deform_axis, orientation);
    if filter == MeshFilterType::EraseDisplacement {
        cache.limit_surface_co = calc_limit_surface_positions(positions, neighbors);
    }
    for _ in 0..iteration_count.max(1) {
        sculpt_mesh_filter_apply(filter, &mut cache, positions, normals,
            neighbors, face_sets, factors, strength);
    }
    true
}
/// Modal strength from horizontal drag (UI scale folded into `ui_scale`).
pub fn sculpt_mesh_update_strength(start_strength: f32, drag_len: f32,
    ui_scale: f32) -> f32 {
    start_strength * -drag_len * 0.001 * ui_scale
}
#[derive(Clone, Debug, Default)]
pub struct ModalState {
    pub cache: FilterCache,
    pub orig_positions: Vec<Float3>,
    pub start_mouse: [i32; 2],
    pub active: bool,
}
pub fn sculpt_mesh_filter_start(positions: &[Float3], start_mouse: [i32; 2],
    start_strength: f32) -> ModalState {
    ModalState {
        cache: cache_init(start_strength,
            MESH_FILTER_DEFORM_X | MESH_FILTER_DEFORM_Y | MESH_FILTER_DEFORM_Z,
            FilterOrientation::Local),
        orig_positions: positions.to_vec(), start_mouse, active: true,
    }
}
pub fn sculpt_mesh_filter_confirm(state: &mut ModalState) -> &'static str {
    state.active = false;
    "OPERATOR_FINISHED"
}
pub fn sculpt_mesh_filter_cancel(state: &mut ModalState,
    positions: &mut [Float3]) -> &'static str {
    positions.copy_from_slice(&state.orig_positions);
    state.active = false;
    "OPERATOR_CANCELLED"
}
pub fn sculpt_mesh_filter_end(state: &mut ModalState) { state.active = false; }
/// Status-bar text plan shown during modal filtering.
pub fn sculpt_mesh_update_status_bar(filter: MeshFilterType, strength: f32) -> String {
    format!("{}: {:.3}", filter.identifier(), strength)
}
/// Redo-panel layout plan.
pub fn sculpt_mesh_ui_exec() -> Vec<&'static str> {
    vec!["strength", "iteration_count", "orientation", "deform_axis"]
}
pub fn register_operator_props() -> Vec<(&'static str, f32, (f32, f32))> {
    vec![
        ("area_normal_radius", 0.25, (0.001, 5.0)),
        ("strength", 1.0, (-10.0, 10.0)),
        ("iteration_count", 1.0, (1.0, 10000.0)),
    ]
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub type_items: &'static [(i32, &'static str)],
    pub type_default: MeshFilterType,
    pub deform_axis_default: i32,
    pub orientation_default: FilterOrientation,
    pub surface_smooth_shape_preservation_default: f32,
    pub surface_smooth_current_vertex_default: f32,
    pub sharpen_smooth_ratio_default: f32,
}
pub fn sculpt_ot_mesh_filter() -> OperatorType {
    OperatorType {
        name: "Filter Mesh", idname: "SCULPT_OT_mesh_filter",
        description: "Applies a filter to modify the current mesh",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_GRAB_CURSOR_X",
            "OPTYPE_BLOCKING", "OPTYPE_DEPENDS_ON_CURSOR"],
        type_items: &[(0, "SMOOTH"), (1, "SCALE"), (2, "INFLATE"), (3, "SPHERE"),
            (4, "RANDOM"), (5, "RELAX"), (6, "RELAX_FACE_SETS"),
            (7, "SURFACE_SMOOTH"), (8, "SHARPEN"), (9, "ENHANCE_DETAILS"),
            (10, "ERASE_DISPLACEMENT")],
        type_default: MeshFilterType::Inflate,
        deform_axis_default: MESH_FILTER_DEFORM_X | MESH_FILTER_DEFORM_Y
            | MESH_FILTER_DEFORM_Z,
        orientation_default: FilterOrientation::Local,
        surface_smooth_shape_preservation_default: 0.5,
        surface_smooth_current_vertex_default: 0.5,
        sharpen_smooth_ratio_default: 0.35,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inflate_smooth_and_axis_gate() {
        let nb = vec![vec![1], vec![0]];
        let normals = vec![[0.0, 0.0, 1.0]; 2];
        let mut pos = vec![[0.0; 3], [2.0, 0.0, 0.0]];
        assert!(sculpt_mesh_filter_exec(MeshFilterType::Inflate,
            MESH_FILTER_DEFORM_Z, FilterOrientation::Local, 0.5, 1,
            &mut pos, &normals, &nb, &[], &[]));
        assert_eq!(pos[0], [0.0, 0.0, 0.5]);
        assert!(!sculpt_mesh_filter_exec(MeshFilterType::Smooth, 0,
            FilterOrientation::Local, 1.0, 1, &mut pos, &normals, &nb, &[], &[]));
        assert_eq!(sculpt_ot_mesh_filter().type_default, MeshFilterType::Inflate);
    }
}
