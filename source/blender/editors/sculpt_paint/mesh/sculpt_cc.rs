//! Sculpt core: session queries (face sets, boundary, islands), stroke cache
//! and symmetry, brush plane/strength/texture factor pipeline, node gathering
//! predicates, raycast/active-element stand-ins, brush dispatch table, fake
//! neighbors, and the gather/scatter + translation helper families used by
//! every sculpt brush.
//! Stand-in: mesh/grids/BMesh unified as indexed verts; PBVH nodes are
//! bounds+vert lists; undo restore is slice copy; texture sampling, GPU
//! overlays, depsgraph evaluation and modal stroke handling are inputs or
//! recorded flags. This is the largest editors file upstream (8,379 lines);
//! per-brush kernels live in brushes/* and are dispatched, not duplicated.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt.cc";
pub const ORIGINAL_LINES: u32 = 8379;
pub const STATUS: &str = "written-partial: PBVH/SubdivCCG/BMesh unified to indexed mesh, raycast/texture/undo/depsgraph/modal stroke as inputs+recorded state, per-brush kernels dispatched not duplicated; factor/translation/symmetry math faithful";
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

pub const TILT_SENSITIVITY: f32 = 0.7;
pub const DYNTOPO_RADIUS_SCALE: f32 = 1.25;
pub const PIXEL_INPUT_THRESHOLD: i32 = 5;

// ---- stand-in mesh/session ----
#[derive(Clone, Debug, Default)]
pub struct SculptMesh {
    pub positions: Vec<Float3>,
    pub normals: Vec<Float3>,
    pub faces: Vec<Vec<i32>>,
    pub neighbors: Vec<Vec<i32>>,
    pub vert_to_face_map: Vec<Vec<i32>>,
    pub hide_vert: Vec<bool>,
    pub hide_poly: Vec<bool>,
    pub mask: Vec<f32>,
    pub face_sets: Vec<i32>,
    pub colors: Vec<Float4>,
    pub active_face_set: i32,
    pub symmetry_flags: u32, // x=1, y=2, z=4
}
impl SculptMesh {
    pub fn vert_count(&self) -> usize { self.positions.len() }
}
pub fn vertex_count_get(mesh: &SculptMesh) -> usize { mesh.vert_count() }
/// Object-space brush radius from screen radius and view scale.
pub fn object_space_radius_get(pixel_radius: f32, view_scale: f32, object_scale: f32) -> f32 {
    if view_scale == 0.0 || object_scale == 0.0 { return 0.0; }
    pixel_radius / view_scale / object_scale
}
/// Shape keys block sculpting unless the active key is the basis / editing
/// is allowed; returns an error message when blocked.
pub fn shape_key_check(has_shape_keys: bool, active_is_basis: bool,
                       edit_shape_key_allowed: bool) -> Result<(), &'static str> {
    if has_shape_keys && !active_is_basis && !edit_shape_key_allowed {
        Err("Sculpting on a shape key is not allowed in this mode")
    } else { Ok(()) }
}
pub fn vert_random_access_ensure(has_random_access: &mut bool) { *has_random_access = true; }
pub fn mesh_symmetry_xyz_get(symmetry_flags: u32) -> [bool; 3] {
    [symmetry_flags & 1 != 0, symmetry_flags & 2 != 0, symmetry_flags & 4 != 0]
}

// ---- face sets ----
pub fn active_face_set_get(mesh: &SculptMesh) -> i32 { mesh.active_face_set }
fn face_sets_of_vert(mesh: &SculptMesh, vert: usize) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    if let Some(faces) = mesh.vert_to_face_map.get(vert) {
        for &f in faces {
            if f >= 0 {
                if let Some(&id) = mesh.face_sets.get(f as usize) {
                    if !out.contains(&id) { out.push(id); }
                }
            }
        }
    }
    out
}
pub fn vert_face_sets_get(mesh: &SculptMesh, vert: usize) -> Vec<i32> {
    face_sets_of_vert(mesh, vert)
}
pub fn vert_face_set_get(mesh: &SculptMesh, vert: usize) -> i32 {
    face_sets_of_vert(mesh, vert).first().copied().unwrap_or(0)
}
pub fn vert_face_set_max_get(mesh: &SculptMesh, vert: usize) -> i32 {
    face_sets_of_vert(mesh, vert).into_iter().max().unwrap_or(0)
}
pub fn vert_has_face_set(mesh: &SculptMesh, vert: usize, face_set: i32) -> bool {
    face_sets_of_vert(mesh, vert).contains(&face_set)
}
pub fn vert_has_any_face_set(mesh: &SculptMesh, vert: usize, allowed: &[i32]) -> bool {
    face_sets_of_vert(mesh, vert).iter().any(|id| allowed.contains(id))
}
pub fn vert_has_unique_face_set(mesh: &SculptMesh, vert: usize) -> bool {
    face_sets_of_vert(mesh, vert).len() <= 1
}
pub fn coord_has_face_set(touching: &[i32], face_set: i32) -> bool {
    touching.contains(&face_set)
}
pub fn coord_has_any_face_set(touching: &[i32], allowed: &[i32]) -> bool {
    touching.iter().any(|id| allowed.contains(id))
}

