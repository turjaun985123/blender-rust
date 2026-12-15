//! Rust port of `extern/bullet2/src/LinearMath/btAabbUtil2.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btAabbUtil2.h";
pub const ORIGINAL_LINES: u32 = 217;
pub const STATUS: &str = "written";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{
 pub fn new(min:Vec3,max:Vec3)->Self{Self{min,max}}
 pub fn from_center_half_extents(center:Vec3,half:Vec3)->Self{
  Self{min:center-half,max:center+half}}
 pub fn center(&self)->Vec3{(self.min+self.max)*0.5}
 pub fn half_extents(&self)->Vec3{(self.max-self.min)*0.5}
 pub fn expand(&mut self,margin:f64){
  let m=Vec3::new(margin,margin,margin);self.min-=m;self.max+=m;}
 pub fn expanded(&self,margin:f64)->Self{let mut a=*self;a.expand(margin);a}
 pub fn contains_point(&self,p:Vec3)->bool{test_point_against_aabb(self.min,self.max,p)}
 pub fn overlaps(&self,other:&Aabb)->bool{
  test_aabb_against_aabb(self.min,self.max,other.min,other.max)}
 pub fn union(&self,other:&Aabb)->Aabb{Aabb{
  min:self.min.component_min(other.min),max:self.max.component_max(other.max)}}
 pub fn surface_area(&self)->f64{let d=self.max-self.min;
  2.0*(d.x*d.y+d.y*d.z+d.z*d.x)}
 pub fn volume(&self)->f64{let d=self.max-self.min;d.x*d.y*d.z}
}
pub fn aabb_expand(min:&mut Vec3,max:&mut Vec3,margin:f64){
 let m=Vec3::new(margin,margin,margin);*min-=m;*max+=m;}
pub fn test_point_against_aabb(min:Vec3,max:Vec3,point:Vec3)->bool{
 !(min.x>point.x||max.x<point.x||min.y>point.y||max.y<point.y
   ||min.z>point.z||max.z<point.z)}
pub fn test_aabb_against_aabb(min1:Vec3,max1:Vec3,min2:Vec3,max2:Vec3)->bool{
 !(min1.x>max2.x||max1.x<min2.x||min1.y>max2.y||max1.y<min2.y
   ||min1.z>max2.z||max1.z<min2.z)}
/// Conservative (AABB-of-triangle) test, as upstream.
pub fn test_triangle_against_aabb(vertices:[Vec3;3],min:Vec3,max:Vec3)->bool{
 for axis in 0..3{
  let (lo,hi)=(match axis{0=>(min.x,max.x),1=>(min.y,max.y),_=>(min.z,max.z)});
  let vals=[match axis{0=>vertices[0].x,1=>vertices[0].y,_=>vertices[0].z},
            match axis{0=>vertices[1].x,1=>vertices[1].y,_=>vertices[1].z},
            match axis{0=>vertices[2].x,1=>vertices[2].y,_=>vertices[2].z}];
  if vals.iter().copied().fold(f64::INFINITY,f64::min)>hi{return false;}
  if vals.iter().copied().fold(f64::NEG_INFINITY,f64::max)<lo{return false;}}
 true}
pub fn bt_outcode(p:Vec3,half_extent:Vec3)->i32{
 (if p.x<-half_extent.x{0x01}else{0})|(if p.x>half_extent.x{0x08}else{0})
 |(if p.y<-half_extent.y{0x02}else{0})|(if p.y>half_extent.y{0x10}else{0})
 |(if p.z<-half_extent.z{0x04}else{0})|(if p.z>half_extent.z{0x20}else{0})}
/// Slab ray/AABB test with precomputed inverse direction and signs.
/// Returns entry parameter tmin when the ray hits within [lambda_min,lambda_max].
pub fn bt_ray_aabb2(ray_from:Vec3,ray_inv_direction:Vec3,ray_sign:[usize;3],
 bounds:[Vec3;2],lambda_min:f64,lambda_max:f64)->Option<f64>{
 let comp=|v:Vec3,i:usize|match i{0=>v.x,1=>v.y,_=>v.z};
 let mut tmin=f64::NEG_INFINITY;let mut tmax=f64::INFINITY;
 for i in 0..3{
  let lo=(comp(bounds[ray_sign[i]],i)-comp(ray_from,i))*comp(ray_inv_direction,i);
  let hi=(comp(bounds[1-ray_sign[i]],i)-comp(ray_from,i))*comp(ray_inv_direction,i);
  if lo>tmax||hi<tmin{return None;}
  tmin=tmin.max(lo);tmax=tmax.min(hi);}
 if tmin<lambda_max&&tmax>lambda_min{Some(tmin)}else{None}}
