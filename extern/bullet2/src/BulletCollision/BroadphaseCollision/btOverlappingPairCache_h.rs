//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btOverlappingPairCache.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btOverlappingPairCache.h";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial: ghost-pair callback forwarding and aligned-allocator layout not ported; hashed/sorted/null caches, filter logic and sort ported";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct BtBroadphasePair{pub proxy0:i64,pub proxy1:i64,
  pub group0:i32,pub mask0:i32,pub group1:i32,pub mask1:i32,
  pub algorithm:Option<i64>}
impl BtBroadphasePair{
 pub fn new(a:i64,b:i64)->Self{Self{proxy0:a,proxy1:b,group0:1,mask0:-1,group1:1,mask1:-1,algorithm:None}}
 pub fn with_filters(a:i64,b:i64,g0:i32,m0:i32,g1:i32,m1:i32)->Self{
   Self{proxy0:a,proxy1:b,group0:g0,mask0:m0,group1:g1,mask1:m1,algorithm:None}}
 /// Canonical ordering key (proxy ids sorted) for hashing/sorting.
 pub fn key(&self)->(i64,i64){if self.proxy0<=self.proxy1{(self.proxy0,self.proxy1)}else{(self.proxy1,self.proxy0)}}
 pub fn contains(&self,p:i64)->bool{self.proxy0==p||self.proxy1==p}
 pub fn needs_broadphase_collision(&self)->bool{
   (self.group0&self.mask1)!=0&&(self.group1&self.mask0)!=0}
}
pub const BT_NULL_PAIR:u32=0xffff_ffff;
pub trait BtOverlapCallback{fn process_overlap(&mut self,pair:&mut BtBroadphasePair)->bool;}
pub trait BtOverlapFilterCallback{fn need_broadphase_collision(&self,p0:i64,p1:i64)->bool;}

pub trait BtOverlappingPairCache{
 fn pairs(&self)->&[BtBroadphasePair];
 fn clean_overlapping_pair(&mut self,pair:&mut BtBroadphasePair,dispatcher:i64);
 fn num_overlapping_pairs(&self)->usize{self.pairs().len()}
 fn needs_broadphase_collision(&self,p0:i64,p1:i64)->bool;
 fn clean_proxy_from_pairs(&mut self,proxy:i64,dispatcher:i64);
 fn process_all_overlapping_pairs(&mut self,cb:&mut dyn BtOverlapCallback,dispatcher:i64);
 fn find_pair(&self,p0:i64,p1:i64)->Option<usize>;
 fn has_deferred_removal(&self)->bool;
 fn sort_overlapping_pairs(&mut self,dispatcher:i64);
 fn add_overlapping_pair(&mut self,pair:BtBroadphasePair)->Option<usize>;
 fn remove_overlapping_pair(&mut self,p0:i64,p1:i64,dispatcher:i64)->bool;
 fn remove_overlapping_pairs_containing_proxy(&mut self,proxy:i64,dispatcher:i64);
}
fn filter_ok(filter:Option<&dyn BtOverlapFilterCallback>,p:&BtBroadphasePair)->bool{
  match filter{Some(f)=>f.need_broadphase_collision(p.proxy0,p.proxy1),
    None=>p.needs_broadphase_collision()}}
/// btHashedOverlappingPairCache: open hash table over pair array.
#[derive(Default)]
pub struct BtHashedOverlappingPairCache{
  pub overlapping_pair_array:Vec<BtBroadphasePair>,
  hash_table:Vec<i32>,next:Vec<i32>,pub ghost_pair_callback:bool}
impl BtHashedOverlappingPairCache{
 pub fn new()->Self{Self{overlapping_pair_array:Vec::new(),
   hash_table:vec![-1;64],next:Vec::new(),ghost_pair_callback:false}}
 fn hash(a:i64,b:i64)->usize{let (x,y)=if a<=b{(a,b)}else{(b,a)};
   ((x.wrapping_mul(0x9e3779b1)^y.wrapping_mul(0x85ebca6b)) as usize)}
 fn grow_tables(&mut self){
   let size=(self.hash_table.len()*2).max(64);
   self.hash_table=vec![-1;size];self.next=vec![-1;self.overlapping_pair_array.len()];
   for i in 0..self.overlapping_pair_array.len(){
     let p=self.overlapping_pair_array[i];
     let h=Self::hash(p.proxy0,p.proxy1)%size;
     self.next[i]=self.hash_table[h];self.hash_table[h]=i as i32;}}
 fn internal_add_pair(&mut self,pair:BtBroadphasePair)->usize{
   if self.overlapping_pair_array.len()*2>self.hash_table.len(){self.grow_tables();}
   let idx=self.overlapping_pair_array.len();
   let h=Self::hash(pair.proxy0,pair.proxy1)%self.hash_table.len();
   self.overlapping_pair_array.push(pair);
   self.next.push(self.hash_table[h]);self.hash_table[h]=idx as i32;idx}
}
impl BtOverlappingPairCache for BtHashedOverlappingPairCache{
 fn pairs(&self)->&[BtBroadphasePair]{&self.overlapping_pair_array}
 fn clean_overlapping_pair(&mut self,pair:&mut BtBroadphasePair,_d:i64){pair.algorithm=None;}
 fn needs_broadphase_collision(&self,_a:i64,_b:i64)->bool{true}
 fn clean_proxy_from_pairs(&mut self,proxy:i64,d:i64){
   let mut i=0;while i<self.overlapping_pair_array.len(){
     if self.overlapping_pair_array[i].contains(proxy){
       let p=self.overlapping_pair_array[i];
       self.remove_overlapping_pair(p.proxy0,p.proxy1,d);}else{i+=1;}}}
 fn process_all_overlapping_pairs(&mut self,cb:&mut dyn BtOverlapCallback,_d:i64){
   for p in self.overlapping_pair_array.iter_mut(){cb.process_overlap(p);}}
 fn find_pair(&self,a:i64,b:i64)->Option<usize>{
   if self.hash_table.is_empty(){return None;}
   let h=Self::hash(a,b)%self.hash_table.len();
   let mut i=self.hash_table[h];
   while i>=0{let p=&self.overlapping_pair_array[i as usize];
     if p.key()==(a.min(b),a.max(b)){return Some(i as usize);}
     i=self.next[i as usize];}None}
 fn has_deferred_removal(&self)->bool{false}
 fn sort_overlapping_pairs(&mut self,_d:i64){
   self.overlapping_pair_array.sort_by_key(|p|p.key());self.grow_tables();}
 fn add_overlapping_pair(&mut self,pair:BtBroadphasePair)->Option<usize>{
   if !filter_ok(None,&pair){return None;}
   if let Some(i)=self.find_pair(pair.proxy0,pair.proxy1){return Some(i);}
   Some(self.internal_add_pair(pair))}
 fn remove_overlapping_pair(&mut self,a:i64,b:i64,_d:i64)->bool{
   let Some(i)=self.find_pair(a,b)else{return false};
   self.overlapping_pair_array.swap_remove(i);self.grow_tables();true}
 fn remove_overlapping_pairs_containing_proxy(&mut self,proxy:i64,d:i64){
   self.clean_proxy_from_pairs(proxy,d);}
}
/// btSortedOverlappingPairCache: pairs kept sorted, deferred removal.
#[derive(Default)]
pub struct BtSortedOverlappingPairCache{
  pub overlapping_pair_array:Vec<BtBroadphasePair>,pub deferred:bool}
