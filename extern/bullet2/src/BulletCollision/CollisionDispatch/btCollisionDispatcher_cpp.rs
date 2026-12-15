//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcher.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcher.cpp";
pub const ORIGINAL_LINES: u32 = 289;
pub const STATUS: &str = "written-partial: btCollisionPairCallback near-callback manifold refresh and algorithm pool placement-new not ported; manifold lifecycle, needsCollision/needsResponse, dispatch loop ported";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DispatcherFlags{StaticStaticReported=1,
  UseRelativeContactBreakingThreshold=2,
  DisableContactpoolDynamicAllocation=4}
#[derive(Clone,Copy,Debug)]
pub struct ManifoldRecord{pub body0:i64,pub body1:i64,pub contact_count:usize}
#[derive(Clone,Copy,Debug)]
pub struct PairRecord{pub proxy0:i64,pub proxy1:i64,
  pub object0:i64,pub object1:i64,pub algorithm:Option<i64>}

#[derive(Clone,Copy,Debug)]
pub struct ObjectInfo{pub id:i64,pub is_static_or_kinematic:bool,
  pub is_active:bool,pub collision_flags:i32,pub proxy_type:i32}
pub const CF_NO_CONTACT_RESPONSE:i32=4;
pub struct BtCollisionDispatcherImpl{
  pub manifolds:Vec<Option<ManifoldRecord>>,
  pub dispatcher_flags:i32,
  pub create_funcs:Vec<Option<usize>>,pub max_proxy_types:usize,
  pub allocated_algorithms:Vec<bool>}
impl BtCollisionDispatcherImpl{
 pub fn new(max_proxy_types:usize)->Self{Self{
   manifolds:Vec::new(),dispatcher_flags:0,
   create_funcs:vec![None;max_proxy_types*max_proxy_types],
   max_proxy_types,allocated_algorithms:Vec::new()}}
 pub fn register_collision_create_func(&mut self,t0:i32,t1:i32,func:usize){
   let i=t0 as usize*self.max_proxy_types+t1 as usize;
   if i<self.create_funcs.len(){self.create_funcs[i]=Some(func);}}
 pub fn register_closest_points_create_func(&mut self,t0:i32,t1:i32,func:usize){
   self.register_collision_create_func(t0,t1,func);}
 pub fn get_new_manifold(&mut self,body0:i64,body1:i64)->usize{
   let rec=ManifoldRecord{body0,body1,contact_count:0};
   if let Some(i)=self.manifolds.iter().position(|m|m.is_none()){
     self.manifolds[i]=Some(rec);i}
   else{self.manifolds.push(Some(rec));self.manifolds.len()-1}}
 pub fn clear_manifold(&mut self,index:usize){
   if let Some(Some(m))=self.manifolds.get_mut(index){m.contact_count=0;}}
 pub fn release_manifold(&mut self,index:usize){
   if index<self.manifolds.len(){self.manifolds[index]=None;}}
 pub fn num_manifolds(&self)->usize{
   self.manifolds.iter().filter(|m|m.is_some()).count()}
 /// needsCollision: skip static-static (unless flag) and inactive pairs.
 pub fn needs_collision(&self,a:&ObjectInfo,b:&ObjectInfo)->bool{
   if !a.is_active&&!b.is_active{return false;}
   if a.is_static_or_kinematic&&b.is_static_or_kinematic
     &&self.dispatcher_flags&(DispatcherFlags::StaticStaticReported as i32)==0{
     return false;}
   true}
 pub fn needs_response(&self,a:&ObjectInfo,b:&ObjectInfo)->bool{
   (a.collision_flags&CF_NO_CONTACT_RESPONSE)==0
     &&(b.collision_flags&CF_NO_CONTACT_RESPONSE)==0
     &&!(a.is_static_or_kinematic&&b.is_static_or_kinematic)}
 pub fn find_algorithm(&self,a:&ObjectInfo,b:&ObjectInfo)->Option<usize>{
   let i=a.proxy_type as usize*self.max_proxy_types+b.proxy_type as usize;
   self.create_funcs.get(i).copied().flatten()}
 pub fn allocate_collision_algorithm(&mut self,_size:usize)->usize{
   if let Some(i)=self.allocated_algorithms.iter().position(|u|!u){
     self.allocated_algorithms[i]=true;i}
   else{self.allocated_algorithms.push(true);self.allocated_algorithms.len()-1}}
 pub fn free_collision_algorithm(&mut self,index:usize){
   if index<self.allocated_algorithms.len(){
     self.allocated_algorithms[index]=false;}}
 /// dispatchAllCollisionPairs + defaultNearCallback: for each pair that
 /// needs collision, ensure algorithm + manifold and count contacts via
 /// the supplied narrowphase closure.
 pub fn dispatch_all_collision_pairs<F:FnMut(&PairRecord)->usize>(
     &mut self,pairs:&mut [PairRecord],objects:&dyn Fn(i64)->ObjectInfo,
     narrowphase:&mut F){
   for pair in pairs.iter_mut(){
     let (a,b)=(objects(pair.object0),objects(pair.object1));
     if !self.needs_collision(&a,&b){continue;}
     if pair.algorithm.is_none(){
       if self.find_algorithm(&a,&b).is_some(){
         pair.algorithm=Some(self.allocate_collision_algorithm(0) as i64);}}
     let contacts=narrowphase(pair);
     if contacts>0{
       let m=self.get_new_manifold(pair.object0,pair.object1);
       if let Some(Some(rec))=&mut self.manifolds.get_mut(m){
         rec.contact_count=contacts;}}}}
}
#[cfg(test)]mod tests{use super::*;
 fn obj(id:i64,stat:bool)->ObjectInfo{ObjectInfo{id,
   is_static_or_kinematic:stat,is_active:true,collision_flags:0,proxy_type:1}}
 #[test]fn dispatch(){let mut d=BtCollisionDispatcherImpl::new(8);
   d.register_collision_create_func(1,1,0);
   assert!(!d.needs_collision(&obj(1,true),&obj(2,true)));
   assert!(d.needs_collision(&obj(1,true),&obj(2,false)));
   let mut pairs=vec![PairRecord{proxy0:0,proxy1:1,object0:1,object1:2,algorithm:None}];
   d.dispatch_all_collision_pairs(&mut pairs,
     &|id|obj(id,id==1),&mut|_|2);
   assert_eq!(d.num_manifolds(),1);
   assert!(pairs[0].algorithm.is_some());}}
