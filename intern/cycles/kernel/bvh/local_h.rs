//! Rust port of upstream Blender file `intern/cycles/kernel/bvh/local.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/bvh/local.h";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written-partial: primitive intersect and instance push are closures; motion variant shares the walk";

pub type Vec3=[f32;3]; pub type Vec4=[f32;4];
pub const ENTRYPOINT_SENTINEL:i32=0x76543210;
pub const BVH_STACK_SIZE:usize=192;
pub const OBJECT_NONE:i32=-1;
pub const PRIMITIVE_TRIANGLE:u32=1; pub const PRIMITIVE_MOTION_TRIANGLE:u32=2;
pub const PRIMITIVE_ALL:u32=0xffff;
pub const SD_OBJECT_TRANSFORM_APPLIED:u32=1<<0;
#[derive(Clone,Copy,Debug,Default)]
pub struct Ray { pub p:Vec3, pub d:Vec3, pub tmin:f32, pub tmax:f32, pub time:f32,
    pub self_prim:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct LocalIntersection { pub num_hits:i32, pub hits:Vec3 }
#[derive(Clone,Copy,Debug,Default)]
pub struct Leaf { pub prim_addr:i32, pub prim_addr2:i32, pub ty:u32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct Node { pub child:[i32;2], pub boxes:[[Vec3;2];2] }
pub fn clamp_direction(d:Vec3)->Vec3{ let mut o=d; for i in 0..3{
    if o[i].abs()<1e-12 { o[i]=if o[i]<0.0{-1e-12}else{1e-12}; } } o }
pub fn inverse_direction(d:Vec3)->Vec3{ [1.0/d[0],1.0/d[1],1.0/d[2]] }
fn box_hit(p:Vec3,idir:Vec3,tmin:f32,tmax:f32,b:&[Vec3;2])->Option<f32>{
    let (mut t0,mut t1)=(tmin,tmax);
    for i in 0..3 { let a=(b[0][i]-p[i])*idir[i]; let c=(b[1][i]-p[i])*idir[i];
        t0=t0.max(a.min(c)); t1=t1.min(a.max(c)); if t1<t0 { return None; } }
    Some(t0) }
pub struct LocalBvh<'a> { pub nodes:&'a [Node], pub leaves:&'a [Leaf],
    pub object_node:&'a [i32], pub object_flag:&'a [u32],
    pub prim_index:&'a [i32], pub prim_object:&'a [i32] }
/// Local intersection walk around a shading point (SSS/bevel): only the
/// local object's primitives, self hits skipped, early-out when the
/// primitive callback reports enough hits.
pub fn bvh_intersect_local<F,G>(bvh:&LocalBvh,ray:&Ray,
        local_isect:Option<&mut LocalIntersection>,local_object:i32,
        max_hits:i32,motion:bool,mut prim_hit:F,mut instance_push:G)->bool
    where F:FnMut(i32,bool,Vec3,Vec3,f32,f32)->bool,
          G:FnMut(i32,Vec3,Vec3)->(Vec3,Vec3){
    debug_assert_eq!(local_isect.is_none(),max_hits==0);
    if let Some(li)=local_isect { li.num_hits=0; }
    let mut stack=[ENTRYPOINT_SENTINEL;BVH_STACK_SIZE];
    let mut stack_ptr=0usize;
    let mut node_addr=bvh.object_node[local_object as usize];
    let (mut p,mut dir)=(ray.p,clamp_direction(ray.d));
    let mut idir=inverse_direction(dir);
    let mut object=OBJECT_NONE;
    let flag=bvh.object_flag[local_object as usize];
    if flag&SD_OBJECT_TRANSFORM_APPLIED==0 {
        let (np,nd)=instance_push(local_object,p,dir);
        p=np; dir=clamp_direction(nd); idir=inverse_direction(dir);
        object=local_object; }
    loop {
        while node_addr>=0&&node_addr!=ENTRYPOINT_SENTINEL {
            let node=&bvh.nodes[node_addr as usize];
            let mut mask=0; let mut dist=[0.0;2];
            for c in 0..2 {
                if let Some(d)=box_hit(p,idir,ray.tmin,ray.tmax,&node.boxes[c]) {
                    mask|=1<<c; dist[c]=d; } }
            let (mut c0,c1)=(node.child[0],node.child[1]);
            if mask==3 { let mut far=c1;
                if dist[1]<dist[0] { far=c0; c0=c1; }
                stack_ptr+=1; debug_assert!(stack_ptr<BVH_STACK_SIZE);
                stack[stack_ptr]=far; node_addr=c0; }
            else if mask==2 { node_addr=c1; }
            else if mask==1 { node_addr=c0; }
            else { node_addr=stack[stack_ptr];
                   stack_ptr=stack_ptr.saturating_sub(1); }
        }
        if node_addr<0 {
            let leaf=bvh.leaves[(-node_addr-1) as usize];
            node_addr=stack[stack_ptr];
            stack_ptr=stack_ptr.saturating_sub(1);
            let ty=leaf.ty&PRIMITIVE_ALL;
            if ty==PRIMITIVE_TRIANGLE||(motion&&ty==PRIMITIVE_MOTION_TRIANGLE) {
                for prim_addr in leaf.prim_addr..leaf.prim_addr2 {
                    if object==OBJECT_NONE
                        && bvh.prim_object[prim_addr as usize]!=local_object {
                        continue; }
                    let prim=bvh.prim_index[prim_addr as usize];
                    if prim==ray.self_prim { continue; } // skip self
                    if prim_hit(prim,ty==PRIMITIVE_MOTION_TRIANGLE,p,dir,
                                ray.tmin,ray.tmax) { return true; }
                } }
        }
        if node_addr==ENTRYPOINT_SENTINEL { break; }
    }
    false }
#[cfg(test)] mod tests { use super::*;
  #[test] fn finds_local_prim_skipping_self_and_others(){
    let nodes=[Node{child:[-1,-2],boxes:[[[-1.0;3],[1.0;3]],[[-1.0;3],[1.0;3]]]}];
    let leaves=[Leaf{prim_addr:0,prim_addr2:3,ty:PRIMITIVE_TRIANGLE},
                Leaf{prim_addr:3,prim_addr2:3,ty:PRIMITIVE_TRIANGLE}];
    let bvh=LocalBvh{nodes:&nodes,leaves:&leaves,object_node:&[0],
        object_flag:&[SD_OBJECT_TRANSFORM_APPLIED],prim_index:&[10,11,12],
        prim_object:&[0,1,0]};
    let ray=Ray{p:[0.0;3],d:[0.0,0.0,1.0],tmin:0.0,tmax:10.0,time:0.5,
        self_prim:10};
    let mut seen=Vec::new();
    let hit=bvh_intersect_local(&bvh,&ray,None,0,0,false,
        |prim,_,_,_,_,_|{ seen.push(prim); prim==12 },
        |_,p,d|(p,d));
    assert!(hit); assert_eq!(seen,vec![12]); } }