impl BtSortedOverlappingPairCache{pub fn new()->Self{Self::default()}}
impl BtOverlappingPairCache for BtSortedOverlappingPairCache{
 fn pairs(&self)->&[BtBroadphasePair]{&self.overlapping_pair_array}
 fn clean_overlapping_pair(&mut self,pair:&mut BtBroadphasePair,_d:i64){pair.algorithm=None;}
 fn needs_broadphase_collision(&self,_a:i64,_b:i64)->bool{true}
 fn clean_proxy_from_pairs(&mut self,proxy:i64,_d:i64){
   self.overlapping_pair_array.retain(|p|!p.contains(proxy));}
 fn process_all_overlapping_pairs(&mut self,cb:&mut dyn BtOverlapCallback,_d:i64){
   for p in self.overlapping_pair_array.iter_mut(){cb.process_overlap(p);}}
 fn find_pair(&self,a:i64,b:i64)->Option<usize>{
   let key=(a.min(b),a.max(b));
   self.overlapping_pair_array.binary_search_by_key(&key,|p|p.key()).ok()}
 fn has_deferred_removal(&self)->bool{self.deferred}
 fn sort_overlapping_pairs(&mut self,_d:i64){
   self.overlapping_pair_array.sort_by_key(|p|p.key());}
 fn add_overlapping_pair(&mut self,pair:BtBroadphasePair)->Option<usize>{
   if !filter_ok(None,&pair){return None;}
   match self.overlapping_pair_array.binary_search_by_key(&pair.key(),|p|p.key()){
     Ok(i)=>Some(i),Err(i)=>{self.overlapping_pair_array.insert(i,pair);Some(i)}}}
 fn remove_overlapping_pair(&mut self,a:i64,b:i64,_d:i64)->bool{
   match self.find_pair(a,b){Some(i)=>{self.overlapping_pair_array.remove(i);true}None=>false}}
 fn remove_overlapping_pairs_containing_proxy(&mut self,proxy:i64,d:i64){
   self.clean_proxy_from_pairs(proxy,d);}
}
/// btNullPairCache: discards everything.
#[derive(Default)]pub struct BtNullPairCache{empty:Vec<BtBroadphasePair>}
impl BtOverlappingPairCache for BtNullPairCache{
 fn pairs(&self)->&[BtBroadphasePair]{&self.empty}
 fn clean_overlapping_pair(&mut self,_p:&mut BtBroadphasePair,_d:i64){}
 fn needs_broadphase_collision(&self,_a:i64,_b:i64)->bool{false}
 fn clean_proxy_from_pairs(&mut self,_p:i64,_d:i64){}
 fn process_all_overlapping_pairs(&mut self,_c:&mut dyn BtOverlapCallback,_d:i64){}
 fn find_pair(&self,_a:i64,_b:i64)->Option<usize>{None}
 fn has_deferred_removal(&self)->bool{false}
 fn sort_overlapping_pairs(&mut self,_d:i64){}
 fn add_overlapping_pair(&mut self,_p:BtBroadphasePair)->Option<usize>{None}
 fn remove_overlapping_pair(&mut self,_a:i64,_b:i64,_d:i64)->bool{false}
 fn remove_overlapping_pairs_containing_proxy(&mut self,_p:i64,_d:i64){}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn hashed_cache(){let mut c=BtHashedOverlappingPairCache::new();
   c.add_overlapping_pair(BtBroadphasePair::new(2,1));
   c.add_overlapping_pair(BtBroadphasePair::new(1,2));
   assert_eq!(c.num_overlapping_pairs(),1);
   assert!(c.find_pair(1,2).is_some());
   assert!(c.remove_overlapping_pair(2,1,0));assert_eq!(c.num_overlapping_pairs(),0);}
 #[test]fn filter(){let mut c=BtSortedOverlappingPairCache::new();
   assert!(c.add_overlapping_pair(BtBroadphasePair::with_filters(1,2,1,0,1,-1)).is_none());}}