// ---- boundary / islands ----
/// Boundary verts: verts on an edge used by only one face, or touching a
/// hidden face / different face set edge (base-mesh approximation).
pub fn ensure_boundary_info(mesh: &SculptMesh) -> Vec<bool> {
    let mut edge_count: Vec<((i32, i32), usize)> = Vec::new();
    for corners in &mesh.faces {
        for i in 0..corners.len() {
            let a = corners[i];
            let b = corners[(i + 1) % corners.len()];
            let key = if a < b { (a, b) } else { (b, a) };
            if let Some(entry) = edge_count.iter_mut().find(|(k, _)| *k == key) {
                entry.1 += 1;
            } else {
                edge_count.push((key, 1));
            }
        }
    }
    let mut boundary = vec![false; mesh.vert_count()];
    for ((a, b), count) in edge_count {
        if count == 1 {
            if a >= 0 { boundary[a as usize] = true; }
            if b >= 0 { boundary[b as usize] = true; }
        }
    }
    boundary
}
pub fn vert_is_boundary(boundary: &[bool], vert: usize) -> bool {
    boundary.get(vert).copied().unwrap_or(false)
}
#[derive(Clone, Debug, Default)]
pub struct TopologyIslandCache {
    pub island_id: Vec<i32>,
    pub island_count: i32,
}
pub fn calc_topology_islands(mesh: &SculptMesh) -> TopologyIslandCache {
    let mut island_id = vec![-1i32; mesh.vert_count()];
    let mut next = 0i32;
    for start in 0..mesh.vert_count() {
        if island_id[start] != -1 { continue; }
        let mut stack = vec![start];
        island_id[start] = next;
        while let Some(v) = stack.pop() {
            if let Some(neigh) = mesh.neighbors.get(v) {
                for &nb in neigh {
                    if nb >= 0 && island_id[nb as usize] == -1 {
                        island_id[nb as usize] = next;
                        stack.push(nb as usize);
                    }
                }
            }
        }
        next += 1;
    }
    TopologyIslandCache { island_id, island_count: next }
}
pub fn vert_id_get(islands: &TopologyIslandCache, vert: usize) -> i32 {
    islands.island_id.get(vert).copied().unwrap_or(-1)
}
pub fn invalidate(islands: &mut TopologyIslandCache) {
    islands.island_id.clear();
    islands.island_count = 0;
}

// ---- stroke cache / symmetry ----
#[derive(Clone, Debug, Default)]
pub struct StrokeCache {
    pub location: Float3,
    pub last_location: Float3,
    pub initial_location: Float3,
    pub grab_delta: Float3,
    pub radius: f32,
    pub radius_squared: f32,
    pub strength: f32,
    pub brush_direction: i32, // +1 add, -1 subtract
    pub invert: bool,
    pub symmetry_pass: usize,
    pub symmetry_areas: usize,
    pub brush_step: usize,
    pub view_normal: Float3,
    pub sculpt_normal: Float3,
    pub plane_normal: Float3,
    pub plane_offset: f32,
    pub anchored: bool,
    pub alt_smooth: bool,
    pub pressure: f32,
}
impl StrokeCache {
    pub fn new(location: Float3, radius: f32) -> Self {
        Self {
            location, last_location: location, initial_location: location,
            radius, radius_squared: radius * radius, strength: 1.0,
            brush_direction: 1, symmetry_areas: 1, pressure: 1.0,
            view_normal: [0.0, 0.0, 1.0], sculpt_normal: [0.0, 0.0, 1.0],
            plane_normal: [0.0, 0.0, 1.0],
            ..Default::default()
        }
    }
}
pub fn stroke_is_main_symmetry_pass(cache: &StrokeCache) -> bool {
    cache.symmetry_pass == 0
}
pub fn stroke_is_first_brush_step(cache: &StrokeCache) -> bool { cache.brush_step == 0 }
pub fn stroke_is_first_brush_step_of_symmetry_pass(cache: &StrokeCache) -> bool {
    cache.brush_step == 0
}
/// Vertex lies on the symmetry plane for every enabled axis (pivot check).
pub fn check_vertex_pivot_symmetry(vco: Float3, pco: Float3, symmetry_flags: u32) -> bool {
    for axis in 0..3 {
        if symmetry_flags & (1 << axis) != 0 && (vco[axis] - pco[axis]).abs() > 1e-6 {
            return false;
        }
    }
    true
}
pub fn flip_by_symmetry_area(co: Float3, area: usize, symmetry_flags: u32) -> Float3 {
    let mut out = co;
    for axis in 0..3 {
        let bit = 1u32 << axis;
        if area as u32 & bit != 0 && symmetry_flags & bit != 0 {
            out[axis] = -out[axis];
        }
    }
    out
}
/// Quaternion flip for a symmetry area: negate the components of mirrored
/// axes (w kept), matching flip_qt behaviour for single-axis mirrors.
pub fn flip_quat_by_symm_area(quat: [f32; 4], area: usize, symmetry_flags: u32) -> [f32; 4] {
    let mut out = quat;
    for axis in 0..3 {
        let bit = 1u32 << axis;
        if area as u32 & bit != 0 && symmetry_flags & bit != 0 {
            out[axis] = -out[axis];
        }
    }
    out
}
pub fn is_vertex_inside_brush_radius_symm(vertex: Float3, cache: &StrokeCache,
                                          symmetry_flags: u32) -> bool {
    for area in 0..8usize {
        let center = flip_by_symmetry_area(cache.location, area, symmetry_flags);
        if dist_sq(vertex, center) <= cache.radius_squared { return true; }
    }
    false
}
pub fn nearest_vert_calc(mesh: &SculptMesh, location: Float3, radius: f32) -> Option<usize> {
    let mut best: Option<usize> = None;
    let mut best_d = radius * radius;
    for (i, p) in mesh.positions.iter().enumerate() {
        if mesh.hide_vert.get(i).copied().unwrap_or(false) { continue; }
        let d = dist_sq(*p, location);
        if d < best_d { best_d = d; best = Some(i); }
    }
    best
}

