//! Rust port of upstream Blender file `intern/cycles/kernel/bvh/nodes.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/bvh/nodes.h";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written-partial: kernel_data_fetch is a slice stand-in; transform is a 3x4 stand-in";

pub type Vec3=[f32;3]; pub type Vec4=[f32;4];
pub const PATH_RAY_VISIBILITY_NODE_UNALIGNED:u32=1<<31;
#[derive(Clone,Copy,Debug,Default)]
pub struct Transform { pub x:Vec4, pub y:Vec4, pub z:Vec4 }
impl Transform {
    pub fn transform_point(&self,p:Vec3)->Vec3{
        [self.x[0]*p[0]+self.x[1]*p[1]+self.x[2]*p[2]+self.x[3],
         self.y[0]*p[0]+self.y[1]*p[1]+self.y[2]*p[2]+self.y[3],
         self.z[0]*p[0]+self.z[1]*p[1]+self.z[2]*p[2]+self.z[3]] }
    pub fn transform_direction(&self,d:Vec3)->Vec3{
        [self.x[0]*d[0]+self.x[1]*d[1]+self.x[2]*d[2],
         self.y[0]*d[0]+self.y[1]*d[1]+self.y[2]*d[2],
         self.z[0]*d[0]+self.z[1]*d[1]+self.z[2]*d[2]] }
}
pub fn fetch(nodes:&[Vec4],addr:i32)->Vec4{
    nodes.get(addr.max(0) as usize).copied().unwrap_or([0.0;4]) }
/// Unaligned child space: three float4 rows following the child slot.
pub fn bvh_unaligned_node_fetch_space(nodes:&[Vec4],node_addr:i32,child:i32)->Transform{
    let child_addr=node_addr+child*3;
    Transform{x:fetch(nodes,child_addr+1),y:fetch(nodes,child_addr+2),
              z:fetch(nodes,child_addr+3)} }
fn max4(a:f32,b:f32,c:f32,d:f32)->f32{ a.max(b).max(c).max(d) }
fn min4(a:f32,b:f32,c:f32,d:f32)->f32{ a.min(b).min(c).min(d) }
/// Aligned node: child bounds interleaved across three float4s; returns
/// hit mask (bit per child) and near distances.
pub fn bvh_aligned_node_intersect(nodes:&[Vec4],p:Vec3,idir:Vec3,tmin:f32,tmax:f32,
        node_addr:i32,visibility:u32,use_visibility:bool)->(i32,[f32;2]){
    let cnodes=fetch(nodes,node_addr);
    let n0=fetch(nodes,node_addr+1);
    let n1=fetch(nodes,node_addr+2);
    let n2=fetch(nodes,node_addr+3);
    let c0min=max4(tmin,((n0[0]-p[0])*idir[0]).min((n0[2]-p[0])*idir[0]),
                        ((n1[0]-p[1])*idir[1]).min((n1[2]-p[1])*idir[1]),
                        ((n2[0]-p[2])*idir[2]).min((n2[2]-p[2])*idir[2]));
    let c0max=min4(tmax,((n0[0]-p[0])*idir[0]).max((n0[2]-p[0])*idir[0]),
                        ((n1[0]-p[1])*idir[1]).max((n1[2]-p[1])*idir[1]),
                        ((n2[0]-p[2])*idir[2]).max((n2[2]-p[2])*idir[2]));
    let c1min=max4(tmin,((n0[1]-p[0])*idir[0]).min((n0[3]-p[0])*idir[0]),
                        ((n1[1]-p[1])*idir[1]).min((n1[3]-p[1])*idir[1]),
                        ((n2[1]-p[2])*idir[2]).min((n2[3]-p[2])*idir[2]));
    let c1max=min4(tmax,((n0[1]-p[0])*idir[0]).max((n0[3]-p[0])*idir[0]),
                        ((n1[1]-p[1])*idir[1]).max((n1[3]-p[1])*idir[1]),
                        ((n2[1]-p[2])*idir[2]).max((n2[3]-p[2])*idir[2]));
    let vis0=!use_visibility||(cnodes[0].to_bits()&visibility)!=0;
    let vis1=!use_visibility||(cnodes[1].to_bits()&visibility)!=0;
    let mask=(if c0max>=c0min&&vis0{1}else{0})|(if c1max>=c1min&&vis1{2}else{0});
    (mask,[c0min,c1min]) }
