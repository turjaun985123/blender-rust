//! Rust port of Bullet LinearMath `btGrahamScan2dConvexHull.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btGrahamScan2dConvexHull.h";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct GrahamVector3{pub x:f32,pub y:f32,pub z:f32,pub angle:f32}
impl GrahamVector3{
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z,angle:0.0}}
}
fn cross2(o:&GrahamVector3,a:&GrahamVector3,b:&GrahamVector3)->f32{
 (a.x-o.x)*(b.y-o.y)-(a.y-o.y)*(b.x-o.x)}
/// btGrahamScanConvexHull2D: hull of XY projection, CCW, no duplicate
/// closing point. Collinear edge points are dropped (strict turns).
pub fn graham_scan_convex_hull_2d(points:&[GrahamVector3])->Vec<GrahamVector3>{
 let mut pts:Vec<GrahamVector3>=Vec::new();
 for &p in points{if !pts.iter().any(|q|(q.x-p.x).abs()<1e-9&&(q.y-p.y).abs()<1e-9){pts.push(p);}}
 if pts.len()<=1{return pts;}
 // pivot: lowest y, then lowest x
 let pivot=*pts.iter().min_by(|a,b|a.y.partial_cmp(&b.y).unwrap()
   .then(a.x.partial_cmp(&b.x).unwrap())).unwrap();
 for p in &mut pts{p.angle=(p.y-pivot.y).atan2(p.x-pivot.x);}
 pts.sort_by(|a,b|a.angle.partial_cmp(&b.angle).unwrap()
   .then(((a.x-pivot.x).powi(2)+(a.y-pivot.y).powi(2))
     .partial_cmp(&((b.x-pivot.x).powi(2)+(b.y-pivot.y).powi(2))).unwrap()));
 let mut stack:Vec<GrahamVector3>=Vec::new();
 for p in pts{
  while stack.len()>=2&&cross2(&stack[stack.len()-2],&stack[stack.len()-1],&p)<=1e-12{
   stack.pop();}
  stack.push(p);
 }
 stack
}
pub fn hull_area_2d(hull:&[GrahamVector3])->f32{
 let mut a=0.0;for i in 0..hull.len(){let p=hull[i];let q=hull[(i+1)%hull.len()];
  a+=p.x*q.y-q.x*p.y;}a*0.5}
pub fn point_in_convex_2d(hull:&[GrahamVector3],p:GrahamVector3)->bool{
 if hull.len()<3{return false;}
 (0..hull.len()).all(|i|cross2(&hull[i],&hull[(i+1)%hull.len()],&p)>=-1e-9)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn square_with_interior(){
  let pts=[(0.0,0.0),(2.0,0.0),(2.0,2.0),(0.0,2.0),(1.0,1.0),(1.0,0.0)]
   .iter().map(|&(x,y)|GrahamVector3::new(x,y,0.0)).collect::<Vec<_>>();
  let h=graham_scan_convex_hull_2d(&pts);
  assert_eq!(h.len(),4);assert!((hull_area_2d(&h).abs()-4.0).abs()<1e-6);
  assert!(point_in_convex_2d(&h,GrahamVector3::new(1.0,1.0,0.0)));
  assert!(!point_in_convex_2d(&h,GrahamVector3::new(3.0,1.0,0.0)));}}
