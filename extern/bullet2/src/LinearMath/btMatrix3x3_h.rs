//! Rust port of Bullet LinearMath `btMatrix3x3.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btMatrix3x3.h";
pub const ORIGINAL_LINES: u32 = 1431;
pub const STATUS: &str = "written-partial: SIMD/double-precision serialize variants and getOpenGLSubMatrix unported; core matrix algebra implemented";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>0.0{self.scale(1.0/l)}else{Self::default()}}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Default for Quat{fn default()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}}

/// btMatrix3x3: rows m[0..3], as in the original.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BtMatrix3x3{pub m:[Vec3;3]}
impl Default for BtMatrix3x3{fn default()->Self{Self::identity()}}
impl BtMatrix3x3{
 pub fn identity()->Self{Self{m:[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)]}}
 pub fn from_rows(r0:Vec3,r1:Vec3,r2:Vec3)->Self{Self{m:[r0,r1,r2]}}
 pub fn from_columns(c0:Vec3,c1:Vec3,c2:Vec3)->Self{
  Self{m:[Vec3::new(c0.x,c1.x,c2.x),Vec3::new(c0.y,c1.y,c2.y),Vec3::new(c0.z,c1.z,c2.z)]}}
 pub fn column(&self,i:usize)->Vec3{Vec3::new(
  [self.m[0].x,self.m[0].y,self.m[0].z][i],
  [self.m[1].x,self.m[1].y,self.m[1].z][i],
  [self.m[2].x,self.m[2].y,self.m[2].z][i])}
 pub fn row(&self,i:usize)->Vec3{self.m[i]}
 pub fn transpose(&self)->Self{Self::from_columns(self.m[0],self.m[1],self.m[2])}
 pub fn mul_vec(&self,v:Vec3)->Vec3{
  Vec3::new(self.m[0].dot(v),self.m[1].dot(v),self.m[2].dot(v))}
 pub fn mul(&self,o:&Self)->Self{
  let t=o.transpose();
  Self{m:[Vec3::new(self.m[0].dot(t.m[0]),self.m[0].dot(t.m[1]),self.m[0].dot(t.m[2])),
          Vec3::new(self.m[1].dot(t.m[0]),self.m[1].dot(t.m[1]),self.m[1].dot(t.m[2])),
          Vec3::new(self.m[2].dot(t.m[0]),self.m[2].dot(t.m[1]),self.m[2].dot(t.m[2]))]}}
 pub fn add(&self,o:&Self)->Self{Self{m:[self.m[0].add(o.m[0]),self.m[1].add(o.m[1]),self.m[2].add(o.m[2])]}}
 pub fn sub(&self,o:&Self)->Self{Self{m:[self.m[0].sub(o.m[0]),self.m[1].sub(o.m[1]),self.m[2].sub(o.m[2])]}}
 pub fn scale(&self,s:f32)->Self{Self{m:[self.m[0].scale(s),self.m[1].scale(s),self.m[2].scale(s)]}}
 pub fn determinant(&self)->f32{self.m[0].dot(self.m[1].cross(self.m[2]))}
 pub fn cofac(&self,r1:usize,c1:usize,r2:usize,c2:usize)->f32{
  let e=|r:usize,c:usize|[self.m[r].x,self.m[r].y,self.m[r].z][c];
  e(r1,c1)*e(r2,c2)-e(r1,c2)*e(r2,c1)}
 pub fn adjoint(&self)->Self{
  Self{m:[Vec3::new(self.cofac(1,1,2,2),self.cofac(1,2,2,0),self.cofac(1,0,2,1)),
          Vec3::new(self.cofac(2,1,0,2),self.cofac(2,2,0,0),self.cofac(2,0,0,1)),
          Vec3::new(self.cofac(0,1,1,2),self.cofac(0,2,1,0),self.cofac(0,0,1,1))]}}
 pub fn inverse(&self)->Self{
  let det=self.determinant();
  if det.abs()<1e-30{Self::identity()}else{self.adjoint().scale(1.0/det)}}
 pub fn absolute(&self)->Self{
  let a=|v:Vec3|Vec3::new(v.x.abs(),v.y.abs(),v.z.abs());
  Self{m:[a(self.m[0]),a(self.m[1]),a(self.m[2])]}}
 pub fn scaled(&self,s:Vec3)->Self{ // columns scaled
  Self{m:[Vec3::new(self.m[0].x*s.x,self.m[0].y*s.y,self.m[0].z*s.z),
          Vec3::new(self.m[1].x*s.x,self.m[1].y*s.y,self.m[1].z*s.z),
          Vec3::new(self.m[2].x*s.x,self.m[2].y*s.y,self.m[2].z*s.z)]}}
 pub fn from_quat(q:Quat)->Self{
  let(x,y,z,w)=(q.x,q.y,q.z,q.w);
  Self{m:[
   Vec3::new(1.0-2.0*(y*y+z*z),2.0*(x*y-z*w),2.0*(x*z+y*w)),
   Vec3::new(2.0*(x*y+z*w),1.0-2.0*(x*x+z*z),2.0*(y*z-x*w)),
   Vec3::new(2.0*(x*z-y*w),2.0*(y*z+x*w),1.0-2.0*(x*x+y*y))]}}
 pub fn to_quat(&self)->Quat{
  let trace=self.m[0].x+self.m[1].y+self.m[2].z;
  if trace>0.0{let s=(trace+1.0).sqrt()*2.0;
   Quat{x:(self.m[2].y-self.m[1].z)/s,y:(self.m[0].z-self.m[2].x)/s,
        z:(self.m[1].x-self.m[0].y)/s,w:0.25*s}}
  else if self.m[0].x>self.m[1].y&&self.m[0].x>self.m[2].z{
   let s=(1.0+self.m[0].x-self.m[1].y-self.m[2].z).sqrt()*2.0;
   Quat{x:0.25*s,y:(self.m[0].y+self.m[1].x)/s,z:(self.m[0].z+self.m[2].x)/s,
        w:(self.m[2].y-self.m[1].z)/s}}
  else if self.m[1].y>self.m[2].z{
   let s=(1.0+self.m[1].y-self.m[0].x-self.m[2].z).sqrt()*2.0;
   Quat{x:(self.m[0].y+self.m[1].x)/s,y:0.25*s,z:(self.m[1].z+self.m[2].y)/s,
        w:(self.m[0].z-self.m[2].x)/s}}
  else{let s=(1.0+self.m[2].z-self.m[0].x-self.m[1].y).sqrt()*2.0;
   Quat{x:(self.m[0].z+self.m[2].x)/s,y:(self.m[1].z+self.m[2].y)/s,z:0.25*s,
        w:(self.m[1].x-self.m[0].y)/s}}}
 /// Euler YPR (yaw,pitch,roll) as in setEulerYPR.
 pub fn from_euler_ypr(yaw:f32,pitch:f32,roll:f32)->Self{
  let(cy,sy)=(yaw.cos(),yaw.sin());let(cp,sp)=(pitch.cos(),pitch.sin());
  let(cr,sr)=(roll.cos(),roll.sin());
  Self{m:[
   Vec3::new(cp*cy,sp*sr*cy-cr*sy,sp*cr*cy+sr*sy),
   Vec3::new(cp*sy,sp*sr*sy+cr*cy,sp*cr*sy-sr*cy),
   Vec3::new(-sp,cp*sr,cp*cr)]}}
 pub fn euler_ypr(&self)->(f32,f32,f32){
  let pitch=(-self.m[2].x).asin();
  if pitch.cos().abs()>1e-6{
   (self.m[1].x.atan2(self.m[0].x),pitch,self.m[2].y.atan2(self.m[2].z))}
  else{((-self.m[0].y).atan2(self.m[1].y),pitch,0.0)}}
 pub fn from_axis_angle(axis:Vec3,angle:f32)->Self{
  let a=axis.normalized();let(c,s)=(angle.cos(),angle.sin());let t=1.0-c;
  Self{m:[
   Vec3::new(t*a.x*a.x+c,t*a.x*a.y-s*a.z,t*a.x*a.z+s*a.y),
   Vec3::new(t*a.x*a.y+s*a.z,t*a.y*a.y+c,t*a.y*a.z-s*a.x),
   Vec3::new(t*a.x*a.z-s*a.y,t*a.y*a.z+s*a.x,t*a.z*a.z+c)]}}
 /// tdotx: transpose(self) * v
 pub fn tdot(&self,v:Vec3)->Vec3{
  self.column(0).scale(v.x).add(self.column(1).scale(v.y)).add(self.column(2).scale(v.z))}
 /// Solve self * x = b (via inverse; fine for rotation-ish matrices).
 pub fn solve(&self,b:Vec3)->Vec3{self.inverse().mul_vec(b)}
 pub fn serialize_f32(&self)->[f32;12]{
  [self.m[0].x,self.m[0].y,self.m[0].z,0.0,self.m[1].x,self.m[1].y,self.m[1].z,0.0,
   self.m[2].x,self.m[2].y,self.m[2].z,0.0]}
 pub fn deserialize_f32(d:&[f32;12])->Self{
  Self{m:[Vec3::new(d[0],d[1],d[2]),Vec3::new(d[4],d[5],d[6]),Vec3::new(d[8],d[9],d[10])]}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn inverse_and_quat(){
  let m=BtMatrix3x3::from_euler_ypr(0.3,-0.2,0.5);
  let p=m.mul(&m.inverse());
  for i in 0..3{let r=p.row(i);let e=BtMatrix3x3::identity().row(i);
   assert!(r.sub(e).length()<1e-5);}
  assert!((m.determinant()-1.0).abs()<1e-5);
  let q=m.to_quat();let m2=BtMatrix3x3::from_quat(q);
  assert!(m2.m[0].sub(m.m[0]).length()<1e-5);
  let(y,pitch,r)=m.euler_ypr();
  assert!((y-0.3).abs()<1e-5&&(pitch+0.2).abs()<1e-5&&(r-0.5).abs()<1e-5);}}
