//! Implementation: remove points and split curves.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/curves_remove_and_split.cc";
pub const ORIGINAL_LINES: u32 = 191;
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

/// Core split: runs of kept points become curves. Cyclic curves with no
/// removals stay cyclic; with removals they open at the first gap.
/// `keep_singletons` preserves isolated points (grease pencil dots).
pub fn remove_points_and_split_impl(curves:&Curves,mask:&[bool],keep_singletons:bool)->Curves{
    let mut out=Curves::default(); out.offsets.push(0);
    let min_run=if keep_singletons {1} else {2};
    for ci in 0..curves.curves_num() { let r=curves.range(ci); let n=r.end-r.start;
        if n==0 { continue; }
        let removed=|i:usize| mask.get(r.start+i).copied().unwrap_or(false);
        if curves.cyclic[ci] && (0..n).all(|i| !removed(i)) {
            out.positions.extend_from_slice(curves.curve(ci));
            out.radius.extend_from_slice(&curves.radius[r.clone()]);
            out.offsets.push(out.positions.len()); out.cyclic.push(true); continue; }
        let start=if curves.cyclic[ci] {
            (0..n).find(|&i| removed(i)).map(|i| (i+1)%n).unwrap_or(0) } else { 0 };
        let mut run:Vec<usize>=Vec::new();
        let mut flush=|run:&mut Vec<usize>,out:&mut Curves|{
            if run.len()>=min_run {
                for &i in run.iter() { out.positions.push(curves.positions[r.start+i]);
                    out.radius.push(curves.radius[r.start+i]); }
                out.offsets.push(out.positions.len()); out.cyclic.push(false); }
            run.clear(); };
        for k in 0..n { let i=(start+k)%n;
            if removed(i) { flush(&mut run,&mut out); } else { run.push(i); } }
        flush(&mut run,&mut out);
    }
    out
}
pub fn remove_points_and_split(curves:&Curves,mask:&[bool])->Curves{
    remove_points_and_split_impl(curves,mask,false) }
pub fn grease_pencil_remove_points_and_split(curves:&Curves,mask:&[bool])->Curves{
    remove_points_and_split_impl(curves,mask,true) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn cyclic_opens() { let mut c=Curves::new(vec![
            vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]]]);
        c.cyclic[0]=true;
        let out=remove_points_and_split(&c,&[true,false,false,false]);
        assert_eq!(out.curves_num(),1); assert_eq!(out.points_num(),3);
        assert!(!out.cyclic[0]); }
    #[test] fn gp_keeps_dot() { let c=Curves::new(vec![vec![[0.,0.,0.],[1.,0.,0.],[2.,0.,0.]]]);
        let out=grease_pencil_remove_points_and_split(&c,&[false,true,true]);
        assert_eq!(out.points_num(),1); }
}
