//! Rust port of upstream Blender file `intern/cycles/kernel/bvh/traversal.h` (Cycles kernel).
//! Self-contained: kernel globals / device types are local stand-ins;
//! the arithmetic and control flow follow the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/bvh/traversal.h";
pub const ORIGINAL_LINES: u32 = 303;
pub const STATUS: &str = "written-partial: primitive intersect dispatch (triangle/curve/point/gsplat, motion variants) and instance push/pop transforms are callbacks";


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

pub const ENTRYPOINT_SENTINEL:i32=0x76543210; pub const BVH_STACK_SIZE:usize=192;
pub const OBJECT_NONE:i32=-1; pub const PRIM_NONE:i32=-1;
#[derive(Clone,Copy,Debug)] pub struct Ray{pub p:Vec3,pub d:Vec3,pub tmin:f32,pub tmax:f32,pub time:f32}
#[derive(Clone,Copy,Debug)] pub struct Intersection{pub t:f32,pub u:f32,pub v:f32,pub prim:i32,pub object:i32,pub ty:u32}
impl Intersection{pub fn miss(tmax:f32)->Self{Self{t:tmax,u:0.0,v:0.0,prim:PRIM_NONE,object:OBJECT_NONE,ty:0}}}
#[derive(Clone,Copy,Debug)] pub struct ChildBox{pub lo:Vec3,pub hi:Vec3}
#[derive(Clone,Copy,Debug)] pub struct Node{pub child:[i32;2],pub boxes:[ChildBox;2]}
#[derive(Clone,Copy,Debug)] pub struct Leaf{pub prim_addr:i32,pub prim_addr2:i32,pub ty:u32}
pub fn clamp_direction(d:Vec3)->Vec3{let mut o=d;for i in 0..3{
 if o[i].abs()<1e-12{o[i]=if o[i]<0.0{-1e-12}else{1e-12};}}o}
pub fn inverse_direction(d:Vec3)->Vec3{[1.0/d[0],1.0/d[1],1.0/d[2]]}
pub fn box_dist(p:Vec3,idir:Vec3,tmin:f32,tmax:f32,b:&ChildBox)->Option<f32>{
 let (mut t0,mut t1)=(tmin,tmax);
 for i in 0..3{let a=(b.lo[i]-p[i])*idir[i];let c=(b.hi[i]-p[i])*idir[i];
  t0=t0.max(a.min(c));t1=t1.min(a.max(c));if t1<t0{return None;}}Some(t0)}
pub fn node_intersect(node:&Node,p:Vec3,idir:Vec3,tmin:f32,tmax:f32)->(i32,[f32;2]){
 let mut mask=0;let mut dist=[0.0;2];
 for i in 0..2{if let Some(d)=box_dist(p,idir,tmin,tmax,&node.boxes[i]){
  mask|=1<<i;dist[i]=d;}}(mask,dist)}
pub struct Bvh<'a>{pub nodes:&'a [Node],pub leaves:&'a [Leaf],pub root:i32,
 pub prim_index:&'a [i32],pub prim_object:&'a [i32],pub object_node:&'a [i32]}