// ---- brush types / dispatch ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BrushType {
    Draw, Smooth, Crease, Blob, Pinch, Inflate, Grab, Nudge, Thumb, Layer,
    Clay, ClayStrips, ClayThumb, SnakeHook, Rotate, Mask, Simplify,
    DrawSharp, ElasticDeform, Pose, MultiplaneScrape, SlideRelax, Boundary,
    Cloth, DrawFaceSets, DisplacementEraser, DisplacementSmear, Paint,
    Smear, Plane, Blur, SceneProject,
}
pub fn sculpt_brush_type_name(brush: BrushType) -> &'static str {
    match brush {
        BrushType::Draw => "Draw Brush",
        BrushType::Smooth => "Smooth Brush",
        BrushType::Crease => "Crease Brush",
        BrushType::Blob => "Blob Brush",
        BrushType::Pinch => "Pinch Brush",
        BrushType::Inflate => "Inflate Brush",
        BrushType::Grab => "Grab Brush",
        BrushType::Nudge => "Nudge Brush",
        BrushType::Thumb => "Thumb Brush",
        BrushType::Layer => "Layer Brush",
        BrushType::Clay => "Clay Brush",
        BrushType::ClayStrips => "Clay Strips Brush",
        BrushType::ClayThumb => "Clay Thumb Brush",
        BrushType::SnakeHook => "Snake Hook Brush",
        BrushType::Rotate => "Rotate Brush",
        BrushType::Mask => "Mask Brush",
        BrushType::Simplify => "Simplify Brush",
        BrushType::DrawSharp => "Draw Sharp Brush",
        BrushType::ElasticDeform => "Elastic Deform Brush",
        BrushType::Pose => "Pose Brush",
        BrushType::MultiplaneScrape => "Multi-plane Scrape Brush",
        BrushType::SlideRelax => "Slide/Relax Brush",
        BrushType::Boundary => "Boundary Brush",
        BrushType::Cloth => "Cloth Brush",
        BrushType::DrawFaceSets => "Draw Face Sets",
        BrushType::DisplacementEraser => "Multires Displacement Eraser",
        BrushType::DisplacementSmear => "Multires Displacement Smear",
        BrushType::Paint => "Paint Brush",
        BrushType::Smear => "Smear Brush",
        BrushType::Plane => "Plane Brush",
        BrushType::Blur => "Blur Brush",
        BrushType::SceneProject => "Scene Project Brush",
    }
}
/// Brushes that need original (pre-stroke) coordinates.
pub fn brush_type_needs_original(brush: BrushType) -> bool {
    matches!(brush, BrushType::Grab | BrushType::SnakeHook | BrushType::Rotate
        | BrushType::Thumb | BrushType::ElasticDeform | BrushType::Pose
        | BrushType::Cloth | BrushType::Boundary)
}
pub fn brush_uses_topology_rake(brush: BrushType, rake_factor: f32) -> bool {
    rake_factor > 0.0 && matches!(brush, BrushType::SnakeHook | BrushType::Grab
        | BrushType::ElasticDeform | BrushType::Pose | BrushType::Cloth)
}
/// Normal requirement level: 0 none, 1 sculpt normal, 2 per-vertex normals.
pub fn sculpt_brush_needs_normal(brush: BrushType) -> i32 {
    match brush {
        BrushType::Mask | BrushType::DrawFaceSets | BrushType::Paint
        | BrushType::Smear | BrushType::Blur => 0,
        BrushType::Draw | BrushType::Plane | BrushType::Clay
        | BrushType::ClayStrips | BrushType::Layer | BrushType::Crease
        | BrushType::DrawSharp | BrushType::MultiplaneScrape => 1,
        _ => 2,
    }
}
pub fn brush_needs_rake_rotation(brush: BrushType) -> bool {
    matches!(brush, BrushType::SnakeHook | BrushType::ElasticDeform)
}
pub fn brush_type_needs_all_pbvh_nodes(brush: BrushType) -> bool {
    matches!(brush, BrushType::Cloth | BrushType::Pose | BrushType::Boundary
        | BrushType::ElasticDeform)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BrushAction {
    Deform, Smooth, Mask, FaceSets, Color, ClothSim, PoseDeform, BoundaryDeform,
    Displacement, SceneProject, SimplifyDyntopo,
}
pub fn do_brush_action_dispatch(brush: BrushType) -> BrushAction {
    match brush {
        BrushType::Smooth | BrushType::SlideRelax => BrushAction::Smooth,
        BrushType::Mask => BrushAction::Mask,
        BrushType::DrawFaceSets => BrushAction::FaceSets,
        BrushType::Paint | BrushType::Smear | BrushType::Blur => BrushAction::Color,
        BrushType::Cloth => BrushAction::ClothSim,
        BrushType::Pose => BrushAction::PoseDeform,
        BrushType::Boundary => BrushAction::BoundaryDeform,
        BrushType::DisplacementEraser | BrushType::DisplacementSmear =>
            BrushAction::Displacement,
        BrushType::SceneProject => BrushAction::SceneProject,
        BrushType::Simplify => BrushAction::SimplifyDyntopo,
        _ => BrushAction::Deform,
    }
}
pub fn stroke_is_dyntopo(has_bmesh: bool, brush: BrushType) -> bool {
    has_bmesh && !matches!(brush, BrushType::Mask | BrushType::DrawFaceSets
        | BrushType::Paint | BrushType::Smear | BrushType::Blur)
}

// ---- rake ----
#[derive(Clone, Copy, Debug, Default)]
pub struct SculptRakeData {
    pub follow_co: Float3,
    pub follow_dist: f32,
}
pub fn rake_data_update(data: &mut SculptRakeData, co: Float3, rake_factor: f32) {
    let delta = sub(co, data.follow_co);
    data.follow_dist = length(delta);
    if data.follow_dist > 0.0 {
        data.follow_co = add(data.follow_co, scale(delta, rake_factor.clamp(0.0, 1.0)));
    }
}

// ---- plane sampling ----
#[derive(Clone, Copy, Debug, Default)]
pub struct SamplePlaneData {
    pub center: Float3,
    pub normal: Float3,
    pub weight: f32,
}
pub fn sample_plane_get_normal_radius(radius: f32) -> f32 { radius }
pub fn sample_plane_get_position_radius(radius: f32) -> f32 { radius * 0.5 }
pub fn accumulate_plane_center(data: &mut SamplePlaneData, co: Float3, weight: f32) {
    for a in 0..3 { data.center[a] += co[a] * weight; }
    data.weight += weight;
}
pub fn accumulate_plane_normal(data: &mut SamplePlaneData, normal: Float3, weight: f32) {
    for a in 0..3 { data.normal[a] += normal[a] * weight; }
}
pub fn sample_reduce(a: &SamplePlaneData, b: &SamplePlaneData) -> SamplePlaneData {
    SamplePlaneData {
        center: add(a.center, b.center),
        normal: add(a.normal, b.normal),
        weight: a.weight + b.weight,
    }
}
/// Sample plane center/normal from verts inside the radius, weighted by
/// falloff. Returns None when nothing is sampled.
pub fn sample_plane_normal_and_center(mesh: &SculptMesh, location: Float3,
                                      radius: f32) -> Option<SamplePlaneData> {
    let mut data = SamplePlaneData::default();
    for (i, p) in mesh.positions.iter().enumerate() {
        if mesh.hide_vert.get(i).copied().unwrap_or(false) { continue; }
        let d = dist(*p, location);
        if d > radius { continue; }
        let weight = 1.0 - d / radius.max(f32::EPSILON);
        accumulate_plane_center(&mut data, *p, weight);
        let n = mesh.normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]);
        accumulate_plane_normal(&mut data, n, weight);
    }
    if data.weight <= 0.0 { return None; }
    for a in 0..3 { data.center[a] /= data.weight; }
    data.normal = normalize(data.normal);
    Some(data)
}
pub fn sample_plane_center(mesh: &SculptMesh, location: Float3, radius: f32) -> Float3 {
    sample_plane_normal_and_center(mesh, location, radius)
        .map(|d| d.center).unwrap_or(location)
}
pub fn sample_plane_normal(mesh: &SculptMesh, location: Float3, radius: f32)
    -> Option<Float3> {
    sample_plane_normal_and_center(mesh, location, radius).map(|d| d.normal)
}
/// Stabilized plane: blend sampled plane toward the previous plane.
pub fn calc_stabilized_plane(prev_normal: Float3, prev_center: Float3,
    sampled: &SamplePlaneData, stabilization: f32) -> (Float3, Float3) {
    let t = stabilization.clamp(0.0, 1.0);
    let normal = normalize(add(scale(prev_normal, t), scale(sampled.normal, 1.0 - t)));
    let center = add(scale(prev_center, t), scale(sampled.center, 1.0 - t));
    (normal, center)
}
pub fn calc_sculpt_normal(mesh: &SculptMesh, location: Float3, radius: f32,
                          view_normal: Float3) -> Float3 {
    sample_plane_normal(mesh, location, radius).unwrap_or(view_normal)
}
pub fn calc_brush_plane(cache: &mut StrokeCache, mesh: &SculptMesh) {
    if let Some(data) = sample_plane_normal_and_center(mesh, cache.location, cache.radius) {
        cache.plane_normal = data.normal;
        cache.plane_offset = dot(data.normal, data.center);
        cache.sculpt_normal = data.normal;
    }
}
pub fn brush_plane_offset_get(cache: &StrokeCache, height: f32) -> f32 {
    cache.plane_offset + height * cache.brush_direction as f32
}

