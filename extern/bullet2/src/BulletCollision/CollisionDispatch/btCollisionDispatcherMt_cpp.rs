//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcherMt.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcherMt.cpp";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial: btIParallelForBody task scheduler integration not ported (sequential grain batches); batched manifold allocation/release and dispatch ported";

#[derive(Clone,Copy,Debug)]
pub struct ManifoldRecord{pub body0:i64,pub body1:i64,pub contact_count:usize}
#[derive(Clone,Copy,Debug)]
pub struct PairRecord{pub object0:i64,pub object1:i64,pub algorithm:Option<i64>}
/// CollisionDispatcherUpdater analogue: processes one grain of pairs.
pub struct CollisionDispatcherUpdater{pub processed:usize}
impl CollisionDispatcherUpdater{
 pub fn process<F:FnMut(&PairRecord)->usize>(&mut self,
     pairs:&[PairRecord],narrowphase:&mut F)->Vec<ManifoldRecord>{
   let mut out=Vec::new();
   for p in pairs{let contacts=narrowphase(p);self.processed+=1;
     if contacts>0{out.push(ManifoldRecord{
       body0:p.object0,body1:p.object1,contact_count:contacts});}}
   out}}
pub struct BtCollisionDispatcherMtImpl{
  pub manifolds:Vec<Option<ManifoldRecord>>,
  pub batch_manifolds:Vec<Vec<usize>>,
  pub batch_updating:bool,pub grain_size:usize}
impl BtCollisionDispatcherMtImpl{
 pub fn new(grain_size:usize)->Self{Self{
   manifolds:Vec::new(),batch_manifolds:Vec::new(),
   batch_updating:false,grain_size:grain_size.max(1)}}
 pub fn get_new_manifold(&mut self,body0:i64,body1:i64)->usize{
   let rec=ManifoldRecord{body0,body1,contact_count:0};
   if let Some(i)=self.manifolds.iter().position(|m|m.is_none()){
     self.manifolds[i]=Some(rec);i}
   else{self.manifolds.push(Some(rec));self.manifolds.len()-1}}
 pub fn release_manifold(&mut self,index:usize){
   if index<self.manifolds.len(){self.manifolds[index]=None;}}
 /// dispatchAllCollisionPairs: split into grain-sized batches, run the
 /// updater per batch (parallel in original), merge batch manifolds.
 pub fn dispatch_all_collision_pairs<F:FnMut(&PairRecord)->usize>(
     &mut self,pairs:&[PairRecord],narrowphase:&mut F){
   self.batch_updating=true;
   self.batch_manifolds.clear();
   for chunk in pairs.chunks(self.grain_size){
     let mut updater=CollisionDispatcherUpdater{processed:0};
     let records=updater.process(chunk,narrowphase);
     let mut batch=Vec::new();
     for rec in records{
       let idx=self.get_new_manifold(rec.body0,rec.body1);
       if let Some(Some(m))=&mut self.manifolds.get_mut(idx){
         m.contact_count=rec.contact_count;}
       batch.push(idx);}
     self.batch_manifolds.push(batch);}
   self.batch_updating=false;}
 pub fn num_manifolds(&self)->usize{
   self.manifolds.iter().filter(|m|m.is_some()).count()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn batched_dispatch(){let mut d=BtCollisionDispatcherMtImpl::new(2);
   let pairs:Vec<PairRecord>=(0..5).map(|i|PairRecord{
     object0:i,object1:i+10,algorithm:None}).collect();
   d.dispatch_all_collision_pairs(&pairs,&mut|_|1);
   assert_eq!(d.batch_manifolds.len(),3);
   assert_eq!(d.num_manifolds(),5);}}
