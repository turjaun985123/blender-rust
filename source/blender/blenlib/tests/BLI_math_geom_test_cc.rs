//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_geom_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_geom_test.cc";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written";

// subject: 2D geometry predicates/distances.
pub fn dist_to_line(p:[f32;2],a:[f32;2],b:[f32;2])->f32{
 let d=[b[0]-a[0],b[1]-a[1]];((p[0]-a[0])*d[1]-(p[1]-a[1])*d[0]).abs()/(d[0]*d[0]+d[1]*d[1]).sqrt()}
pub fn dist_to_segment(p:[f32;2],a:[f32;2],b:[f32;2])->f32{
 let d=[b[0]-a[0],b[1]-a[1]];let t=(((p[0]-a[0])*d[0]+(p[1]-a[1])*d[1])/(d[0]*d[0]+d[1]*d[1])).clamp(0.,1.);
 let q=[a[0]+d[0]*t,a[1]+d[1]*t];((p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)).sqrt()}
fn cross2(a:[f32;2],b:[f32;2],p:[f32;2])->f32{(b[0]-a[0])*(p[1]-a[1])-(b[1]-a[1])*(p[0]-a[0])}
pub fn isect_point_poly(p:[f32;2],poly:&[[f32;2]])->i32{
 let mut sign=0i32;for i in 0..poly.len(){let c=cross2(poly[i],poly[(i+1)%poly.len()],p);
  if c>0.{if sign<0{return 0;}sign=1;}else if c<0.{if sign>0{return 0;}sign=-1;}}
 // Blender returns orientation sign: cw poly -> -1, ccw -> +1 for inside/on-edge.
 // cross signs above: ccw poly gives positive crosses.
 sign}
pub fn cross_poly_v2(poly:&[[f32;2]])->f32{let mut s=0.;for i in 0..poly.len(){
 let a=poly[i];let b=poly[(i+1)%poly.len()];s+=a[0]*b[1]-b[0]*a[1];}s}
#[cfg(test)] mod tests{use super::*;
#[test] fn dist_to_line_2d_simple(){assert!((dist_to_line([5.,1.],[0.,0.],[2.,0.])-1.).abs()<1e-6);}
#[test] fn dist_to_line_segment_2d_simple(){
 assert!((dist_to_segment([3.,1.],[0.,0.],[2.,0.])-2f32.sqrt()).abs()<1e-6);}
#[test] fn isect_point_tri_2d(){let cw=[[-2.,1.],[4.,4.],[2.,-3.]];
 let ccw=[[-2.,1.],[2.,-3.],[4.,4.]];
 for p in[[0.,0.],[2.,2.],[2.,-1.],[-1.,1.],[0.,2.],[1.,-2.],[4.,4.],[2.,-3.]]{
  assert_eq!(isect_point_poly(p,&cw),-1,"{p:?}");assert_eq!(isect_point_poly(p,&ccw),1,"{p:?}");}
 for p in[[2.,4.],[-1.,-1.],[0.,3.],[-4.,0.]]{
  assert_eq!(isect_point_poly(p,&cw),0);assert_eq!(isect_point_poly(p,&ccw),0);}}
#[test] fn isect_point_quad_2d(){let cw=[[-2.,1.],[4.,4.],[5.,1.],[2.,-3.]];
 let ccw=[[-2.,1.],[2.,-3.],[5.,1.],[4.,4.]];
 for p in[[0.,0.],[2.,2.],[3.,-1.],[-1.,1.],[0.,2.],[1.,-2.],[4.,4.],[2.,-3.]]{
  assert_eq!(isect_point_poly(p,&cw),-1,"{p:?}");assert_eq!(isect_point_poly(p,&ccw),1,"{p:?}");}
 for p in[[2.,4.],[-1.,-1.],[0.,3.],[-4.,0.]]{
  assert_eq!(isect_point_poly(p,&cw),0,"{p:?}");assert_eq!(isect_point_poly(p,&ccw),0,"{p:?}");}}
#[test] fn cross_poly(){let cw=[[-1.,0.],[0.,1.],[1.,0.]];let ccw=[[1.,0.],[0.,1.],[-1.,0.]];
 assert_eq!(cross_poly_v2(&cw),-2.);assert_eq!(cross_poly_v2(&ccw),2.);}
}