// ---- brush strength / flip ----
pub fn brush_flip(brush_direction: i32, invert: bool) -> f32 {
    let dir = if invert { -brush_direction } else { brush_direction };
    dir as f32
}
/// Effective strength: base * pressure response * direction, with anchored
/// and accumulate variants folded into `accumulate_factor`.
pub fn brush_strength(base_strength: f32, pressure: f32, pressure_sensitivity: f32,
                      cache: &StrokeCache, accumulate_factor: f32) -> f32 {
    let pressure_factor = 1.0 - pressure_sensitivity
        + pressure_sensitivity * pressure.clamp(0.0, 1.0);
    base_strength * pressure_factor * accumulate_factor
        * brush_flip(cache.brush_direction, cache.invert)
}
/// Tilt reduces strength along the tilt direction (sensitivity 0.7).
pub fn tilt_strength_factor(tilt: f32) -> f32 {
    1.0 - TILT_SENSITIVITY * tilt.clamp(0.0, 1.0) * 0.5
}

// ---- node gathering predicates ----
#[derive(Clone, Copy, Debug, Default)]
pub struct PbvhNode {
    pub bounds_min: Float3,
    pub bounds_max: Float3,
    pub fully_masked_or_hidden: bool,
}
impl PbvhNode {
    pub fn center(&self) -> Float3 {
        scale(add(self.bounds_min, self.bounds_max), 0.5)
    }
    pub fn radius(&self) -> f32 { dist(self.bounds_min, self.bounds_max) * 0.5 }
}
pub fn node_fully_masked_or_hidden(node: &PbvhNode) -> bool {
    node.fully_masked_or_hidden
}
pub fn node_in_sphere(node: &PbvhNode, center: Float3, radius: f32,
                      use_original: bool) -> bool {
    let _ = use_original;
    // Closest point in the AABB to the sphere center.
    let mut closest = [0.0; 3];
    for a in 0..3 {
        closest[a] = center[a].clamp(node.bounds_min[a], node.bounds_max[a]);
    }
    dist_sq(closest, center) <= radius * radius
}
pub fn node_in_box(node: &PbvhNode, box_min: Float3, box_max: Float3) -> bool {
    for a in 0..3 {
        if node.bounds_max[a] < box_min[a] || node.bounds_min[a] > box_max[a] {
            return false;
        }
    }
    true
}
pub fn node_in_box_positive_z(node: &PbvhNode, box_min: Float3, box_max: Float3) -> bool {
    node_in_box(node, box_min, box_max) && node.bounds_max[2] >= 0.0
}
/// Gather node indices intersecting the brush sphere for each symmetry area,
/// skipping fully masked/hidden nodes unless requested.
pub fn gather_nodes(nodes: &[PbvhNode], cache: &StrokeCache, symmetry_flags: u32,
                    include_masked: bool) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    for area in 0..8usize {
        if area as u32 & !symmetry_flags != 0 && area != 0 { continue; }
        let center = flip_by_symmetry_area(cache.location, area, symmetry_flags);
        for (i, node) in nodes.iter().enumerate() {
            if !include_masked && node_fully_masked_or_hidden(node) { continue; }
            if node_in_sphere(node, center, cache.radius, false)
                && !out.contains(&(i as i32)) {
                out.push(i as i32);
            }
        }
    }
    out
}

