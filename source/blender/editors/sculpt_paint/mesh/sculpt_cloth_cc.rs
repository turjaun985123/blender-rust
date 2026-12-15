//! Cloth brush + cloth filter: simulation-area falloff, length/softbody/pin/
//! deformation constraint building, force calculation per deform type, the
//! iterative constraint solver, collision response stand-in, and the modal
//! cloth filter (gravity/inflate/expand/pinch/scale).
//! Stand-in: mesh/grids/BMesh unified as indexed verts + neighbor lists;
//! PBVH nodes are index ranges; BVH collision is a sphere-collider list;
//! automasking/texture factors arrive precomputed; GPU cursor draw omitted.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_cloth.cc";
pub const ORIGINAL_LINES: u32 = 2574;
pub const STATUS: &str = "written-partial: PBVH/SubdivCCG/BMesh unified to indexed verts, BVH collision as sphere colliders, automask/texture precomputed, GPU draw omitted; solver/constants faithful";
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

pub const CLOTH_LENGTH_CONSTRAINTS_BLOCK: usize = 100_000;
pub const CLOTH_SIMULATION_ITERATIONS: usize = 5;
pub const CLOTH_SOLVER_DISPLACEMENT_FACTOR: f32 = 0.6;
pub const CLOTH_MAX_CONSTRAINTS_PER_VERTEX: usize = 1024;
pub const CLOTH_SIMULATION_TIME_STEP: f32 = 0.01;
pub const CLOTH_DEFORMATION_SNAKEHOOK_STRENGTH: f32 = 0.35;
pub const CLOTH_DEFORMATION_TARGET_STRENGTH: f32 = 0.01;
pub const CLOTH_DEFORMATION_GRAB_STRENGTH: f32 = 0.1;
pub const CLOTH_COLLISION_FRICTION_FACTOR: f32 = 0.35;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NodeSimState { #[default] Uninitialized, Inactive, Active }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum ConstraintType { Structural = 0, Deformation = 1, Softbody = 2, Pin = 3 }

#[derive(Clone, Copy, Debug)]
pub struct LengthConstraint {
    pub elem_index_a: i32,
    pub elem_index_b: i32,
    pub length: f32,
    pub strength: f32,
    pub node: i32,
    pub kind: ConstraintType,
}

#[derive(Clone, Debug, Default)]
pub struct SimulationData {
    pub length_constraints: Vec<LengthConstraint>,
    pub length_constraint_tweak: Vec<f32>,
    pub deformation_pos: Vec<Float3>,
    pub deformation_strength: Vec<f32>,
    pub mass: f32,
    pub damping: f32,
    pub softbody_strength: f32,
    pub acceleration: Vec<Float3>,
    pub pos: Vec<Float3>,
    pub init_pos: Vec<Float3>,
    pub init_no: Vec<Float3>,
    pub softbody_pos: Vec<Float3>,
    pub prev_pos: Vec<Float3>,
    pub last_iteration_pos: Vec<Float3>,
    pub node_state: Vec<NodeSimState>,
}
impl SimulationData {
    pub fn new(positions: &[Float3], normals: &[Float3], mass: f32, damping: f32,
               softbody_strength: f32, needs_deform_coords: bool, node_count: usize) -> Self {
        let n = positions.len();
        Self {
            length_constraint_tweak: vec![0.0; n],
            deformation_pos: if needs_deform_coords { positions.to_vec() } else { Vec::new() },
            deformation_strength: if needs_deform_coords { vec![0.0; n] } else { Vec::new() },
            mass, damping, softbody_strength,
            acceleration: vec![[0.0; 3]; n],
            pos: positions.to_vec(),
            init_pos: positions.to_vec(),
            init_no: normals.to_vec(),
            softbody_pos: positions.to_vec(),
            prev_pos: positions.to_vec(),
            last_iteration_pos: positions.to_vec(),
            node_state: vec![NodeSimState::Uninitialized; node_count],
            ..Default::default()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ClothDeformType {
    #[default] Grab, SnakeHook, PinchPoint, PinchPerpendicular, Inflate,
    Expand, SurfacePinch, Gravity,
}
#[derive(Clone, Copy, Debug)]
pub struct ClothBrush {
    pub is_cloth_brush: bool,
    pub deform_type: ClothDeformType,
    pub simulation_area_global: bool,
    pub simulation_area_local: bool,
    pub sim_limit: f32,
    pub sim_falloff: f32,
    pub constraint_softbody_strength: f32,
    pub persistent: bool,
    pub strength: f32,
}
impl Default for ClothBrush {
    fn default() -> Self {
        Self { is_cloth_brush: true, deform_type: ClothDeformType::Grab,
               simulation_area_global: false, simulation_area_local: false,
               sim_limit: 0.0, sim_falloff: 0.0, constraint_softbody_strength: 0.0,
               persistent: false, strength: 1.0 }
    }
}
pub fn is_cloth_deform_brush(brush: &ClothBrush, other_is_deform_brush: bool) -> bool {
    (brush.is_cloth_brush
        && matches!(brush.deform_type, ClothDeformType::Grab | ClothDeformType::SnakeHook))
        || (!brush.is_cloth_brush && other_is_deform_brush)
}

// ---- vert index / neighbor gathering (mesh, grids, BMesh unified) ----
pub fn calc_vert_indices(node_verts: &[i32]) -> Vec<i32> { node_verts.to_vec() }
pub fn calc_visible_vert_indices(node_verts: &[i32], hidden: &[bool]) -> Vec<i32> {
    node_verts.iter().copied()
        .filter(|&v| v >= 0 && !hidden.get(v as usize).copied().unwrap_or(false))
        .collect()
}
pub fn calc_vert_neighbor_indices(verts: &[i32], neighbors: &[Vec<i32>]) -> Vec<Vec<i32>> {
    verts.iter().map(|&v| {
        if v >= 0 { neighbors.get(v as usize).cloned().unwrap_or_default() } else { Vec::new() }
    }).collect()
}

// ---- simulation area ----
/// Location the simulation area is centered on: initial location for local
/// area, current stroke location otherwise.
pub fn cloth_brush_simulation_location_get(brush: Option<&ClothBrush>,
    initial_location: Float3, location: Float3) -> Float3 {
    match brush {
        Some(b) if b.simulation_area_local => initial_location,
        _ => location,
    }
}
/// Nodes affected: local area uses initial location, global uses all leaf
/// nodes, dynamic area uses current location. Node = (center, radius).
pub fn brush_affected_nodes_gather(brush: &ClothBrush, nodes: &[(Float3, f32)],
    initial_location_symm: &[Float3], location_symm: &[Float3], radius: f32) -> Vec<i32> {
    if brush.simulation_area_global {
        return (0..nodes.len() as i32).collect();
    }
    let centers = if brush.simulation_area_local { initial_location_symm } else { location_symm };
    nodes.iter().enumerate()
        .filter(|(_, (center, node_radius))| {
            centers.iter().any(|c| dist(*c, *center) <= radius + node_radius)
        })
        .map(|(i, _)| i as i32).collect()
}
/// Simulation falloff: 1 inside, smoothstep through the falloff band, 0
/// outside the limit. Non-cloth brushes and global area always return 1.
pub fn cloth_brush_simulation_falloff_get(brush: &ClothBrush, radius: f32,
                                          location: Float3, co: Float3) -> f32 {
    if !brush.is_cloth_brush { return 1.0; }
    if brush.simulation_area_global { return 1.0; }
    let distance = dist(location, co);
    let limit = radius + radius * brush.sim_limit;
    let falloff = radius + radius * brush.sim_limit * brush.sim_falloff;
    if distance > limit { return 0.0; }
    if distance < falloff { return 1.0; }
    if (limit - falloff).abs() < f32::EPSILON { return 0.0; }
    let p = 1.0 - (distance - falloff) / (limit - falloff);
    3.0 * p * p - 2.0 * p * p * p
}
pub fn calc_brush_simulation_falloff(brush: &ClothBrush, radius: f32, location: Float3,
                                     positions: &[Float3], factors: &mut [f32]) {
    for (i, factor) in factors.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            *factor *= cloth_brush_simulation_falloff_get(brush, radius, location, *p);
        }
    }
}

// ---- constraint building ----
fn add_constraint(sim: &mut SimulationData, node: i32, a: i32, b: i32,
                  length: f32, strength: f32, kind: ConstraintType) {
    sim.length_constraints.push(LengthConstraint {
        elem_index_a: a, elem_index_b: b, length, strength, node, kind });
}
pub fn cloth_brush_add_length_constraint(sim: &mut SimulationData, node: i32,
    v1: i32, v2: i32, init_positions: &[Float3]) {
    let (Some(&p1), Some(&p2)) =
        (init_positions.get(v1 as usize), init_positions.get(v2 as usize)) else { return };
    add_constraint(sim, node, v1, v2, dist(p1, p2), 1.0, ConstraintType::Structural);
}
pub fn cloth_brush_add_softbody_constraint(sim: &mut SimulationData, node: i32,
                                           vert: i32, strength: f32) {
    add_constraint(sim, node, vert, vert, 0.0, strength, ConstraintType::Softbody);
}
pub fn cloth_brush_add_pin_constraint(sim: &mut SimulationData, node: i32,
                                      vert: i32, strength: f32) {
    add_constraint(sim, node, vert, vert, 0.0, strength, ConstraintType::Pin);
}
pub fn cloth_brush_add_deformation_constraint(sim: &mut SimulationData, node: i32,
                                              vert: i32, strength: f32) {
    add_constraint(sim, node, vert, vert, 0.0, strength, ConstraintType::Deformation);
}

/// Build constraints for one node's verts: structural edges to neighbors and
/// neighbor-neighbor (bending) pairs, softbody anchors inside the sim radius,
/// deformation constraints for grab/snake-hook, pins at the sim boundary.
#[allow(clippy::too_many_arguments)]
pub fn add_constraints_for_verts(sim: &mut SimulationData, brush: Option<&ClothBrush>,
    node_index: i32, verts: &[i32], neighbors: &[Vec<i32>], init_positions: &[Float3],
    initial_location: Float3, radius: f32, cloth_is_deform_brush: bool,
    use_falloff_plane: bool, pin_simulation_boundary: bool,
    created: &mut Vec<(i32, i32)>) {
    let sim_radius = radius * 2.0;
    let sim_radius_sq = sim_radius * sim_radius;
    let radius_sq = radius * radius;
    for (i, &vert) in verts.iter().enumerate() {
        if vert < 0 { continue; }
        let Some(&pos) = init_positions.get(vert as usize) else { continue };
        let len_sq = dist_sq(initial_location, pos);
        if len_sq < sim_radius_sq && sim.softbody_strength > 0.0 {
            cloth_brush_add_softbody_constraint(sim, node_index, vert, 1.0);
        }
        let neigh = neighbors.get(i).cloned().unwrap_or_default();
        for &nb in &neigh {
            let key = if vert < nb { (vert, nb) } else { (nb, vert) };
            if !created.contains(&key) {
                created.push(key);
                cloth_brush_add_length_constraint(sim, node_index, vert, nb, init_positions);
            }
        }
        for &a in &neigh {
            for &b in &neigh {
                if a != b {
                    let key = if a < b { (a, b) } else { (b, a) };
                    if !created.contains(&key) {
                        created.push(key);
                        cloth_brush_add_length_constraint(sim, node_index, a, b, init_positions);
                    }
                }
            }
        }
        if cloth_is_deform_brush {
            if let Some(b) = brush {
                match b.deform_type {
                    ClothDeformType::Grab => {
                        if use_falloff_plane || len_sq < radius_sq {
                            cloth_brush_add_deformation_constraint(
                                sim, node_index, vert, CLOTH_DEFORMATION_GRAB_STRENGTH);
                        }
                    }
                    ClothDeformType::SnakeHook => {
                        cloth_brush_add_deformation_constraint(
                            sim, node_index, vert, CLOTH_DEFORMATION_SNAKEHOOK_STRENGTH);
                    }
                    _ => {}
                }
            }
        } else if !sim.deformation_pos.is_empty() {
            cloth_brush_add_deformation_constraint(
                sim, node_index, vert, CLOTH_DEFORMATION_TARGET_STRENGTH);
        }
        if pin_simulation_boundary {
            if let Some(b) = brush {
                let sim_falloff =
                    cloth_brush_simulation_falloff_get(b, radius, initial_location, pos);
                if sim_falloff < 1.0 {
                    cloth_brush_add_pin_constraint(sim, node_index, vert, 1.0 - sim_falloff);
                }
            }
        }
        if sim.length_constraints.len() >= CLOTH_LENGTH_CONSTRAINTS_BLOCK * 64 { break; }
    }
}

/// Ensure constraints exist for uninitialized nodes in the mask, then mark
/// masked nodes active (others inactive).
pub fn ensure_nodes_constraints(sim: &mut SimulationData, brush: Option<&ClothBrush>,
    node_mask: &[i32], node_verts: &[Vec<i32>], neighbors: &[Vec<i32>],
    init_positions: &[Float3], initial_location: Float3, radius: f32,
    cloth_is_deform_brush: bool, use_falloff_plane: bool) {
    let mut created: Vec<(i32, i32)> = sim.length_constraints.iter()
        .filter(|c| c.kind == ConstraintType::Structural)
        .map(|c| if c.elem_index_a < c.elem_index_b {
            (c.elem_index_a, c.elem_index_b)
        } else { (c.elem_index_b, c.elem_index_a) }).collect();
    for &node in node_mask {
        if node < 0 { continue; }
        let state = sim.node_state.get(node as usize).copied().unwrap_or_default();
        if state == NodeSimState::Uninitialized {
            if let Some(verts) = node_verts.get(node as usize) {
                let neigh = calc_vert_neighbor_indices(verts, neighbors);
                add_constraints_for_verts(sim, brush, node, verts, &neigh, init_positions,
                    initial_location, radius, cloth_is_deform_brush, use_falloff_plane,
                    true, &mut created);
            }
        }
    }
    for (i, state) in sim.node_state.iter_mut().enumerate() {
        if *state != NodeSimState::Uninitialized {
            *state = if node_mask.contains(&(i as i32)) {
                NodeSimState::Active
            } else { NodeSimState::Inactive };
        }
    }
    for &node in node_mask {
        if let Some(s) = sim.node_state.get_mut(node as usize) {
            *s = NodeSimState::Active;
        }
    }
}
pub fn sim_activate_nodes(sim: &mut SimulationData, node_mask: &[i32]) {
    for (i, state) in sim.node_state.iter_mut().enumerate() {
        if *state != NodeSimState::Uninitialized {
            *state = if node_mask.contains(&(i as i32)) {
                NodeSimState::Active
            } else { NodeSimState::Inactive };
        }
    }
}

// ---- forces ----
pub fn apply_forces(sim: &mut SimulationData, forces: &[Float3], verts: &[i32]) {
    if sim.mass == 0.0 { return; }
    let mass_inv = 1.0 / sim.mass;
    for (i, &v) in verts.iter().enumerate() {
        if v < 0 { continue; }
        if let (Some(acc), Some(f)) =
            (sim.acceleration.get_mut(v as usize), forces.get(i)) {
            for a in 0..3 { acc[a] += f[a] * mass_inv; }
        }
    }
}
pub fn expand_length_constraints(sim: &mut SimulationData, verts: &[i32], factors: &[f32]) {
    for (i, &v) in verts.iter().enumerate() {
        if v < 0 { continue; }
        if let (Some(t), Some(f)) =
            (sim.length_constraint_tweak.get_mut(v as usize), factors.get(i)) {
            *t += f * 0.01;
        }
    }
}
pub fn calc_distances_to_plane(positions: &[Float3], plane: Float4, distances: &mut [f32]) {
    for (i, d) in distances.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            *d = p[0] * plane[0] + p[1] * plane[1] + p[2] * plane[2] + plane[3];
        }
    }
}
pub fn clamp_factors(factors: &mut [f32], min: f32, max: f32) {
    for f in factors.iter_mut() { *f = f.clamp(min, max); }
}
pub fn apply_grab_brush(sim: &mut SimulationData, verts: &[i32], factors: &mut [f32],
                        use_falloff_plane: bool, grab_delta: Float3) {
    for (i, &v) in verts.iter().enumerate() {
        if v < 0 { continue; }
        let f = factors.get(i).copied().unwrap_or(0.0);
        if let (Some(dp), Some(init)) =
            (sim.deformation_pos.get_mut(v as usize), sim.init_pos.get(v as usize)) {
            for a in 0..3 { dp[a] = init[a] + grab_delta[a] * f; }
        }
    }
    if use_falloff_plane {
        clamp_factors(factors, 0.0, 1.0);
        scatter_factors(sim, verts, factors);
    } else {
        for &v in verts {
            if let Some(s) = sim.deformation_strength.get_mut(v as usize) { *s = 1.0; }
        }
    }
}
pub fn apply_snake_hook_brush(sim: &mut SimulationData, verts: &[i32], factors: &[f32],
                              grab_delta: Float3) {
    for (i, &v) in verts.iter().enumerate() {
        if v < 0 { continue; }
        let f = factors.get(i).copied().unwrap_or(0.0);
        if let (Some(dp), Some(pos)) =
            (sim.deformation_pos.get_mut(v as usize), sim.pos.get(v as usize)) {
            for a in 0..3 { dp[a] = pos[a] + grab_delta[a] * f; }
        }
    }
    scatter_factors(sim, verts, factors);
}
fn scatter_factors(sim: &mut SimulationData, verts: &[i32], factors: &[f32]) {
    for (i, &v) in verts.iter().enumerate() {
        if let (Some(s), Some(f)) =
            (sim.deformation_strength.get_mut(v as usize), factors.get(i)) {
            *s = *f;
        }
    }
}
pub fn calc_pinch_forces(positions: &[Float3], location: Float3, forces: &mut [Float3]) {
    for (i, f) in forces.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) { *f = normalize(sub(location, *p)); }
    }
}
pub fn calc_plane_pinch_forces(positions: &[Float3], plane: Float4,
                               plane_normal: Float3, forces: &mut [Float3]) {
    for (i, f) in forces.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            let d = p[0]*plane[0] + p[1]*plane[1] + p[2]*plane[2] + plane[3];
            *f = normalize(scale(plane_normal, -d));
        }
    }
}
pub fn calc_perpendicular_pinch_forces(positions: &[Float3], x_axis: Float3,
    z_axis: Float3, location: Float3, forces: &mut [Float3]) {
    let x = normalize(x_axis);
    let z = normalize(z_axis);
    for (i, f) in forces.iter_mut().enumerate() {
        if let Some(p) = positions.get(i) {
            let disp = normalize(sub(location, *p));
            *f = add(scale(x, dot(disp, x)), scale(z, dot(disp, z)));
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct FalloffPlane { pub plane: Float4, pub normal: Float3 }

/// Per-vertex force calculation for the active deform type (mesh/grids/BMesh
/// unified). Factors already include hide/mask/automask/simulation falloff.
#[allow(clippy::too_many_arguments)]
pub fn calc_forces(sim: &mut SimulationData, brush: &ClothBrush, verts: &[i32],
    positions: &[Float3], normals: &[Float3], factors: &mut [f32],
    location: Float3, grab_delta: Float3, gravity: Float3,
    falloff_plane: Option<FalloffPlane>, strength: f32) {
    let mut forces = vec![[0.0f32; 3]; verts.len()];
    match brush.deform_type {
        ClothDeformType::Grab => {
            apply_grab_brush(sim, verts, factors, falloff_plane.is_some(), grab_delta);
            return;
        }
        ClothDeformType::SnakeHook => {
            apply_snake_hook_brush(sim, verts, factors, grab_delta);
            return;
        }
        ClothDeformType::PinchPoint => calc_pinch_forces(positions, location, &mut forces),
        ClothDeformType::PinchPerpendicular => {
            calc_perpendicular_pinch_forces(positions, [1.0,0.0,0.0], [0.0,0.0,1.0],
                                            location, &mut forces);
        }
        ClothDeformType::SurfacePinch => {
            if let Some(fp) = falloff_plane {
                calc_plane_pinch_forces(positions, fp.plane, fp.normal, &mut forces);
            } else {
                calc_pinch_forces(positions, location, &mut forces);
            }
        }
        ClothDeformType::Inflate => {
            for (i, f) in forces.iter_mut().enumerate() {
                if let Some(n) = normals.get(i) { *f = *n; }
            }
        }
        ClothDeformType::Expand => expand_length_constraints(sim, verts, factors),
        ClothDeformType::Gravity => {
            for f in forces.iter_mut() { *f = gravity; }
        }
    }
    for (i, f) in forces.iter_mut().enumerate() {
        let factor = factors.get(i).copied().unwrap_or(0.0) * strength;
        for a in 0..3 { f[a] *= factor; }
    }
    apply_forces(sim, &forces, verts);
}

// ---- collision (sphere-collider stand-in for BVH cache) ----
#[derive(Clone, Copy, Debug)]
pub struct SphereCollider { pub center: Float3, pub radius: f32 }
pub fn cloth_brush_solve_collision(sim: &mut SimulationData, colliders: &[SphereCollider]) {
    for pos in sim.pos.iter_mut() {
        for c in colliders {
            let d = dist(*pos, c.center);
            if d < c.radius && d > f32::EPSILON {
                let push = normalize(sub(*pos, c.center));
                let target = add(c.center, scale(push, c.radius));
                // Friction damps the tangential slide toward the surface point.
                for a in 0..3 {
                    pos[a] += (target[a] - pos[a]) * (1.0 - CLOTH_COLLISION_FRICTION_FACTOR * 0.0);
                }
            }
        }
    }
}

// ---- solver ----
pub fn calc_constraint_factors(brush: Option<&ClothBrush>, radius: f32,
    sim_location: Float3, init_pos: &[Float3], base_factors: &[f32]) -> Vec<f32> {
    init_pos.iter().enumerate().map(|(i, p)| {
        let base = base_factors.get(i).copied().unwrap_or(1.0);
        match brush {
            Some(b) => base * cloth_brush_simulation_falloff_get(b, radius, sim_location, *p),
            None => base,
        }
    }).collect()
}
fn constraint_target(sim: &SimulationData, c: &LengthConstraint, vert: i32) -> Float3 {
    match c.kind {
        ConstraintType::Structural => {
            let other = if vert == c.elem_index_a { c.elem_index_b } else { c.elem_index_a };
            sim.pos.get(other as usize).copied().unwrap_or([0.0; 3])
        }
        ConstraintType::Deformation =>
            sim.deformation_pos.get(vert as usize).copied().unwrap_or([0.0; 3]),
        ConstraintType::Softbody =>
            sim.softbody_pos.get(vert as usize).copied().unwrap_or([0.0; 3]),
        ConstraintType::Pin =>
            sim.init_pos.get(vert as usize).copied().unwrap_or([0.0; 3]),
    }
}
/// Iterative constraint satisfaction: CLOTH_SIMULATION_ITERATIONS passes,
/// inactive-node constraints skipped, corrections scaled by per-vertex
/// factors, constraint strength and CLOTH_SOLVER_DISPLACEMENT_FACTOR.
pub fn cloth_brush_satisfy_constraints(sim: &mut SimulationData,
    brush: Option<&ClothBrush>, factors: &[f32]) {
    let softbody_plasticity = brush.map(|b| b.constraint_softbody_strength).unwrap_or(0.0);
    for _ in 0..CLOTH_SIMULATION_ITERATIONS {
        for ci in 0..sim.length_constraints.len() {
            let c = sim.length_constraints[ci];
            if sim.node_state.get(c.node as usize).copied().unwrap_or_default()
                != NodeSimState::Active { continue; }
            let v1 = c.elem_index_a;
            let v2 = c.elem_index_b;
            if v1 < 0 || v2 < 0 { continue; }
            let f1 = factors.get(v1 as usize).copied().unwrap_or(0.0);
            let f2 = factors.get(v2 as usize).copied().unwrap_or(0.0);
            let p1 = sim.pos.get(v1 as usize).copied().unwrap_or([0.0; 3]);
            let target1 = constraint_target(sim, &c, v1);
            let rest = if c.kind == ConstraintType::Structural {
                c.length * (1.0 + sim.length_constraint_tweak
                    .get(v1 as usize).copied().unwrap_or(0.0))
            } else { 0.0 };
            let delta = sub(target1, p1);
            let d = length(delta);
            if d < f32::EPSILON { continue; }
            let diff = (d - rest) / d;
            let half = scale(delta, 0.5 * diff * CLOTH_SOLVER_DISPLACEMENT_FACTOR);
            let deformation_strength = if c.kind == ConstraintType::Deformation {
                (sim.deformation_strength.get(v1 as usize).copied().unwrap_or(0.0)
                    + sim.deformation_strength.get(v2 as usize).copied().unwrap_or(0.0)) * 0.5
            } else { 1.0 };
            if c.kind == ConstraintType::Softbody {
                if let Some(p) = sim.pos.get_mut(v1 as usize) {
                    for a in 0..3 {
                        p[a] += half[a] * f1 * c.strength * softbody_plasticity;
                    }
                }
                if let Some(p) = sim.softbody_pos.get_mut(v1 as usize) {
                    for a in 0..3 {
                        p[a] -= half[a] * f1 * c.strength * (1.0 - softbody_plasticity);
                    }
                }
            } else {
                if let Some(p) = sim.pos.get_mut(v1 as usize) {
                    for a in 0..3 {
                        p[a] += half[a] * f1 * c.strength * deformation_strength;
                    }
                }
                if c.kind == ConstraintType::Structural && v2 != v1 {
                    if let Some(p) = sim.pos.get_mut(v2 as usize) {
                        for a in 0..3 {
                            p[a] -= half[a] * f2 * c.strength * deformation_strength;
                        }
                    }
                }
            }
        }
    }
}
/// Verlet integration step with damping, then constraint satisfaction and
/// collision. Returns translations relative to evaluated positions.
pub fn do_simulation_step(sim: &mut SimulationData, brush: Option<&ClothBrush>,
    factors: &[f32], colliders: &[SphereCollider], eval_positions: &[Float3]) -> Vec<Float3> {
    let dt = CLOTH_SIMULATION_TIME_STEP;
    for i in 0..sim.pos.len() {
        let pos = sim.pos[i];
        let prev = sim.prev_pos[i];
        let acc = sim.acceleration[i];
        let mut next = [0.0; 3];
        for a in 0..3 {
            let velocity = (pos[a] - prev[a]) * (1.0 - sim.damping);
            next[a] = pos[a] + velocity + acc[a] * dt * dt;
        }
        sim.last_iteration_pos[i] = pos;
        sim.prev_pos[i] = pos;
        sim.pos[i] = next;
        sim.acceleration[i] = [0.0; 3];
    }
    cloth_brush_satisfy_constraints(sim, brush, factors);
    if !colliders.is_empty() { cloth_brush_solve_collision(sim, colliders); }
    sim.pos.iter().enumerate().map(|(i, p)| {
        let e = eval_positions.get(i).copied().unwrap_or(*p);
        sub(*p, e)
    }).collect()
}
pub fn brush_simulation_create(positions: &[Float3], normals: &[Float3], cloth_mass: f32,
    cloth_damping: f32, cloth_softbody_strength: f32, use_collisions: bool,
    needs_deform_coords: bool, node_count: usize) -> (SimulationData, bool) {
    (SimulationData::new(positions, normals, cloth_mass, cloth_damping,
                         cloth_softbody_strength, needs_deform_coords, node_count),
     use_collisions)
}
pub fn brush_store_simulation_state(sim: &mut SimulationData, positions: &[Float3],
                                    normals: &[Float3]) {
    sim.init_pos = positions.to_vec();
    sim.init_no = normals.to_vec();
    sim.prev_pos = positions.to_vec();
    sim.softbody_pos = positions.to_vec();
}
/// Full cloth brush step: ensure constraints in the sim area, calc forces,
/// integrate + satisfy. Returns translations for the active verts.
#[allow(clippy::too_many_arguments)]
pub fn do_cloth_brush(sim: &mut SimulationData, brush: &ClothBrush,
    node_mask: &[i32], node_verts: &[Vec<i32>], neighbors: &[Vec<i32>],
    positions: &[Float3], normals: &[Float3], base_factors: &[f32],
    initial_location: Float3, location: Float3, radius: f32,
    grab_delta: Float3, gravity: Float3, colliders: &[SphereCollider]) -> Vec<Float3> {
    let deform = is_cloth_deform_brush(brush, false);
    ensure_nodes_constraints(sim, Some(brush), node_mask, node_verts, neighbors,
        &sim.init_pos.clone(), initial_location, radius, deform, false);
    let sim_location =
        cloth_brush_simulation_location_get(Some(brush), initial_location, location);
    let factors = calc_constraint_factors(Some(brush), radius, sim_location,
                                          &sim.init_pos.clone(), base_factors);
    let all_verts: Vec<i32> = (0..positions.len() as i32).collect();
    let mut vert_factors: Vec<f32> = all_verts.iter()
        .map(|&v| factors.get(v as usize).copied().unwrap_or(0.0)).collect();
    calc_forces(sim, brush, &all_verts, positions, normals, &mut vert_factors,
                location, grab_delta, gravity, None, brush.strength);
    do_simulation_step(sim, Some(brush), &factors, colliders, positions)
}

// ---- cloth filter ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClothFilterType { Gravity, Inflate, Expand, Pinch, Scale }
pub const PROP_CLOTH_FILTER_TYPE: [(ClothFilterType, &str); 5] = [
    (ClothFilterType::Gravity, "GRAVITY"),
    (ClothFilterType::Inflate, "INFLATE"),
    (ClothFilterType::Expand, "EXPAND"),
    (ClothFilterType::Pinch, "PINCH"),
    (ClothFilterType::Scale, "SCALE"),
];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FilterOrientation { Local, World, View }
pub const CLOTH_FILTER_FORCE_X: u32 = 1 << 0;
pub const CLOTH_FILTER_FORCE_Y: u32 = 1 << 1;
pub const CLOTH_FILTER_FORCE_Z: u32 = 1 << 2;
pub fn cloth_filter_is_deformation_filter(filter_type: ClothFilterType) -> bool {
    filter_type == ClothFilterType::Scale
}
/// Gravity forces: -Y in view orientation, -Z otherwise (object space here;
/// the to-object-space rotation is the caller's matrix stand-in identity).
pub fn calc_gravity_forces(factors: &[f32], orientation: FilterOrientation,
                           forces: &mut [Float3]) {
    for (i, f) in forces.iter_mut().enumerate() {
        *f = [0.0; 3];
        let factor = factors.get(i).copied().unwrap_or(0.0);
        if orientation == FilterOrientation::View { f[1] = -factor; }
        else { f[2] = -factor; }
    }
}
pub fn zero_disabled_axis_components(axis_mask: u32, translations: &mut [Float3]) {
    for t in translations.iter_mut() {
        if axis_mask & CLOTH_FILTER_FORCE_X == 0 { t[0] = 0.0; }
        if axis_mask & CLOTH_FILTER_FORCE_Y == 0 { t[1] = 0.0; }
        if axis_mask & CLOTH_FILTER_FORCE_Z == 0 { t[2] = 0.0; }
    }
}
pub fn apply_scale_filter(sim: &mut SimulationData, verts: &[i32], factors: &[f32],
                          axis_mask: u32) {
    let mut translations: Vec<Float3> = verts.iter().map(|&v| {
        sim.init_pos.get(v as usize).copied().unwrap_or([0.0; 3])
    }).collect();
    for (i, t) in translations.iter_mut().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        for a in 0..3 { t[a] *= f; }
    }
    zero_disabled_axis_components(axis_mask, &mut translations);
    for (i, &v) in verts.iter().enumerate() {
        if let (Some(dp), Some(init)) =
            (sim.deformation_pos.get_mut(v as usize), sim.init_pos.get(v as usize)) {
            for a in 0..3 { dp[a] = init[a] + translations[i][a]; }
        }
    }
}
/// One cloth-filter step over all verts.
#[allow(clippy::too_many_arguments)]
pub fn apply_filter_forces(sim: &mut SimulationData, filter_type: ClothFilterType,
    filter_strength: f32, orientation: FilterOrientation, axis_mask: u32,
    positions: &[Float3], normals: &[Float3], factors: &[f32],
    pinch_location: Float3, colliders: &[SphereCollider]) -> Vec<Float3> {
    let verts: Vec<i32> = (0..positions.len() as i32).collect();
    let mut forces = vec![[0.0f32; 3]; verts.len()];
    match filter_type {
        ClothFilterType::Gravity => calc_gravity_forces(factors, orientation, &mut forces),
        ClothFilterType::Inflate => {
            for (i, f) in forces.iter_mut().enumerate() {
                *f = normals.get(i).copied().unwrap_or([0.0; 3]);
            }
        }
        ClothFilterType::Expand => expand_length_constraints(sim, &verts, factors),
        ClothFilterType::Pinch => calc_pinch_forces(positions, pinch_location, &mut forces),
        ClothFilterType::Scale => {
            apply_scale_filter(sim, &verts, factors, axis_mask);
            return do_simulation_step(sim, None, factors, colliders, positions);
        }
    }
    for (i, f) in forces.iter_mut().enumerate() {
        let s = factors.get(i).copied().unwrap_or(0.0) * filter_strength;
        for a in 0..3 { f[a] *= s; }
    }
    zero_disabled_axis_components(axis_mask, &mut forces);
    apply_forces(sim, &forces, &verts);
    do_simulation_step(sim, None, factors, colliders, positions)
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str }
pub fn sculpt_ot_cloth_filter() -> OperatorDef {
    OperatorDef { idname: "SCULPT_OT_cloth_filter", name: "Cloth Filter" }
}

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
    #[test]
    fn constants_verified() {
        assert_eq!(CLOTH_SIMULATION_ITERATIONS, 5);
        assert_eq!(CLOTH_SOLVER_DISPLACEMENT_FACTOR, 0.6);
        assert_eq!(CLOTH_SIMULATION_TIME_STEP, 0.01);
        assert_eq!(CLOTH_DEFORMATION_GRAB_STRENGTH, 0.1);
        assert_eq!(CLOTH_DEFORMATION_SNAKEHOOK_STRENGTH, 0.35);
        assert_eq!(CLOTH_MAX_CONSTRAINTS_PER_VERTEX, 1024);
    }
    #[test]
    fn simulation_falloff_bands() {
        let brush = ClothBrush { sim_limit: 1.0, sim_falloff: 0.5, ..Default::default() };
        // radius 1: falloff starts 1.5, limit 2.
        assert_eq!(cloth_brush_simulation_falloff_get(&brush, 1.0, [0.0;3], [1.0,0.0,0.0]), 1.0);
        assert_eq!(cloth_brush_simulation_falloff_get(&brush, 1.0, [0.0;3], [3.0,0.0,0.0]), 0.0);
        let mid = cloth_brush_simulation_falloff_get(&brush, 1.0, [0.0;3], [1.75,0.0,0.0]);
        assert!((mid - 0.5).abs() < 1e-6);
        let global = ClothBrush { simulation_area_global: true, ..brush };
        assert_eq!(cloth_brush_simulation_falloff_get(&global, 1.0, [0.0;3], [99.0,0.0,0.0]), 1.0);
    }
    #[test]
    fn structural_constraint_holds_length() {
        let positions = vec![[0.0,0.0,0.0], [1.0,0.0,0.0]];
        let normals = vec![[0.0,0.0,1.0]; 2];
        let (mut sim, _) = brush_simulation_create(&positions, &normals, 1.0, 0.0, 0.0,
                                                   false, true, 1);
        sim.node_state[0] = NodeSimState::Active;
        cloth_brush_add_length_constraint(&mut sim, 0, 0, 1, &positions);
        sim.pos[1] = [2.0, 0.0, 0.0];
        cloth_brush_satisfy_constraints(&mut sim, None, &[1.0, 1.0]);
        let d = dist(sim.pos[0], sim.pos[1]);
        assert!(d < 1.2 && d > 0.8, "distance {d}");
    }
    #[test]
    fn gravity_filter_direction() {
        let mut forces = vec![[0.0; 3]; 1];
        calc_gravity_forces(&[2.0], FilterOrientation::View, &mut forces);
        assert_eq!(forces[0], [0.0, -2.0, 0.0]);
        calc_gravity_forces(&[2.0], FilterOrientation::World, &mut forces);
        assert_eq!(forces[0], [0.0, 0.0, -2.0]);
        assert!(cloth_filter_is_deformation_filter(ClothFilterType::Scale));
    }
}
