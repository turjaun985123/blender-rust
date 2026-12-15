//! Extend curve ends by given lengths, optionally following curvature.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_extend_curves.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: attribute propagation omitted; curvature extrapolation approximated";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CurveSampleMode { Length, Count }
#[derive(Clone,Copy,Debug)]
pub struct ExtendParams { pub overshoot_fac:f32, pub follow_curvature:bool, pub point_density:f32,
    pub segment_influence:f32, pub max_angle:f32, pub invert_curvature:bool, pub sample_mode:CurveSampleMode }
impl Default for ExtendParams { fn default()->Self{ Self{overshoot_fac:1.0,follow_curvature:true,point_density:10.0,segment_influence:0.5,max_angle:0.5,invert_curvature:false,sample_mode:CurveSampleMode::Length} } }
fn extend_end(pts:&[Vec3], len:f32, at_start:bool, p:&ExtendParams) -> Vec<Vec3> {
    if len<=0.0 || pts.len()<2 { return Vec::new(); }
    let n=pts.len(); let (tip, prev)=if at_start {(pts[0],pts[1])} else {(pts[n-1],pts[n-2])};
    let mut dir=normalize(sub(tip,prev));
    // Curvature: turn direction away from the second segment by clamped angle.
    let mut turn=[0.0;3];
    if p.follow_curvature && n>=3 { let prev2=if at_start {pts[2]} else {pts[n-3]};
        let d2=normalize(sub(prev,prev2)); turn=scale(sub(dir,d2), if p.invert_curvature {-1.0} else {1.0}); }
    let count=match p.sample_mode { CurveSampleMode::Length=>((len*p.point_density).ceil() as usize).max(1),
        CurveSampleMode::Count=>(p.point_density as usize).max(1) };
    let step=len*p.overshoot_fac/count as f32; let mut out=Vec::new(); let mut pos=tip;
    for _ in 0..count { dir=normalize(add(dir, scale(turn, p.segment_influence.min(p.max_angle))));
        pos=add(pos, scale(dir,step)); out.push(pos); }
    if at_start { out.reverse(); } out
}
pub fn extend_curves(src:&Curves, selection:&[bool], start_lengths:&[f32], end_lengths:&[f32], p:&ExtendParams) -> Curves {
    let mut out=Curves::default(); out.offsets.push(0);
    for ci in 0..src.curves_num() { let pts=src.curve(ci);
        let mut new:Vec<Vec3>=Vec::new();
        if selection.get(ci).copied().unwrap_or(true) && !src.cyclic[ci] {
            new.extend(extend_end(pts, start_lengths.get(ci).copied().unwrap_or(0.0), true, p)); }
        new.extend_from_slice(pts);
        if selection.get(ci).copied().unwrap_or(true) && !src.cyclic[ci] {
            new.extend(extend_end(pts, end_lengths.get(ci).copied().unwrap_or(0.0), false, p)); }
        out.radius.extend(std::iter::repeat(src.radius.get(src.offsets[ci]).copied().unwrap_or(0.01)).take(new.len()));
        out.positions.extend(new); out.offsets.push(out.positions.len()); out.cyclic.push(src.cyclic[ci]); }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn extends_straight() { let c=Curves::new(vec![vec![[0.,0.,0.],[1.,0.,0.]]]);
        let p=ExtendParams{point_density:2.0,..Default::default()};
        let out=extend_curves(&c,&[true],&[0.0],&[1.0],&p); assert_eq!(out.points_num(),4);
        assert!((out.positions[3][0]-2.0).abs()<1e-5); }
}