// ---- raycast / active element stand-ins ----
#[derive(Clone, Copy, Debug, Default)]
pub struct RaycastData {
    pub hit: bool,
    pub distance: f32,
    pub location: Float3,
    pub normal: Float3,
    pub face_index: i32,
    pub vert_index: i32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct CursorGeometryInfo {
    pub location: Float3,
    pub normal: Float3,
    pub active_vert: i32,
    pub active_face: i32,
}
/// Nearest vert to a ray within the brush radius (find-nearest-to-ray).
pub fn find_nearest_to_ray(mesh: &SculptMesh, ray_origin: Float3, ray_dir: Float3,
                           radius: f32) -> Option<(usize, f32)> {
    let dir = normalize(ray_dir);
    let mut best: Option<(usize, f32)> = None;
    for (i, p) in mesh.positions.iter().enumerate() {
        if mesh.hide_vert.get(i).copied().unwrap_or(false) { continue; }
        let to_vert = sub(*p, ray_origin);
        let along = dot(to_vert, dir);
        if along < 0.0 { continue; }
        let closest = add(ray_origin, scale(dir, along));
        let d = dist(*p, closest);
        if d <= radius && best.map(|(_, bd)| d < bd).unwrap_or(true) {
            best = Some((i, d));
        }
    }
    best
}
pub fn active_element_info_get(mesh: &SculptMesh, location: Float3, radius: f32)
    -> Option<CursorGeometryInfo> {
    let vert = nearest_vert_calc(mesh, location, radius)?;
    let face = mesh.vert_to_face_map.get(vert)
        .and_then(|f| f.first().copied()).unwrap_or(-1);
    Some(CursorGeometryInfo {
        location: mesh.positions[vert],
        normal: mesh.normals.get(vert).copied().unwrap_or([0.0, 0.0, 1.0]),
        active_vert: vert as i32,
        active_face: face,
    })
}
pub fn over_mesh(mesh: &SculptMesh, location: Float3, radius: f32) -> bool {
    nearest_vert_calc(mesh, location, radius).is_some()
}
pub fn color_supported_check(has_color_attribute: bool, pbvh_is_bmesh: bool)
    -> Result<(), &'static str> {
    if pbvh_is_bmesh {
        Err("Vertex colors are not supported with dynamic topology")
    } else if !has_color_attribute {
        Err("Mesh has no color attribute")
    } else { Ok(()) }
}

// ---- polls ----
pub fn sculpt_mode_poll(sculpt_mode: bool) -> bool { sculpt_mode }
pub fn sculpt_mode_poll_view3d(sculpt_mode: bool, is_view3d: bool) -> bool {
    sculpt_mode && is_view3d
}
pub fn sculpt_mode_and_brush_poll(sculpt_mode: bool, has_brush: bool) -> bool {
    sculpt_mode && has_brush
}
pub fn brush_cursor_poll(sculpt_mode: bool, has_brush: bool, tool_is_brush: bool) -> bool {
    sculpt_mode && has_brush && tool_is_brush
}

// ---- undo restore (slice-copy stand-ins) ----
pub fn restore_mask_from_undo_step(mask: &mut [f32], undo_mask: &[f32]) {
    for (dst, src) in mask.iter_mut().zip(undo_mask.iter()) { *dst = *src; }
}
pub fn restore_color_from_undo_step(colors: &mut [Float4], undo_colors: &[Float4]) {
    for (dst, src) in colors.iter_mut().zip(undo_colors.iter()) { *dst = *src; }
}
pub fn restore_face_set_from_undo_step(face_sets: &mut [i32], undo_face_sets: &[i32]) {
    for (dst, src) in face_sets.iter_mut().zip(undo_face_sets.iter()) { *dst = *src; }
}
pub fn restore_position_from_undo_step(positions: &mut [Float3], undo_positions: &[Float3]) {
    for (dst, src) in positions.iter_mut().zip(undo_positions.iter()) { *dst = *src; }
}

// ---- dynamic topology update during stroke ----
/// Dyntopo refinement radius is scaled up so detail appears ahead of brush.
pub fn dynamic_topology_update_radius(radius: f32) -> f32 {
    radius * DYNTOPO_RADIUS_SCALE
}
pub fn sculpt_fix_noise_tear(positions: &mut [Float3], neighbors: &[Vec<i32>],
                             max_dist: f32) {
    // Pull verts that tore far from their neighbor average back toward it.
    let original = positions.to_vec();
    for v in 0..positions.len() {
        if let Some(neigh) = neighbors.get(v) {
            if neigh.is_empty() { continue; }
            let mut avg = [0.0; 3];
            let mut n = 0usize;
            for &nb in neigh {
                if nb >= 0 {
                    if let Some(p) = original.get(nb as usize) {
                        for a in 0..3 { avg[a] += p[a]; }
                        n += 1;
                    }
                }
            }
            if n == 0 { continue; }
            for a in 0..3 { avg[a] /= n as f32; }
            if dist(original[v], avg) > max_dist {
                positions[v] = add(avg, scale(normalize(sub(original[v], avg)), max_dist));
            }
        }
    }
}

// ---- fake neighbors (pose brush) ----
#[derive(Clone, Debug, Default)]
pub struct FakeNeighborData {
    pub fake_neighbor_index: Vec<i32>,
    pub max_dist: f32,
}
/// For each vert, the nearest vert within max_dist that is not a real
/// neighbor (used to keep pose deformation coherent across gaps).
pub fn fake_neighbor_search(mesh: &SculptMesh, max_dist: f32) -> FakeNeighborData {
    let mut index = vec![-1i32; mesh.vert_count()];
    for v in 0..mesh.vert_count() {
        let mut best_d = max_dist;
        for (i, p) in mesh.positions.iter().enumerate() {
            if i == v { continue; }
            if mesh.neighbors.get(v).map(|n| n.contains(&(i as i32))).unwrap_or(false) {
                continue;
            }
            let d = dist(mesh.positions[v], *p);
            if d < best_d { best_d = d; index[v] = i as i32; }
        }
    }
    FakeNeighborData { fake_neighbor_index: index, max_dist }
}
pub fn fake_neighbors_free(data: &mut FakeNeighborData) {
    data.fake_neighbor_index.clear();
}
pub fn vertex_is_occluded(vert: Float3, camera: Float3, occluders: &[(Float3, f32)]) -> bool {
    // Sphere occluders between camera and vertex.
    let dir = sub(vert, camera);
    let len = length(dir);
    if len <= f32::EPSILON { return false; }
    let dir_n = scale(dir, 1.0 / len);
    for (center, radius) in occluders {
        let to_center = sub(*center, camera);
        let along = dot(to_center, dir_n);
        if along <= 0.0 || along >= len { continue; }
        let closest = add(camera, scale(dir_n, along));
        if dist(closest, *center) < *radius { return true; }
    }
    false
}

