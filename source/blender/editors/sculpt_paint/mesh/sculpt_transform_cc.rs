//! Sculpt transform (all-vertices + radius elastic) and set-pivot operator.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_transform.cc";
pub const ORIGINAL_LINES: u32 = 1059;
pub const STATUS: &str = "written-partial: PBVH node iteration, kelvinlet solver, symmetry flip helpers, depsgraph/notifiers";

pub const PAINT_SYMM_AREAS: usize = 8;
pub const TRANSFORM_MIRROR_MAX_DISTANCE_EPS: f32 = 0.00002;
pub type Float3 = [f32; 3];
pub type Float4x4 = [[f32; 4]; 4];
pub const IDENTITY_4X4: Float4x4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                                    [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpStatus { #[default] Finished, Cancelled }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PbvhType { #[default] Mesh, Grids, BMesh }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransformMode { #[default] AllVertices, RadiusElastic }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransformDisplacementMode { #[default] Original, Incremental }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PivotState { pub pos: Float3, pub rot: [f32; 4], pub scale: Float3,
    pub init_pos: Float3, pub init_rot: [f32; 4], pub init_scale: Float3,
    pub prev_pos: Float3, pub prev_rot: [f32; 4], pub prev_scale: Float3 }
impl Default for PivotState {
    fn default() -> Self { Self { pos: [0.0;3], rot: [1.0,0.0,0.0,0.0], scale: [1.0;3],
        init_pos: [0.0;3], init_rot: [1.0,0.0,0.0,0.0], init_scale: [1.0;3],
        prev_pos: [0.0;3], prev_rot: [1.0,0.0,0.0,0.0], prev_scale: [1.0;3] } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformSession { pub pivot: PivotState, pub pivot_only: bool,
    pub undo_begun: bool, pub displacement_mode: TransformDisplacementMode,
    pub filter_cache_radius: f32, pub filter_cache_strength: f32 }
/// Pivot-only transforms don't push undo steps; elastic mode is incremental.
pub fn init_transform(session: &mut TransformSession, mode: TransformMode,
                      undo_name: &str) -> Option<String> {
    session.pivot.init_pos = session.pivot.pos;
    session.pivot.init_rot = session.pivot.rot;
    session.pivot.init_scale = session.pivot.scale;
    session.pivot.prev_pos = session.pivot.pos;
    session.pivot.prev_rot = session.pivot.rot;
    session.pivot.prev_scale = session.pivot.scale;
    if session.pivot_only { return None; }
    session.undo_begun = true;
    session.filter_cache_radius = 5.0;
    session.filter_cache_strength = 1.0;
    session.displacement_mode = match mode {
        TransformMode::RadiusElastic => TransformDisplacementMode::Incremental,
        TransformMode::AllVertices => TransformDisplacementMode::Original,
    };
    Some(undo_name.to_string())
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PivotChangePlan { pub stroke_location: Float3, pub redraw: bool,
    pub select_notified: bool }
pub fn finish_pivot_change(pivot_pos: Float3) -> PivotChangePlan {
    PivotChangePlan { stroke_location: pivot_pos, redraw: true, select_notified: true }
}
fn quat_mul(a: [f32;4], b: [f32;4]) -> [f32;4] {
    [a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3], a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
     a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1], a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]]
}
fn quat_normalize(q: [f32;4]) -> [f32;4] {
    let l = (q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
    if l > 0.0 { [q[0]/l, q[1]/l, q[2]/l, q[3]/l] } else { [1.0,0.0,0.0,0.0] }
}
pub fn quat_to_mat4(q: [f32;4]) -> Float4x4 {
    let [w,x,y,z] = quat_normalize(q);
    [[1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w), 2.0*(x*z+y*w), 0.0],
     [2.0*(x*y+z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w), 0.0],
     [2.0*(x*z-y*w), 2.0*(y*z+x*w), 1.0-2.0*(x*x+y*y), 0.0],
     [0.0,0.0,0.0,1.0]]
}
pub fn mat_mul(a: Float4x4, b: Float4x4) -> Float4x4 {
    let mut out = [[0.0f32;4];4];
    for i in 0..4 { for j in 0..4 {
        out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
    } }
    out
}
pub fn transform_point(m: Float4x4, p: Float3) -> Float3 {
    [m[0][0]*p[0]+m[0][1]*p[1]+m[0][2]*p[2]+m[0][3],
     m[1][0]*p[0]+m[1][1]*p[1]+m[1][2]*p[2]+m[1][3],
     m[2][0]*p[0]+m[2][1]*p[1]+m[2][2]*p[2]+m[2][3]]
}
fn translation_mat(t: Float3) -> Float4x4 {
    [[1.0,0.0,0.0,t[0]],[0.0,1.0,0.0,t[1]],[0.0,0.0,1.0,t[2]],[0.0,0.0,0.0,1.0]]
}
fn scale_mat(s: Float3) -> Float4x4 {
    [[s[0],0.0,0.0,0.0],[0.0,s[1],0.0,0.0],[0.0,0.0,s[2],0.0],[0.0,0.0,0.0,1.0]]
}
/// Symmetry area index from sign bits (x=1, y=2, z=4).
pub fn get_vertex_symm_area(pos: Float3) -> usize {
    (pos[0] < 0.0) as usize | ((pos[1] < 0.0) as usize) << 1
        | ((pos[2] < 0.0) as usize) << 2
}
/// Flip a vector into a symmetry area for the enabled symmetry axes.
pub fn flip_v3_by_symm_area(v: Float3, symm: [bool; 3], area: usize,
                            _pivot: Float3) -> Float3 {
    let mut out = v;
    for a in 0..3 {
        if symm[a] && (area >> a) & 1 == 1 { out[a] = -out[a]; }
    }
    out
}
pub fn flip_quat_by_symm_area(q: [f32;4], symm: [bool; 3], area: usize) -> [f32;4] {
    let mut out = q;
    // Mirroring across an odd number of planes flips the rotation sense.
    let flips = (0..3).filter(|&a| symm[a] && (area >> a) & 1 == 1).count();
    if flips % 2 == 1 { out[1] = -out[1]; out[2] = -out[2]; out[3] = -out[3]; }
    out
}
/// One transform matrix per symmetry area:
/// pivot * (rotation * translation * scale) * pivot^-1.
pub fn transform_matrices_init(pivot: &PivotState, symm: [bool; 3],
    mode: TransformDisplacementMode) -> [Float4x4; PAINT_SYMM_AREAS] {
    let (start_pos, start_rot, start_scale) = match mode {
        TransformDisplacementMode::Original =>
            (pivot.init_pos, pivot.init_rot, pivot.init_scale),
        TransformDisplacementMode::Incremental =>
            (pivot.prev_pos, pivot.prev_rot, pivot.prev_scale),
    };
    let mut mats = [IDENTITY_4X4; PAINT_SYMM_AREAS];
    for (area, mat) in mats.iter_mut().enumerate() {
        let d_t = flip_v3_by_symm_area(
            [pivot.pos[0]-start_pos[0], pivot.pos[1]-start_pos[1],
             pivot.pos[2]-start_pos[2]], symm, area, pivot.init_pos);
        let start_inv = [start_rot[0], -start_rot[1], -start_rot[2], -start_rot[3]];
        let d_r = flip_quat_by_symm_area(
            quat_normalize(quat_mul(pivot.rot, start_inv)), symm, area);
        let d_s = [pivot.scale[0]-start_scale[0]+1.0,
                   pivot.scale[1]-start_scale[1]+1.0,
                   pivot.scale[2]-start_scale[2]+1.0];
        let final_pivot = flip_v3_by_symm_area(pivot.pos, symm, area, start_pos);
        let pivot_mat = translation_mat(final_pivot);
        let pivot_imat = translation_mat([-final_pivot[0], -final_pivot[1], -final_pivot[2]]);
        let transform = mat_mul(mat_mul(quat_to_mat4(d_r), translation_mat(d_t)),
                                scale_mat(d_s));
        *mat = mat_mul(pivot_mat, mat_mul(transform, pivot_imat));
    }
    mats
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransformLocalData { pub factors: Vec<f32>, pub translations: Vec<Float3> }
pub fn calc_symm_area_transform_translations(positions: &[Float3],
    mats: &[Float4x4; PAINT_SYMM_AREAS], translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        let Some(&pos) = positions.get(i) else { continue };
        let transformed = transform_point(mats[get_vertex_symm_area(pos)], pos);
        *t = [transformed[0]-pos[0], transformed[1]-pos[1], transformed[2]-pos[2]];
    }
}
/// Zero translation components for verts on an enabled mirror plane.
pub fn filter_translations_with_symmetry(positions: &[Float3], symm: [bool; 3],
                                         translations: &mut [Float3]) {
    if !symm.iter().any(|s| *s) { return; }
    for (i, t) in translations.iter_mut().enumerate() {
        let Some(&pos) = positions.get(i) else { continue };
        for a in 0..3 {
            if symm[a] && pos[a].abs() < TRANSFORM_MIRROR_MAX_DISTANCE_EPS { t[a] = 0.0; }
        }
    }
}
/// Shared mesh/grids/bmesh node transform over gathered original positions.
pub fn transform_node(orig_positions: &[Float3], factors: &[f32],
    mats: &[Float4x4; PAINT_SYMM_AREAS], symm: [bool; 3],
    translations: &mut [Float3], tls: &mut TransformLocalData) {
    tls.factors = factors.to_vec();
    tls.translations = vec![[0.0;3]; orig_positions.len()];
    calc_symm_area_transform_translations(orig_positions, mats, &mut tls.translations);
    for (i, t) in tls.translations.iter_mut().enumerate() {
        let f = tls.factors.get(i).copied().unwrap_or(0.0);
        for a in 0..3 { t[a] *= f; }
    }
    filter_translations_with_symmetry(orig_positions, symm, &mut tls.translations);
    translations.copy_from_slice(&tls.translations[..translations.len().min(tls.translations.len())]);
}
pub fn transform_node_mesh(orig: &[Float3], factors: &[f32],
    mats: &[Float4x4; PAINT_SYMM_AREAS], symm: [bool; 3],
    translations: &mut [Float3], tls: &mut TransformLocalData) {
    transform_node(orig, factors, mats, symm, translations, tls);
}
pub fn transform_node_grids(orig: &[Float3], factors: &[f32],
    mats: &[Float4x4; PAINT_SYMM_AREAS], symm: [bool; 3],
    translations: &mut [Float3], tls: &mut TransformLocalData) {
    transform_node(orig, factors, mats, symm, translations, tls);
}
pub fn transform_node_bmesh(orig: &[Float3], factors: &[f32],
    mats: &[Float4x4; PAINT_SYMM_AREAS], symm: [bool; 3],
    translations: &mut [Float3], tls: &mut TransformLocalData) {
    transform_node(orig, factors, mats, symm, translations, tls);
}
pub fn sculpt_transform_all_vertices(session: &TransformSession, kind: PbvhType,
    symm: [bool; 3], orig_positions: &[Float3], factors: &[f32],
    positions: &mut [Float3]) {
    let mats = transform_matrices_init(&session.pivot, symm, session.displacement_mode);
    let mut translations = vec![[0.0;3]; orig_positions.len()];
    let mut tls = TransformLocalData::default();
    match kind {
        PbvhType::Mesh => transform_node_mesh(orig_positions, factors, &mats, symm,
                                              &mut translations, &mut tls),
        PbvhType::Grids => transform_node_grids(orig_positions, factors, &mats, symm,
                                                &mut translations, &mut tls),
        PbvhType::BMesh => transform_node_bmesh(orig_positions, factors, &mats, symm,
                                                &mut translations, &mut tls),
    }
    for (i, p) in positions.iter_mut().enumerate() {
        let orig = orig_positions.get(i).copied().unwrap_or(*p);
        let t = translations.get(i).copied().unwrap_or([0.0;3]);
        *p = [orig[0]+t[0], orig[1]+t[1], orig[2]+t[2]];
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KelvinletParams { pub radius: f32, pub force: f32,
    pub shear_modulus: f32, pub poisson_ratio: f32 }
impl KelvinletParams {
    pub fn new(radius: f32) -> Self {
        // Elastic-deform triscale grab defaults.
        Self { radius, force: 1.0, shear_modulus: 1.0, poisson_ratio: 0.4 }
    }
}
/// Triscale-grab style falloff: full at the pivot, decaying with distance.
pub fn kelvinlet_grab_falloff(params: &KelvinletParams, pos: Float3, pivot: Float3) -> f32 {
    let d = ((pos[0]-pivot[0]).powi(2) + (pos[1]-pivot[1]).powi(2)
        + (pos[2]-pivot[2]).powi(2)).sqrt();
    let r = params.radius.max(1e-6);
    let x = d / r;
    params.force / (1.0 + x * x).powf(1.5)
}
pub fn elastic_transform_node(positions: &[Float3], factors: &[f32],
    params: &KelvinletParams, mat: Float4x4, pivot: Float3,
    translations: &mut [Float3], tls: &mut TransformLocalData) {
    // Hide/mask factors are scaled by 20 upstream before clamping effect.
    tls.factors = factors.iter().map(|f| f * 20.0).collect();
    for (i, t) in translations.iter_mut().enumerate() {
        let Some(&pos) = positions.get(i) else { continue };
        let transformed = transform_point(mat, pos);
        let mut delta = [transformed[0]-pos[0], transformed[1]-pos[1],
                         transformed[2]-pos[2]];
        let falloff = kelvinlet_grab_falloff(params, pos, pivot);
        let f = tls.factors.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        for a in 0..3 { delta[a] *= falloff * f; }
        *t = delta;
    }
}
pub fn transform_radius_elastic(session: &TransformSession, kind: PbvhType,
    symm: [bool; 3], transform_radius: f32, positions: &mut [Float3],
    factors: &[f32]) {
    debug_assert_eq!(session.displacement_mode, TransformDisplacementMode::Incremental);
    let mats = transform_matrices_init(&session.pivot, symm, session.displacement_mode);
    let params = KelvinletParams::new(transform_radius);
    // One pass per valid symmetry iteration; identity pass shown, mirrored
    // passes flip the pivot the same way.
    let mut passes: Vec<Float3> = vec![session.pivot.pos];
    for a in 0..3 {
        if symm[a] {
            let mut flipped = session.pivot.pos;
            flipped[a] = -flipped[a];
            passes.push(flipped);
        }
    }
    let orig = positions.to_vec();
    let mut total = vec![[0.0f32;3]; positions.len()];
    let mut tls = TransformLocalData::default();
    for pivot in passes {
        let mat = mats[get_vertex_symm_area(pivot)];
        let mut translations = vec![[0.0;3]; orig.len()];
        elastic_transform_node(&orig, factors, &params, mat, pivot,
                               &mut translations, &mut tls);
        for (i, t) in total.iter_mut().enumerate() {
            for a in 0..3 { t[a] += translations[i][a]; }
        }
        let _ = kind;
    }
    for (i, p) in positions.iter_mut().enumerate() {
        for a in 0..3 { p[a] = orig[i][a] + total[i][a]; }
    }
}
pub fn update_modal_transform(session: &mut TransformSession, mode: TransformMode,
    kind: PbvhType, symm: [bool; 3], orig_positions: &[Float3], factors: &[f32],
    positions: &mut [Float3], locked_size: bool, unprojected_radius: f32,
    object_space_radius: f32) {
    if !session.pivot_only {
        match mode {
            TransformMode::AllVertices => sculpt_transform_all_vertices(
                session, kind, symm, orig_positions, factors, positions),
            TransformMode::RadiusElastic => {
                let radius = if locked_size { unprojected_radius }
                             else { object_space_radius };
                transform_radius_elastic(session, kind, symm, radius, positions, factors);
            }
        }
    }
    session.pivot.prev_pos = session.pivot.pos;
    session.pivot.prev_rot = session.pivot.rot;
    session.pivot.prev_scale = session.pivot.scale;
}
/// Cancel restores positions from the undo step (both modes).
pub fn cancel_modal_transform(orig_positions: &[Float3], positions: &mut [Float3]) {
    for (i, p) in positions.iter_mut().enumerate() {
        if let Some(o) = orig_positions.get(i) { *p = *o; }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EndTransformPlan { #[default] PushUndoEnd, PivotOnly }
pub fn end_transform(pivot_only: bool) -> EndTransformPlan {
    if pivot_only { EndTransformPlan::PivotOnly } else { EndTransformPlan::PushUndoEnd }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum PivotPositionMode { Origin = 0, #[default] Unmasked = 1,
    MaskBorder = 2, ActiveVert = 3, CursorSurface = 4 }
pub const PIVOT_POSITION_TYPES: &[(i32, &str, &str, &str)] = &[
    (0,"ORIGIN","Origin","Sets the pivot to the origin of the sculpt"),
    (1,"UNMASKED","Unmasked","Sets the pivot position to the average position of the unmasked vertices"),
    (2,"BORDER","Mask Border","Sets the pivot position to the center of the border of the mask"),
    (3,"ACTIVE","Active Vertex","Sets the pivot position to the active vertex position"),
    (4,"SURFACE","Surface","Sets the pivot position to the surface under the cursor")];
pub fn set_pivot_depends_on_cursor(mode: Option<PivotPositionMode>) -> bool {
    match mode {
        None => true,
        Some(m) => matches!(m, PivotPositionMode::CursorSurface
                             | PivotPositionMode::ActiveVert),
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AveragePositionAccumulation { pub position: [f64; 3], pub weight_total: f64 }
pub fn combine_average_position_accumulation(a: AveragePositionAccumulation,
    b: AveragePositionAccumulation) -> AveragePositionAccumulation {
    AveragePositionAccumulation {
        position: [a.position[0]+b.position[0], a.position[1]+b.position[1],
                   a.position[2]+b.position[2]],
        weight_total: a.weight_total + b.weight_total }
}
pub fn accumulate_weighted_average_position(positions: &[Float3], factors: &[f32],
    total: &mut AveragePositionAccumulation) {
    for (i, p) in positions.iter().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0) as f64;
        for a in 0..3 { total.position[a] += p[a] as f64 * f; }
        total.weight_total += f;
    }
}
fn safe_divide(total: &AveragePositionAccumulation) -> Float3 {
    if total.weight_total == 0.0 { [0.0; 3] } else {
        [(total.position[0]/total.weight_total) as f32,
         (total.position[1]/total.weight_total) as f32,
         (total.position[2]/total.weight_total) as f32]
    }
}
/// Zero factors outside the symmetry area containing the pivot.
pub fn filter_verts_outside_symmetry_area(positions: &[Float3], pivot: Float3,
    symm: [bool; 3], factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        let Some(&pos) = positions.get(i) else { continue };
        for a in 0..3 {
            if symm[a] && (pos[a] < 0.0) != (pivot[a] < 0.0) { *f = 0.0; }
        }
    }
}
pub fn average_unmasked_position(positions: &[Float3], hide_mask_factors: &[f32],
                                 pivot: Float3, symm: [bool; 3]) -> Float3 {
    let mut factors = hide_mask_factors.to_vec();
    filter_verts_outside_symmetry_area(positions, pivot, symm, &mut factors);
    let mut total = AveragePositionAccumulation::default();
    accumulate_weighted_average_position(positions, &factors, &mut total);
    safe_divide(&total)
}
pub fn mask_border_weight_calc(masks: &[f32], factors: &mut [f32]) {
    const THRESHOLD: f32 = 0.2;
    for (i, f) in factors.iter_mut().enumerate() {
        if (masks.get(i).copied().unwrap_or(0.0) - 0.5).abs() > THRESHOLD { *f = 0.0; }
    }
}
pub fn average_mask_border_position(positions: &[Float3], masks: &[f32],
    hide_factors: &[f32], pivot: Float3, symm: [bool; 3]) -> Float3 {
    let mut factors = hide_factors.to_vec();
    mask_border_weight_calc(masks, &mut factors);
    filter_verts_outside_symmetry_area(positions, pivot, symm, &mut factors);
    let mut total = AveragePositionAccumulation::default();
    accumulate_weighted_average_position(positions, &factors, &mut total);
    safe_divide(&total)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetPivotProps { pub mode: PivotPositionMode, pub mouse_x: f32, pub mouse_y: f32 }
impl Default for SetPivotProps {
    fn default() -> Self { Self { mode: PivotPositionMode::Unmasked,
                                 mouse_x: 0.0, mouse_y: 0.0 } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool,
    pub poll: &'static str }
pub const OPERATOR: OperatorDef = OperatorDef {
    idname: "SCULPT_OT_set_pivot_position", name: "Set Pivot Position",
    description: "Sets the sculpt transform pivot position",
    register: true, undo: true, poll: "sculpt_mode_poll_view3d" };
#[allow(clippy::too_many_arguments)]
pub fn set_pivot_position_exec(visible: bool, props: SetPivotProps,
    positions: &[Float3], hide_mask_factors: &[f32], masks: &[f32],
    hide_factors: &[f32], current_pivot: Float3, symm: [bool; 3],
    active_vert_pos: Option<Float3>, surface_pos: Option<Float3>,
    pivot_pos: &mut Float3) -> OpStatus {
    if !visible { return OpStatus::Cancelled; }
    match props.mode {
        PivotPositionMode::Origin => *pivot_pos = [0.0; 3],
        PivotPositionMode::Unmasked => *pivot_pos = average_unmasked_position(
            positions, hide_mask_factors, current_pivot, symm),
        PivotPositionMode::MaskBorder => *pivot_pos = average_mask_border_position(
            positions, masks, hide_factors, current_pivot, symm),
        PivotPositionMode::ActiveVert => {
            if let Some(p) = active_vert_pos { *pivot_pos = p; }
        }
        PivotPositionMode::CursorSurface => {
            if let Some(p) = surface_pos { *pivot_pos = p; }
        }
    }
    OpStatus::Finished
}
pub fn set_pivot_position_invoke(props: &mut SetPivotProps, mval: [i32; 2]) {
    props.mouse_x = mval[0] as f32;
    props.mouse_y = mval[1] as f32;
}
pub fn set_pivot_position_poll_property(identifier: &str, mode: PivotPositionMode) -> bool {
    if identifier.starts_with("mouse_") {
        matches!(mode, PivotPositionMode::CursorSurface | PivotPositionMode::ActiveVert)
    } else { true }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn matrices_and_mirror_filter() {
        let mut pivot = PivotState::default();
        pivot.pos = [1.0,0.0,0.0];
        let mats = transform_matrices_init(&pivot, [false;3],
                                           TransformDisplacementMode::Original);
        assert_eq!(transform_point(mats[0], [0.0;3]), [1.0,0.0,0.0]);
        let mut tr = [[1.0,2.0,3.0]];
        filter_translations_with_symmetry(&[[0.0,1.0,1.0]], [true,false,false], &mut tr);
        assert_eq!(tr, [[0.0,2.0,3.0]]);
        assert_eq!(TRANSFORM_MIRROR_MAX_DISTANCE_EPS, 0.00002);
    }
    #[test] fn pivot_modes() {
        assert_eq!(PIVOT_POSITION_TYPES.len(), 5);
        assert!(set_pivot_depends_on_cursor(None));
        assert!(!set_pivot_depends_on_cursor(Some(PivotPositionMode::Origin)));
        let pos = [[0.0;3],[2.0,0.0,0.0]];
        assert_eq!(average_unmasked_position(&pos,&[1.0,1.0],[0.0;3],[false;3]),
                   [1.0,0.0,0.0]);
        // Only the mask-border vert (mask 0.5) counts.
        assert_eq!(average_mask_border_position(&pos,&[0.0,0.5],&[1.0,1.0],
                                                [0.0;3],[false;3]), [2.0,0.0,0.0]);
        let mut session = TransformSession { pivot_only: true, ..Default::default() };
        assert!(init_transform(&mut session, TransformMode::AllVertices, "x").is_none());
    }
}