pub fn inverse_direction(d:Vec3)->Vec3{ [1.0/d[0],1.0/d[1],1.0/d[2]] }
/// Unaligned child is a unit box in its own space.
pub fn bvh_unaligned_node_intersect_child(nodes:&[Vec4],p:Vec3,dir:Vec3,
        tmin:f32,tmax:f32,node_addr:i32,child:i32)->(bool,f32){
    let space=bvh_unaligned_node_fetch_space(nodes,node_addr,child);
    let aligned_dir=space.transform_direction(dir);
    let aligned_p=space.transform_point(p);
    let idir=inverse_direction(aligned_dir);
    let nrdir=[-idir[0],-idir[1],-idir[2]];
    let lower=[aligned_p[0]*nrdir[0],aligned_p[1]*nrdir[1],aligned_p[2]*nrdir[2]];
    let upper=[lower[0]-nrdir[0],lower[1]-nrdir[1],lower[2]-nrdir[2]];
    let tnear=max4(tmin,lower[0].min(upper[0]),lower[1].min(upper[1]),
                        lower[2].min(upper[2]));
    let tfar=min4(tmax,lower[0].max(upper[0]),lower[1].max(upper[1]),
                       lower[2].max(upper[2]));
    (tnear<=tfar,tnear) }
pub fn bvh_unaligned_node_intersect(nodes:&[Vec4],p:Vec3,dir:Vec3,tmin:f32,tmax:f32,
        node_addr:i32,visibility:u32,use_visibility:bool)->(i32,[f32;2]){
    let cnodes=fetch(nodes,node_addr);
    let mut mask=0; let mut dist=[0.0;2];
    for child in 0..2 {
        let (hit,d)=bvh_unaligned_node_intersect_child(
            nodes,p,dir,tmin,tmax,node_addr,child);
        dist[child as usize]=d;
        let vis=!use_visibility||(cnodes[child as usize].to_bits()&visibility)!=0;
        if hit&&vis { mask|=1<<child; } }
    (mask,dist) }
pub fn bvh_node_intersect(nodes:&[Vec4],p:Vec3,dir:Vec3,idir:Vec3,tmin:f32,tmax:f32,
        node_addr:i32,visibility:u32,use_visibility:bool)->(i32,[f32;2]){
    let node=fetch(nodes,node_addr);
    if node[0].to_bits()&PATH_RAY_VISIBILITY_NODE_UNALIGNED!=0 {
        return bvh_unaligned_node_intersect(nodes,p,dir,tmin,tmax,node_addr,
                                            visibility,use_visibility); }
    bvh_aligned_node_intersect(nodes,p,idir,tmin,tmax,node_addr,
                               visibility,use_visibility) }
#[cfg(test)] mod tests { use super::*;
  fn aligned_nodes()->Vec<Vec4>{ vec![
      [f32::from_bits(1),f32::from_bits(1),0.0,0.0],
      [-1.0,2.0,1.0,3.0],[-1.0,-1.0,1.0,1.0],[2.0,2.0,4.0,4.0]] }
  #[test] fn aligned_mask(){ let n=aligned_nodes();
    let (mask,dist)=bvh_aligned_node_intersect(&n,[0.0,0.0,0.0],[1.0,1.0,1.0],
        0.0,100.0,0,1,true);
    assert_eq!(mask,1); assert!((dist[0]-2.0).abs()<1e-6); }
  #[test] fn visibility_filters(){ let n=aligned_nodes();
    let (mask,_)=bvh_aligned_node_intersect(&n,[0.0,0.0,0.0],[1.0,1.0,1.0],
        0.0,100.0,0,2,true);
    assert_eq!(mask,0); } }