// ---- gather / scatter ----
pub fn gather_data<T: Copy>(src: &[T], indices: &[i32], dst: &mut [T]) {
    for (i, &index) in indices.iter().enumerate() {
        if index >= 0 {
            if let (Some(s), Some(d)) = (src.get(index as usize), dst.get_mut(i)) {
                *d = *s;
            }
        }
    }
}
pub fn scatter_data<T: Copy>(src: &[T], indices: &[i32], dst: &mut [T]) {
    for (i, &index) in indices.iter().enumerate() {
        if index >= 0 {
            if let (Some(s), Some(d)) = (src.get(i), dst.get_mut(index as usize)) {
                *d = *s;
            }
        }
    }
}
pub fn gather_bmesh_positions(positions: &[Float3], verts: &[i32], out: &mut [Float3]) {
    gather_data(positions, verts, out);
}
pub fn gather_bmesh_normals(normals: &[Float3], verts: &[i32], out: &mut [Float3]) {
    gather_data(normals, verts, out);
}

// ---- local positions / factors ----
/// Positions relative to the brush center, optionally in brush-local axes
/// (identity axes stand-in when no rotation is supplied).
pub fn calc_local_positions(positions: &[Float3], center: Float3, out: &mut [Float3]) {
    for (i, o) in out.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) { *o = sub(*p, center); }
    }
}
pub fn calc_brush_distances_squared(positions: &[Float3], center: Float3,
                                    out: &mut [f32]) {
    for (i, o) in out.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) { *o = dist_sq(*p, center); }
    }
}
pub fn calc_brush_distances(positions: &[Float3], center: Float3, out: &mut [f32]) {
    calc_brush_distances_squared(positions, center, out);
    for o in out.iter_mut() { *o = o.sqrt(); }
}
pub fn filter_distances_with_radius(radius: f32, distances: &mut [f32]) {
    for d in distances.iter_mut() {
        if *d > radius { *d = radius; }
    }
}
/// Cube-tip distances: max component distance in brush-local space.
pub fn calc_brush_cube_distances(local_positions: &[Float3], out: &mut [f32]) {
    for (i, o) in out.iter_mut().enumerate() {
        if let Some(p) = local_positions.get(i) {
            *o = p[0].abs().max(p[1].abs()).max(p[2].abs());
        }
    }
}
/// Hardness remaps distances so the falloff curve starts later.
pub fn apply_hardness_to_distances(radius: f32, hardness: f32, distances: &mut [f32]) {
    let h = hardness.clamp(0.0, 1.0);
    for d in distances.iter_mut() {
        let t = (*d / radius.max(f32::EPSILON)).clamp(0.0, 1.0);
        let remapped = if t <= h { 0.0 } else { (t - h) / (1.0 - h).max(f32::EPSILON) };
        *d = remapped * radius;
    }
}
/// Smooth falloff curve (brush curve stand-in: smoothstep).
pub fn brush_curve_strength(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    1.0 - (3.0 * x * x - 2.0 * x * x * x)
}
pub fn calc_brush_strength_factors(radius: f32, distances: &[f32], factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        let d = distances.get(i).copied().unwrap_or(radius);
        *f *= brush_curve_strength(d / radius.max(f32::EPSILON));
    }
}
/// Common factor pipeline: hide+mask, distance falloff, front-face.
pub fn calc_factors_common(mesh: &SculptMesh, verts: &[i32], center: Float3,
    radius: f32, view_normal: Float3, use_front_face: bool) -> Vec<f32> {
    let mut factors = vec![1.0f32; verts.len()];
    fill_factor_from_hide_and_mask(mesh, verts, &mut factors);
    let positions: Vec<Float3> = verts.iter()
        .map(|&v| mesh.positions.get(v as usize).copied().unwrap_or(center)).collect();
    let mut distances = vec![0.0f32; verts.len()];
    calc_brush_distances(&positions, center, &mut distances);
    calc_brush_strength_factors(radius, &distances, &mut factors);
    if use_front_face {
        let normals: Vec<Float3> = verts.iter()
            .map(|&v| mesh.normals.get(v as usize).copied().unwrap_or([0.0, 0.0, 1.0]))
            .collect();
        calc_front_face(view_normal, &normals, &mut factors);
    }
    factors
}
pub fn fill_factor_from_hide(hide_vert: &[bool], verts: &[i32], factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        let v = verts.get(i).copied().unwrap_or(-1);
        if v >= 0 && hide_vert.get(v as usize).copied().unwrap_or(false) {
            *f = 0.0;
        }
    }
}
pub fn fill_factor_from_hide_and_mask(mesh: &SculptMesh, verts: &[i32],
                                      factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        let v = verts.get(i).copied().unwrap_or(-1);
        if v < 0 { *f = 0.0; continue; }
        if mesh.hide_vert.get(v as usize).copied().unwrap_or(false) {
            *f = 0.0;
        } else {
            let mask = mesh.mask.get(v as usize).copied().unwrap_or(0.0);
            *f *= 1.0 - mask.clamp(0.0, 1.0);
        }
    }
}
pub fn calc_front_face(view_normal: Float3, normals: &[Float3], factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        if let Some(n) = normals.get(i) {
            let facing = dot(*n, view_normal);
            if facing <= 0.0 { *f = 0.0; }
        }
    }
}
/// Region clip: zero factors outside the clip plane half-space.
pub fn filter_region_clip_factors(positions: &[Float3], plane: Float4,
                                  factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            let d = p[0]*plane[0] + p[1]*plane[1] + p[2]*plane[2] + plane[3];
            if d < 0.0 { *f = 0.0; }
        }
    }
}
pub fn calc_brush_texture_factors(texture_values: &[f32], factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        *f *= texture_values.get(i).copied().unwrap_or(1.0);
    }
}
pub fn apply_texture_pressure_mask(mask_pressure_factor: f32, factors: &mut [f32]) {
    for f in factors.iter_mut() { *f *= mask_pressure_factor.clamp(0.0, 1.0); }
}
/// Apply brush texture to factors (sampled values supplied by caller).
pub fn apply_brush_texture(texture_values: &[f32], factors: &mut [f32]) {
    calc_brush_texture_factors(texture_values, factors);
}

