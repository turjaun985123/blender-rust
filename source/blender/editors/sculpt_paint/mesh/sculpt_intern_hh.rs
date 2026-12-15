//! Internal sculpt declarations: stroke cache, polls, symmetry, orig data.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_intern.hh";
pub const ORIGINAL_LINES: u32 = 1015;
pub const STATUS: &str = "written-partial: BVH raycast, PBVH node queries, BMesh/SubdivCCG neighbor gathering, texture sampling and undo-node storage replaced by stand-in data and plans";
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Float4x4 = [[f32; 4]; 4];
pub const IDENTITY4: Float4x4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub const FACE_SET_NONE_ID: i32 = 0;
pub const SCULPT_RAKE_BRUSH_FACTOR: f32 = 0.25;
pub const PLANE_BRUSH_MAX_ROLLING_AVERAGE_NUM: i32 = 20;
pub const FAKE_NEIGHBOR_NONE: i32 = -1;
pub const PAINT_SYMM_AREAS: usize = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum UpdateType {
    #[default] Position = 0, Mask = 1, Visibility = 2, Color = 3, FaceSet = 4,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum TransformDisplacementMode { #[default] Original = 0, Incremental = 1 }
#[derive(Clone, Debug, Default)]
pub struct ShapeKeyData {
    pub active_key_data: Vec<Float3>,
    pub basis_key_active: bool,
    pub dependent_keys: Vec<Vec<Float3>>,
}
impl ShapeKeyData {
    pub fn from_object(active_key: Option<Vec<Float3>>, basis_key_active: bool,
        dependent_keys: Vec<Vec<Float3>>) -> Option<Self> {
        active_key.map(|data| Self {
            active_key_data: data, basis_key_active, dependent_keys,
        })
    }
}
/// Deform original positions from evaluated-space translations.
#[derive(Clone, Debug, Default)]
pub struct PositionDeformData {
    pub eval_positions: Vec<Float3>,
    pub orig_positions: Vec<Float3>,
}
impl PositionDeformData {
    pub fn deform(&self, translations: &[Float3], verts: &[i32],
        orig_out: &mut [Float3]) {
        for (i, &v) in verts.iter().enumerate() {
            if v >= 0 && (v as usize) < orig_out.len() {
                let base = self.orig_positions.get(v as usize).copied().unwrap_or([0.0; 3]);
                let t = translations.get(i).copied().unwrap_or([0.0; 3]);
                orig_out[v as usize] = [base[0] + t[0], base[1] + t[1], base[2] + t[2]];
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SculptRakeData {
    pub follow_dist: f32,
    pub follow_co: Float3,
    pub angle: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ProjectBrushTarget {
    pub has_tree: bool,
    pub active_to_target_matrix: Float4x4,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct StrokeToggleSettings {
    pub invert: bool,
    pub alt_smooth: bool,
    pub alt_mask: bool,
    pub has_original_brush: bool,
    pub original_brush_mask_tool: i32,
    pub original_brush_size: i32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MirrorModifierClip {
    pub flag: u8,
    pub tolerance: Float3,
    pub mat: Float4x4,
    pub mat_inv: Float4x4,
}
/// Temporary data for one brush stroke (host pointers held as presence flags).
#[derive(Clone, Debug)]
pub struct StrokeCache {
    pub initial_radius: f32,
    pub scale: Float3,
    pub mirror_modifier_clip: MirrorModifierClip,
    pub initial_mouse: Float2,
    pub initial_direction_flipped: bool,
    pub toggle_settings: StrokeToggleSettings,
    pub radius: f32,
    pub radius_squared: f32,
    pub location: Float3,
    pub last_location: Float3,
    pub location_symm: Float3,
    pub last_location_symm: Float3,
    pub stroke_distance: f32,
    pub iteration_count: i32,
    pub dyntopo_pixel_radius: f32,
    pub is_last_valid: bool,
    pub pressure: f32,
    pub hardness: f32,
    pub base_brush_strength: f32,
    pub feather: f32,
    pub bstrength: f32,
    pub tilt: Float2,
    pub mouse: Float2,
    pub mouse_event: Float2,
    pub initial_hsv_jitter: Option<Float3>,
    pub first_time: bool,
    pub projection_mat: Float4x4,
    pub has_view_context: bool,
    pub has_brush: bool,
    pub has_paint: bool,
    pub tip_motion_normal: Float3,
    pub tip_motion_normal_symm: Float3,
    pub grab_delta: Float3,
    pub grab_delta_symm: Float3,
    pub old_grab_location: Float3,
    pub orig_grab_location: Float3,
    pub rake_rotation: Option<Float4>,
    pub rake_rotation_symm: Option<Float4>,
    pub rake_data: SculptRakeData,
    pub paint_face_set: i32,
    pub mirror_symmetry_pass: u32,
    pub view_normal: Float3,
    pub view_normal_symm: Float3,
    pub sculpt_normal: Float3,
    pub sculpt_normal_symm: Float3,
    pub brush_local_mat: Float4x4,
    pub plane_offset: Float3,
    pub tile_pass: i32,
    pub last_center: Float3,
    pub radial_symmetry_pass: i32,
    pub symm_rot_mat: Float4x4,
    pub symm_rot_mat_inv: Float4x4,
    pub accum: bool,
    pub has_pose_ik_chain: bool,
    pub detail_directions: Vec<Float3>,
    pub project_targets: Vec<ProjectBrushTarget>,
    pub has_cloth_sim: bool,
    pub initial_location_symm: Float3,
    pub initial_location: Float3,
    pub initial_normal_symm: Float3,
    pub initial_normal: Float3,
    pub surface_smooth_laplacian_disp: Vec<Float3>,
    pub layer_displacement_factor: Vec<f32>,
    pub vertex_rotation: f32,
    pub has_dial: bool,
    pub plane_trim_squared: f32,
    pub supports_gravity: bool,
    pub gravity_direction: Float3,
    pub gravity_direction_symm: Float3,
    pub has_automasking: bool,
    pub stroke_local_mat: Float4x4,
    pub multiplane_scrape_angle: f32,
}
impl Default for StrokeCache {
    fn default() -> Self {
        Self {
            initial_radius: 0.0, scale: [0.0; 3],
            mirror_modifier_clip: MirrorModifierClip {
                flag: 0, tolerance: [0.0; 3], mat: IDENTITY4, mat_inv: IDENTITY4,
            },
            initial_mouse: [0.0; 2], initial_direction_flipped: false,
            toggle_settings: StrokeToggleSettings::default(),
            radius: 0.0, radius_squared: 0.0,
            location: [0.0; 3], last_location: [0.0; 3],
            location_symm: [0.0; 3], last_location_symm: [0.0; 3],
            stroke_distance: 0.0, iteration_count: 0, dyntopo_pixel_radius: 0.0,
            is_last_valid: false, pressure: 0.0, hardness: 0.0,
            base_brush_strength: 0.0, feather: 0.0, bstrength: 0.0,
            tilt: [0.0; 2], mouse: [0.0; 2], mouse_event: [0.0; 2],
            initial_hsv_jitter: None, first_time: false, projection_mat: IDENTITY4,
            has_view_context: false, has_brush: false, has_paint: false,
            tip_motion_normal: [0.0; 3], tip_motion_normal_symm: [0.0; 3],
            grab_delta: [0.0; 3], grab_delta_symm: [0.0; 3],
            old_grab_location: [0.0; 3], orig_grab_location: [0.0; 3],
            rake_rotation: None, rake_rotation_symm: None,
            rake_data: SculptRakeData::default(), paint_face_set: FACE_SET_NONE_ID,
            mirror_symmetry_pass: 0, view_normal: [0.0; 3], view_normal_symm: [0.0; 3],
            sculpt_normal: [0.0; 3], sculpt_normal_symm: [0.0; 3],
            brush_local_mat: [[0.0; 4]; 4], plane_offset: [0.0; 3], tile_pass: 0,
            last_center: [0.0; 3], radial_symmetry_pass: 0,
            symm_rot_mat: IDENTITY4, symm_rot_mat_inv: IDENTITY4, accum: false,
            has_pose_ik_chain: false, detail_directions: Vec::new(),
            project_targets: Vec::new(), has_cloth_sim: false,
            initial_location_symm: [0.0; 3], initial_location: [0.0; 3],
            initial_normal_symm: [0.0; 3], initial_normal: [0.0; 3],
            surface_smooth_laplacian_disp: Vec::new(),
            layer_displacement_factor: Vec::new(), vertex_rotation: 0.0,
            has_dial: false, plane_trim_squared: 0.0, supports_gravity: false,
            gravity_direction: [0.0; 3], gravity_direction_symm: [0.0; 3],
            has_automasking: false, stroke_local_mat: IDENTITY4,
            multiplane_scrape_angle: 0.0,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub sculpt_mode: bool,
    pub view3d: bool,
    pub has_object: bool,
    pub has_brush: bool,
    pub cursor_over_mesh: bool,
}
pub fn sculpt_mode_poll(ctx: &PollContext) -> bool { ctx.sculpt_mode && ctx.has_object }
pub fn sculpt_mode_poll_view3d(ctx: &PollContext) -> bool {
    sculpt_mode_poll(ctx) && ctx.view3d
}
pub fn sculpt_mode_and_brush_poll(ctx: &PollContext) -> bool {
    sculpt_mode_poll(ctx) && ctx.has_brush
}
pub fn brush_cursor_poll(ctx: &PollContext) -> bool {
    sculpt_mode_and_brush_poll(ctx) && ctx.cursor_over_mesh
}
pub fn color_supported_check(has_color_attribute: bool, reports: &mut Vec<&'static str>) -> bool {
    if !has_color_attribute {
        reports.push("Active color attribute required");
    }
    has_color_attribute
}
/// Flush/update plans per update type.
pub fn flush_update_step(update_type: UpdateType) -> Vec<&'static str> {
    match update_type {
        UpdateType::Position => vec!["pbvh_update_positions", "tag_redraw"],
        UpdateType::Mask => vec!["pbvh_update_mask", "tag_redraw"],
        UpdateType::Visibility => vec!["pbvh_update_visibility", "tag_redraw"],
        UpdateType::Color => vec!["pbvh_update_color", "tag_redraw"],
        UpdateType::FaceSet => vec!["pbvh_update_face_set", "tag_overlay_redraw"],
    }
}
pub fn flush_update_done(update_type: UpdateType) -> Vec<&'static str> {
    let mut plan = flush_update_step(update_type);
    plan.push("depsgraph_tag_update");
    plan
}
pub fn tag_update_overlays() -> Vec<&'static str> { vec!["tag_overlay_redraw"] }
#[derive(Clone, Copy, Debug, Default)]
pub struct ActiveElementInfo {
    pub vert: i32,
    pub active_face_idx: i32,
    pub active_grid_idx: i32,
}
impl ActiveElementInfo {
    pub fn new() -> Self { Self { vert: -1, active_face_idx: -1, active_grid_idx: -1 } }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct CursorGeometryInfo {
    pub location: Float3,
    pub normal: Float3,
}
pub fn cursor_geometry_info_update(hit: Option<CursorGeometryInfo>) -> Option<CursorGeometryInfo> {
    hit
}
pub fn geometry_preview_lines_update(radius: f32) -> Vec<Float3> {
    // Circle preview plan points around the cursor.
    (0..16).map(|i| {
        let angle = i as f32 / 16.0 * std::f32::consts::TAU;
        [angle.cos() * radius, angle.sin() * radius, 0.0]
    }).collect()
}
pub fn raycast_init(mouse: Float2, view_origin: Float3, view_dir: Float3)
    -> (Float3, Float3, Float3) {
    let _ = mouse;
    (view_origin,
        [view_origin[0] + view_dir[0], view_origin[1] + view_dir[1],
            view_origin[2] + view_dir[2]],
        view_dir)
}
/// Symmetry flags: bit per axis (X=1, Y=2, Z=4).
pub fn mesh_symmetry_xyz_get(symmetry_flags: u32) -> u32 { symmetry_flags & 0b111 }
pub fn stroke_is_main_symmetry_pass(cache: &StrokeCache) -> bool {
    cache.mirror_symmetry_pass == 0 && cache.radial_symmetry_pass == 0
}
pub fn stroke_is_first_brush_step(cache: &StrokeCache) -> bool {
    cache.iteration_count == 0
}
pub fn stroke_is_first_brush_step_of_symmetry_pass(cache: &StrokeCache) -> bool {
    cache.first_time
}
pub fn grab_delta_get(cache: &StrokeCache) -> Float3 { cache.grab_delta }
pub fn vertex_count_get(vertex_count: usize) -> i32 { vertex_count as i32 }
pub fn vertex_is_occluded(depth_test_passed: bool) -> bool { !depth_test_passed }
pub fn vert_neighbors_get(neighbors: &[Vec<i32>], vert: usize) -> &[i32] {
    neighbors.get(vert).map(|v| v.as_slice()).unwrap_or(&[])
}
pub fn fake_neighbors_ensure(fake_neighbors: &mut Option<Vec<i32>>,
    vertex_count: usize) -> &[i32] {
    if fake_neighbors.is_none() {
        *fake_neighbors = Some(vec![FAKE_NEIGHBOR_NONE; vertex_count]);
    }
    fake_neighbors.as_deref().unwrap_or(&[])
}
pub fn fake_neighbors_free(fake_neighbors: &mut Option<Vec<i32>>) {
    *fake_neighbors = None;
}
/// Symmetry area index from sign bits of the coordinates.
pub fn get_vertex_symm_area(co: Float3) -> usize {
    (co[0] < 0.0) as usize | ((co[1] < 0.0) as usize) << 1
        | ((co[2] < 0.0) as usize) << 2
}
pub fn check_vertex_pivot_symmetry(vco: Float3, pco: Float3, symm_axis: u8) -> bool {
    let axis = match symm_axis { b'X' | b'x' => 0, b'Y' | b'y' => 1, _ => 2 };
    (vco[axis] - pco[axis]).abs() < 1e-6
}
pub fn is_vertex_inside_brush_radius_symm(vertex: Float3, center: Float3,
    radius: f32) -> bool {
    let d = [vertex[0] - center[0], vertex[1] - center[1], vertex[2] - center[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= radius * radius
}
pub fn flip_v3_by_symm_area(vector: Float3, symm_area: usize) -> Float3 {
    let mut out = vector;
    for axis in 0..3 {
        if symm_area & (1 << axis) != 0 { out[axis] = -out[axis]; }
    }
    out
}
pub fn flip_quat_by_symm_area(quat: &mut Float4, symm_area: usize) {
    // Mirroring flips the vector part components of the other axes.
    for axis in 0..3 {
        if symm_area & (1 << axis) != 0 {
            for other in 0..3 {
                if other != axis { quat[other] = -quat[other]; }
            }
        }
    }
}
/// Nearest vert in a position list to `target` within `max_dist`.
pub fn nearest_vert_calc(positions: &[Float3], target: Float3,
    max_dist: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, p) in positions.iter().enumerate() {
        let d = [p[0] - target[0], p[1] - target[1], p[2] - target[2]];
        let dist_sq = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        if dist_sq <= max_dist * max_dist
            && best.map_or(true, |(_, b)| dist_sq < b) {
            best = Some((i, dist_sq));
        }
    }
    best.map(|(i, _)| i)
}
pub fn find_symm_verts(positions: &[Float3], vert: usize, symmetry_flags: u32,
    tolerance: f32) -> Vec<i32> {
    let mut out = Vec::new();
    if let Some(&co) = positions.get(vert) {
        for area in 0..PAINT_SYMM_AREAS {
            if area != 0 && (area as u32 & symmetry_flags) != area as u32 { continue; }
            let mirrored = flip_v3_by_symm_area(co, area);
            if let Some(found) = nearest_vert_calc(positions, mirrored, tolerance) {
                out.push(found as i32);
            }
        }
    }
    out
}
pub fn find_all_symm_verts(positions: &[Float3], vert: usize, symmetry_flags: u32,
    tolerance: f32) -> [i32; PAINT_SYMM_AREAS] {
    let mut out = [-1; PAINT_SYMM_AREAS];
    if let Some(&co) = positions.get(vert) {
        for area in 0..PAINT_SYMM_AREAS {
            if area != 0 && (area as u32 & symmetry_flags) != area as u32 { continue; }
            let mirrored = flip_v3_by_symm_area(co, area);
            if let Some(found) = nearest_vert_calc(positions, mirrored, tolerance) {
                out[area] = found as i32;
            }
        }
    }
    out
}
#[derive(Clone, Copy, Debug, Default)]
pub struct NodeBounds {
    pub min: Float3,
    pub max: Float3,
    pub fully_masked_or_hidden: bool,
}
pub fn node_fully_masked_or_hidden(node: &NodeBounds) -> bool {
    node.fully_masked_or_hidden
}
pub fn node_in_sphere(node: &NodeBounds, center: Float3, radius: f32) -> bool {
    let closest = [
        center[0].clamp(node.min[0], node.max[0]),
        center[1].clamp(node.min[1], node.max[1]),
        center[2].clamp(node.min[2], node.max[2]),
    ];
    is_vertex_inside_brush_radius_symm(closest, center, radius)
}
pub fn node_in_box(node: &NodeBounds, box_min: Float3, box_max: Float3) -> bool {
    (0..3).all(|a| node.min[a] <= box_max[a] && node.max[a] >= box_min[a])
}
pub fn node_in_box_positive_z(node: &NodeBounds, box_min: Float3,
    box_max: Float3) -> bool {
    node_in_box(node, box_min, box_max) && node.max[2] > 0.0
}
pub fn gather_nodes(nodes: &[NodeBounds], center: Float3, radius: f32) -> Vec<usize> {
    nodes.iter().enumerate()
        .filter(|(_, n)| !node_fully_masked_or_hidden(n) && node_in_sphere(n, center, radius))
        .map(|(i, _)| i).collect()
}
/// Brush texture factor plan: sample values scaled into factors.
pub fn apply_brush_texture(samples: &[f32], factors: &mut [f32]) {
    for (i, factor) in factors.iter_mut().enumerate() {
        *factor *= samples.get(i).copied().unwrap_or(1.0);
    }
}
pub fn tilt_apply_to_normal(normal: Float3, tilt: Float2, tilt_strength: f32) -> Float3 {
    let out = [normal[0] + tilt[0] * tilt_strength,
        normal[1] + tilt[1] * tilt_strength, normal[2]];
    let len = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2]).sqrt();
    if len == 0.0 { normal } else { out.map(|c| c / len) }
}
pub fn tilt_effective_normal_get(cache: &StrokeCache, tilt_strength: f32) -> Float3 {
    tilt_apply_to_normal(cache.sculpt_normal, cache.tilt, tilt_strength)
}
pub fn calc_smooth_translations(positions: &[Float3], neighbors: &[Vec<usize>],
    factors: &[f32], translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        *t = [0.0; 3];
        if let Some(ns) = neighbors.get(i) {
            if !ns.is_empty() {
                let mut avg = [0.0f32; 3];
                for &n in ns {
                    if let Some(p) = positions.get(n) {
                        for a in 0..3 { avg[a] += p[a]; }
                    }
                }
                let factor = factors.get(i).copied().unwrap_or(1.0);
                for a in 0..3 {
                    t[a] = (avg[a] / ns.len() as f32 - positions[i][a]) * factor;
                }
            }
        }
    }
}
pub fn object_space_radius_get(screen_radius: f32, object_scale: f32) -> f32 {
    if object_scale == 0.0 { screen_radius } else { screen_radius / object_scale }
}
#[derive(Clone, Debug, Default)]
pub struct OrigPositionData {
    pub positions: Vec<Float3>,
    pub normals: Vec<Float3>,
}
pub fn orig_position_data_lookup(orig: &Option<OrigPositionData>)
    -> Option<&OrigPositionData> {
    orig.as_ref()
}
pub fn orig_color_data_lookup(orig: &Option<Vec<Float4>>) -> Option<&[Float4]> {
    orig.as_deref()
}
pub fn orig_face_set_data_lookup(orig: &Option<Vec<i32>>) -> Option<&[i32]> {
    orig.as_deref()
}
pub fn orig_mask_data_lookup(orig: &Option<Vec<f32>>) -> Option<&[f32]> {
    orig.as_deref()
}
/// Brush-type classification helpers (tool ids as stand-in strings).
pub fn brush_type_is_paint(tool: &str) -> bool {
    matches!(tool, "PAINT" | "SMEAR" | "BLUR")
}
pub fn brush_type_is_mask(tool: &str) -> bool { tool == "MASK" }
/// Operator registration table declared in this header.
pub const OPERATOR_REGISTRATIONS: &[&str] = &[
    "SCULPT_OT_brush_stroke",
    "SCULPT_OT_expand",
    "SCULPT_OT_project_line_gesture",
    "SCULPT_OT_trim_lasso_gesture",
    "SCULPT_OT_trim_box_gesture",
    "SCULPT_OT_trim_line_gesture",
    "SCULPT_OT_trim_polyline_gesture",
    "SCULPT_OT_face_sets_randomize_colors",
    "SCULPT_OT_face_set_change_visibility",
    "SCULPT_OT_face_sets_init",
    "SCULPT_OT_face_sets_create",
    "SCULPT_OT_face_sets_edit",
    "SCULPT_OT_face_set_lasso_gesture",
    "SCULPT_OT_face_set_box_gesture",
    "SCULPT_OT_face_set_line_gesture",
    "SCULPT_OT_face_set_polyline_gesture",
    "SCULPT_OT_set_pivot_position",
    "SCULPT_OT_paint_mask_extract",
    "SCULPT_OT_face_set_extract",
    "SCULPT_OT_paint_mask_slice",
    "SCULPT_OT_mesh_filter",
    "SCULPT_OT_cloth_filter",
    "SCULPT_OT_color_filter",
    "SCULPT_OT_mask_filter",
    "SCULPT_OT_mask_init",
    "SCULPT_OT_detail_flood_fill",
    "SCULPT_OT_sample_detail_size",
    "SCULPT_OT_dyntopo_detail_size_edit",
    "SCULPT_OT_dynamic_topology_toggle",
];
pub fn mask_overlay_check(overlay_enabled: bool) -> Vec<&'static str> {
    if overlay_enabled { vec!["show_mask_overlay"] } else { Vec::new() }
}
pub fn face_set_overlay_check(overlay_enabled: bool) -> Vec<&'static str> {
    if overlay_enabled { vec!["show_face_set_overlay"] } else { Vec::new() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn polls_symmetry_and_nodes() {
        let ctx = PollContext { sculpt_mode: true, view3d: true, has_object: true,
            has_brush: true, cursor_over_mesh: false };
        assert!(sculpt_mode_poll_view3d(&ctx));
        assert!(!brush_cursor_poll(&ctx));
        assert_eq!(get_vertex_symm_area([-1.0, 1.0, -1.0]), 0b101);
        assert_eq!(flip_v3_by_symm_area([1.0, 2.0, 3.0], 0b001), [-1.0, 2.0, 3.0]);
        let nodes = vec![NodeBounds { min: [0.0; 3], max: [1.0; 3],
            fully_masked_or_hidden: false }];
        assert_eq!(gather_nodes(&nodes, [0.5; 3], 1.0), vec![0]);
        assert_eq!(OPERATOR_REGISTRATIONS.len(), 29);
        assert_eq!(StrokeCache::default().paint_face_set, FACE_SET_NONE_ID);
    }
}
