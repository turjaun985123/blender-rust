//! Trim curves by factor or length from start/end.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_trim_curves.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: attribute interpolation reduced to radius";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TrimMode { Factor, Length }
fn cumulative(pts:&[Vec3],cyclic:bool)->Vec<f32>{ let mut lens=vec![0.0];
    for w in pts.windows(2) { lens.push(lens.last().unwrap()+length(sub(w[1],w[0]))); }
    if cyclic&&pts.len()>1 { lens.push(lens.last().unwrap()+length(sub(pts[0],*pts.last().unwrap()))); } lens }
fn sample_at(pts:&[Vec3],lens:&[f32],cyclic:bool,target:f32)->Vec3{
    let total=*lens.last().unwrap(); if total<=1e-12 { return pts[0]; }
    let target=target.clamp(0.0,total);
    let seg=lens.windows(2).position(|w| target<=w[1]).unwrap_or(lens.len()-2);
    let a=pts[seg%pts.len()]; let b=pts[(seg+1)%pts.len()];
    let t=if lens[seg+1]>lens[seg] {(target-lens[seg])/(lens[seg+1]-lens[seg])} else {0.0};
    let _=cyclic; lerp(a,b,t) }
pub fn trim_curves(src:&Curves, selection:&[bool], start:&[f32], end:&[f32], mode:TrimMode) -> Curves {
    let mut out=Curves::default(); out.offsets.push(0);
    for ci in 0..src.curves_num() { let pts=src.curve(ci);
        if !selection.get(ci).copied().unwrap_or(true) || pts.len()<2 {
            out.positions.extend_from_slice(pts);
            out.radius.extend_from_slice(&src.radius[src.range(ci)]);
            out.offsets.push(out.positions.len()); out.cyclic.push(src.cyclic[ci]); continue; }
        let lens=cumulative(pts,src.cyclic[ci]); let total=*lens.last().unwrap();
        let (mut s,mut e)=match mode { TrimMode::Factor=>
                (start.get(ci).copied().unwrap_or(0.0).clamp(0.0,1.0)*total,
                 end.get(ci).copied().unwrap_or(1.0).clamp(0.0,1.0)*total),
            TrimMode::Length=>(start.get(ci).copied().unwrap_or(0.0).clamp(0.0,total),
                 total-end.get(ci).copied().unwrap_or(0.0).clamp(0.0,total)) };
        if e<s { std::mem::swap(&mut s,&mut e); }
        let mut new=vec![sample_at(pts,&lens,src.cyclic[ci],s)];
        for (i,&l) in lens.iter().enumerate() { if l>s && l<e && i<pts.len() { new.push(pts[i]); } }
        new.push(sample_at(pts,&lens,src.cyclic[ci],e));
        out.radius.extend(std::iter::repeat(0.01).take(new.len()));
        out.positions.extend(new); out.offsets.push(out.positions.len()); out.cyclic.push(false); }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn trims_factor() { let c=Curves::new(vec![vec![[0.,0.,0.],[2.,0.,0.]]]);
        let out=trim_curves(&c,&[true],&[0.25],&[0.75],TrimMode::Factor);
        assert!((out.positions[0][0]-0.5).abs()<1e-5);
        assert!((out.positions.last().unwrap()[0]-1.5).abs()<1e-5); }
}
