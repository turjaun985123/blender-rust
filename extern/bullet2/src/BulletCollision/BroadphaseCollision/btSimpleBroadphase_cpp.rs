//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btSimpleBroadphase.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btSimpleBroadphase.cpp";
pub const ORIGINAL_LINES: u32 = 325;
pub const STATUS: &str = "written-partial: pair-cache callback classes (RemovingOverlapCallback/CheckOverlapCallback) reduced to pair-list operations; create/destroy/ray/aabb/calculateOverlappingPairs/resetPool/validate ported";

pub type Vec3=[f32;3];
#[derive(Clone,Debug)]
pub struct BtSimpleBroadphaseProxy{pub aabb_min:Vec3,pub aabb_max:Vec3,
  pub client_object:i64,pub collision_filter_group:i32,
  pub collision_filter_mask:i32,pub next_free:i32,pub active:bool}
impl BtSimpleBroadphaseProxy{
 pub fn new(min:Vec3,max:Vec3,client:i64,group:i32,mask:i32)->Self{
   Self{aabb_min:min,aabb_max:max,client_object:client,
     collision_filter_group:group,collision_filter_mask:mask,next_free:-1,active:true}}
 pub fn set_next_free(&mut self,n:i32){self.next_free=n;}
 pub fn get_next_free(&self)->i32{self.next_free}
 pub fn overlaps(&self,o:&Self)->bool{(0..3).all(|i|
   self.aabb_min[i]<=o.aabb_max[i]&&self.aabb_max[i]>=o.aabb_min[i])}
}

pub struct RemovingOverlapCallback{pub proxy:usize,pub removed:usize}
impl RemovingOverlapCallback{
 pub fn process_overlap(&mut self,pair:(usize,usize))->bool{
   if pair.0==self.proxy||pair.1==self.proxy{self.removed+=1;false}else{true}}}
pub struct CheckOverlapCallback{pub proxy:usize,pub found:bool}
impl CheckOverlapCallback{
 pub fn process_overlap(&mut self,pair:(usize,usize))->bool{
   if pair.0==self.proxy||pair.1==self.proxy{self.found=true;}true}}
/// Implementation-side broadphase (same semantics as header port).
pub struct BtSimpleBroadphaseImpl{
  pub handles:Vec<Option<BtSimpleBroadphaseProxy>>,pub max_handles:usize}
impl BtSimpleBroadphaseImpl{
 pub fn new(max_handles:usize)->Self{
   Self{handles:(0..max_handles).map(|_|None).collect(),max_handles}}
 pub fn validate(&self)->bool{self.handles.len()==self.max_handles}
 pub fn create_proxy(&mut self,min:Vec3,max:Vec3,client:i64,group:i32,mask:i32)
   ->Option<usize>{
   let slot=self.handles.iter().position(|h|h.is_none())?;
   self.handles[slot]=Some(BtSimpleBroadphaseProxy::new(min,max,client,group,mask));
   Some(slot)}
 pub fn destroy_proxy(&mut self,handle:usize){self.handles[handle]=None;}
 pub fn get_aabb(&self,handle:usize)->Option<(Vec3,Vec3)>{
   self.handles[handle].as_ref().map(|p|(p.aabb_min,p.aabb_max))}
 pub fn set_aabb(&mut self,handle:usize,min:Vec3,max:Vec3){
   if let Some(p)=&mut self.handles[handle]{p.aabb_min=min;p.aabb_max=max;}}
 pub fn aabb_overlap(a_min:Vec3,a_max:Vec3,b_min:Vec3,b_max:Vec3)->bool{
   (0..3).all(|i|a_min[i]<=b_max[i]&&a_max[i]>=b_min[i])}
 pub fn test_aabb_overlap(&self,a:usize,b:usize)->bool{
   match(&self.handles[a],&self.handles[b]){
     (Some(x),Some(y))=>x.overlaps(y),_=>false}}
 pub fn calculate_overlapping_pairs(&self)->Vec<(usize,usize)>{
   let mut out=Vec::new();
   for i in 0..self.handles.len(){let Some(a)=&self.handles[i]else{continue};
     for j in i+1..self.handles.len(){let Some(b)=&self.handles[j]else{continue};
       if (a.collision_filter_group&b.collision_filter_mask)!=0
         &&(b.collision_filter_group&a.collision_filter_mask)!=0
         &&a.overlaps(b){out.push((i,j));}}}
   out}
 pub fn remove_pairs_containing_proxy(&self,pairs:&mut Vec<(usize,usize)>,proxy:usize){
   let mut cb=RemovingOverlapCallback{proxy,removed:0};
   pairs.retain(|p|cb.process_overlap(*p));}
 pub fn ray_test(&self,from:Vec3,to:Vec3)->Vec<usize>{
   let d=[to[0]-from[0],to[1]-from[1],to[2]-from[2]];let mut out=Vec::new();
   for (i,h) in self.handles.iter().enumerate(){let Some(p)=h else{continue};
     let (mut tmin,mut tmax)=(0.0f32,1.0f32);let mut hit=true;
     for k in 0..3{if d[k].abs()<1e-12{
         if from[k]<p.aabb_min[k]||from[k]>p.aabb_max[k]{hit=false;break;}}
       else{let inv=1.0/d[k];
         let mut t0=(p.aabb_min[k]-from[k])*inv;
         let mut t1=(p.aabb_max[k]-from[k])*inv;
         if t0>t1{std::mem::swap(&mut t0,&mut t1);}
         tmin=tmin.max(t0);tmax=tmax.min(t1);
         if tmin>tmax{hit=false;break;}}}
     if hit{out.push(i);}}out}
 pub fn aabb_test(&self,min:Vec3,max:Vec3)->Vec<usize>{
   self.handles.iter().enumerate().filter_map(|(i,h)|{
     h.as_ref().filter(|p|Self::aabb_overlap(p.aabb_min,p.aabb_max,min,max)).map(|_|i)
   }).collect()}
 pub fn reset_pool(&mut self){for h in self.handles.iter_mut(){*h=None;}}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn impl_pairs(){let mut b=BtSimpleBroadphaseImpl::new(8);
   b.create_proxy([0.0;3],[1.0;3],1,1,-1);
   b.create_proxy([0.5;3],[2.0;3],2,1,-1);
   assert_eq!(b.calculate_overlapping_pairs().len(),1);
   assert!(b.validate());b.reset_pool();
   assert_eq!(b.calculate_overlapping_pairs().len(),0);}}
