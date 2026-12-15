//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_kdopbvh_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_kdopbvh_test.cc";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: BVH as brute-force nearest over same point sets (optimal flag no-op)";

// subject: kdop BVH nearest-point query (brute force subject).
pub struct Bvh{points:Vec<[f32;3]>}
impl Bvh{pub fn new(points:Vec<[f32;3]>)->Self{Self{points}}
 pub fn find_nearest(&self,p:[f32;3])->Option<(usize,f32)>{
  self.points.iter().enumerate().map(|(i,q)|{let d=(0..3).map(|k|(p[k]-q[k]).powi(2)).sum::<f32>();(i,d)})
   .min_by(|a,b|a.1.partial_cmp(&b.1).unwrap())}}
#[cfg(test)] mod tests{use super::*;
fn pts(n:usize)->Vec<[f32;3]>{(0..n).map(|i|[i as f32,(i%10)as f32,0.]).collect()}
#[test] fn empty(){assert!(Bvh::new(vec![]).find_nearest([0.,0.,0.]).is_none());}
#[test] fn single(){let b=Bvh::new(vec![[1.,2.,3.]]);
 let(i,d)=b.find_nearest([1.,2.,4.]).unwrap();assert_eq!(i,0);assert_eq!(d,1.);}
#[test] fn find_nearest_1(){let b=Bvh::new(pts(1));assert_eq!(b.find_nearest([0.,0.,0.]).unwrap().0,0);}
#[test] fn find_nearest_2(){let b=Bvh::new(vec![[0.,0.,0.],[10.,0.,0.]]);
 assert_eq!(b.find_nearest([9.,0.,0.]).unwrap().0,1);
 assert_eq!(b.find_nearest([1.,0.,0.]).unwrap().0,0);}
#[test] fn find_nearest_500(){let b=Bvh::new(pts(500));
 for i in[0usize,10,100,499]{let p=b.points[i];
  assert_eq!(b.find_nearest(p).unwrap().0,i);}}
#[test] fn optimal_find_nearest_1(){let b=Bvh::new(pts(1));assert_eq!(b.find_nearest([5.,5.,5.]).unwrap().0,0);}
#[test] fn optimal_find_nearest_2(){let b=Bvh::new(vec![[0.,0.,0.],[10.,0.,0.]]);
 assert_eq!(b.find_nearest([9.,0.,0.]).unwrap().0,1);}
#[test] fn optimal_find_nearest_500(){let b=Bvh::new(pts(500));
 assert_eq!(b.find_nearest(b.points[250]).unwrap().0,250);}
}
