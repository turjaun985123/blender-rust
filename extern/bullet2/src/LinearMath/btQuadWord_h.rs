//! Rust port of Bullet LinearMath `btQuadWord.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btQuadWord.h";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written";

/// btQuadWord: 4-wide scalar quad (SIMD register stand-in).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct BtQuadWord{pub m:[f32;4]}
impl BtQuadWord{
 pub fn new(x:f32,y:f32,z:f32,w:f32)->Self{Self{m:[x,y,z,w]}}
 pub fn splat(v:f32)->Self{Self{m:[v;4]}}
 pub fn x(&self)->f32{self.m[0]}pub fn y(&self)->f32{self.m[1]}
 pub fn z(&self)->f32{self.m[2]}pub fn w(&self)->f32{self.m[3]}
 pub fn set_x(&mut self,v:f32){self.m[0]=v;}
 pub fn set_y(&mut self,v:f32){self.m[1]=v;}
 pub fn set_z(&mut self,v:f32){self.m[2]=v;}
 pub fn set_w(&mut self,v:f32){self.m[3]=v;}
 pub fn get(&self,i:usize)->f32{self.m[i]}
 pub fn set(&mut self,i:usize,v:f32){self.m[i]=v;}
 pub fn add(self,o:Self)->Self{Self{m:[self.m[0]+o.m[0],self.m[1]+o.m[1],self.m[2]+o.m[2],self.m[3]+o.m[3]]}}
 pub fn sub(self,o:Self)->Self{Self{m:[self.m[0]-o.m[0],self.m[1]-o.m[1],self.m[2]-o.m[2],self.m[3]-o.m[3]]}}
 pub fn mul(self,o:Self)->Self{Self{m:[self.m[0]*o.m[0],self.m[1]*o.m[1],self.m[2]*o.m[2],self.m[3]*o.m[3]]}}
 pub fn div(self,o:Self)->Self{Self{m:[self.m[0]/o.m[0],self.m[1]/o.m[1],self.m[2]/o.m[2],self.m[3]/o.m[3]]}}
 pub fn scale(self,s:f32)->Self{self.mul(Self::splat(s))}
 pub fn neg(self)->Self{self.scale(-1.0)}
 pub fn abs(self)->Self{Self{m:[self.m[0].abs(),self.m[1].abs(),self.m[2].abs(),self.m[3].abs()]}}
 pub fn dot3(self,o:Self)->f32{self.m[0]*o.m[0]+self.m[1]*o.m[1]+self.m[2]*o.m[2]}
 pub fn dot4(self,o:Self)->f32{self.dot3(o)+self.m[3]*o.m[3]}
 pub fn length3(self)->f32{self.dot3(self).sqrt()}
 pub fn length4(self)->f32{self.dot4(self).sqrt()}
 pub fn normalized3(self)->Self{let l=self.length3();
  if l>0.0{Self{m:[self.m[0]/l,self.m[1]/l,self.m[2]/l,self.m[3]]}}else{self}}
 pub fn cross3(self,o:Self)->Self{Self::new(
  self.m[1]*o.m[2]-self.m[2]*o.m[1],
  self.m[2]*o.m[0]-self.m[0]*o.m[2],
  self.m[0]*o.m[1]-self.m[1]*o.m[0],0.0)}
 pub fn min(self,o:Self)->Self{Self{m:[self.m[0].min(o.m[0]),self.m[1].min(o.m[1]),self.m[2].min(o.m[2]),self.m[3].min(o.m[3])]}}
 pub fn max(self,o:Self)->Self{Self{m:[self.m[0].max(o.m[0]),self.m[1].max(o.m[1]),self.m[2].max(o.m[2]),self.m[3].max(o.m[3])]}}
 pub fn clamp(self,lo:Self,hi:Self)->Self{self.max(lo).min(hi)}
 pub fn lerp(self,o:Self,t:f32)->Self{self.add(o.sub(self).scale(t))}
 pub fn swizzle(self,idx:[usize;4])->Self{
  Self{m:[self.m[idx[0]],self.m[idx[1]],self.m[idx[2]],self.m[idx[3]]]}}
 pub fn is_finite(self)->bool{self.m.iter().all(|v|v.is_finite())}
 pub fn approx_eq(self,o:Self,eps:f32)->bool{
  (0..4).all(|i|(self.m[i]-o.m[i]).abs()<=eps)}
}
impl std::ops::Add for BtQuadWord{type Output=Self;
 fn add(self,o:Self)->Self{BtQuadWord::add(self,o)}}
impl std::ops::Sub for BtQuadWord{type Output=Self;
 fn sub(self,o:Self)->Self{BtQuadWord::sub(self,o)}}
impl std::ops::Mul<f32> for BtQuadWord{type Output=Self;
 fn mul(self,s:f32)->Self{self.scale(s)}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn ops(){let a=BtQuadWord::new(1.0,2.0,3.0,4.0);
  assert_eq!(a.dot4(a),30.0);
  assert_eq!(a.swizzle([3,2,1,0]),BtQuadWord::new(4.0,3.0,2.0,1.0));
  assert_eq!((a+a).x(),2.0);
  assert!(a.normalized3().length3()-1.0<1e-6);}}