/// Ray segment vs AABB; on hit returns (param, hit normal) with param in
/// [0, max_param] as a fraction of (ray_to - ray_from).
pub fn bt_ray_aabb(ray_from:Vec3,ray_to:Vec3,aabb_min:Vec3,aabb_max:Vec3,
 max_param:f64)->Option<(f64,Vec3)>{
 let half=(aabb_max-aabb_min)*0.5;let center=(aabb_max+aabb_min)*0.5;
 let source=ray_from-center;let target=ray_to-center;
 let source_out=bt_outcode(source,half);let target_out=bt_outcode(target,half);
 if source_out&target_out!=0{return None;}
 let r=target-source;
 let comp=|v:Vec3,i:usize|match i{0=>v.x,1=>v.y,_=>v.z};
 let mut lambda_enter=0.0f64;let mut lambda_exit=max_param;
 let mut hit_normal=Vec3::ZERO;let mut norm_sign=1.0f64;let mut bit=1i32;
 for _ in 0..2{
  for i in 0..3{
   if source_out&bit!=0{
    let lambda=(-comp(source,i)-comp(half,i)*norm_sign)/comp(r,i);
    if lambda_enter<=lambda{lambda_enter=lambda;
     hit_normal=match i{0=>Vec3::new(norm_sign,0.0,0.0),
      1=>Vec3::new(0.0,norm_sign,0.0),_=>Vec3::new(0.0,0.0,norm_sign)};}}
   else if target_out&bit!=0{
    let lambda=(-comp(source,i)-comp(half,i)*norm_sign)/comp(r,i);
    lambda_exit=lambda_exit.min(lambda);}
   bit<<=1;}
  norm_sign=-1.0;}
 if lambda_enter<=lambda_exit{Some((lambda_enter,hit_normal))}else{None}}
/// Transform an AABB by basis rows + origin (absolute-basis extent method).
pub fn bt_transform_aabb(half_extents:Vec3,margin:f64,basis:[Vec3;3],
 origin:Vec3)->(Vec3,Vec3){
 let h=half_extents+Vec3::new(margin,margin,margin);
 let abs=|v:Vec3|Vec3::new(v.x.abs(),v.y.abs(),v.z.abs());
 let extent=Vec3::new(h.dot(abs(basis[0])),h.dot(abs(basis[1])),h.dot(abs(basis[2])));
 (origin-extent,origin+extent)}
pub fn bt_transform_aabb_min_max(local_min:Vec3,local_max:Vec3,margin:f64,
 basis:[Vec3;3],origin:Vec3)->(Vec3,Vec3){
 debug_assert!(local_min.x<=local_max.x&&local_min.y<=local_max.y
  &&local_min.z<=local_max.z);
 let half=(local_max-local_min)*0.5;
 let local_center=(local_max+local_min)*0.5;
 let center=Vec3::new(basis[0].dot(local_center),basis[1].dot(local_center),
  basis[2].dot(local_center))+origin;
 bt_transform_aabb(half,margin,basis,center)}
pub fn test_quantized_aabb_against_quantized_aabb(min1:[u16;3],max1:[u16;3],
 min2:[u16;3],max2:[u16;3])->bool{
 (0..3).all(|i|min1[i]<=max2[i]&&max1[i]>=min2[i])}
#[cfg(test)] mod tests{use super::*;
 #[test] fn overlap_and_point(){let a=Aabb::new(Vec3::ZERO,Vec3::new(1.0,1.0,1.0));
  assert!(a.contains_point(Vec3::new(0.5,0.5,0.5)));
  assert!(!a.contains_point(Vec3::new(2.0,0.0,0.0)));
  assert!(a.overlaps(&Aabb::new(Vec3::new(0.5,0.5,0.5),Vec3::new(2.0,2.0,2.0))));
  assert!(!a.overlaps(&Aabb::new(Vec3::new(2.0,0.0,0.0),Vec3::new(3.0,1.0,1.0))));
  assert_eq!(a.surface_area(),6.0);}
 #[test] fn ray_hit_and_miss(){
  let hit=bt_ray_aabb(Vec3::new(-2.0,0.5,0.5),Vec3::new(2.0,0.5,0.5),
   Vec3::ZERO,Vec3::new(1.0,1.0,1.0),1.0).unwrap();
  assert!((hit.0-0.5).abs()<1e-9);assert_eq!(hit.1,Vec3::new(-1.0,0.0,0.0));
  assert!(bt_ray_aabb(Vec3::new(-2.0,5.0,0.5),Vec3::new(2.0,5.0,0.5),
   Vec3::ZERO,Vec3::new(1.0,1.0,1.0),1.0).is_none());}
 #[test] fn ray_aabb2_slabs(){
  let t=bt_ray_aabb2(Vec3::new(-2.0,0.5,0.5),Vec3::new(0.25,f64::INFINITY,f64::INFINITY),
   [0,0,0],[Vec3::ZERO,Vec3::new(1.0,1.0,1.0)],0.0,1.0);
  assert!(t.is_some()&&(t.unwrap()-0.5).abs()<1e-9);}
 #[test] fn transform_identity_and_rotate(){
  let basis=[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)];
  let (lo,hi)=bt_transform_aabb(Vec3::new(1.0,2.0,3.0),0.0,basis,Vec3::ZERO);
  assert_eq!(lo,Vec3::new(-1.0,-2.0,-3.0));assert_eq!(hi,Vec3::new(1.0,2.0,3.0));
  // 90-degree rotation about z swaps x/y extents.
  let rot=[Vec3::new(0.0,-1.0,0.0),Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,0.0,1.0)];
  let (_,hi)=bt_transform_aabb(Vec3::new(1.0,2.0,3.0),0.0,rot,Vec3::ZERO);
  assert_eq!(hi,Vec3::new(2.0,1.0,3.0));}
 #[test] fn quantized_and_triangle(){
  assert!(test_quantized_aabb_against_quantized_aabb([0,0,0],[10,10,10],[5,5,5],[6,6,6]));
  assert!(!test_quantized_aabb_against_quantized_aabb([0,0,0],[1,1,1],[5,5,5],[6,6,6]));
  assert!(test_triangle_against_aabb(
   [Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0)],
   Vec3::new(0.1,0.1,-1.0),Vec3::new(2.0,2.0,1.0)));}
}
