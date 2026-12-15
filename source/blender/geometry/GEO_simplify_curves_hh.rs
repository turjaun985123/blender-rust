//! Simplify curves by removing points within epsilon (Douglas-Peucker style).
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_simplify_curves.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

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

fn point_segment_distance(p:Vec3,a:Vec3,b:Vec3)->f32{
    let ab=sub(b,a); let t=if dot(ab,ab)>1e-12 { (dot(sub(p,a),ab)/dot(ab,ab)).clamp(0.0,1.0) } else {0.0};
    length(sub(p,add(a,scale(ab,t)))) }
/// Mark points to delete so kept polyline stays within `epsilon`.
pub fn curve_simplify(positions:&[Vec3], cyclic:bool, epsilon:f32, points_to_delete:&mut [bool]) {
    let n=positions.len(); if n<=2 { return; }
    let mut keep=vec![false;n]; keep[0]=true; keep[n-1]=true;
    // Iterative Douglas-Peucker.
    let mut stack=vec![(0,n-1)];
    while let Some((a,b))=stack.pop() { if b<=a+1 { continue; }
        let (mut best,mut best_d)=(usize::MAX,0.0f32);
        for i in a+1..b { let d=point_segment_distance(positions[i],positions[a],positions[b]);
            if d>best_d { best_d=d; best=i; } }
        if best_d>epsilon && best!=usize::MAX { keep[best]=true;
            stack.push((a,best)); stack.push((best,b)); } }
    if cyclic { keep[0]=true; }
    for i in 0..n { points_to_delete[i]=!keep[i]; }
}
/// Returns indices of points to keep across selected curves.
pub fn simplify_curve_attribute(curves:&Curves, selection:&[bool], epsilon:f32) -> Vec<usize> {
    let mut keep_indices=Vec::new();
    for ci in 0..curves.curves_num() { let r=curves.range(ci);
        if !selection.get(ci).copied().unwrap_or(true) { keep_indices.extend(r); continue; }
        let mut delete=vec![false;r.end-r.start];
        curve_simplify(curves.curve(ci),curves.cyclic[ci],epsilon,&mut delete);
        for (i,d) in delete.iter().enumerate() { if !d { keep_indices.push(r.start+i); } } }
    keep_indices
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn removes_collinear() { let pts:Vec<Vec3>=(0..5).map(|i| [i as f32,0.,0.]).collect();
        let mut del=vec![false;5]; curve_simplify(&pts,false,0.01,&mut del);
        assert_eq!(del,vec![false,true,true,true,false]); }
}