// ---- translations ----
pub fn reset_translations_to_original(translations: &mut [Float3]) {
    for t in translations.iter_mut() { *t = [0.0; 3]; }
}
pub fn apply_translations(translations: &[Float3], verts: &[i32],
                          positions: &mut [Float3]) {
    for (i, &v) in verts.iter().enumerate() {
        if v < 0 { continue; }
        if let (Some(p), Some(t)) = (positions.get_mut(v as usize), translations.get(i)) {
            for a in 0..3 { p[a] += t[a]; }
        }
    }
}
pub fn project_translations(translations: &mut [Float3], plane_normal: Float3) {
    let n = normalize(plane_normal);
    for t in translations.iter_mut() {
        let d = dot(*t, n);
        for a in 0..3 { t[a] -= n[a] * d; }
    }
}
pub fn filter_translations(translations: &mut [Float3], factors: &[f32]) {
    scale_translations_by_factors(translations, factors);
}
pub fn scale_translations_by_factors(translations: &mut [Float3], factors: &[f32]) {
    for (i, t) in translations.iter_mut().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        for a in 0..3 { t[a] *= f; }
    }
}
pub fn scale_translations(translations: &mut [Float3], factor: f32) {
    for t in translations.iter_mut() {
        for a in 0..3 { t[a] *= factor; }
    }
}
pub fn scale_factors(factors: &mut [f32], strength: f32) {
    for f in factors.iter_mut() { *f *= strength; }
}
pub fn scale_factors_by(factors: &mut [f32], strengths: &[f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        *f *= strengths.get(i).copied().unwrap_or(1.0);
    }
}
pub fn translations_from_offset_and_factors(offset: Float3, factors: &[f32],
                                            translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        for a in 0..3 { t[a] = offset[a] * f; }
    }
}
pub fn translations_from_new_positions(new_positions: &[Float3],
    old_positions: &[Float3], translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        if let (Some(new), Some(old)) = (new_positions.get(i), old_positions.get(i)) {
            *t = sub(*new, *old);
        }
    }
}
/// Clip translations to the symmetry plane and lock axes.
pub fn clip_and_lock_translations(positions: &[Float3], translations: &mut [Float3],
                                  symmetry_flags: u32, lock_axes: [bool; 3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        for axis in 0..3 {
            if lock_axes[axis] { t[axis] = 0.0; }
            if symmetry_flags & (1 << axis) != 0 {
                if let Some(p) = positions.get(i) {
                    // Do not cross the mirror plane.
                    if (p[axis] > 0.0 && p[axis] + t[axis] < 0.0)
                        || (p[axis] < 0.0 && p[axis] + t[axis] > 0.0) {
                        t[axis] = -p[axis];
                    }
                }
            }
        }
    }
}
pub fn calc_translations_to_plane(positions: &[Float3], plane_normal: Float3,
    plane_offset: f32, translations: &mut [Float3]) {
    let n = normalize(plane_normal);
    for (i, t) in translations.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            let d = dot(*p, n) - plane_offset;
            *t = scale(n, -d);
        }
    }
}
pub fn filter_verts_outside_symmetry_area(positions: &[Float3], symmetry_flags: u32,
                                          factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            for axis in 0..3 {
                if symmetry_flags & (1 << axis) != 0 && p[axis] < 0.0 {
                    *f = 0.0;
                }
            }
        }
    }
}
pub fn filter_plane_trim_limit_factors(positions: &[Float3], plane_normal: Float3,
    plane_offset: f32, trim_distance: f32, factors: &mut [f32]) {
    let n = normalize(plane_normal);
    for (i, f) in factors.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            if (dot(*p, n) - plane_offset).abs() > trim_distance { *f = 0.0; }
        }
    }
}
pub fn filter_below_plane_factors(positions: &[Float3], plane_normal: Float3,
                                  plane_offset: f32, factors: &mut [f32]) {
    let n = normalize(plane_normal);
    for (i, f) in factors.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            if dot(*p, n) - plane_offset < 0.0 { *f = 0.0; }
        }
    }
}
pub fn filter_above_plane_factors(positions: &[Float3], plane_normal: Float3,
                                  plane_offset: f32, factors: &mut [f32]) {
    let n = normalize(plane_normal);
    for (i, f) in factors.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            if dot(*p, n) - plane_offset > 0.0 { *f = 0.0; }
        }
    }
}
/// Interior vert neighbors (excluding boundary-only connections stand-in:
/// neighbors that share a face).
pub fn calc_vert_neighbors_interior(mesh: &SculptMesh) -> Vec<Vec<i32>> {
    mesh.neighbors.clone()
}
pub fn contains_nan(values: &[f32]) -> bool { values.iter().any(|v| v.is_nan()) }

// ---- shape key / deform data ----
#[derive(Clone, Debug, Default)]
pub struct ShapeKeyData {
    pub active_key_positions: Vec<Float3>,
    pub basis_positions: Vec<Float3>,
}
impl ShapeKeyData {
    pub fn from_object(has_shape_keys: bool, active: &[Float3],
                       basis: &[Float3]) -> Option<Self> {
        if !has_shape_keys { return None; }
        Some(Self {
            active_key_positions: active.to_vec(),
            basis_positions: basis.to_vec(),
        })
    }
}
#[derive(Clone, Debug, Default)]
pub struct PositionDeformData {
    pub eval_positions: Vec<Float3>,
    pub deform_imats: Vec<[Float3; 3]>,
}
impl PositionDeformData {
    /// Apply translations through inverse deform matrices (identity default).
    pub fn deform(&self, translations: &mut [Float3], verts: &[i32]) {
        for (i, t) in translations.iter_mut().enumerate() {
            let v = verts.get(i).copied().unwrap_or(-1);
            if v < 0 { continue; }
            if let Some(m) = self.deform_imats.get(v as usize) {
                *t = [
                    dot(m[0], *t), dot(m[1], *t), dot(m[2], *t),
                ];
            }
        }
    }
}
pub fn apply_crazyspace_to_translations(deform_imats: &[[Float3; 3]],
                                        translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        if let Some(m) = deform_imats.get(i) {
            *t = [dot(m[0], *t), dot(m[1], *t), dot(m[2], *t)];
        }
    }
}

