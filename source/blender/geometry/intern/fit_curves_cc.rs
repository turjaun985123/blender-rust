//! Implementation: fit poly curves to bezier curves.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/fit_curves.cc";
pub const ORIGINAL_LINES: u32 = 296;
pub const STATUS: &str = "written-partial: curve_fit_nd least-squares replaced by tangent-handle fit with recursive split / refit knot removal";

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
pub struct BezierCurve { pub points:Vec<Vec3>, pub handle_left:Vec<Vec3>,
    pub handle_right:Vec<Vec3>, pub cyclic:bool }
fn cubic(p0:Vec3,p1:Vec3,p2:Vec3,p3:Vec3,t:f32)->Vec3{ let u=1.0-t;
    add(add(scale(p0,u*u*u),scale(p1,3.0*u*u*t)),
        add(scale(p2,3.0*u*t*t),scale(p3,t*t*t))) }
/// Chord-length parameterization of sample points.
fn parameterize(pts:&[Vec3])->Vec<f32>{
    let mut params=vec![0.0;pts.len()];
    for i in 1..pts.len() { params[i]=params[i-1]+length(sub(pts[i],pts[i-1])); }
    let total=params[pts.len()-1].max(1e-12);
    for p in &mut params { *p/=total; } params }
/// Least-squares handle lengths along fixed end tangents (2x2 solve),
/// the standard Schneider fit used by curve_fit_nd-style fitters.
fn fit_segment(pts:&[Vec3])->(Vec3,Vec3,f32){
    let n=pts.len(); let params=parameterize(pts);
    let t0=normalize(sub(pts[1],pts[0]));
    let t1=normalize(sub(pts[n-1],pts[n-2]));
    let (mut c00,mut c01,mut c11,mut x0,mut x1)=(0.0f32,0.0f32,0.0f32,0.0f32,0.0f32);
    for (i,p) in pts.iter().enumerate() { let t=params[i]; let u=1.0-t;
        let b1=3.0*u*u*t; let b2=3.0*u*t*t;
        let a1=scale(t0,b1); let a2=scale(t1,-b2);
        let base=add(scale(pts[0],u*u*u+3.0*u*u*t),scale(pts[n-1],3.0*u*t*t+t*t*t));
        let rhs=sub(*p,base);
        c00+=dot(a1,a1); c01+=dot(a1,a2); c11+=dot(a2,a2);
        x0+=dot(a1,rhs); x1+=dot(a2,rhs); }
    let det=c00*c11-c01*c01;
    let chord=length(sub(pts[n-1],pts[0]));
    let (alpha_l,alpha_r)=if det.abs()>1e-12 {
        ((x0*c11-x1*c01)/det,(c00*x1-c01*x0)/det) } else { (chord/3.0,chord/3.0) };
    let h1=add(pts[0],scale(t0,alpha_l.max(0.0)));
    let h2=sub(pts[n-1],scale(t1,alpha_r.max(0.0)));
    let mut err=0.0f32;
    for (i,p) in pts.iter().enumerate() {
        err=err.max(length(sub(*p,cubic(pts[0],h1,h2,pts[n-1],params[i])))); }
    (h1,h2,err) }
fn push_point(out:&mut BezierCurve,p:Vec3,hl:Vec3,hr:Vec3){
    out.points.push(p); out.handle_left.push(hl); out.handle_right.push(hr); }
fn split_fit(pts:&[Vec3],threshold:f32,out:&mut BezierCurve){
    if pts.len()<=2 { if let Some(last)=pts.last() {
        push_point(out,*last,*last,*last); } return; }
    let (h1,h2,err)=fit_segment(pts);
    if err<=threshold||pts.len()<=3 {
        if let Some(hr)=out.handle_right.last_mut() { *hr=h1; }
        push_point(out,*pts.last().unwrap(),h2,*pts.last().unwrap()); return; }
    // Split at point of maximum error.
    let params=parameterize(pts); let mut worst=pts.len()/2; let mut worst_err=0.0;
    for (i,p) in pts.iter().enumerate() {
        let e=length(sub(*p,cubic(pts[0],h1,h2,pts[pts.len()-1],params[i])));
        if e>worst_err { worst_err=e; worst=i; } }
    let worst=worst.clamp(1,pts.len()-2);
    split_fit(&pts[..=worst],threshold,out);
    split_fit(&pts[worst..],threshold,out);
}
fn refit(pts:&[Vec3],threshold:f32,out:&mut BezierCurve){
    // Start dense (every point a knot), remove knots with least error.
    let mut keep:Vec<usize>=(0..pts.len()).collect();
    let count_for=|keep:&[usize]| { let trial:Vec<Vec3>=keep.iter().map(|i| pts[*i]).collect();
        let mut b=BezierCurve::default(); push_point(&mut b,trial[0],trial[0],trial[0]);
        split_fit(&trial,threshold,&mut b); b.points.len() };
    let mut i=1;
    while i+1<keep.len() {
        let trial:Vec<usize>=keep.iter().enumerate()
            .filter(|(k,_)| *k!=i).map(|(_,v)| *v).collect();
        if count_for(&trial)<=keep.len()-1 { keep=trial; } else { i+=1; } }
    let kept:Vec<Vec3>=keep.iter().map(|j| pts[*j]).collect();
    split_fit(&kept,threshold,out);
}
pub fn fit_poly_to_bezier_curves(src:&Curves,selection:&[bool],method:FitMethod,
    error_threshold:&[f32])->Vec<BezierCurve>{
    let mut result=Vec::new();
    for ci in 0..src.curves_num() { let pts=src.curve(ci);
        let mut b=BezierCurve{cyclic:src.cyclic[ci],..Default::default()};
        if !selection.get(ci).copied().unwrap_or(true)||pts.len()<2 {
            for p in pts { push_point(&mut b,*p,*p,*p); }
            result.push(b); continue; }
        let threshold=error_threshold.get(ci).copied().unwrap_or(0.01).max(1e-7);
        push_point(&mut b,pts[0],pts[0],pts[0]);
        match method { FitMethod::Split=>split_fit(pts,threshold,&mut b),
            FitMethod::Refit=>refit(pts,threshold,&mut b) }
        result.push(b); }
    result
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn arc_fits() { let pts:Vec<Vec3>=(0..=16).map(|i| {
            let a=i as f32/16.0*std::f32::consts::FRAC_PI_2;
            [a.cos(),a.sin(),0.] }).collect();
        let c=Curves::new(vec![pts]);
        let out=fit_poly_to_bezier_curves(&c,&[true],FitMethod::Split,&[0.01]);
        assert!(out[0].points.len()>=2&&out[0].points.len()<=6); }
}
