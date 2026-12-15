//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btSimpleBroadphase.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btSimpleBroadphase.h";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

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

/// btSimpleBroadphase: O(n^2) broadphase with a fixed handle pool.
pub struct BtSimpleBroadphase{
  pub num_handles:usize,pub max_handles:usize,pub last_handle_index:i32,
  pub handles:Vec<BtSimpleBroadphaseProxy>,pub first_free_handle:i32,
  pub invalid_pair:i32,pub owns_pair_cache:bool}
impl BtSimpleBroadphase{
 pub fn new(max_handles:usize)->Self{
   let mut handles=Vec::with_capacity(max_handles);
   for i in 0..max_handles{
     let mut p=BtSimpleBroadphaseProxy::new([0.0;3],[0.0;3],0,0,0);
     p.active=false;p.next_free=if i+1<max_handles{(i+1) as i32}else{-1};
     handles.push(p);}
   Self{num_handles:0,max_handles,last_handle_index:-1,handles,
     first_free_handle:if max_handles>0{0}else{-1},invalid_pair:-1,owns_pair_cache:true}}
 fn alloc_handle(&mut self)->Option<usize>{
   if self.num_handles>=self.max_handles{return None;}
   let free=self.first_free_handle as usize;
   self.first_free_handle=self.handles[free].get_next_free();
   self.num_handles+=1;
   if free as i32>self.last_handle_index{self.last_handle_index=free as i32;}
   Some(free)}
 fn free_handle(&mut self,handle:usize){
   if handle as i32==self.last_handle_index{self.last_handle_index-=1;}
   self.handles[handle].set_next_free(self.first_free_handle);
   self.handles[handle].client_object=0;
   self.handles[handle].active=false;
   self.first_free_handle=handle as i32;self.num_handles-=1;}
 pub fn create_proxy(&mut self,min:Vec3,max:Vec3,client:i64,group:i32,mask:i32)
   ->Option<usize>{let h=self.alloc_handle()?;
   self.handles[h]=BtSimpleBroadphaseProxy::new(min,max,client,group,mask);Some(h)}
 pub fn destroy_proxy(&mut self,handle:usize){self.free_handle(handle);}
 pub fn get_aabb(&self,handle:usize)->(Vec3,Vec3){
   (self.handles[handle].aabb_min,self.handles[handle].aabb_max)}
 pub fn set_aabb(&mut self,handle:usize,min:Vec3,max:Vec3){
   self.handles[handle].aabb_min=min;self.handles[handle].aabb_max=max;}
 pub fn test_aabb_overlap(&self,a:usize,b:usize)->bool{
   self.handles[a].overlaps(&self.handles[b])}
 pub fn calculate_overlapping_pairs(&self)->Vec<(usize,usize)>{
   let mut out=Vec::new();
   for i in 0..self.handles.len(){if !self.handles[i].active{continue;}
     for j in i+1..self.handles.len(){if !self.handles[j].active{continue;}
       let (a,b)=(&self.handles[i],&self.handles[j]);
       if (a.collision_filter_group&b.collision_filter_mask)!=0
         &&(b.collision_filter_group&a.collision_filter_mask)!=0
         &&a.overlaps(b){out.push((i,j));}}}
   out}
 pub fn ray_test(&self,from:Vec3,to:Vec3)->Vec<(usize,f32)>{
   let d=[to[0]-from[0],to[1]-from[1],to[2]-from[2]];let mut out=Vec::new();
   for (i,p) in self.handles.iter().enumerate(){if !p.active{continue;}
     let (mut tmin,mut tmax)=(0.0f32,1.0f32);let mut hit=true;
     for k in 0..3{if d[k].abs()<1e-12{
         if from[k]<p.aabb_min[k]||from[k]>p.aabb_max[k]{hit=false;break;}}
       else{let inv=1.0/d[k];
         let mut t0=(p.aabb_min[k]-from[k])*inv;
         let mut t1=(p.aabb_max[k]-from[k])*inv;
         if t0>t1{std::mem::swap(&mut t0,&mut t1);}
         tmin=tmin.max(t0);tmax=tmax.min(t1);
         if tmin>tmax{hit=false;break;}}}
     if hit{out.push((i,tmin));}}
   out.sort_by(|a,b|a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));out}
 pub fn aabb_test(&self,min:Vec3,max:Vec3)->Vec<usize>{
   self.handles.iter().enumerate()
     .filter(|(_,p)|p.active&&(0..3).all(|i|p.aabb_min[i]<=max[i]&&p.aabb_max[i]>=min[i]))
     .map(|(i,_)|i).collect()}
 pub fn reset_pool(&mut self){
   for (i,p) in self.handles.iter_mut().enumerate(){
     p.active=false;p.client_object=0;
     p.next_free=if i+1<self.max_handles{(i+1) as i32}else{-1};}
   self.num_handles=0;self.last_handle_index=-1;
   self.first_free_handle=if self.max_handles>0{0}else{-1};}
 pub fn validate(&self)->bool{
   self.handles.iter().filter(|p|p.active).count()==self.num_handles}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn pool_and_pairs(){let mut b=BtSimpleBroadphase::new(16);
   let a=b.create_proxy([0.0;3],[1.0;3],1,1,-1).unwrap();
   let c=b.create_proxy([0.5;3],[1.5;3],2,1,-1).unwrap();
   b.create_proxy([5.0;3],[6.0;3],3,1,-1);
   assert_eq!(b.calculate_overlapping_pairs(),vec![(a,c)]);
   b.destroy_proxy(c);assert!(b.validate());
   assert_eq!(b.ray_test([-1.0,0.5,0.5],[2.0,0.5,0.5]).len(),1);}}