/// Shared stack walk: visits leaves in near-first order, entering instances
/// (negative prim_addr) with a sentinel; `visit` returns false to stop.
pub fn walk<F,G>(bvh:&Bvh,ray:&Ray,tmax_of:&dyn Fn()->f32,mut visit:F,mut instance_push:G,
                 enter_instance:&dyn Fn(i32)->bool)
 where F:FnMut(&Leaf,i32,Vec3,Vec3)->bool,G:FnMut(i32,Vec3,Vec3)->(Vec3,Vec3){
 let mut stack=[ENTRYPOINT_SENTINEL;BVH_STACK_SIZE];
 let mut sp=0usize;let mut node_addr=bvh.root;
 let (mut p,mut dir)=(ray.p,clamp_direction(ray.d));
 let mut idir=inverse_direction(dir);let mut object=OBJECT_NONE;
 'outer:loop{
  loop{
   while node_addr>=0&&node_addr!=ENTRYPOINT_SENTINEL{
    let node=&bvh.nodes[node_addr as usize];
    let (mask,dist)=node_intersect(node,p,idir,ray.tmin,tmax_of());
    let (mut c0,c1)=(node.child[0],node.child[1]);
    if mask==3{let mut far=c1;if dist[1]<dist[0]{far=c0;c0=c1;}
     sp+=1;debug_assert!(sp<BVH_STACK_SIZE);stack[sp]=far;node_addr=c0;}
    else if mask==2{node_addr=c1;}else if mask==1{node_addr=c0;}
    else{node_addr=stack[sp];sp=sp.saturating_sub(1);}
   }
   if node_addr<0{
    let leaf=bvh.leaves[(-node_addr-1) as usize];
    if leaf.prim_addr>=0{
     node_addr=stack[sp];sp=sp.saturating_sub(1);
     if !visit(&leaf,object,p,dir){break 'outer;}
    }else{
     object=bvh.prim_object[(-leaf.prim_addr-1) as usize];
     if enter_instance(object){
      let (np,nd)=instance_push(object,p,dir);p=np;dir=clamp_direction(nd);
      idir=inverse_direction(dir);sp+=1;debug_assert!(sp<BVH_STACK_SIZE);
      stack[sp]=ENTRYPOINT_SENTINEL;node_addr=bvh.object_node[object as usize];
     }else{object=OBJECT_NONE;node_addr=stack[sp];sp=sp.saturating_sub(1);}
    }
   }
   if node_addr==ENTRYPOINT_SENTINEL{break;}
  }
  if sp==0{break;}
  p=ray.p;dir=clamp_direction(ray.d);idir=inverse_direction(dir);
  object=OBJECT_NONE;node_addr=stack[sp];sp-=1;
  if node_addr==ENTRYPOINT_SENTINEL{break;}
 }}

pub const PATH_RAY_VISIBILITY_SHADOW_OPAQUE:u32=1;
/// Closest-hit traversal. `prim_hit(addr,object,prim,ty,p,dir,tmin,&mut isect)`
/// tests one primitive and shrinks isect.t; a hit under shadow-opaque
/// visibility terminates early. Instance push transforms the ray.
pub fn bvh_traverse<F,G>(bvh:&Bvh,ray:&Ray,visibility:u32,
  mut prim_hit:F,mut instance_push:G)->Intersection
 where F:FnMut(i32,i32,i32,u32,Vec3,Vec3,f32,&mut Intersection)->bool,
       G:FnMut(i32,Vec3,Vec3)->(Vec3,Vec3){
 use std::cell::Cell;
 let mut isect=Intersection::miss(ray.tmax);
 let cur_t=Cell::new(ray.tmax);
 walk(bvh,ray,&||cur_t.get(),|leaf,object,p,dir|{
  for addr in leaf.prim_addr..leaf.prim_addr2{
   let prim_object=if object==OBJECT_NONE{bvh.prim_object[addr as usize]}else{object};
   let prim=bvh.prim_index[addr as usize];
   if prim_hit(addr,prim_object,prim,leaf.ty,p,dir,ray.tmin,&mut isect){
    cur_t.set(isect.t);
    if visibility&PATH_RAY_VISIBILITY_SHADOW_OPAQUE!=0{return false;}
   }
  } true},&mut instance_push,&|_|true);
 isect}
pub fn bvh_hit(isect:&Intersection)->bool{isect.prim!=PRIM_NONE}
#[cfg(test)]mod tests{use super::*;
 #[test]fn closest(){let nodes=[Node{child:[-1,-2],boxes:[
   ChildBox{lo:[-1.0,-1.0,1.0],hi:[1.0,1.0,2.0]},
   ChildBox{lo:[-1.0,-1.0,3.0],hi:[1.0,1.0,4.0]}]}];
  let leaves=[Leaf{prim_addr:0,prim_addr2:1,ty:1},Leaf{prim_addr:1,prim_addr2:2,ty:1}];
  let bvh=Bvh{nodes:&nodes,leaves:&leaves,root:0,prim_index:&[10,11],prim_object:&[0,0],object_node:&[]};
  let ray=Ray{p:[0.0;3],d:[0.0,0.0,1.0],tmin:0.0,tmax:100.0,time:0.5};
  let hit=bvh_traverse(&bvh,&ray,0,|addr,_,prim,_,_,_,_,isect|{
   let t=if addr==0{1.5}else{3.5}; if t<isect.t{isect.t=t;isect.prim=prim;true}else{false}},
   |_,p,d|(p,d));
  assert_eq!(hit.prim,10);}}
