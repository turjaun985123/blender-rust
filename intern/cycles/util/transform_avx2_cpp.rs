//! Rust conversion of upstream Blender file `intern/cycles/util/transform_avx2.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/transform_avx2.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 14;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: AVX2 intrinsics; scalar inverse used";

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

/// Affine transform: three rows, each xyz = basis, w = translation.
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Transform{pub x:Float4,pub y:Float4,pub z:Float4}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct DecomposedTransform{
 pub x:Float4,pub y:Float4,pub z:Float4,pub w:Float4}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct PackedTransform{pub rows:[Float4;3]}
pub fn make_transform_rows(x:Float4,y:Float4,z:Float4)->Transform{Transform{x,y,z}}
#[allow(clippy::too_many_arguments)]
pub fn make_transform(a:f32,b:f32,c:f32,d:f32,e:f32,f:f32,g:f32,h:f32,i:f32,j:f32,k:f32,l:f32)->Transform{
 Transform{x:make_float4(a,b,c,d),y:make_float4(e,f,g,h),z:make_float4(i,j,k,l)}}
pub fn transform_identity()->Transform{make_transform(1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0,0.0)}
pub fn transform_zero()->Transform{Transform::default()}
pub fn transform_empty()->Transform{make_transform(0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0)}
pub fn transform_translate_xyz(x:f32,y:f32,z:f32)->Transform{
 make_transform(1.0,0.0,0.0,x,0.0,1.0,0.0,y,0.0,0.0,1.0,z)}
pub fn transform_translate(t:Float3)->Transform{transform_translate_xyz(t.x,t.y,t.z)}
pub fn transform_scale_xyz(x:f32,y:f32,z:f32)->Transform{
 make_transform(x,0.0,0.0,0.0,0.0,y,0.0,0.0,0.0,0.0,z,0.0)}
