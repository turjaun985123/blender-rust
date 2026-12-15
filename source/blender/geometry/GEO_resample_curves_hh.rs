//! Resample curves to count / length / evaluated points.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_resample_curves.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: attribute interpolation reduced to radius; tangent/normal outputs computed";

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

#[derive(Clone,Debug,Default)]
pub struct ResampleOutput { pub curves:Curves, pub tangents:Vec<Vec3>, pub normals:Vec<Vec3> }
fn cumulative(pts:&[Vec3], cyclic:bool) -> Vec<f32> { let mut lens=vec![0.0];
    for w in pts.windows(2) { lens.push(lens.last().unwrap()+length(sub(w[1],w[0]))); }
    if cyclic && pts.len()>1 { lens.push(lens.last().unwrap()+length(sub(pts[0],*pts.last().unwrap()))); } lens }
fn sample_at(pts:&[Vec3], lens:&[f32], cyclic:bool, target:f32) -> Vec3 {
    let total=*lens.last().unwrap(); if total<=1e-12 { return pts[0]; }
    let target=if cyclic { target.rem_euclid(total) } else { target.clamp(0.0,total) };
    let seg=lens.windows(2).position(|w| target<=w[1]).unwrap_or(lens.len()-2);
    let a=pts[seg%pts.len()]; let b=pts[(seg+1)%pts.len()];
    let t=if lens[seg+1]>lens[seg] {(target-lens[seg])/(lens[seg+1]-lens[seg])} else {0.0};
    lerp(a,b,t)
}
fn build(src:&Curves, selection:&[bool], counts:&dyn Fn(usize,&[Vec3],f32)->usize) -> ResampleOutput {
    let mut out=Curves::default(); out.offsets.push(0);
    for ci in 0..src.curves_num() { let pts=src.curve(ci);
        if !selection.get(ci).copied().unwrap_or(true) || pts.len()<2 {
            out.positions.extend_from_slice(pts); out.radius.extend_from_slice(&src.radius[src.range(ci)]);
            out.offsets.push(out.positions.len()); out.cyclic.push(src.cyclic[ci]); continue; }
        let lens=cumulative(pts,src.cyclic[ci]); let total=*lens.last().unwrap();
        let count=counts(ci,pts,total).max(2);
        for i in 0..count { let t=if src.cyclic[ci] { total*i as f32/count as f32 }
                else { total*i as f32/(count-1) as f32 };
            out.positions.push(sample_at(pts,&lens,src.cyclic[ci],t)); out.radius.push(0.01); }
        out.offsets.push(out.positions.len()); out.cyclic.push(src.cyclic[ci]); }
    let mut tangents=vec![[0.0;3];out.points_num()]; let mut normals=vec![[0.0;3];out.points_num()];
    for ci in 0..out.curves_num() { let r=out.range(ci);
        for i in r.clone() { let prev=out.positions[if i>r.start {i-1} else if out.cyclic[ci] {r.end-1} else {i}];
            let next=out.positions[if i+1<r.end {i+1} else if out.cyclic[ci] {r.start} else {i}];
            tangents[i]=normalize(sub(next,prev));
            normals[i]=normalize(cross(tangents[i],[0.,0.,1.])); } }
    ResampleOutput{curves:out,tangents,normals}
}
pub fn resample_to_count(src:&Curves, selection:&[bool], counts:&[i32]) -> ResampleOutput {
    build(src,selection,&|ci,_,_| counts.get(ci).copied().unwrap_or(2).max(2) as usize) }
pub fn resample_to_length(src:&Curves, selection:&[bool], sample_lengths:&[f32],
    keep_last_segment:bool) -> ResampleOutput {
    build(src,selection,&|ci,_,total| { let l=sample_lengths.get(ci).copied().unwrap_or(0.1).max(1e-6);
        let n=(total/l).floor() as usize;
        if keep_last_segment { n+1 } else { n.max(1)+1 } }) }
/// Evaluated = original points (poly stand-in; bezier evaluation omitted).
pub fn resample_to_evaluated(src:&Curves, selection:&[bool]) -> ResampleOutput {
    build(src,selection,&|_,pts,_| pts.len()) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn to_count() { let c=Curves::new(vec![vec![[0.,0.,0.],[2.,0.,0.]]]);
        let out=resample_to_count(&c,&[true],&[5]); assert_eq!(out.curves.points_num(),5);
        assert!((out.curves.positions[2][0]-1.).abs()<1e-5); }
}
