//! Rust conversion of upstream Blender file `intern/cycles/util/projection.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/projection.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 284;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
pub fn make_float2(x:f32,y:f32)->Float2{Float2{x,y}}
pub fn make_float3(x:f32,y:f32,z:f32)->Float3{Float3{x,y,z}}
pub fn make_float4(x:f32,y:f32,z:f32,w:f32)->Float4{Float4{x,y,z,w}}
pub fn zero_float3()->Float3{Float3::default()}
pub fn dot3(a:Float3,b:Float3)->f32{a.x*b.x+a.y*b.y+a.z*b.z}
pub fn dot4(a:Float4,b:Float4)->f32{a.x*b.x+a.y*b.y+a.z*b.z+a.w*b.w}
impl std::ops::Div<f32> for Float3{type Output=Self;fn div(self,s:f32)->Self{make_float3(self.x/s,self.y/s,self.z/s)}}
impl std::ops::Sub for Float3{type Output=Self;fn sub(self,o:Self)->Self{make_float3(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<f32> for Float3{type Output=Self;fn mul(self,s:f32)->Self{make_float3(self.x*s,self.y*s,self.z*s)}}

pub fn safe_acosf(x:f32)->f32{x.clamp(-1.0,1.0).acos()}
pub fn safe_sqrtf(x:f32)->f32{x.max(0.0).sqrt()}
pub fn sin_from_cos(c:f32)->f32{safe_sqrtf(1.0-c*c)}
pub fn direction_to_spherical(dir:Float3)->Float2{make_float2(safe_acosf(dir.z),dir.y.atan2(dir.x))}
pub fn spherical_to_direction(theta:f32,phi:f32)->Float3{
 make_float3(theta.sin()*phi.cos(),theta.sin()*phi.sin(),theta.cos())}
pub fn spherical_cos_to_direction(cos_theta:f32,phi:f32)->Float3{
 let s=sin_from_cos(cos_theta);make_float3(s*phi.cos(),s*phi.sin(),cos_theta)}
pub fn polar_to_cartesian(r:f32,phi:f32)->Float2{make_float2(r*phi.cos(),r*phi.sin())}
pub fn disk_to_hemisphere(p:Float2)->Float3{make_float3(p.x,p.y,safe_sqrtf(1.0-p.x*p.x-p.y*p.y))}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ProjectionTransform{pub x:Float4,pub y:Float4,pub z:Float4,pub w:Float4}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct PerspectiveMotionTransform{pub pre:ProjectionTransform,pub post:ProjectionTransform}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Transform{pub x:Float4,pub y:Float4,pub z:Float4}
impl From<Transform> for ProjectionTransform{fn from(t:Transform)->Self{
 Self{x:t.x,y:t.y,z:t.z,w:make_float4(0.0,0.0,0.0,1.0)}}}
pub fn transform_perspective(t:&ProjectionTransform,a:Float3)->Float3{
 let b=make_float4(a.x,a.y,a.z,1.0);
 let c=make_float3(dot4(t.x,b),dot4(t.y,b),dot4(t.z,b)); let w=dot4(t.w,b);
 if w!=0.0{c/w}else{zero_float3()}}
pub fn transform_perspective_direction(t:&ProjectionTransform,a:Float3)->Float3{
 make_float3(a.x*t.x.x+a.y*t.x.y+a.z*t.x.z,a.x*t.y.x+a.y*t.y.y+a.z*t.y.z,a.x*t.z.x+a.y*t.z.y+a.z*t.z.z)}
pub fn transform_perspective_deriv(t:&ProjectionTransform,a:Float3,dx:Float3,dy:Float3)
 ->(Float3,Float3,Float3){
 let b=make_float4(a.x,a.y,a.z,1.0);
 let c=make_float3(dot4(t.x,b),dot4(t.y,b),dot4(t.z,b)); let w=dot4(t.w,b);
 if w==0.0{return (zero_float3(),zero_float3(),zero_float3());}
 let wd=make_float3(t.w.x,t.w.y,t.w.z);
 let out_dx=(transform_perspective_direction(t,dx)-c*dot3(wd,dx))/w;
 let out_dy=(transform_perspective_direction(t,dy)-c*dot3(wd,dy))/w;
 (c/w,out_dx,out_dy)}
#[allow(clippy::too_many_arguments)]
pub fn make_projection(a:f32,b:f32,c:f32,d:f32,e:f32,f:f32,g:f32,h:f32,i:f32,j:f32,k:f32,l:f32,m:f32,n:f32,o:f32,p:f32)->ProjectionTransform{
 ProjectionTransform{x:make_float4(a,b,c,d),y:make_float4(e,f,g,h),z:make_float4(i,j,k,l),w:make_float4(m,n,o,p)}}
pub fn projection_identity()->ProjectionTransform{
 make_projection(1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0)}
pub fn projection_to_transform(a:&ProjectionTransform)->Transform{Transform{x:a.x,y:a.y,z:a.z}}
pub fn projection_transpose(a:ProjectionTransform)->ProjectionTransform{
 make_projection(a.x.x,a.y.x,a.z.x,a.w.x,a.x.y,a.y.y,a.z.y,a.w.y,a.x.z,a.y.z,a.z.z,a.w.z,a.x.w,a.y.w,a.z.w,a.w.w)}
pub fn projection_inverse(tfm:ProjectionTransform)->ProjectionTransform{
 let mut m=[[tfm.x.x,tfm.x.y,tfm.x.z,tfm.x.w],[tfm.y.x,tfm.y.y,tfm.y.z,tfm.y.w],
  [tfm.z.x,tfm.z.y,tfm.z.z,tfm.z.w],[tfm.w.x,tfm.w.y,tfm.w.z,tfm.w.w]];
 let mut r=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
 // Gauss-Jordan with partial pivoting.
 for i in 0..4{let mut piv=i;for j in i+1..4{if m[j][i].abs()>m[piv][i].abs(){piv=j;}}
  if m[piv][i]==0.0{return projection_identity();}
  m.swap(i,piv);r.swap(i,piv);
  for j in i+1..4{let f=m[j][i]/m[i][i];for k in 0..4{m[j][k]-=f*m[i][k];r[j][k]-=f*r[i][k];}}}
 for i in (0..4).rev(){let f=m[i][i];for j in 0..4{m[i][j]/=f;r[i][j]/=f;}
  for j in 0..i{let f=m[j][i];for k in 0..4{m[j][k]-=f*m[i][k];r[j][k]-=f*r[i][k];}}}
 make_projection(r[0][0],r[0][1],r[0][2],r[0][3],r[1][0],r[1][1],r[1][2],r[1][3],
  r[2][0],r[2][1],r[2][2],r[2][3],r[3][0],r[3][1],r[3][2],r[3][3])}
impl std::ops::Mul for ProjectionTransform{type Output=Self;fn mul(self,b:Self)->Self{
 let c=projection_transpose(b);
 ProjectionTransform{
  x:make_float4(dot4(self.x,c.x),dot4(self.x,c.y),dot4(self.x,c.z),dot4(self.x,c.w)),
  y:make_float4(dot4(self.y,c.x),dot4(self.y,c.y),dot4(self.y,c.z),dot4(self.y,c.w)),
  z:make_float4(dot4(self.z,c.x),dot4(self.z,c.y),dot4(self.z,c.z),dot4(self.z,c.w)),
  w:make_float4(dot4(self.w,c.x),dot4(self.w,c.y),dot4(self.w,c.z),dot4(self.w,c.w))}}}
pub fn projection_perspective(fov:f32,n:f32,f:f32)->ProjectionTransform{
 let persp=make_projection(1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,f/(f-n),-f*n/(f-n),0.0,0.0,1.0,0.0);
 let inv=1.0/(0.5*fov).tan();
 let scale=ProjectionTransform{x:make_float4(inv,0.0,0.0,0.0),y:make_float4(0.0,inv,0.0,0.0),
  z:make_float4(0.0,0.0,1.0,0.0),w:make_float4(0.0,0.0,0.0,1.0)};
 scale*persp}
pub fn projection_orthographic(znear:f32,zfar:f32)->ProjectionTransform{
 let t=Transform{x:make_float4(1.0,0.0,0.0,0.0),y:make_float4(0.0,1.0,0.0,0.0),
  z:make_float4(0.0,0.0,1.0/(zfar-znear),0.0)}; ProjectionTransform::from(t)}
pub fn print_projection(label:&str,t:&ProjectionTransform){println!("{label} {:?} {:?} {:?} {:?}",t.x,t.y,t.z,t.w);}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let id=projection_identity();let p=transform_perspective(&id,make_float3(1.0,2.0,3.0));
 assert_eq!(p,make_float3(1.0,2.0,3.0));
 let d=spherical_to_direction(0.0,0.0);assert!((d.z-1.0).abs()<1e-6);}}
