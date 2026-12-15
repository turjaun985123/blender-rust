//! Rust equivalent of upstream `intern/cycles/util/math_float3x3.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_float3x3.h";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written";

use std::ops::{Div,Mul};
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3x3{
 pub x:Float3,pub y:Float3,pub z:Float3}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Quaternion{
 pub w:f32,pub x:f32,pub y:f32,pub z:f32}
pub fn make_float3(x:f32,y:f32,z:f32)->Float3{Float3{x,y,z}}
pub fn make_float3x3(x:Float3,y:Float3,z:Float3)->Float3x3{Float3x3{x,y,z}}
pub fn zero_float3x3()->Float3x3{Float3x3::default()}
pub fn identity_float3x3()->Float3x3{make_float3x3(
 make_float3(1.0,0.0,0.0),make_float3(0.0,1.0,0.0),make_float3(0.0,0.0,1.0))}
fn dot(a:Float3,b:Float3)->f32{a.x*b.x+a.y*b.y+a.z*b.z}
fn scale3(a:Float3,s:f32)->Float3{make_float3(a.x*s,a.y*s,a.z*s)}
impl Mul<f32> for Float3x3{type Output=Self;
 fn mul(self,a:f32)->Self{make_float3x3(scale3(self.x,a),scale3(self.y,a),scale3(self.z,a))}}
impl Mul<Float3x3> for f32{type Output=Float3x3;
 fn mul(self,m:Float3x3)->Float3x3{m*self}}
impl Mul for Float3x3{type Output=Self;fn mul(self,b:Self)->Self{
 let cx=make_float3(b.x.x,b.y.x,b.z.x);
 let cy=make_float3(b.x.y,b.y.y,b.z.y);
 let cz=make_float3(b.x.z,b.y.z,b.z.z);
 make_float3x3(
  make_float3(dot(self.x,cx),dot(self.x,cy),dot(self.x,cz)),
  make_float3(dot(self.y,cx),dot(self.y,cy),dot(self.y,cz)),
  make_float3(dot(self.z,cx),dot(self.z,cy),dot(self.z,cz)))}}
impl Mul<Float3> for Float3x3{type Output=Float3;
 fn mul(self,v:Float3)->Float3{make_float3(dot(self.x,v),dot(self.y,v),dot(self.z,v))}}
impl Div<f32> for Float3x3{type Output=Self;
 fn div(self,a:f32)->Self{self*(1.0/a)}}
pub fn float3x3_scale(s:Float3)->Float3x3{make_float3x3(
 make_float3(s.x,0.0,0.0),make_float3(0.0,s.y,0.0),make_float3(0.0,0.0,s.z))}
pub fn transposed(m:Float3x3)->Float3x3{make_float3x3(
 make_float3(m.x.x,m.y.x,m.z.x),make_float3(m.x.y,m.y.y,m.z.y),
 make_float3(m.x.z,m.y.z,m.z.z))}
pub fn determinant(m:Float3x3)->f32{
 m.x.x*(m.y.y*m.z.z-m.z.y*m.y.z)-m.x.y*(m.y.x*m.z.z-m.z.x*m.y.z)
 +m.x.z*(m.y.x*m.z.y-m.z.x*m.y.y)}
pub fn adjoint(m:Float3x3)->Float3x3{make_float3x3(
 make_float3(m.y.y*m.z.z-m.z.y*m.y.z,-m.x.y*m.z.z+m.z.y*m.x.z,
  m.x.y*m.y.z-m.y.y*m.x.z),
 make_float3(-m.y.x*m.z.z+m.z.x*m.y.z,m.x.x*m.z.z-m.z.x*m.x.z,
  -m.x.x*m.y.z+m.y.x*m.x.z),
 make_float3(m.y.x*m.z.y-m.z.x*m.y.y,-m.x.x*m.z.y+m.z.x*m.x.y,
  m.x.x*m.y.y-m.y.x*m.x.y))}
pub fn inverted(m:Float3x3)->Float3x3{let d=determinant(m);
 if d!=0.0{adjoint(m)/d}else{zero_float3x3()}}
pub fn quaternion_to_scaled_rotation(q:Quaternion)->Float3x3{
 let(a,b,c,d)=(q.w,q.x,q.y,q.z);
 make_float3x3(
  make_float3(a*a+b*b-c*c-d*d,2.0*(b*c-a*d),2.0*(a*c+b*d)),
  make_float3(2.0*(a*d+b*c),a*a-b*b+c*c-d*d,2.0*(c*d-a*b)),
  make_float3(2.0*(b*d-a*c),2.0*(a*b+c*d),a*a-b*b-c*c+d*d))}
pub fn quaternion_to_rotation(q:Quaternion)->Float3x3{
 let n=1.0/(q.w*q.w+q.x*q.x+q.y*q.y+q.z*q.z);
 quaternion_to_scaled_rotation(q)*n}
#[cfg(test)] mod tests{use super::*;
 #[test] fn inverse_and_rotation(){
  let m=float3x3_scale(make_float3(2.0,4.0,5.0));
  assert_eq!(determinant(m),40.0);
  assert_eq!(m*inverted(m),identity_float3x3());
  let q=Quaternion{w:1.0,x:0.0,y:0.0,z:0.0};
  assert_eq!(quaternion_to_rotation(q),identity_float3x3());}}
