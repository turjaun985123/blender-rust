//! Rust equivalent of upstream `intern/cycles/util/math_float3.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_float3.h";
pub const ORIGINAL_LINES: u32 = 853;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,Div,DivAssign,Mul,MulAssign,Neg,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Float3{pub x:f32,pub y:f32,pub z:f32,}
pub fn make_float3(x:f32,y:f32,z:f32)->Float3{Float3{x,y,z}}
impl Float3{
 pub fn splat(v:f32)->Self{Self{x:v,y:v,z:v}}
 pub fn to_array(self)->[f32;3]{[self.x,self.y,self.z]}
 pub fn from_array(a:[f32;3])->Self{Self{x:a[0],y:a[1],z:a[2]}}
 pub fn map(self,f:impl Fn(f32)->f32)->Self{Self::from_array(self.to_array().map(f))}
 pub fn zip(self,o:Self,f:impl Fn(f32,f32)->f32)->Self{let(a,b)=(self.to_array(),o.to_array());Self::from_array(std::array::from_fn(|i|f(a[i],b[i])))}
}
pub fn zero_float3()->Float3{Float3::splat(0.0)}
pub fn one_float3()->Float3{Float3::splat(1.0)}
pub fn make_zero()->Float3{zero_float3()}
impl Neg for Float3{type Output=Self;fn neg(self)->Self{self.map(|v|-v)}}
impl Add for Float3{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a+b)}}
impl Sub for Float3{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a-b)}}
impl Mul for Float3{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a*b)}}
impl Div for Float3{type Output=Self;fn div(self,o:Self)->Self{self.zip(o,|a,b|a/b)}}
impl Add<f32> for Float3{type Output=Self;fn add(self,o:f32)->Self{self.map(|a|a+o)}}
impl Sub<f32> for Float3{type Output=Self;fn sub(self,o:f32)->Self{self.map(|a|a-o)}}
impl Mul<f32> for Float3{type Output=Self;fn mul(self,o:f32)->Self{self.map(|a|a*o)}}
impl Div<f32> for Float3{type Output=Self;fn div(self,o:f32)->Self{self.map(|a|a/o)}}
impl Mul<Float3> for f32{type Output=Float3;fn mul(self,o:Float3)->Float3{o*self}}
impl Div<Float3> for f32{type Output=Float3;fn div(self,o:Float3)->Float3{o.map(|a|self/a)}}
impl AddAssign for Float3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for Float3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl MulAssign for Float3{fn mul_assign(&mut self,o:Self){*self=*self*o;}}
impl MulAssign<f32> for Float3{fn mul_assign(&mut self,o:f32){*self=*self*o;}}
impl DivAssign for Float3{fn div_assign(&mut self,o:Self){*self=*self/o;}}
impl DivAssign<f32> for Float3{fn div_assign(&mut self,o:f32){*self=*self/o;}}
pub fn dot(a:Float3,b:Float3)->f32{a.to_array().iter().zip(b.to_array()).map(|(x,y)|x*y).sum()}
pub fn len_squared(a:Float3)->f32{dot(a,a)}
pub fn len(a:Float3)->f32{len_squared(a).sqrt()}
pub fn distance(a:Float3,b:Float3)->f32{len(a-b)}
pub fn reduce_add(a:Float3)->f32{a.to_array().iter().sum()}
pub fn average(a:Float3)->f32{reduce_add(a)/3.0}
pub fn reduce_min(a:Float3)->f32{a.to_array().into_iter().fold(f32::INFINITY,|x,y|if y<x{y}else{x})}
pub fn reduce_max(a:Float3)->f32{a.to_array().into_iter().fold(f32::NEG_INFINITY,|x,y|if y>x{y}else{x})}
pub fn is_zero(a:Float3)->bool{a.to_array().iter().all(|v|*v==0.0)}
pub fn isequal(a:Float3,b:Float3)->bool{a==b}
pub fn min(a:Float3,b:Float3)->Float3{a.zip(b,|x,y|if x<y{x}else{y})}
pub fn max(a:Float3,b:Float3)->Float3{a.zip(b,|x,y|if x>y{x}else{y})}
pub fn clamp(a:Float3,mn:Float3,mx:Float3)->Float3{min(max(a,mn),mx)}
pub fn fabs(a:Float3)->Float3{a.map(|v|v.abs())}
pub fn floor(a:Float3)->Float3{a.map(|v|v.floor())}
pub fn saturate(a:Float3)->Float3{clamp(a,zero_float3(),one_float3())}
pub fn interp(a:Float3,b:Float3,t:f32)->Float3{a+(b-a)*t}
pub fn normalize(a:Float3)->Float3{a/len(a)}
pub fn safe_normalize(a:Float3)->Float3{let l=len(a);if l==0.0{zero_float3()}else{a/l}}
pub fn select(mask:[bool;3],a:Float3,b:Float3)->Float3{let(x,y)=(a.to_array(),b.to_array());Float3::from_array(std::array::from_fn(|i|if mask[i]{x[i]}else{y[i]}))}
pub fn mask(mask:[bool;3],a:Float3)->Float3{select(mask,a,zero_float3())}
pub fn power(v:Float3,e:f32)->Float3{v.map(|x|x.powf(e))}
pub fn safe_divide(a:Float3,b:Float3)->Float3{a.zip(b,|x,y|if y!=0.0{x/y}else{0.0})}
pub fn isfinite_safe(a:Float3)->bool{a.to_array().iter().all(|v|v.is_finite())}
pub fn ensure_finite(a:Float3)->Float3{a.map(|v|if v.is_finite(){v}else{0.0})}

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Uint3{pub x:u32,pub y:u32,pub z:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int3{pub x:i32,pub y:i32,pub z:i32}
pub fn reciprocal(a:Float3)->Float3{a.map(|v|1.0/v)}
pub fn dot_xy(a:Float3,b:Float3)->f32{a.x*b.x+a.y*b.y}
pub fn cross(a:Float3,b:Float3)->Float3{make_float3(
 a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
pub fn fmod(a:Float3,b:Float3)->Float3{a.zip(b,|x,y|x%y)}
pub fn fmod_scalar(a:Float3,b:f32)->Float3{a.map(|v|v%b)}
pub fn sqrt(a:Float3)->Float3{a.map(|v|v.sqrt())}
pub fn round(a:Float3)->Float3{a.map(|v|v.round())}
pub fn ceil(a:Float3)->Float3{a.map(|v|v.ceil())}
pub fn exp(a:Float3)->Float3{a.map(|v|v.exp())}
pub fn log(a:Float3)->Float3{a.map(|v|v.ln())}
pub fn sin(a:Float3)->Float3{a.map(|v|v.sin())}
pub fn cos(a:Float3)->Float3{a.map(|v|v.cos())}
pub fn tan(a:Float3)->Float3{a.map(|v|v.tan())}
pub fn atan2(y:Float3,x:Float3)->Float3{y.zip(x,|a,b|a.atan2(b))}
pub fn reflect(incident:Float3,unit_normal:Float3)->Float3{
 incident-unit_normal*(2.0*dot(incident,unit_normal))}
pub fn refract(incident:Float3,normal:Float3,eta:f32)->Float3{
 let ni=dot(incident,normal);let k=1.0-eta*eta*(1.0-ni*ni);
 if k<0.0{zero_float3()}else{incident*eta-normal*(eta*ni+k.sqrt())}}
pub fn faceforward(vector:Float3,incident:Float3,reference:Float3)->Float3{
 if dot(reference,incident)<0.0{vector}else{-vector}}
pub fn safe_sqrt(a:Float3)->Float3{a.map(|v|v.max(0.0).sqrt())}
pub fn project(v:Float3,v_proj:Float3)->Float3{let ls=dot(v_proj,v_proj);
 if ls!=0.0{v_proj*(dot(v,v_proj)/ls)}else{zero_float3()}}
pub fn normalize_len(a:Float3)->(Float3,f32){let l=len(a);(a/l,l)}
pub fn safe_normalize_fallback(a:Float3,fallback:Float3)->Float3{
 let l=len(a);if l==0.0{fallback}else{a/l}}
pub fn safe_normalize_len(a:Float3)->(Float3,f32){let l=len(a);
 if l==0.0{(zero_float3(),0.0)}else{(a/l,l)}}
pub fn safe_divide_scalar(a:Float3,b:f32)->Float3{
 if b!=0.0{a/b}else{zero_float3()}}
pub fn sqr(a:Float3)->Float3{a*a}
pub fn any_zero(a:Float3)->bool{a.x==0.0||a.y==0.0||a.z==0.0}
pub fn safe_pow(a:Float3,b:Float3)->Float3{a.zip(b,|x,y|
 if x<0.0&&y!=(y as i32) as f32{0.0}else{x.powf(y)})}
pub fn safe_log(a:Float3)->Float3{a.map(|v|if v>0.0{v.ln()}else{0.0})}
pub fn sincos(x:Float3)->(Float3,Float3){(sin(x),cos(x))}
pub fn component_wise_equal(a:Float3,b:Float3)->[bool;3]{
 [a.x==b.x,a.y==b.y,a.z==b.z]}
pub fn component_is_zero(a:Float3)->[bool;3]{[a.x==0.0,a.y==0.0,a.z==0.0]}
pub fn safe_fmod(a:Float3,b:Float3)->Float3{a.zip(b,|x,y|if y!=0.0{x%y}else{0.0})}
pub fn safe_floored_fmod(a:Float3,b:Float3)->Float3{a.zip(b,|x,y|
 if y!=0.0{x-(x/y).floor()*y}else{0.0})}
pub fn wrap(value:Float3,max:Float3,min:Float3)->Float3{
 safe_floored_fmod(value-min,max-min)+min}
pub fn compatible_sign(a:Float3)->Float3{a.map(|v|
 if v==0.0{0.0}else if v<0.0{-1.0}else{1.0})}
pub fn ge_mask(a:Float3,b:Float3)->[bool;3]{[a.x>=b.x,a.y>=b.y,a.z>=b.z]}
pub fn lt_mask(a:Float3,b:Float3)->[bool;3]{[a.x<b.x,a.y<b.y,a.z<b.z]}
pub fn gt_mask(a:Float3,b:Float3)->[bool;3]{[a.x>b.x,a.y>b.y,a.z>b.z]}
pub fn eq_scalar_mask(a:Float3,b:f32)->[bool;3]{[a.x==b,a.y==b,a.z==b]}
pub fn triangle_area(v1:Float3,v2:Float3,v3:Float3)->f32{
 len(cross(v3-v2,v1-v2))*0.5}
pub fn make_orthonormals(n:Float3)->(Float3,Float3){
 let mut a=if n.x!=n.y||n.x!=n.z{make_float3(n.z-n.y,n.x-n.z,n.y-n.x)}
  else{make_float3(n.z-n.y,n.x+n.z,-n.y-n.x)};
 a=normalize(a);let b=cross(n,a);(a,b)}
pub fn rotate_around_axis(p:Float3,axis:Float3,angle:f32)->Float3{
 let c=angle.cos();let s=angle.sin();let t=1.0-c;
 make_float3(
  (c+t*axis.x*axis.x)*p.x+(t*axis.x*axis.y-axis.z*s)*p.y+(t*axis.x*axis.z+axis.y*s)*p.z,
  (t*axis.x*axis.y+axis.z*s)*p.x+(c+t*axis.y*axis.y)*p.y+(t*axis.y*axis.z-axis.x*s)*p.z,
  (t*axis.x*axis.z-axis.y*s)*p.x+(t*axis.y*axis.z+axis.x*s)*p.y+(c+t*axis.z*axis.z)*p.z)}
pub fn precise_angle(a:Float3,b:Float3)->f32{2.0*len(a-b).atan2(len(a+b))}
pub fn tan_angle(a:Float3,b:Float3)->f32{len(cross(a,b))/dot(a,b)}
pub fn map_to_tube(co:Float3)->Float2{let l=(co.x*co.x+co.y*co.y).sqrt();
 if l>0.0{Float2{x:(1.0-(co.x/l).atan2(co.y/l)/std::f32::consts::PI)*0.5,
  y:(co.z+1.0)*0.5}}else{Float2{x:0.0,y:0.0}}}
pub fn map_to_sphere(co:Float3)->Float2{let l=dot(co,co);
 if l>0.0{let u=if co.x==0.0&&co.y==0.0{0.0}
   else{0.5-co.x.atan2(co.y)/(2.0*std::f32::consts::PI)};
  Float2{x:u,y:1.0-(co.z/l.sqrt()).clamp(-1.0,1.0).acos()/std::f32::consts::PI}}
 else{Float2{x:0.0,y:0.0}}}
pub fn copy_v3_v3(val:Float3)->[f32;3]{[val.x,val.y,val.z]}
pub fn float3_as_uint3(f:Float3)->Uint3{Uint3{x:f.x.to_bits(),y:f.y.to_bits(),z:f.z.to_bits()}}
pub fn uint3_as_float3(u:Uint3)->Float3{make_float3(
 f32::from_bits(u.x),f32::from_bits(u.y),f32::from_bits(u.z))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn geometry(){let x=make_float3(1.0,0.0,0.0);let y=make_float3(0.0,1.0,0.0);
  assert_eq!(cross(x,y),make_float3(0.0,0.0,1.0));
  assert!((precise_angle(x,y)-std::f32::consts::FRAC_PI_2).abs()<1e-6);
  let(a,b)=make_orthonormals(make_float3(0.0,0.0,1.0));
  assert!(dot(a,b).abs()<1e-6&&(len(a)-1.0).abs()<1e-6);}}
