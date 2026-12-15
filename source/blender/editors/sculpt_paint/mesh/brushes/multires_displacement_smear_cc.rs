//! Multires displacement smear: drag/pinch/expand displacement across the limit surface.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/multires_displacement_smear.cc";
pub const ORIGINAL_LINES: u32 = 200;
pub const STATUS: &str = "written-partial: PBVH mesh/grids/BMesh node traversal, brush factor/automasking/texture calculation, threading, clip/lock, bounds/undo tagging";

pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn length_squared(a: Vec3) -> f32 { dot(a, a) }
pub fn length(a: Vec3) -> f32 { length_squared(a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a); if l > 0.0 { scale(a, 1.0/l) } else { [0.0; 3] }
}
pub fn is_zero(a: Vec3) -> bool { a == [0.0; 3] }
/// Rotate `v` around unit `axis` by `angle` radians (Rodrigues).
pub fn rotate_axis(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    add(add(scale(v, c), scale(cross(axis, v), s)),
        scale(axis, dot(axis, v) * (1.0 - c)))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbvhKind { Mesh, Grids, BMesh }
#[derive(Clone, Debug, Default)]
pub struct LocalData {
    pub positions: Vec<Vec3>, pub local_positions: Vec<Vec3>,
    pub factors: Vec<f32>, pub distances: Vec<f32>, pub translations: Vec<Vec3>,
}
/// Apply translations scaled per-vertex by factors (clip/lock upstream).
pub fn apply_translations(positions: &mut [Vec3], translations: &[Vec3], factors: &[f32]) {
    for i in 0..positions.len().min(translations.len()) {
        let f = factors.get(i).copied().unwrap_or(1.0);
        positions[i] = add(positions[i], scale(translations[i], f));
    }
}
pub fn scale_factors(factors: &mut [f32], s: f32) { for f in factors { *f *= s; } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmearDeformType { Drag, Pinch, Expand }
/// Current displacement direction source per deform type.
pub fn current_displacement(kind: SmearDeformType, location: Vec3,
                            last_location: Vec3, vert_position: Vec3) -> Vec3 {
    match kind {
        SmearDeformType::Drag => sub(location, last_location),
        SmearDeformType::Pinch => sub(location, vert_position),
        SmearDeformType::Expand => sub(vert_position, location),
    }
}
/// Interpolate neighbour displacements: neighbours whose limit-surface offset
/// direction opposes the current displacement contribute with weight
/// clamp(-dot(current_norm, vert_disp_norm), 0, 1); self weight is 1.
pub fn interp_displacement(current_disp: Vec3, own_prev_disp: Vec3,
    neighbors: &[(Vec3, Vec3)]) -> Vec3 {
    // neighbors: (limit_surface_offset_from_vert, prev_displacement)
    let current_norm = normalize(current_disp);
    let mut accum = own_prev_disp;
    let mut weights = 1.0f32;
    for &(offset, prev_disp) in neighbors {
        let vert_disp_norm = normalize(offset);
        let d = dot(current_norm, vert_disp_norm);
        if d >= 0.0 { continue; }
        let w = (-d).clamp(0.0, 1.0);
        accum = add(accum, scale(prev_disp, w));
        weights += w;
    }
    scale(accum, 1.0 / weights)
}
pub fn smear_strength(bstrength: f32) -> f32 { bstrength.clamp(0.0, 1.0) }
/// prev_displacement = position - limit_position, stored before the dab.
pub fn store_prev_displacement(positions: &[Vec3],
                               limit_positions: &[Vec3]) -> Vec<Vec3> {
    positions.iter().zip(limit_positions).map(|(&p, &l)| sub(p, l)).collect()
}
/// One vertex: new_co = limit_co + interpolated displacement; position is
/// interpolated toward it by factor * strength.
pub fn smear_vertex(position: Vec3, limit_co: Vec3, interp_disp: Vec3,
                    factor: f32) -> Vec3 {
    let new_co = add(limit_co, interp_disp);
    add(position, scale(sub(new_co, position), factor))
}
pub fn calc_node(positions: &mut [Vec3], limit_positions: &[Vec3],
    prev_displacement: &[Vec3], neighbor_offsets: &[Vec<(Vec3, Vec3)>],
    kind: SmearDeformType, location: Vec3, last_location: Vec3,
    strength: f32, factors: &[f32]) {
    let original = positions.to_vec();
    for i in 0..positions.len() {
        let current = current_displacement(kind, location, last_location, original[i]);
        let own = prev_displacement.get(i).copied().unwrap_or([0.0; 3]);
        let ns: &[(Vec3, Vec3)] = neighbor_offsets.get(i)
            .map(|v| v.as_slice()).unwrap_or(&[]);
        let interp = interp_displacement(current, own, ns);
        let limit = limit_positions.get(i).copied().unwrap_or(original[i]);
        let f = factors.get(i).copied().unwrap_or(0.0) * strength;
        positions[i] = smear_vertex(original[i], limit, interp, f);
    }
}
/// Grids only upstream; limit surface evaluated once per stroke.
pub fn do_displacement_smear_brush(nodes: &mut [Vec<Vec3>],
    node_limit: &[Vec<Vec3>], node_prev: &[Vec<Vec3>],
    node_neighbors: &[Vec<Vec<(Vec3, Vec3)>>], node_factors: &[Vec<f32>],
    kind: SmearDeformType, location: Vec3, last_location: Vec3, bstrength: f32) {
    let strength = smear_strength(bstrength);
    for i in 0..nodes.len() {
        let limit: &[Vec3] = node_limit.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let prev: &[Vec3] = node_prev.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let ns: &[Vec<(Vec3, Vec3)>] = node_neighbors.get(i)
            .map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(&mut nodes[i], limit, prev, ns, kind, location, last_location,
                  strength, f);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn opposing_neighbor_contributes() {
        // current +x, neighbour offset -x with prev disp (0,2,0): weight 1.
        let d = interp_displacement([1.0,0.0,0.0], [0.0;3],
            &[([-1.0,0.0,0.0],[0.0,2.0,0.0]), ([1.0,0.0,0.0],[9.0,9.0,9.0])]);
        assert_eq!(d, [0.0,1.0,0.0]); }
    #[test] fn deform_sources() {
        assert_eq!(current_displacement(SmearDeformType::Drag,
            [2.0,0.0,0.0],[1.0,0.0,0.0],[0.0;3]), [1.0,0.0,0.0]);
        assert_eq!(current_displacement(SmearDeformType::Expand,
            [0.0;3],[0.0;3],[1.0,0.0,0.0]), [1.0,0.0,0.0]); }
}
