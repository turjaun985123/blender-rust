//! Rust port of upstream Blender file `intern/cycles/kernel/bvh/util.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/bvh/util.h";
pub const ORIGINAL_LINES: u32 = 317;
pub const STATUS: &str = "written-partial: kernel_data fetches (shader/object flags, attribute map, curve keys) and RGBE decode are caller-supplied slices";


pub type Vec3=[f32;3]; pub type Spectrum=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn neg(a:Vec3)->Vec3{scale(a,-1.0)}
pub fn mul(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn len2(a:Vec3)->f32{dot(a,a)} pub fn len(a:Vec3)->f32{len2(a).sqrt()}
pub fn norm(a:Vec3)->Vec3{let l=len(a); if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}
pub fn reflect(i:Vec3,n:Vec3)->Vec3{sub(scale(n,2.0*dot(n,i)),i)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn saturate(x:f32)->f32{clampf(x,0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn avg(a:Spectrum)->f32{(a[0]+a[1]+a[2])/3.0}
pub fn splat(x:f32)->Spectrum{[x;x;x]}
pub fn orthonormals(n:Vec3)->(Vec3,Vec3){
 let a=if n[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};
 let t=norm(cross(a,n)); (t,cross(n,t))}
pub fn orthonormals_tangent(n:Vec3,tan:Vec3)->(Vec3,Vec3){
 let t=norm(sub(tan,scale(n,dot(n,tan))));
 if len2(t)==0.0{return orthonormals(n);} (t,cross(n,t))}
pub fn to_local(w:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{[dot(x,w),dot(y,w),dot(z,w)]}
pub fn to_global(w:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{add(add(scale(x,w[0]),scale(y,w[1])),scale(z,w[2]))}
pub fn sample_cos_hemisphere(n:Vec3,r:[f32;2])->(Vec3,f32){
 let phi=2.0*std::f32::consts::PI*r[0]; let ct=r[1].sqrt(); let st=(1.0-r[1]).max(0.0).sqrt();
 let (t,b)=orthonormals(n);
 (to_global([st*phi.cos(),st*phi.sin(),ct],t,b,n),ct/std::f32::consts::PI)}
pub fn sample_uniform_hemisphere(n:Vec3,r:[f32;2])->(Vec3,f32){
 let phi=2.0*std::f32::consts::PI*r[0]; let ct=r[1]; let st=(1.0-ct*ct).max(0.0).sqrt();
 let (t,b)=orthonormals(n);
 (to_global([st*phi.cos(),st*phi.sin(),ct],t,b,n),0.5/std::f32::consts::PI)}
pub fn sample_uniform_disk(r:[f32;2])->[f32;2]{
 let rad=r[0].sqrt(); let phi=2.0*std::f32::consts::PI*r[1]; [rad*phi.cos(),rad*phi.sin()]}
pub const LABEL_NONE:i32=0; pub const LABEL_REFLECT:i32=1; pub const LABEL_TRANSMIT:i32=2;
pub const LABEL_DIFFUSE:i32=4; pub const LABEL_GLOSSY:i32=8; pub const LABEL_SINGULAR:i32=16;
pub const LABEL_TRANSPARENT:i32=32; pub const LABEL_VOLUME_SCATTER:i32=64;
pub const SR_BSDF:i32=1; pub const SR_BSDF_HAS_EVAL:i32=2; pub const SR_BSDF_HAS_TRANSMISSION:i32=4;
pub const SR_SCATTER:i32=8; pub const CLOSURE_WEIGHT_CUTOFF:f32=1e-5;

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Ray{pub p:Vec3,pub d:Vec3,pub tmin:f32,pub tmax:f32,pub time:f32,
 pub self_prim:i32,pub self_object:i32,pub light_prim:i32,pub light_object:i32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Intersection{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,pub object:i32,pub ty:u32}
pub const PRIM_NONE:i32=-1; pub const OBJECT_NONE:i32=-1;
pub const CURVE_SHADOW_TRANSPARENCY_CUTOFF:f32=0.001;
pub fn intersection_ray_valid(ray:&Ray)->bool{
 ray.p[0].is_finite()&&ray.d[0].is_finite()&&len2(ray.d)!=0.0&&ray.tmin<ray.tmax}
/// Smallest float strictly above non-negative finite `t`.
pub fn intersection_t_offset(t:f32)->f32{
 debug_assert!(t>=0.0&&t.is_finite());
 if t==0.0{return f32::MIN_POSITIVE;}
 f32::from_bits(t.to_bits()+1)}
/// Ray origin offset avoiding self-intersection (Ray Tracing Gems ch.6).
pub fn ray_offset(p:Vec3,ng:Vec3)->Vec3{
 let mut out=[0.0;3];
 for i in 0..3{
  let of=(256.0*ng[i]) as i32;
  let stepped=f32::from_bits((p[i].to_bits() as i32 + if p[i]<0.0{-of}else{of}) as u32);
  out[i]=if p[i].abs()<1.0/32.0{p[i]+(1.0/65536.0)*ng[i]}else{stepped};}
 out}
pub fn intersections_compare(a:&Intersection,b:&Intersection)->i32{
 if a.t<b.t{-1}else if a.t>b.t{1}else{0}}
/// Bubble sort (small hit counts, subsurface) keeping normals paired.
pub fn sort_intersections_and_normals(hits:&mut [Intersection],ng:&mut [Vec3]){
 let mut n=hits.len();
 loop{ let mut swapped=false;
  if n<2{break;}
  for j in 0..n-1{ if hits[j].t>hits[j+1].t{
   hits.swap(j,j+1); ng.swap(j,j+1); swapped=true; } }
  n-=1; if !swapped{break;} }}
pub const PRIMITIVE_TRIANGLE:u32=1; pub const PRIMITIVE_CURVE:u32=2; pub const PRIMITIVE_ANY_POINT:u32=4;
pub const SHADER_MASK:i32=0x7fffff;
pub fn intersection_get_shader_from_isect_prim(ty:u32,prim:i32,tri:&[i32],points:&[i32],curves:&[i32])->i32{
 let s=if ty&PRIMITIVE_TRIANGLE!=0{tri.get(prim as usize).copied().unwrap_or(0)}
 else if ty&PRIMITIVE_ANY_POINT!=0{points.get(prim as usize).copied().unwrap_or(0)}
 else if ty&PRIMITIVE_CURVE!=0{curves.get(prim as usize).copied().unwrap_or(0)}else{0};
 s&SHADER_MASK}
pub fn intersection_get_shader_flags(ty:u32,prim:i32,tri:&[i32],points:&[i32],curves:&[i32],shader_flags:&[i32])->i32{
 let s=intersection_get_shader_from_isect_prim(ty,prim,tri,points,curves);
 shader_flags.get(s as usize).copied().unwrap_or(0)}
#[derive(Clone,Copy)] pub struct AttributeMap{pub id:u32,pub element:u32,pub offset:i32}
pub const ATTR_STD_NONE:u32=0; pub const ATTR_ELEMENT_NONE:u32=0; pub const ATTR_STD_NOT_FOUND:i32=-1;
pub const ATTR_PRIM_TYPES:usize=4;
/// Walk an object's attribute map, following chain jumps (id==NONE, element!=0).
pub fn intersection_find_attribute(map:&[AttributeMap],mut attr_offset:usize,id:u32)->i32{
 loop{ let Some(m)=map.get(attr_offset)else{return ATTR_STD_NOT_FOUND};
  if m.id==id{return if m.element==ATTR_ELEMENT_NONE{ATTR_STD_NOT_FOUND}else{m.offset};}
  if m.id==ATTR_STD_NONE{
   if m.element==0{return ATTR_STD_NOT_FOUND;}
   attr_offset=m.offset as usize;
  } else { attr_offset+=ATTR_PRIM_TYPES; } }}
/// Interpolate decoded curve shadow-transparency; opaque (zero) if absent.
pub fn intersection_curve_shadow_transparency(found:Option<(Vec3,Vec3)>,u:f32)->Vec3{
 match found{None=>[0.0;3],Some((f0,f1))=>add(scale(f0,1.0-u),scale(f1,u))}}
pub fn intersection_skip_self(ray:&Ray,object:i32,prim:i32)->bool{
 ray.self_prim==prim&&ray.self_object==object}
pub fn intersection_skip_self_shadow(ray:&Ray,object:i32,prim:i32)->bool{
 intersection_skip_self(ray,object,prim)||(ray.light_prim==prim&&ray.light_object==object)}
pub fn intersection_skip_self_local(ray:&Ray,prim:i32)->bool{ray.self_prim==prim}
pub const LIGHT_LINK_MASK_ALL:u64=u64::MAX;
pub fn ray_get_shadow_set_membership(ray:&Ray,membership:&[u64])->u64{
 if ray.light_object!=OBJECT_NONE{
  membership.get(ray.light_object as usize).copied().unwrap_or(LIGHT_LINK_MASK_ALL)}
 else{LIGHT_LINK_MASK_ALL}}
pub fn intersection_skip_shadow_link(enabled:bool,set_membership:u64,blocker_set:u32)->bool{
 if !enabled||set_membership==LIGHT_LINK_MASK_ALL{return false;}
 (1u64<<blocker_set)&set_membership==0}
/// Spatial-split duplicate check against already recorded shadow hits.
pub fn intersection_skip_shadow_already_recoded(recorded:&[(i32,i32)],object:i32,prim:i32)->bool{
 recorded.iter().any(|&(o,p)|o==object&&p==prim)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn offset_and_sort(){assert!(intersection_t_offset(1.0)>1.0);
  assert_eq!(intersection_t_offset(0.0),f32::MIN_POSITIVE);
  let mut h=[Intersection{t:2.0,u:0.0,v:0.0,prim:1,object:0,ty:1},
             Intersection{t:1.0,u:0.0,v:0.0,prim:2,object:0,ty:1}];
  let mut n=[[0.0;3],[1.0,0.0,0.0]]; sort_intersections_and_normals(&mut h,&mut n);
  assert_eq!(h[0].prim,2); assert_eq!(n[0],[1.0,0.0,0.0]);}}
