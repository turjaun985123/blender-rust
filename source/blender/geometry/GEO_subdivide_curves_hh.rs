//! Subdivide curve segments.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_subdivide_curves.hh";
pub const ORIGINAL_LINES: u32 = 31;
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

pub fn subdivide_curves(src:&Curves, selection:&[bool], cuts:&[i32]) -> Curves {
    let mut out=Curves::default(); out.offsets.push(0);
    for ci in 0..src.curves_num() { let pts=src.curve(ci);
        let cut=if selection.get(ci).copied().unwrap_or(true) {
            cuts.get(ci).copied().unwrap_or(0).max(0) as usize } else { 0 };
        if cut==0 || pts.len()<2 { out.positions.extend_from_slice(pts);
            out.radius.extend_from_slice(&src.radius[src.range(ci)]);
            out.offsets.push(out.positions.len()); out.cyclic.push(src.cyclic[ci]); continue; }
        let segments=if src.cyclic[ci] { pts.len() } else { pts.len()-1 };
        for s in 0..segments { let a=pts[s]; let b=pts[(s+1)%pts.len()];
            let ra=src.radius[src.offsets[ci]+s];
            let rb=src.radius[src.offsets[ci]+(s+1)%pts.len()];
            for k in 0..=cut { if s>0 && k==0 { continue; }
                if src.cyclic[ci] && s==segments-1 && k==cut { continue; }
                let t=k as f32/(cut+1) as f32;
                out.positions.push(lerp(a,b,t)); out.radius.push(ra+(rb-ra)*t); } }
        out.offsets.push(out.positions.len()); out.cyclic.push(src.cyclic[ci]); }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn subdivides() { let c=Curves::new(vec![vec![[0.,0.,0.],[2.,0.,0.]]]);
        let out=subdivide_curves(&c,&[true],&[1]);
        assert_eq!(out.points_num(),3); assert!((out.positions[1][0]-1.).abs()<1e-6); }
}
