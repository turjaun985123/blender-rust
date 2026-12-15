//! Auto-masking implementation: effective-bit resolution (brush cavity
//! settings win over paint), normal/cavity factor math, per-vertex factor
//! composition for mesh/grids/BMesh (one shared core), boundary propagation
//! masking and cache init. Stand-ins: PBVH/islands/face-sets/occlusion ray
//! -> per-vertex input fields; cavity blur -> neighbor averaging.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_automasking.cc";
pub const ORIGINAL_LINES: u32 = 1747;
pub const STATUS: &str = "written-partial: PBVH/islands/occlusion-ray stand-ins, factor composition and settings resolution faithful";
pub type Float3 = [f32; 3];
pub mod flags {
    pub const TOPOLOGY: u32 = 1 << 0;
    pub const FACE_SETS: u32 = 1 << 1;
    pub const BOUNDARY_EDGES: u32 = 1 << 2;
    pub const BOUNDARY_FACE_SETS: u32 = 1 << 3;
    pub const CAVITY_NORMAL: u32 = 1 << 4;
    pub const CAVITY_INVERTED: u32 = 1 << 5;
    pub const CAVITY_ALL: u32 = (1 << 4) | (1 << 5);
    pub const CAVITY_USE_CURVE: u32 = 1 << 6;
    pub const BRUSH_NORMAL: u32 = 1 << 8;
    pub const VIEW_NORMAL: u32 = 1 << 9;
    pub const VIEW_OCCLUSION: u32 = 1 << 10;
}
use flags::*;
pub fn flag_is_set(bits: u32, f: u32) -> bool { bits & f != 0 }
#[derive(Clone, Debug, Default)]
pub struct AutomaskSettings {
    pub flags: u32,
    pub cavity_factor: f32,
    pub cavity_blur_steps: i32,
    pub start_normal_limit: f32,
    pub start_normal_falloff: f32,
    pub view_normal_limit: f32,
    pub view_normal_falloff: f32,
    pub boundary_edges_propagation_steps: i32,
}
pub fn mode_enabled(paint: &AutomaskSettings, brush: Option<&AutomaskSettings>, mode: u32) -> bool {
    let mut bits = paint.flags;
    if let Some(b) = brush { bits |= b.flags; }
    bits & mode != 0
}
/// Dyntopo strokes disable automasking; occlusion alone does not enable it.
pub fn is_enabled(paint: &AutomaskSettings, brush: Option<&AutomaskSettings>, dyntopo: bool) -> bool {
    if dyntopo && brush.is_some() { return false; }
    [TOPOLOGY, FACE_SETS, BOUNDARY_EDGES, BOUNDARY_FACE_SETS, BRUSH_NORMAL, VIEW_NORMAL, CAVITY_ALL]
        .iter().any(|&m| mode_enabled(paint, brush, m))
}
/// Cavity bits come wholly from brush if it sets them, else from paint.
pub fn calc_effective_bits(paint: &AutomaskSettings, brush: Option<&AutomaskSettings>) -> u32 {
    let Some(brush) = brush else { return paint.flags };
    let mut bits = paint.flags | brush.flags;
    let cavity_src = if brush.flags & CAVITY_ALL != 0 { brush }
        else if paint.flags & CAVITY_ALL != 0 { paint } else { return bits };
    bits &= !(CAVITY_ALL | CAVITY_USE_CURVE | CAVITY_NORMAL);
    bits |= cavity_src.flags & (CAVITY_ALL | CAVITY_USE_CURVE | CAVITY_NORMAL | CAVITY_INVERTED);
    bits
}
fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
/// Smoothstep falloff between angle limits (limits pre-divided by pi upstream
/// for start normal; here radians throughout).
pub fn normal_calc(compare: Float3, normal: Float3, lower: f32, upper: f32) -> f32 {
    let angle = dot(compare, normal).clamp(-1.0, 1.0).acos();
    if angle > lower && angle < upper {
        let mut t = 1.0 - (angle - lower) / (upper - lower);
        t = t * t * (3.0 - 2.0 * t);
        t
    } else if angle > upper { 0.0 } else { 1.0 }
}
pub fn brush_normal_factor(s: &AutomaskSettings, normal: Float3, initial: Float3) -> f32 {
    let falloff = s.start_normal_falloff * std::f32::consts::PI;
    normal_calc(normal, initial, s.start_normal_limit - falloff * 0.5,
                s.start_normal_limit + falloff * 0.5)
}
pub fn view_normal_factor(s: &AutomaskSettings, normal: Float3, view: Float3) -> f32 {
    let falloff = s.view_normal_falloff * std::f32::consts::PI;
    normal_calc(normal, view, s.view_normal_limit, s.view_normal_limit + falloff)
}
/// Raw cavity curvature -> 0..1 factor (x50 scale upstream).
pub fn calc_cavity_factor(s: &AutomaskSettings, factor: f32) -> f32 {
    let sign = factor.signum();
    let f = (factor.abs() * s.cavity_factor * 50.0 * sign * 0.5 + 0.5).clamp(0.0, 1.0);
    if flag_is_set(s.flags, CAVITY_INVERTED) { 1.0 - f } else { f }
}
pub fn process_cavity_factor(s: &AutomaskSettings, factor: f32,
                             curve: Option<&dyn Fn(f32) -> f32>) -> f32 {
    let inverted = flag_is_set(s.flags, CAVITY_INVERTED);
    if flag_is_set(s.flags, CAVITY_ALL) && flag_is_set(s.flags, CAVITY_USE_CURVE) {
        if let Some(curve) = curve {
            let f = curve(factor.clamp(0.0, 1.0));
            return if inverted { 1.0 - f } else { f };
        }
    }
    factor
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FalloffShape { Sphere, Tube }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SculptBrushKind { Grab, Thumb, Rotate, Other }
/// 2D (tube) falloff is unconstrained; grab-like brushes are radius-bound.
pub fn is_constrained_by_radius(shape: FalloffShape, kind: SculptBrushKind) -> bool {
    if shape == FalloffShape::Tube { return false; }
    matches!(kind, SculptBrushKind::Grab | SculptBrushKind::Thumb | SculptBrushKind::Rotate)
}
pub fn boundary_propagation_steps(paint: &AutomaskSettings, brush: Option<&AutomaskSettings>) -> i32 {
    match brush {
        Some(b) if flag_is_set(b.flags, BOUNDARY_EDGES) || flag_is_set(b.flags, BOUNDARY_FACE_SETS) =>
            b.boundary_edges_propagation_steps,
        _ => paint.boundary_edges_propagation_steps,
    }
}
pub fn needs_factors_cache(paint: &AutomaskSettings, brush: Option<&AutomaskSettings>,
                           constrained: bool) -> bool {
    let bits = calc_effective_bits(paint, brush);
    if flag_is_set(bits, TOPOLOGY) && brush.is_some() && constrained { return true; }
    if flag_is_set(bits, BOUNDARY_EDGES) || flag_is_set(bits, BOUNDARY_FACE_SETS) {
        return boundary_propagation_steps(paint, brush) != 1;
    }
    false
}
#[derive(Clone, Debug, Default)]
pub struct VertInput {
    pub island_nr: i32,
    pub has_initial_face_set: bool,
    pub has_unique_face_set: bool,
    pub is_boundary: bool,
    pub normal: Float3,
    pub occluded: bool,
    pub cavity: f32,
}
#[derive(Clone, Debug)]
pub struct FactorContext {
    pub settings: AutomaskSettings,
    pub initial_island_nr: i32,
    pub initial_face_set_none: bool,
    pub ignore_face_set_boundary: bool,
    pub initial_normal: Float3,
    pub view_normal: Float3,
    pub cached_factor: Option<f32>,
}
/// Shared core of mesh/grids/BMesh calc_vert_factors: hard-zero modes first,
/// then multiplicative normal/cavity factors.
pub fn vert_factor(ctx: &FactorContext, v: &VertInput, mut factor: f32) -> f32 {
    let s = &ctx.settings;
    if let Some(cached) = ctx.cached_factor { factor *= cached; }
    if flag_is_set(s.flags, VIEW_OCCLUSION) && flag_is_set(s.flags, VIEW_NORMAL) && v.occluded {
        return 0.0;
    }
    if flag_is_set(s.flags, TOPOLOGY) && v.island_nr != ctx.initial_island_nr { return 0.0; }
    if flag_is_set(s.flags, FACE_SETS) && !ctx.initial_face_set_none && !v.has_initial_face_set {
        return 0.0;
    }
    if flag_is_set(s.flags, BOUNDARY_EDGES) && v.is_boundary { return 0.0; }
    if flag_is_set(s.flags, BOUNDARY_FACE_SETS)
        && !ctx.ignore_face_set_boundary && !v.has_unique_face_set { return 0.0; }
    if flag_is_set(s.flags, BRUSH_NORMAL) {
        factor *= brush_normal_factor(s, v.normal, ctx.initial_normal);
    }
    if flag_is_set(s.flags, VIEW_NORMAL) {
        factor *= view_normal_factor(s, v.normal, ctx.view_normal);
    }
    if flag_is_set(s.flags, CAVITY_ALL) {
        factor *= process_cavity_factor(s, v.cavity, None);
    }
    factor
}
pub fn calc_vert_factors(ctx: &FactorContext, verts: &[VertInput], factors: &mut [f32]) {
    for (v, f) in verts.iter().zip(factors.iter_mut()) { *f = vert_factor(ctx, v, *f); }
}
/// Face factors interpolate the corner vert factors (face-set brush only).
pub fn calc_interpolated_face_factors(vert_factors: &[f32], faces: &[Vec<i32>]) -> Vec<f32> {
    faces.iter().map(|face| {
        if face.is_empty() { return 0.0; }
        face.iter().map(|&v| vert_factors.get(v as usize).copied().unwrap_or(0.0)).sum::<f32>()
            / face.len() as f32
    }).collect()
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoundaryAutomaskMode { Edges, FaceSets }
/// Boundary masking: verts within `steps` topology steps of a boundary vert
/// (or face-set boundary) are masked out; propagation is BFS over adjacency.
/// EDGE_DISTANCE_INF = -1 upstream.
pub fn init_boundary_masking(adjacency: &[Vec<i32>], is_boundary: &[bool], steps: i32,
                             factors: &mut [f32]) {
    let mut dist = vec![-1i32; adjacency.len()];
    let mut frontier: Vec<usize> = Vec::new();
    for (i, &b) in is_boundary.iter().enumerate() {
        if b && i < dist.len() { dist[i] = 0; frontier.push(i); }
    }
    let mut d = 0;
    while d < steps && !frontier.is_empty() {
        let mut next = Vec::new();
        for &v in &frontier {
            for &n in &adjacency[v] {
                let n = n as usize;
                if n < dist.len() && dist[n] == -1 { dist[n] = d + 1; next.push(n); }
            }
        }
        frontier = next;
        d += 1;
    }
    for (i, f) in factors.iter_mut().enumerate() {
        if dist.get(i).copied().unwrap_or(-1) >= 0 && dist[i] <= steps { *f = 0.0; }
    }
}
/// Cavity blur: repeated neighbor averaging of accumulated curvature.
pub fn blur_cavity(values: &mut [f32], adjacency: &[Vec<i32>], blur_steps: i32) {
    for _ in 0..blur_steps.max(0) {
        let prev = values.to_vec();
        for (i, v) in values.iter_mut().enumerate() {
            let ns = adjacency.get(i).map(|a| a.as_slice()).unwrap_or(&[]);
            if ns.is_empty() { continue; }
            let sum: f32 = ns.iter().map(|&n| prev.get(n as usize).copied().unwrap_or(0.0)).sum();
            *v = (prev[i] + sum) / (ns.len() as f32 + 1.0);
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct CacheInit {
    pub settings: AutomaskSettings,
    pub initial_face_set: i32,
    pub occlusion_len: usize,
    pub cavity_len: usize,
    pub factor_initial: Option<f32>,
}
/// Settings resolution: per-mode brush values win when the brush enables
/// that mode, otherwise paint values; None when automasking is disabled.
pub fn cache_init(paint: &AutomaskSettings, brush: Option<&AutomaskSettings>, dyntopo: bool,
                  verts_num: usize, active_face_set: i32, constrained_topology: bool,
                  needs_cache: bool) -> Option<CacheInit> {
    if !is_enabled(paint, brush, dyntopo) { return None; }
    let pick = |mode: u32| -> &AutomaskSettings {
        match brush { Some(b) if flag_is_set(b.flags, mode) => b, _ => paint }
    };
    let view = pick(VIEW_NORMAL);
    let start = pick(BRUSH_NORMAL);
    let cavity = pick(CAVITY_ALL);
    let settings = AutomaskSettings {
        flags: calc_effective_bits(paint, brush),
        cavity_factor: cavity.cavity_factor,
        cavity_blur_steps: cavity.cavity_blur_steps,
        start_normal_limit: start.start_normal_limit,
        start_normal_falloff: start.start_normal_falloff,
        view_normal_limit: view.view_normal_limit,
        view_normal_falloff: view.view_normal_falloff,
        boundary_edges_propagation_steps: boundary_propagation_steps(paint, brush),
    };
    let mode = settings.flags;
    Some(CacheInit {
        occlusion_len: if flag_is_set(mode, VIEW_OCCLUSION) && flag_is_set(mode, VIEW_NORMAL) {
            verts_num } else { 0 },
        cavity_len: if flag_is_set(mode, CAVITY_ALL) { verts_num } else { 0 },
        factor_initial: if needs_cache {
            Some(if constrained_topology { 0.0 } else { 1.0 })
        } else { None },
        settings,
        initial_face_set: active_face_set,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn effective_bits_and_factors() {
        let paint = AutomaskSettings { flags: CAVITY_NORMAL | TOPOLOGY, cavity_factor: 1.0, ..Default::default() };
        let brush = AutomaskSettings { flags: CAVITY_INVERTED, cavity_factor: 2.0, ..Default::default() };
        let bits = calc_effective_bits(&paint, Some(&brush));
        assert!(flag_is_set(bits, TOPOLOGY) && flag_is_set(bits, CAVITY_INVERTED));
        assert!(!flag_is_set(bits, CAVITY_NORMAL));
        assert_eq!(normal_calc([0.0,0.0,1.0], [0.0,0.0,1.0], 0.1, 0.5), 1.0);
        assert_eq!(normal_calc([0.0,0.0,-1.0], [0.0,0.0,1.0], 0.1, 0.5), 0.0);
        let mut factors = vec![1.0; 4];
        init_boundary_masking(&[vec![1], vec![0,2], vec![1,3], vec![2]],
                              &[true,false,false,false], 1, &mut factors);
        assert_eq!(factors, vec![0.0, 0.0, 1.0, 1.0]);
    }
}