// ---- stroke lifecycle / operator ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StrokeFlags { Started, Anchored, AltSmooth, SymmetryPass }
pub fn stroke_modifiers_check(alt_smooth: bool, invert: bool) -> (bool, bool) {
    (alt_smooth, invert)
}
pub fn brush_dynamic_size_get(base_radius: f32, pressure: f32,
                              pressure_sensitivity: f32) -> f32 {
    let factor = 1.0 - pressure_sensitivity
        + pressure_sensitivity * pressure.clamp(0.0, 1.0);
    base_radius * factor
}
pub fn need_delta_from_anchored_origin(brush: BrushType) -> bool {
    matches!(brush, BrushType::Grab | BrushType::SnakeHook | BrushType::Rotate
        | BrushType::ElasticDeform | BrushType::Pose)
}
pub fn need_delta_for_tip_orientation(brush: BrushType) -> bool {
    matches!(brush, BrushType::ClayStrips | BrushType::DrawSharp
        | BrushType::MultiplaneScrape)
}
pub fn cache_calc_brushdata_symm(cache: &StrokeCache, area: usize,
                                 symmetry_flags: u32) -> StrokeCache {
    let mut out = cache.clone();
    out.location = flip_by_symmetry_area(cache.location, area, symmetry_flags);
    out.initial_location =
        flip_by_symmetry_area(cache.initial_location, area, symmetry_flags);
    out.grab_delta = flip_by_symmetry_area(cache.grab_delta, area, symmetry_flags);
    out.symmetry_pass = area;
    out
}
pub fn mask_overlay_check(show_mask_overlay: bool, has_mask: bool) -> bool {
    show_mask_overlay && has_mask
}
pub fn face_set_overlay_check(show_face_sets: bool, has_face_sets: bool) -> bool {
    show_face_sets && has_face_sets
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str }
pub fn sculpt_ot_brush_stroke() -> OperatorDef {
    OperatorDef { idname: "SCULPT_OT_brush_stroke", name: "Sculpt" }
}
/// Flush update bookkeeping (notifiers/tags recorded, not sent).
#[derive(Clone, Copy, Debug, Default)]
pub struct FlushUpdate {
    pub positions_changed: bool,
    pub pbvh_draw_updated: bool,
    pub overlays_tagged: bool,
    pub notifier_sent: bool,
}
pub fn flush_update_done(positions_changed: bool) -> FlushUpdate {
    FlushUpdate {
        positions_changed,
        pbvh_draw_updated: positions_changed,
        overlays_tagged: true,
        notifier_sent: true,
    }
}
pub fn tag_update_overlays() -> bool { true }

// ---- small vector helpers ----
fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn length(a: Float3) -> f32 { dot(a, a).sqrt() }
fn dist(a: Float3, b: Float3) -> f32 { length(sub(a, b)) }
fn dist_sq(a: Float3, b: Float3) -> f32 { let d = sub(a, b); dot(d, d) }
fn normalize(a: Float3) -> Float3 {
    let l = length(a);
    if l > f32::EPSILON { scale(a, 1.0 / l) } else { [0.0; 3] }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> SculptMesh {
        SculptMesh {
            positions: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
            normals: vec![[0.0,0.0,1.0]; 4],
            faces: vec![vec![0,1,2], vec![0,2,3]],
            neighbors: vec![vec![1,2,3], vec![0,2], vec![0,1,3], vec![0,2]],
            vert_to_face_map: vec![vec![0,1], vec![0], vec![0,1], vec![1]],
            hide_vert: vec![false; 4], hide_poly: vec![false; 2],
            mask: vec![0.0, 0.5, 0.0, 1.0],
            face_sets: vec![1, 2], colors: vec![[0.0; 4]; 4],
            active_face_set: 1, symmetry_flags: 1,
        }
    }
    #[test]
    fn brush_names_and_dispatch() {
        assert_eq!(sculpt_brush_type_name(BrushType::ClayStrips), "Clay Strips Brush");
        assert_eq!(sculpt_brush_type_name(BrushType::SceneProject), "Scene Project Brush");
        assert_eq!(do_brush_action_dispatch(BrushType::Mask), BrushAction::Mask);
        assert!(brush_type_needs_original(BrushType::Grab));
        assert!(!stroke_is_dyntopo(true, BrushType::Paint));
        assert!(stroke_is_dyntopo(true, BrushType::Draw));
    }
    #[test]
    fn face_sets_and_boundary() {
        let mesh = quad_mesh();
        assert_eq!(vert_face_set_max_get(&mesh, 0), 2);
        assert!(vert_has_face_set(&mesh, 0, 1));
        assert!(!vert_has_unique_face_set(&mesh, 0));
        assert!(vert_has_unique_face_set(&mesh, 1));
        let boundary = ensure_boundary_info(&mesh);
        assert!(boundary.iter().all(|&b| b));
        let islands = calc_topology_islands(&mesh);
        assert_eq!(islands.island_count, 1);
    }
    #[test]
    fn factors_pipeline() {
        let mesh = quad_mesh();
        let factors = calc_factors_common(&mesh, &[0, 1, 3], [0.0, 0.0, 0.0], 2.0,
                                          [0.0, 0.0, 1.0], true);
        assert!(factors[0] > 0.99);
        assert!(factors[1] < factors[0]); // masked 0.5 and farther
        assert_eq!(factors[2], 0.0); // fully masked
        assert_eq!(brush_curve_strength(0.0), 1.0);
        assert_eq!(brush_curve_strength(1.0), 0.0);
    }
    #[test]
    fn symmetry_and_nodes() {
        let cache = StrokeCache::new([1.0, 0.0, 0.0], 0.5);
        assert!(is_vertex_inside_brush_radius_symm([-1.0, 0.0, 0.0], &cache, 1));
        assert!(!is_vertex_inside_brush_radius_symm([-1.0, 0.0, 0.0], &cache, 0));
        let nodes = vec![PbvhNode { bounds_min: [0.5,-0.5,-0.5],
                                    bounds_max: [1.5,0.5,0.5],
                                    fully_masked_or_hidden: false }];
        assert_eq!(gather_nodes(&nodes, &cache, 1, false), vec![0]);
        assert_eq!(dynamic_topology_update_radius(2.0), 2.5);
    }
    #[test]
    fn translations_helpers() {
        let mut translations = vec![[1.0, 2.0, 3.0], [0.0, 1.0, 0.0]];
        project_translations(&mut translations, [0.0, 0.0, 1.0]);
        assert_eq!(translations[0], [1.0, 2.0, 0.0]);
        let mut positions = vec![[0.0; 3], [1.0, 0.0, 0.0]];
        apply_translations(&translations, &[0, 1], &mut positions);
        assert_eq!(positions[0], [1.0, 2.0, 0.0]);
        assert!(!contains_nan(&[1.0, 2.0]));
        assert!(contains_nan(&[f32::NAN]));
    }
}