pub fn transform_scale(s:Float3)->Transform{transform_scale_xyz(s.x,s.y,s.z)}
fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
fn normalize3(a:Float3)->Float3{let l=len3(a);if l>0.0{a/l}else{a}}
fn cross3(a:Float3,b:Float3)->Float3{make_float3(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
pub fn transform_rotate(angle:f32,axis:Float3)->Transform{
 let a=normalize3(axis);let (s,c)=(angle.sin(),angle.cos());let t=1.0-c;
 make_transform(t*a.x*a.x+c,t*a.x*a.y-s*a.z,t*a.x*a.z+s*a.y,0.0,
  t*a.x*a.y+s*a.z,t*a.y*a.y+c,t*a.y*a.z-s*a.x,0.0,
  t*a.x*a.z-s*a.y,t*a.y*a.z+s*a.x,t*a.z*a.z+c,0.0)}
pub fn euler_to_transform(euler:Float3)->Transform{
 // XYZ intrinsic order via composing axis rotations.
 transform_rotate(euler.z,make_float3(0.0,0.0,1.0))
  *transform_rotate(euler.y,make_float3(0.0,1.0,0.0))
  *transform_rotate(euler.x,make_float3(1.0,0.0,0.0))}
pub fn transform_euler(euler:Float3)->Transform{euler_to_transform(euler)}
pub fn make_transform_frame(n:Float3)->Transform{
 let nn=normalize3(n);
 let a=if nn.x.abs()<0.9{make_float3(1.0,0.0,0.0)}else{make_float3(0.0,1.0,0.0)};
 let t=normalize3(cross3(a,nn));let b=cross3(nn,t);
 make_transform(t.x,b.x,nn.x,0.0,t.y,b.y,nn.y,0.0,t.z,b.z,nn.z,0.0)}
pub fn transform_point(t:&Transform,a:Float3)->Float3{
 let b=make_float4(a.x,a.y,a.z,1.0);
 make_float3(dot4(t.x,b),dot4(t.y,b),dot4(t.z,b))}
pub fn transform_direction(t:&Transform,a:Float3)->Float3{
 make_float3(a.x*t.x.x+a.y*t.x.y+a.z*t.x.z,a.x*t.y.x+a.y*t.y.y+a.z*t.y.z,
  a.x*t.z.x+a.y*t.z.y+a.z*t.z.z)}
pub fn transform_direction_transposed(t:&Transform,a:Float3)->Float3{
 make_float3(dot3(make_float3(t.x.x,t.y.x,t.z.x),a),
  dot3(make_float3(t.x.y,t.y.y,t.z.y),a),dot3(make_float3(t.x.z,t.y.z,t.z.z),a))}
impl std::ops::Mul for Transform{type Output=Self;fn mul(self,b:Self)->Self{
 // Apply b first, then self.
 let col=|j:usize|->Float4{match j{0=>make_float4(b.x.x,b.y.x,b.z.x,0.0),
  1=>make_float4(b.x.y,b.y.y,b.z.y,0.0),2=>make_float4(b.x.z,b.y.z,b.z.z,0.0),
  _=>make_float4(b.x.w,b.y.w,b.z.w,1.0)}};
 let row=|r:Float4|make_float4(dot4(r,col(0)),dot4(r,col(1)),dot4(r,col(2)),dot4(r,col(3)));
 Transform{x:row(self.x),y:row(self.y),z:row(self.z)}}}
pub fn transform_compose(tfm:&mut Transform,other:&Transform){*tfm=*other**tfm;}
pub fn transform_equal_threshold(a:&Transform,b:&Transform,eps:f32)->bool{
 [a.x,a.y,a.z].iter().zip([b.x,b.y,b.z].iter()).all(|(r,s)|
  (r.x-s.x).abs()<=eps&&(r.y-s.y).abs()<=eps&&(r.z-s.z).abs()<=eps&&(r.w-s.w).abs()<=eps)}
pub fn transform_get_column(t:&Transform,column:usize)->Float3{
 match column{0=>make_float3(t.x.x,t.y.x,t.z.x),1=>make_float3(t.x.y,t.y.y,t.z.y),
  2=>make_float3(t.x.z,t.y.z,t.z.z),_=>make_float3(t.x.w,t.y.w,t.z.w)}}
pub fn transform_set_column(t:&mut Transform,column:usize,v:Float3){
 match column{0=>{t.x.x=v.x;t.y.x=v.y;t.z.x=v.z;}1=>{t.x.y=v.x;t.y.y=v.y;t.z.y=v.z;}
  2=>{t.x.z=v.x;t.y.z=v.y;t.z.z=v.z;}_=>{t.x.w=v.x;t.y.w=v.y;t.z.w=v.z;}}}
pub fn transform_get_translation(t:&Transform)->Float3{make_float3(t.x.w,t.y.w,t.z.w)}
pub fn transform_inverse(tfm:Transform)->Transform{
 let a=make_float3(tfm.x.x,tfm.x.y,tfm.x.z);
 let b=make_float3(tfm.y.x,tfm.y.y,tfm.y.z);
 let c=make_float3(tfm.z.x,tfm.z.y,tfm.z.z);
 let r0=cross3(b,c);let r1=cross3(c,a);let r2=cross3(a,b);
 let det=dot3(a,r0); if det==0.0{return transform_identity();}
 let inv=1.0/det;
 let tr=transform_get_translation(&tfm);
 // Inverse rows are transposed adjugate columns.
 let i0=make_float3(r0.x,r1.x,r2.x)*inv;
 let i1=make_float3(r0.y,r1.y,r2.y)*inv;
 let i2=make_float3(r0.z,r1.z,r2.z)*inv;
 make_transform(i0.x,i0.y,i0.z,-dot3(i0,tr),i1.x,i1.y,i1.z,-dot3(i1,tr),
  i2.x,i2.y,i2.z,-dot3(i2,tr))}
pub fn transform_transposed_inverse(tfm:&Transform)->Transform{
 let inv=transform_inverse(*tfm);
 make_transform(inv.x.x,inv.y.x,inv.z.x,0.0,inv.x.y,inv.y.y,inv.z.y,0.0,
  inv.x.z,inv.y.z,inv.z.z,0.0)}
pub fn transform_uniform_scale(tfm:&Transform)->Option<f32>{
 let sx=len3(transform_get_column(tfm,0));let sy=len3(transform_get_column(tfm,1));
 let sz=len3(transform_get_column(tfm,2));
 if (sx-sy).abs()<1e-5&&(sy-sz).abs()<1e-5{Some(sx)}else{None}}
pub fn transform_negative_scale(tfm:&Transform)->bool{
 let a=transform_get_column(tfm,0);let b=transform_get_column(tfm,1);let c=transform_get_column(tfm,2);
 dot3(a,cross3(b,c))<0.0}
pub fn transform_clear_scale(tfm:&Transform)->Transform{
 let mut t=*tfm;
 for j in 0..3{let col=transform_get_column(&t,j);transform_set_column(&mut t,j,normalize3(col));} t}
pub fn transform_isfinite_safe(t:&Transform)->bool{
 [t.x,t.y,t.z].iter().all(|r|r.x.is_finite()&&r.y.is_finite()&&r.z.is_finite()&&r.w.is_finite())}
pub fn quat_interpolate(q1:Float4,q2:Float4,t:f32)->Float4{
 // Normalized lerp with shortest-arc sign fix (upstream uses slerp blend).
 let dot=q1.x*q2.x+q1.y*q2.y+q1.z*q2.z+q1.w*q2.w;
 let s=if dot<0.0{-1.0}else{1.0};
 let r=make_float4(q1.x+(s*q2.x-q1.x)*t,q1.y+(s*q2.y-q1.y)*t,
  q1.z+(s*q2.z-q1.z)*t,q1.w+(s*q2.w-q1.w)*t);
 let l=(r.x*r.x+r.y*r.y+r.z*r.z+r.w*r.w).sqrt();
 if l>0.0{make_float4(r.x/l,r.y/l,r.z/l,r.w/l)}else{r}}
pub fn transform_to_quat(tfm:&Transform)->Float4{
 let (m00,m01,m02)=(tfm.x.x,tfm.x.y,tfm.x.z);
 let (m10,m11,m12)=(tfm.y.x,tfm.y.y,tfm.y.z);
 let (m20,m21,m22)=(tfm.z.x,tfm.z.y,tfm.z.z);
 let trace=m00+m11+m22;
 if trace>0.0{let s=(trace+1.0).sqrt()*2.0;
  make_float4((m21-m12)/s,(m02-m20)/s,(m10-m01)/s,0.25*s)}
 else if m00>m11&&m00>m22{let s=(1.0+m00-m11-m22).sqrt()*2.0;
  make_float4(0.25*s,(m01+m10)/s,(m02+m20)/s,(m21-m12)/s)}
 else if m11>m22{let s=(1.0+m11-m00-m22).sqrt()*2.0;
  make_float4((m01+m10)/s,0.25*s,(m12+m21)/s,(m02-m20)/s)}
 else{let s=(1.0+m22-m00-m11).sqrt()*2.0;
  make_float4((m02+m20)/s,(m12+m21)/s,0.25*s,(m10-m01)/s)}}
pub fn quat_to_transform(q:Float4)->Transform{
 let (x,y,z,w)=(q.x,q.y,q.z,q.w);
 make_transform(1.0-2.0*(y*y+z*z),2.0*(x*y-z*w),2.0*(x*z+y*w),0.0,
  2.0*(x*y+z*w),1.0-2.0*(x*x+z*z),2.0*(y*z-x*w),0.0,
  2.0*(x*z-y*w),2.0*(y*z+x*w),1.0-2.0*(x*x+y*y),0.0)}
pub fn transform_motion_decompose(motion:&[Transform])->Vec<DecomposedTransform>{
 motion.iter().map(|t|{
  let scale=make_float3(len3(transform_get_column(t,0)),len3(transform_get_column(t,1)),
   len3(transform_get_column(t,2)));
  let rot=transform_clear_scale(t);
  DecomposedTransform{x:transform_to_quat(&rot),
   y:make_float4(scale.x,scale.y,scale.z,0.0),
   z:make_float4(t.x.w,t.y.w,t.z.w,0.0),w:make_float4(0.0,0.0,0.0,1.0)}}).collect()}
pub fn transform_motion_array_interpolate(decomp:&[DecomposedTransform],t:f32)->Transform{
 if decomp.is_empty(){return transform_identity();}
 if decomp.len()==1{let d=&decomp[0];
  return transform_translate(make_float3(d.z.x,d.z.y,d.z.z))
   *quat_to_transform(d.x)*transform_scale(make_float3(d.y.x,d.y.y,d.y.z));}
 let pos=t.clamp(0.0,1.0)*(decomp.len()-1) as f32;
 let i=(pos.floor() as usize).min(decomp.len()-2);let f=pos-i as f32;
 let (a,b)=(&decomp[i],&decomp[i+1]);
 let lerp=|u:f32,v:f32|u+(v-u)*f;
 let q=quat_interpolate(a.x,b.x,f);
 let scale=make_float3(lerp(a.y.x,b.y.x),lerp(a.y.y,b.y.y),lerp(a.y.z,b.y.z));
 let tr=make_float3(lerp(a.z.x,b.z.x),lerp(a.z.y,b.z.y),lerp(a.z.z,b.z.z));
 transform_translate(tr)*quat_to_transform(q)*transform_scale(scale)}
#[derive(Clone,Copy,Debug,Default)] pub struct BoundBox2d{pub min:Float2,pub max:Float2}
pub fn transform_from_viewplane(viewplane:&BoundBox2d)->Transform{
 let sx=viewplane.max.x-viewplane.min.x;let sy=viewplane.max.y-viewplane.min.y;
 make_transform(sx,0.0,0.0,viewplane.min.x,0.0,sy,0.0,viewplane.min.y,0.0,0.0,1.0,0.0)}
pub fn print_transform(label:&str,t:&Transform){println!("{label} {:?} {:?} {:?}",t.x,t.y,t.z);}
impl From<PackedTransform> for Transform{fn from(p:PackedTransform)->Self{
 Transform{x:p.rows[0],y:p.rows[1],z:p.rows[2]}}}
impl From<Transform> for PackedTransform{fn from(t:Transform)->Self{Self{rows:[t.x,t.y,t.z]}}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let t=transform_translate_xyz(1.0,2.0,3.0)*transform_scale_xyz(2.0,2.0,2.0);
 let p=transform_point(&t,make_float3(1.0,0.0,0.0));
 assert_eq!(p,make_float3(3.0,2.0,3.0));
 let inv=transform_inverse(t);
 let q=transform_point(&inv,p);assert!((q.x-1.0).abs()<1e-5);
 assert!(transform_uniform_scale(&t).is_some());}}

pub fn transform_inverse_cpu_avx2(tfm:&Transform)->Transform{transform_inverse(*tfm)}
