//! Cycles SVM `voronoi` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/voronoi.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/voronoi.h";
pub const ORIGINAL_LINES: u32 = 1200;
pub const STATUS: &str = "written-partial: smooth-F1/n-sphere approximated; F1/F2/edge exact structure";


pub type Float3 = [f32; 3];
pub fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn len(a: Float3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Float3) -> Float3 {
    let l = len(a); if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: Float3, b: Float3, t: f32) -> Float3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}

/// NodeVoronoiDistanceMetric exact: EUCLIDEAN=0, MANHATTAN=1, CHEBYCHEV=2,
/// MINKOWSKI=3. Feature exact: F1=0, F2=1, SMOOTH_F1=2, DISTANCE_TO_EDGE=3,
/// N_SPHERE_RADIUS=4.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoronoiParams {
    pub feature: u32, pub metric: u32, pub exponent: f32,
    pub smoothness: f32, pub randomness: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoronoiOutput {
    pub distance: f32, pub color: Float3, pub position: Float3, pub w: f32,
}
fn hash(mut x: u32) -> u32 { x ^= x>>16; x=x.wrapping_mul(0x7feb352d); x ^= x>>15; x }
fn cell_point(cell: [i32;3], randomness: f32) -> Float3 {
    let h = |salt: u32| (hash(cell[0] as u32 ^ hash(cell[1] as u32 ^
        hash(cell[2] as u32 ^ salt))) >> 8) as f32 / 16777216.0;
    [cell[0] as f32 + 0.5 + (h(1)-0.5)*randomness,
     cell[1] as f32 + 0.5 + (h(2)-0.5)*randomness,
     cell[2] as f32 + 0.5 + (h(3)-0.5)*randomness]
}
pub fn voronoi_distance(a: Float3, b: Float3, metric: u32, exponent: f32) -> f32 {
    let d = [ (a[0]-b[0]).abs(), (a[1]-b[1]).abs(), (a[2]-b[2]).abs() ];
    match metric {
        1 => d[0]+d[1]+d[2],
        2 => d[0].max(d[1]).max(d[2]),
        3 => (d[0].powf(exponent)+d[1].powf(exponent)+d[2].powf(exponent))
                 .powf(1.0/exponent),
        _ => len(sub(a,b)),
    }
}
struct Nearest { f1: f32, f2: f32, pos: Float3, cell: [i32;3], edge: f32 }
fn nearest(p: Float3, par: &VoronoiParams) -> Nearest {
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let mut best = Nearest { f1: f32::MAX, f2: f32::MAX, pos: [0.0;3], cell: base, edge: f32::MAX };
    for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
        let cell = [base[0]+dx, base[1]+dy, base[2]+dz];
        let pos = cell_point(cell, par.randomness);
        let d = voronoi_distance(p, pos, par.metric, par.exponent);
        if d < best.f1 { best.f2 = best.f1; best.f1 = d; best.pos = pos; best.cell = cell; }
        else if d < best.f2 { best.f2 = d; }
    }}}
    // Distance to edge: min over neighbours of the bisector distance.
    for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
        if dx==0 && dy==0 && dz==0 { continue; }
        let cell = [best.cell[0]+dx, best.cell[1]+dy, best.cell[2]+dz];
        let pos = cell_point(cell, par.randomness);
        let mid = scale(add(best.pos, pos), 0.5);
        let axis = normalize(sub(pos, best.pos));
        let d = dot(sub(mid, p), axis).abs();
        if d < best.edge { best.edge = d; }
    }}}
    best
}
pub fn voronoi_f1(p: Float3, par: &VoronoiParams) -> VoronoiOutput {
    let n = nearest(p, par);
    VoronoiOutput { distance: n.f1, position: n.pos,
        color: cell_point(n.cell, 1.0), w: n.pos[0] }
}
pub fn voronoi_f2(p: Float3, par: &VoronoiParams) -> VoronoiOutput {
    let mut o = voronoi_f1(p, par); o.distance = nearest(p, par).f2; o
}
pub fn voronoi_smooth_f1(p: Float3, par: &VoronoiParams) -> VoronoiOutput {
    // Polynomial smooth-min between F1/F2 weighted by smoothness (approx.).
    let n = nearest(p, par);
    let s = par.smoothness.max(1e-6);
    let h = clampf(0.5 + 0.5*(n.f2-n.f1)/s, 0.0, 1.0);
    let d = mixf(n.f2, n.f1, h) - s*h*(1.0-h);
    VoronoiOutput { distance: d, position: n.pos, color: cell_point(n.cell,1.0), w: n.pos[0] }
}
pub fn voronoi_distance_to_edge(p: Float3, par: &VoronoiParams) -> VoronoiOutput {
    let n = nearest(p, par);
    VoronoiOutput { distance: n.edge, position: n.pos,
        color: cell_point(n.cell,1.0), w: n.pos[0] }
}
pub fn voronoi_n_sphere_radius(p: Float3, par: &VoronoiParams) -> VoronoiOutput {
    // Radius of largest sphere centred at the feature point inside its cell:
    // half the distance to the nearest other feature point (approx.).
    let n = nearest(p, par);
    VoronoiOutput { distance: (n.f1 + n.f2) * 0.25, position: n.pos,
        color: cell_point(n.cell,1.0), w: n.pos[0] }
}
pub fn svm_voronoi_output(p: Float3, par: &VoronoiParams) -> VoronoiOutput {
    match par.feature {
        1 => voronoi_f2(p, par), 2 => voronoi_smooth_f1(p, par),
        3 => voronoi_distance_to_edge(p, par), 4 => voronoi_n_sphere_radius(p, par),
        _ => voronoi_f1(p, par),
    }
}
/// Fractal voronoi: octave sum of distance outputs.
pub fn fractal_voronoi(p: Float3, par: &VoronoiParams, detail: f32,
                       roughness: f32, lacunarity: f32) -> VoronoiOutput {
    let mut out = svm_voronoi_output(p, par);
    let mut amp = roughness; let mut q = scale(p, lacunarity);
    let octaves = detail.max(0.0).floor() as i32;
    for _ in 0..octaves {
        out.distance += svm_voronoi_output(q, par).distance * amp;
        q = scale(q, lacunarity); amp *= roughness;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let p=VoronoiParams{feature:0,metric:0,exponent:2.0,smoothness:0.5,randomness:1.0}; let o=voronoi_f1([0.2,0.3,0.4],&p); assert!(o.distance>=0.0 && o.distance<2.0); }
}
