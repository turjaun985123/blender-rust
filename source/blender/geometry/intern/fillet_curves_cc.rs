//! Implementation: fillet (round) curve corners.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/fillet_curves_cc.rs";
pub const ORIGINAL_LINES: u32 = 628;
pub const STATUS: &str = "written-partial: bezier handle placement approximated; attribute interpolation reduced to radius";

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

fn fillet_corner(prev:Vec3,corner:Vec3,next:Vec3,radius:f32,segments:usize,
    out:&mut Vec<Vec3>){
    let d1=sub(prev,corner); let d2=sub(next,corner);
    let (l1,l2)=(length(d1),length(d2));
    if l1<1e-9||l2<1e-9||radius<=0.0 { out.push(corner); return; }
    let r=radius.min(l1*0.5).min(l2*0.5);
    let a=add(corner,scale(normalize(d1),r));
    let b=add(corner,scale(normalize(d2),r));
    // Quadratic Bezier through corner approximates tangent arc; endpoints
    // are exact tangent points.
    for i in 0..=segments { let t=i as f32/segments as f32; let u=1.0-t;
        out.push(add(add(scale(a,u*u),scale(corner,2.0*u*t)),scale(b,t*t))); } }
pub fn fillet_curves_poly(src:&Curves,selection:&[bool],radius:&[f32],
    segments:usize)->Curves{
    let mut out=Curves::default(); out.offsets.push(0);
    for ci in 0..src.curves_num() { let pts=src.curve(ci);
        let mut new:Vec<Vec3>=Vec::new();
        if !selection.get(ci).copied().unwrap_or(true)||pts.len()<3 {
            new.extend_from_slice(pts);
        } else { let r=radius.get(ci).copied().unwrap_or(0.1);
            if !src.cyclic[ci] { new.push(pts[0]); }
            for i in 0..pts.len() {
                if !src.cyclic[ci]&&(i==0||i==pts.len()-1) { continue; }
                let prev=pts[(i+pts.len()-1)%pts.len()];
                let next=pts[(i+1)%pts.len()];
                fillet_corner(prev,pts[i],next,r,segments.max(1),&mut new); }
            if !src.cyclic[ci] { new.push(*pts.last().unwrap()); } }
        out.radius.extend(std::iter::repeat(0.01).take(new.len()));
        out.positions.extend(new); out.offsets.push(out.positions.len());
        out.cyclic.push(src.cyclic[ci]); }
    out
}
/// Bezier output: fillet arc endpoints become control points with handles
/// along the arc tangents (length = arc chord / 3).
pub fn fillet_curves_bezier(src:&Curves,selection:&[bool],radius:&[f32])
    ->(Curves,Vec<Vec3>,Vec<Vec3>){
    let out=fillet_curves_poly(src,selection,radius,1);
    let mut hl=Vec::new(); let mut hr=Vec::new();
    for ci in 0..out.curves_num() { let pts=out.curve(ci);
        for i in 0..pts.len() {
            let prev=pts[if i>0 {i-1} else if out.cyclic[ci] {pts.len()-1} else {i}];
            let next=pts[if i+1<pts.len() {i+1} else if out.cyclic[ci] {0} else {i}];
            let tang=scale(sub(next,prev),1.0/6.0);
            hl.push(sub(pts[i],tang)); hr.push(add(pts[i],tang)); } }
    (out,hl,hr)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn fillet_cyclic() { let mut c=Curves::new(vec![
            vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]]]);
        c.cyclic[0]=true;
        let out=fillet_curves_poly(&c,&[true],&[0.2],3);
        assert_eq!(out.points_num(),16); assert!(out.cyclic[0]); }
}
