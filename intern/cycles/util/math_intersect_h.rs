//! Rust equivalent of upstream `intern/cycles/util/math_intersect.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_intersect.h";
pub const ORIGINAL_LINES: u32 = 479;
pub const STATUS: &str = "written";

use std::ops::{Add,Mul,Neg,Sub};
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
pub fn make_float3(x:f32,y:f32,z:f32)->Float3{Float3{x,y,z}}
impl Add for Float3{type Output=Self;fn add(self,o:Self)->Self{
 make_float3(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl Sub for Float3{type Output=Self;fn sub(self,o:Self)->Self{
 make_float3(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl Mul<f32> for Float3{type Output=Self;fn mul(self,s:f32)->Self{
 make_float3(self.x*s,self.y*s,self.z*s)}}
impl Mul<Float3> for f32{type Output=Float3;fn mul(self,v:Float3)->Float3{v*self}}
impl Mul for Float3{type Output=Self;fn mul(self,o:Self)->Self{
 make_float3(self.x*o.x,self.y*o.y,self.z*o.z)}}
impl Neg for Float3{type Output=Self;fn neg(self)->Self{
 make_float3(-self.x,-self.y,-self.z)}}
pub fn dot(a:Float3,b:Float3)->f32{a.x*b.x+a.y*b.y+a.z*b.z}
pub fn cross(a:Float3,b:Float3)->Float3{make_float3(
 a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
pub fn len_squared(a:Float3)->f32{dot(a,a)}
pub fn len(a:Float3)->f32{len_squared(a).sqrt()}
fn normalize_len(a:Float3)->(Float3,f32){let l=len(a);(a*(1.0/l),l)}
fn min3(a:Float3,b:Float3)->Float3{make_float3(a.x.min(b.x),a.y.min(b.y),a.z.min(b.z))}
fn max3(a:Float3,b:Float3)->Float3{make_float3(a.x.max(b.x),a.y.max(b.y),a.z.max(b.z))}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Interval{pub min:f32,pub max:f32}
impl Interval{pub fn is_empty(&self)->bool{!(self.min<self.max)}}
pub fn intervals_intersection(a:Interval,b:Interval)->Interval{
 Interval{min:a.min.max(b.min),max:a.max.min(b.max)}}
fn solve_quadratic(a:f32,b:f32,c:f32)->(bool,f32,f32){
 let valid_linear=a==0.0&&b!=0.0;let mut x1=-c/b;let mut x2=x1;
 let disc=b*b-4.0*a*c;let valid_quad=a!=0.0&&disc>-1e-5;
 if valid_quad{let temp=-0.5*(b+disc.max(0.0).sqrt().copysign(b));
  let r1=temp/a;let r2=c/temp;x1=r1.min(r2);x2=r1.max(r2);}
 (valid_linear||valid_quad,x1,x2)}
pub fn ray_sphere_intersect(p:Float3,d:Float3,tmin:f32,tmax:f32,
 center:Float3,radius:f32)->Option<(Float3,f32)>{
 let dv=center-p;let r_sq=radius*radius;let d_sq=dot(dv,dv);
 let d_cos=dot(dv,d);
 if d_sq>r_sq&&d_cos<0.0{return None;}
 let sin_sq=len_squared(dv-d*d_cos);
 if sin_sq>r_sq{return None;}
 let t=d_cos-(r_sq-sin_sq).sqrt().copysign(d_sq-r_sq);
 if t>tmin&&t<tmax{Some((p+d*t,t))}else{None}}
pub fn ray_aligned_disk_intersect(p:Float3,d:Float3,tmin:f32,tmax:f32,
 center:Float3,radius:f32)->Option<(Float3,f32)>{
 let(n,dist)=normalize_len(p-center);let div=dot(d,n);
 if div==0.0{return None;}
 let t=-dist/div;
 if !(t>tmin&&t<tmax){return None;}
 let hit=p+d*t;
 if len_squared(hit-center)>radius*radius{return None;}
 Some((hit,t))}
pub fn ray_disk_intersect(p:Float3,d:Float3,tmin:f32,tmax:f32,
 center:Float3,normal:Float3,radius:f32)->Option<(Float3,f32)>{
 let vp=p-center;let dp=dot(vp,normal);let cos=dot(normal,-d);
 if dp*cos>0.0{let t=dp/cos;if t<0.0{return None;}
  let hit=p+d*t;let tv=hit-center;
  if dot(tv,tv)<radius*radius&&t>tmin&&t<tmax{return Some((hit,t));}}
 None}
pub fn ray_triangle_reciprocal(x:f32)->f32{1.0/x}
pub fn ray_triangle_dot(a:Float3,b:Float3)->f32{dot(a,b)}
pub fn ray_triangle_cross(a:Float3,b:Float3)->Float3{cross(a,b)}
fn tri_uvw(p:Float3,d:Float3,a:Float3,b:Float3,c:Float3,flip:bool)
 ->(Float3,Float3,Float3,f32,f32,f32){
 let v0=a-p;let v1=b-p;let v2=c-p;
 let e0=v2-v0;let e1=v0-v1;let e2=v1-v2;
 let(u,v,w)=if flip{
  (dot(cross(v2+v0,e0),d),dot(cross(v0+v1,e1),d),dot(cross(v1+v2,e2),d))}
 else{(dot(cross(e0,v2+v0),d),dot(cross(e1,v0+v1),d),dot(cross(e2,v1+v2),d))};
 (v0,e0,e1,u,v,w)}
pub fn ray_triangle_intersect(p:Float3,d:Float3,tmin:f32,tmax:f32,
 a:Float3,b:Float3,c:Float3)->Option<(f32,f32,f32)>{
 let(v0,e0,e1,u,v,w)=tri_uvw(p,d,a,b,c,false);
 let uvw=u+v+w;let eps=f32::EPSILON*uvw.abs();
 if !(u.min(v).min(w)>=-eps||u.max(v).max(w)<=eps){return None;}
 let ng1=cross(e1,e0);let ng=ng1+ng1;let den=dot(ng,d);
 if den==0.0{return None;}
 let t=dot(v0,ng)/den;
 if !(t>=tmin&&t<=tmax){return None;}
 let rcp=if uvw.abs()<1e-18{0.0}else{ray_triangle_reciprocal(uvw)};
 Some(((u*rcp).min(1.0),(v*rcp).min(1.0),t))}
pub fn ray_triangle_uv(p:Float3,d:Float3,a:Float3,b:Float3,c:Float3)->Float2{
 let(_,_,_,u,v,w)=tri_uvw(p,d,a,b,c,false);let uvw=u+v+w;
 let rcp=if uvw.abs()<1e-18{0.0}else{ray_triangle_reciprocal(uvw)};
 Float2{x:(u*rcp).clamp(0.0,1.0),y:(v*rcp).clamp(0.0,1.0)}}
pub fn ray_triangle_intersect_self(p:Float3,d:Float3,verts:[Float3;3])->bool{
 let(_,_,_,u,v,w)=tri_uvw(p,d,verts[0],verts[1],verts[2],true);
 let eps=f32::EPSILON*(u+v+w).abs();
 u.min(v).min(w)>=eps||u.max(v).max(w)<=-eps}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct QuadHit{pub p:Float3,pub t:f32,pub u:f32,pub v:f32}
pub fn ray_quad_intersect(p:Float3,d:Float3,tmin:f32,tmax:f32,center:Float3,
 inv_u:Float3,inv_v:Float3,normal:Float3,ellipse:bool)->Option<QuadHit>{
 let t=-(dot(p,normal)-dot(center,normal))/dot(d,normal);
 if !(t>tmin&&t<tmax){return None;}
 let hit=p+d*t;let inplane=hit-center;
 let u=dot(inplane,inv_u);if !(-0.5..=0.5).contains(&u){return None;}
 let v=dot(inplane,inv_v);if !(-0.5..=0.5).contains(&v){return None;}
 if ellipse&&u*u+v*v>0.25{return None;}
 Some(QuadHit{p:hit,t,u:v+0.5,v:-u-v})}
pub fn ray_plane_intersect(n:Float3,p:Float3,d:Float3,
 range:&mut Interval)->bool{
 let dn=dot(d,n);let t=-dot(p,n)/dn;
 if dn>0.0{range.min=range.min.max(t);}else{range.max=range.max.min(t);}
 !range.is_empty()}
pub fn ray_aabb_intersect(bmin:Float3,bmax:Float3,p:Float3,d:Float3,
 range:&mut Interval)->bool{
 let inv=make_float3(1.0/d.x,1.0/d.y,1.0/d.z);
 let lower=(bmin-p)*inv;let upper=(bmax-p)*inv;
 let tmins=min3(lower,upper);let tmaxes=max3(lower,upper);
 let tmin=tmins.x.max(tmins.y).max(tmins.z).max(range.min);
 let tmax=tmaxes.x.min(tmaxes.y).min(tmaxes.z).min(range.max);
 *range=Interval{min:tmin,max:tmax};!range.is_empty()}
pub fn ray_infinite_cylinder_intersect(p:Float3,d:Float3,
 len_u:f32,len_v:f32,range:&mut Interval)->bool{
 let inv=Float2{x:1.0/len_u,y:1.0/len_v};
 let mut pp=Float2{x:p.x*inv.x,y:p.y*inv.y};
 let dp=Float2{x:d.x*inv.x,y:d.y*inv.y};
 let a=dp.x*dp.x+dp.y*dp.y;let mut b=pp.x*dp.x+pp.y*dp.y;
 let t_mid=-b/a;pp.x+=dp.x*t_mid;pp.y+=dp.y*t_mid;
 b=pp.x*dp.x+pp.y*dp.y;let c=pp.x*pp.x+pp.y*pp.y-1.0;
 let(valid,tmin,tmax)=solve_quadratic(a,2.0*b,c);
 *range=intervals_intersection(*range,
  Interval{min:tmin+t_mid,max:tmax+t_mid});
 valid&&!range.is_empty()}
pub fn ray_cone_intersect(axis:Float3,p:Float3,d_in:Float3,
 cos_angle_sq:f32,range:&mut Interval)->bool{
 if cos_angle_sq<1e-4{return ray_plane_intersect(axis,p,d_in,range);}
 let inv_len=1.0/len_squared(d_in).sqrt();let d=d_in*inv_len;
 let ad=dot(axis,d);let ap=dot(axis,p);
 let a=ad*ad-cos_angle_sq;
 let b=2.0*(ad*ap-cos_angle_sq*dot(d,p));
 let c=ap*ap-cos_angle_sq*dot(p,p);
 let(mut valid,mut tmin,mut tmax)=solve_quadratic(a,b,c);
 let tmin_valid=ap+tmin*ad>0.0;let tmax_valid=ap+tmax*ad>0.0;
 valid=valid&&(tmin_valid||tmax_valid);
 if !tmax_valid{tmax=tmin;tmin=0.0;}
 else if !tmin_valid{tmin=tmax;tmax=f32::MAX;}
 *range=intervals_intersection(*range,
  Interval{min:tmin*inv_len,max:tmax*inv_len});
 valid&&!range.is_empty()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn sphere_and_triangle(){
  let hit=ray_sphere_intersect(make_float3(0.0,0.0,-5.0),
   make_float3(0.0,0.0,1.0),0.0,100.0,make_float3(0.0,0.0,0.0),1.0).unwrap();
  assert!((hit.1-4.0).abs()<1e-5);
  let tri=ray_triangle_intersect(make_float3(0.25,0.25,-1.0),
   make_float3(0.0,0.0,1.0),0.0,10.0,make_float3(0.0,0.0,0.0),
   make_float3(1.0,0.0,0.0),make_float3(0.0,1.0,0.0)).unwrap();
  assert!((tri.2-1.0).abs()<1e-5);}
 #[test] fn aabb(){let mut r=Interval{min:0.0,max:100.0};
  assert!(ray_aabb_intersect(make_float3(-1.0,-1.0,-1.0),
   make_float3(1.0,1.0,1.0),make_float3(0.0,0.0,-5.0),
   make_float3(0.0,0.0,1.0),&mut r));
  assert!((r.min-4.0).abs()<1e-5&&(r.max-6.0).abs()<1e-5);}}
