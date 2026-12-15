//! Plane brush: flatten toward the brush plane with height/depth and roundness.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
//! Factors arrive precomputed (hide/mask/front-face/automask/texture/falloff
//! upstream); node slices stand in for PBVH mesh/grids/BMesh nodes.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/plane.cc";
pub const ORIGINAL_LINES: u32 = 611;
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

/// Local-space distances. Above plane (z>=0) scaled by 1/height, below by
/// 1/depth; zero height/depth gives distance 1 (no displacement that side).
/// Roundness 1: plain length; otherwise XY excess past hardness=1-roundness
/// is divided by roundness, and |xy| max > 1 gives distance 1.
pub fn calc_local_distances(roundness: f32, height: f32, depth: f32,
                            local_positions: &[Vec3]) -> Vec<f32> {
    let roundness_rcp = if roundness != 0.0 { 1.0 / roundness } else { 0.0 };
    let hardness = 1.0 - roundness;
    local_positions.iter().map(|p| {
        let (extent, above) = if p[2] >= 0.0 { (height, true) } else { (depth, false) };
        let _ = above;
        if extent == 0.0 { return 1.0; }
        let z = p[2] / extent;
        if roundness == 1.0 {
            length([p[0], p[1], z])
        } else {
            let xy = [p[0].abs(), p[1].abs()];
            if xy[0].max(xy[1]) > 1.0 { return 1.0; }
            let excess = [(xy[0] - hardness).max(0.0), (xy[1] - hardness).max(0.0)];
            length([excess[0] * roundness_rcp, excess[1] * roundness_rcp, z])
        }
    }).collect()
}
/// Factors scaled by height above the plane / depth below (unless 0 or 1).
pub fn scale_factors_by_height_and_depth(height: f32, depth: f32,
    local_positions: &[Vec3], factors: &mut [f32]) {
    for (f, p) in factors.iter_mut().zip(local_positions) {
        if p[2] > 0.0 && height != 1.0 && height != 0.0 { *f *= height; }
        if p[2] < 0.0 && depth != 0.0 && depth != 1.0 { *f *= depth; }
    }
}
/// translation = (factor * local_z) * (-plane_normal * radius * strength).
pub fn calc_translations(plane_normal: Vec3, radius: f32, strength: f32,
    local_positions: &[Vec3], factors: &mut [f32]) -> Vec<Vec3> {
    let base = scale(plane_normal, -radius * strength);
    local_positions.iter().enumerate().map(|(i, p)| {
        factors[i] *= p[2];
        scale(base, factors[i])
    }).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneInversionMode { InvertDisplacement, SwapHeightAndDepth }
/// Flip handling: displace = radius*offset*(flip?-1:1), center shifted along
/// normal by scale*displace; strength negated or height/depth swapped.
pub fn plane_params(plane_center: Vec3, plane_normal: Vec3, radius: f32,
    plane_offset: f32, scale_factor: f32, flip: bool, bstrength: f32,
    height: f32, depth: f32, mode: PlaneInversionMode)
    -> (Vec3, f32, f32, f32) {
    let displace = radius * plane_offset * if flip { -1.0 } else { 1.0 };
    let center = add(plane_center, scale(plane_normal, scale_factor * displace));
    let (mut strength, mut h, mut d) = (bstrength, height, depth);
    if flip {
        match mode {
            PlaneInversionMode::InvertDisplacement => strength *= -1.0,
            PlaneInversionMode::SwapHeightAndDepth => core::mem::swap(&mut h, &mut d),
        }
    }
    (center, strength, h, d)
}
pub fn calc_node(positions: &mut [Vec3], local_positions: &[Vec3],
    plane_normal: Vec3, radius: f32, strength: f32, height: f32, depth: f32,
    roundness: f32, factors_in: &[f32]) {
    // Distances feed the upstream falloff; factors arrive precomputed from
    // them, then height/depth scaling and z-scaling happen here.
    let _distances = calc_local_distances(roundness, height, depth, local_positions);
    let mut factors = factors_in.to_vec();
    factors.resize(positions.len(), 0.0);
    scale_factors_by_height_and_depth(height, depth, local_positions, &mut factors);
    let translations = calc_translations(plane_normal, radius, strength,
                                         local_positions, &mut factors);
    let ones = vec![1.0; positions.len()];
    apply_translations(positions, &translations, &ones);
}
pub fn calc_faces(p:&mut[Vec3],l:&[Vec3],n:Vec3,r:f32,s:f32,h:f32,d:f32,ro:f32,f:&[f32])
    { calc_node(p,l,n,r,s,h,d,ro,f); }
pub fn calc_grids(p:&mut[Vec3],l:&[Vec3],n:Vec3,r:f32,s:f32,h:f32,d:f32,ro:f32,f:&[f32])
    { calc_node(p,l,n,r,s,h,d,ro,f); }
pub fn calc_bmesh(p:&mut[Vec3],l:&[Vec3],n:Vec3,r:f32,s:f32,h:f32,d:f32,ro:f32,f:&[f32])
    { calc_node(p,l,n,r,s,h,d,ro,f); }
/// Zero grab delta cancels (false). Node-mask sampling upstream searches a
/// unit box in brush-local space.
pub fn do_plane_brush(grab_delta: Vec3, nodes: &mut [Vec<Vec3>],
    node_local: &[Vec<Vec3>], node_factors: &[Vec<f32>], plane_normal: Vec3,
    radius: f32, strength: f32, height: f32, depth: f32, roundness: f32) -> bool {
    if is_zero(grab_delta) { return false; }
    for (i, node) in nodes.iter_mut().enumerate() {
        let l: &[Vec3] = node_local.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let f: &[f32] = node_factors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        calc_node(node, l, plane_normal, radius, strength, height, depth,
                  roundness, f);
    }
    true
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn distances_height_depth() {
        let d = calc_local_distances(1.0, 2.0, 0.0,
            &[[0.0,0.0,1.0],[0.0,0.0,-1.0]]);
        assert_eq!(d, vec![0.5, 1.0]); }
    #[test] fn square_tip_outside() {
        let d = calc_local_distances(0.5, 1.0, 1.0, &[[2.0,0.0,0.0]]);
        assert_eq!(d, vec![1.0]); }
    #[test] fn flatten_translation() {
        let mut p = vec![[0.0,0.0,0.5]];
        calc_node(&mut p, &[[0.0,0.0,0.5]], [0.0,0.0,1.0], 1.0, 1.0,
                  1.0, 1.0, 1.0, &[1.0]);
        assert_eq!(p[0], [0.0,0.0,0.0]); }
    #[test] fn flip_swaps() {
        let (_, s, h, d) = plane_params([0.0;3],[0.0,0.0,1.0],1.0,0.0,1.0,
            true, 0.5, 0.2, 0.8, PlaneInversionMode::SwapHeightAndDepth);
        assert_eq!((s, h, d), (0.5, 0.8, 0.2)); }
}
