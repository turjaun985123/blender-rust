//! Length and surface-collision constraints for curve points (XPBD-style projection).
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_curve_constraints.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: collision solve approximated by distance projection to surface points";

pub type Vec2 = [f32; 2]; pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn length(a: Vec3) -> f32 { dot(a,a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 { let l=length(a); if l>1e-12 { scale(a,1.0/l) } else { [0.0,0.0,1.0] } }
pub fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b,a), t)) }
/// Stand-in curves: flat points plus per-curve offsets (len = curves+1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curves { pub positions: Vec<Vec3>, pub offsets: Vec<usize>, pub cyclic: Vec<bool>, pub radius: Vec<f32> }
impl Curves {
    pub fn new(curves: Vec<Vec<Vec3>>) -> Self { let mut c=Curves::default(); c.offsets.push(0);
        for pts in curves { c.radius.extend(std::iter::repeat(0.01).take(pts.len())); c.positions.extend(pts); c.offsets.push(c.positions.len()); c.cyclic.push(false); } c }
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn range(&self, i: usize) -> std::ops::Range<usize> { self.offsets[i]..self.offsets[i+1] }
    pub fn curve(&self, i: usize) -> &[Vec3] { &self.positions[self.range(i)] }
}

pub fn compute_segment_lengths(offsets:&[usize], positions:&[Vec3], selection:&[bool], out:&mut [f32]) {
    for ci in 0..offsets.len().saturating_sub(1) { if !selection.get(ci).copied().unwrap_or(true) { continue; }
        for i in offsets[ci]..offsets[ci+1].saturating_sub(1) { out[i]=length(sub(positions[i+1],positions[i])); } }
}
/// Iteratively restore segment lengths, root point pinned.
pub fn solve_length_constraints(offsets:&[usize], selection:&[bool], segment_lengths:&[f32], positions:&mut [Vec3], iterations: usize) {
    for _ in 0..iterations.max(1) {
        for ci in 0..offsets.len().saturating_sub(1) { if !selection.get(ci).copied().unwrap_or(true) { continue; }
            for i in offsets[ci]..offsets[ci+1].saturating_sub(1) {
                let d=sub(positions[i+1],positions[i]); let l=length(d);
                if l>1e-12 { positions[i+1]=add(positions[i], scale(d, segment_lengths[i]/l)); }
            } }
    }
}
/// Length solve plus push-out from surface sample points within `distance`.
pub fn solve_length_and_collision_constraints(offsets:&[usize], selection:&[bool], segment_lengths:&[f32],
    _start:&[Vec3], surface_points:&[Vec3], positions:&mut [Vec3], distance:f32) {
    solve_length_constraints(offsets,selection,segment_lengths,positions,4);
    for ci in 0..offsets.len().saturating_sub(1) { if !selection.get(ci).copied().unwrap_or(true) { continue; }
        for i in offsets[ci]+1..offsets[ci+1] { for &s in surface_points {
            let d=sub(positions[i],s); let l=length(d);
            if l<distance && l>1e-12 { positions[i]=add(s, scale(d, distance/l)); }
        } } }
    solve_length_constraints(offsets,selection,segment_lengths,positions,2);
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn restores_length() { let off=vec![0,3]; let mut pos=vec![[0.,0.,0.],[2.,0.,0.],[2.,2.,0.]];
        solve_length_constraints(&off,&[true],&[1.,1.,0.],&mut pos,1);
        assert!((length(sub(pos[1],pos[0]))-1.).abs()<1e-5); assert!((length(sub(pos[2],pos[1]))-1.).abs()<1e-5); }
}
