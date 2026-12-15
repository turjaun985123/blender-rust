//! Fit poly curves to bezier curves within an error threshold.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_fit_curves.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written-partial: curve_fit_nd least-squares replaced by recursive split / knot-removal approximations";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum FitMethod { Refit, Split }
#[derive(Clone,Debug,Default)]
pub struct BezierCurve { pub points:Vec<Vec3>, pub handle_left:Vec<Vec3>, pub handle_right:Vec<Vec3>, pub cyclic:bool }
fn cubic(p0:Vec3,p1:Vec3,p2:Vec3,p3:Vec3,t:f32)->Vec3{ let u=1.-t;
    add(add(scale(p0,u*u*u),scale(p1,3.*u*u*t)),add(scale(p2,3.*u*t*t),scale(p3,t*t*t))) }
/// Fit one segment: handles along end tangents (Catmull-Rom style), scaled
/// by chord length; error = max distance of samples to the cubic.
fn fit_segment(pts:&[Vec3]) -> (Vec3,Vec3,f32) {
    let n=pts.len(); let chord=length(sub(pts[n-1],pts[0]));
    let t0=normalize(sub(pts[1],pts[0])); let t1=normalize(sub(pts[n-1],pts[n-2]));
    let h1=add(pts[0],scale(t0,chord/3.)); let h2=sub(pts[n-1],scale(t1,chord/3.));
    let mut err=0.0f32; for (i,p) in pts.iter().enumerate() { let t=i as f32/(n-1) as f32;
        err=err.max(length(sub(*p,cubic(pts[0],h1,h2,pts[n-1],t)))); }
    (h1,h2,err)
}
fn split_fit(pts:&[Vec3], threshold:f32, out:&mut BezierCurve) {
    if pts.len()<=2 { push_point(out,*pts.last().unwrap(),*pts.last().unwrap(),*pts.last().unwrap()); return; }
    let (h1,h2,err)=fit_segment(pts);
    if err<=threshold || pts.len()<=3 {
        // Patch previous point's right handle, then add end point.
        if let Some(hr)=out.handle_right.last_mut() { *hr=h1; }
        push_point(out,*pts.last().unwrap(),h2,*pts.last().unwrap()); return; }
    let mid=pts.len()/2; split_fit(&pts[..=mid],threshold,out); split_fit(&pts[mid..],threshold,out);
}
fn push_point(out:&mut BezierCurve,p:Vec3,hl:Vec3,hr:Vec3){ out.points.push(p); out.handle_left.push(hl); out.handle_right.push(hr); }
pub fn fit_poly_to_bezier_curves(src:&Curves, selection:&[bool], method:FitMethod, error_threshold:&[f32]) -> Vec<BezierCurve> {
    let mut result=Vec::new();
    for ci in 0..src.curves_num() { let pts=src.curve(ci);
        if !selection.get(ci).copied().unwrap_or(true) || pts.len()<2 {
            let mut b=BezierCurve{cyclic:src.cyclic[ci],..Default::default()};
            for p in pts { push_point(&mut b,*p,*p,*p); } result.push(b); continue; }
        let threshold=error_threshold.get(ci).copied().unwrap_or(0.01).max(1e-6);
        let mut b=BezierCurve{cyclic:src.cyclic[ci],..Default::default()};
        push_point(&mut b,pts[0],pts[0],pts[0]);
        match method { FitMethod::Split=>split_fit(pts,threshold,&mut b),
            FitMethod::Refit=>{ // Dense start, greedily drop interior points while error allows.
                let mut keep:Vec<usize>=(0..pts.len()).collect(); let mut i=1;
                while i+1<keep.len() { let trial:Vec<Vec3>=keep.iter().enumerate().filter(|(k,_)| *k!=i).map(|(_,j)| pts[*j]).collect();
                    let mut tb=BezierCurve::default(); push_point(&mut tb,trial[0],trial[0],trial[0]);
                    split_fit(&trial,threshold,&mut tb);
                    if tb.points.len()<=keep.len()-1 { keep.remove(i); } else { i+=1; } }
                let kept:Vec<Vec3>=keep.iter().map(|j| pts[*j]).collect(); split_fit(&kept,threshold,&mut b); } }
        result.push(b); }
    result
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn straight_line_one_segment() { let c=Curves::new(vec![(0..5).map(|i| [i as f32,0.,0.]).collect()]);
        let out=fit_poly_to_bezier_curves(&c,&[true],FitMethod::Split,&[0.01]); assert_eq!(out[0].points.len(),2); }
}
