//! Gaussian smoothing of curve point attributes.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_smooth_curves.hh";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written-partial: generic attribute types reduced to Vec3/f32 channels";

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

/// 1D gaussian blur (kernel [1,2,1]/4 per iteration) with influence weights.
pub fn gaussian_blur_1d(src:&[Vec3], iterations:usize, influence:&[f32],
    smooth_ends:bool, keep_shape:bool, is_cyclic:bool) -> Vec<Vec3> {
    let n=src.len(); if n==0 { return Vec::new(); }
    let mut current=src.to_vec();
    for _ in 0..iterations {
        let prev=current.clone();
        for i in 0..n {
            let is_end=i==0||i==n-1;
            if is_end && !smooth_ends && !is_cyclic { continue; }
            let a=prev[if i>0 {i-1} else if is_cyclic {n-1} else {i}];
            let b=prev[if i+1<n {i+1} else if is_cyclic {0} else {i}];
            let blurred=scale(add(add(a,scale(prev[i],2.0)),b),0.25);
            let w=influence.get(i).copied().unwrap_or(1.0).clamp(0.0,1.0);
            current[i]=lerp(prev[i],blurred,w);
        }
        if keep_shape && n>2 {
            // Restore centroid to limit shrinkage.
            let centroid=|v:&[Vec3]| scale(v.iter().fold([0.0;3],|a,p| add(a,*p)),1.0/n as f32);
            let delta=sub(centroid(src),centroid(&current));
            for p in &mut current { *p=add(*p,delta); }
        }
    }
    current
}
pub fn smooth_curve_attribute(curves:&mut Curves, curves_to_smooth:&[bool],
    point_selection:&[bool], iterations:usize, influence:f32,
    smooth_ends:bool, keep_shape:bool) {
    for ci in 0..curves.curves_num() {
        if !curves_to_smooth.get(ci).copied().unwrap_or(true) { continue; }
        let r=curves.range(ci);
        let influence_by_point:Vec<f32>=r.clone().map(|i|
            if point_selection.get(i).copied().unwrap_or(true) { influence } else { 0.0 }).collect();
        let smoothed=gaussian_blur_1d(curves.curve(ci),iterations,&influence_by_point,
            smooth_ends,keep_shape,curves.cyclic[ci]);
        curves.positions[r].copy_from_slice(&smoothed);
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn smooths_spike() { let src=vec![[0.,0.,0.],[1.,1.,0.],[2.,0.,0.]];
        let out=gaussian_blur_1d(&src,1,&[1.,1.,1.],false,false,false);
        assert!(out[1][1]<1.0); assert_eq!(out[0],src[0]); }
}
