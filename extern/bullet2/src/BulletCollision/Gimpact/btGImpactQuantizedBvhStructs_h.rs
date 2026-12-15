//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btGImpactQuantizedBvhStructs.h` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btGImpactQuantizedBvhStructs.h";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{pub fn new(min:Vec3,max:Vec3)->Self{Self{min:min.min(max),max:min.max(max)}}
 pub fn from_points(p:&[Vec3])->Self{let mut a=Self{min:Vec3::new(f64::INFINITY,f64::INFINITY,f64::INFINITY),
  max:Vec3::new(f64::NEG_INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY)};
  for &q in p{a=a.merged_point(q);} if p.is_empty(){Self{min:Vec3::ZERO,max:Vec3::ZERO}}else{a}}
 pub fn merged_point(self,p:Vec3)->Self{Self{min:self.min.min(p),max:self.max.max(p)}}
 pub fn merged(self,o:Self)->Self{Self{min:self.min.min(o.min),max:self.max.max(o.max)}}
 pub fn overlaps(self,o:Self)->bool{self.min.x<=o.max.x&&o.min.x<=self.max.x&&
  self.min.y<=o.max.y&&o.min.y<=self.max.y&&self.min.z<=o.max.z&&o.min.z<=self.max.z}
 pub fn contains(self,p:Vec3)->bool{p.x>=self.min.x&&p.x<=self.max.x&&p.y>=self.min.y&&
  p.y<=self.max.y&&p.z>=self.min.z&&p.z<=self.max.z}
 pub fn center(self)->Vec3{(self.min+self.max)*0.5}
 pub fn extents(self)->Vec3{self.max-self.min}
 pub fn surface_area(self)->Scalar{let e=self.extents();2.0*(e.x*e.y+e.y*e.z+e.z*e.x).max(0.0)}
 pub fn expanded(self,m:Scalar)->Self{let d=Vec3::new(m,m,m);Self{min:self.min-d,max:self.max+d}}
 pub fn ray_hit(self,from:Vec3,to:Vec3)->Option<Scalar>{let d=to-from;let mut t0=0.0f64;let mut t1=1.0f64;
  for i in 0..3{let (o,dd,lo,hi)=(from.axis(i),d.axis(i),self.min.axis(i),self.max.axis(i));
   if dd.abs()<1e-12{if o<lo||o>hi{return None;}}
   else{let mut a=(lo-o)/dd;let mut b=(hi-o)/dd;if a>b{std::mem::swap(&mut a,&mut b);}
    t0=t0.max(a);t1=t1.min(b);if t0>t1{return None;}}}Some(t0)}}

/// Quantisation parameters for a 16-bit BVH (btQuantization core).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quantization{pub min_bound:Vec3,pub max_bound:Vec3,pub scale:Vec3}
impl Quantization{pub fn calc(src_min:Vec3,src_max:Vec3,margin:Scalar)->Self{
  let clamp=Vec3::new(margin,margin,margin);
  let min_bound=src_min-clamp;let max_bound=src_max+clamp;
  let size=max_bound-min_bound;
  let inv=|v:Scalar|if v.abs()<1e-12{0.0}else{65535.0/v};
  Self{min_bound,max_bound,scale:Vec3::new(inv(size.x),inv(size.y),inv(size.z))}}
 pub fn quantize_clamp(self,p:Vec3)->[u16;3]{
  let c=p.max(self.min_bound).min(self.max_bound);
  let v=Vec3::new((c.x-self.min_bound.x)*self.scale.x,
   (c.y-self.min_bound.y)*self.scale.y,(c.z-self.min_bound.z)*self.scale.z);
  [(v.x+0.5) as u16,(v.y+0.5) as u16,(v.z+0.5) as u16]}
 pub fn unquantize(self,q:[u16;3])->Vec3{Vec3::new(
  q[0] as Scalar/self.scale.x.max(1e-12)+self.min_bound.x,
  q[1] as Scalar/self.scale.y.max(1e-12)+self.min_bound.y,
  q[2] as Scalar/self.scale.z.max(1e-12)+self.min_bound.z)}
 pub fn quantize_aabb(self,b:Aabb)->([u16;3],[u16;3]){
  (self.quantize_clamp(b.min),self.quantize_clamp(b.max))}}
pub fn bt_calc_quantization_parameters(src_min:Vec3,src_max:Vec3,margin:Scalar)
 ->Quantization{Quantization::calc(src_min,src_max,margin)}
pub fn bt_quantize_clamp(q:&Quantization,p:Vec3)->[u16;3]{q.quantize_clamp(p)}
pub fn bt_unquantize(q:&Quantization,v:[u16;3])->Vec3{q.unquantize(v)}

/// Quantised BVH node: u16 bounds + escape/data index.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct GimQuantizedBvhNode{pub quantized_min:[u16;3],pub quantized_max:[u16;3],
 pub escape_index_or_data_index:i32}
impl GimQuantizedBvhNode{pub fn is_leaf(self)->bool{self.escape_index_or_data_index>=0}
 pub fn bound(self,q:&Quantization)->Aabb{Aabb::new(
  q.unquantize(self.quantized_min),q.unquantize(self.quantized_max))}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn node_bound(){let q=Quantization::calc(Vec3::ZERO,Vec3::new(1.0,1.0,1.0),0.0);
  let n=GimQuantizedBvhNode{quantized_min:[0,0,0],quantized_max:[65535,65535,65535],
   escape_index_or_data_index:2};
  assert!(n.is_leaf());assert!((n.bound(&q).max.x-1.0).abs()<0.01);}}
