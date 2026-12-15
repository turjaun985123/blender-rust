//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btOverlappingPairCache.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btOverlappingPairCache.cpp";
pub const ORIGINAL_LINES: u32 = 611;
pub const STATUS: &str = "written-partial: CleanPairCallback/RemovePairCallback dispatcher manifold release and ghost callback plumbing reduced to algorithm-slot clearing; hashed+sorted cache bodies ported";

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

// Implementation bodies for the pair caches declared in the header port;
// kept independent here (integration merges the two modules).
pub struct CleanPairCallback{pub cleaned:usize}
impl BtOverlapCallback for CleanPairCallback{
 fn process_overlap(&mut self,pair:&mut BtBroadphasePair)->bool{
   pair.algorithm=None;self.cleaned+=1;true}}
pub struct RemovePairCallback{pub proxy:i64,pub removed:usize}
impl BtOverlapCallback for RemovePairCallback{
 fn process_overlap(&mut self,pair:&mut BtBroadphasePair)->bool{
   if pair.contains(self.proxy){pair.algorithm=None;self.removed+=1;}true}}
#[derive(Clone,Copy)]pub struct MyPairIndex{pub index:usize,pub key:(i64,i64)}
pub fn my_pair_index_sort_predicate(a:&MyPairIndex,b:&MyPairIndex)->std::cmp::Ordering{a.key.cmp(&b.key)}
/// Hashed cache implementation (growTables/internalAddPair/findPair/...).
#[derive(Default)]
pub struct BtHashedOverlappingPairCacheImpl{
  pub pairs:Vec<BtBroadphasePair>,hash_table:Vec<i32>,next:Vec<i32>}
impl BtHashedOverlappingPairCacheImpl{
 pub fn new()->Self{Self{pairs:Vec::new(),hash_table:vec![-1;64],next:Vec::new()}}
 fn hash(a:i64,b:i64)->usize{let (x,y)=if a<=b{(a,b)}else{(b,a)};
   (x.wrapping_mul(0x9e3779b1)^y.wrapping_mul(0x85ebca6b)) as usize}
 pub fn grow_tables(&mut self){
   let size=(self.hash_table.len()*2).max(64);
   self.hash_table=vec![-1;size];self.next=vec![-1;self.pairs.len()];
   for i in 0..self.pairs.len(){let p=self.pairs[i];
     let h=Self::hash(p.proxy0,p.proxy1)%size;
     self.next[i]=self.hash_table[h];self.hash_table[h]=i as i32;}}
 pub fn find_pair(&self,a:i64,b:i64)->Option<usize>{
   let h=Self::hash(a,b)%self.hash_table.len();let mut i=self.hash_table[h];
   while i>=0{let p=&self.pairs[i as usize];
     if p.key()==(a.min(b),a.max(b)){return Some(i as usize);}
     i=self.next[i as usize];}None}
 pub fn internal_add_pair(&mut self,pair:BtBroadphasePair)->usize{
   if self.pairs.len()*2>self.hash_table.len(){self.grow_tables();}
   let idx=self.pairs.len();
   let h=Self::hash(pair.proxy0,pair.proxy1)%self.hash_table.len();
   self.pairs.push(pair);self.next.push(self.hash_table[h]);
   self.hash_table[h]=idx as i32;idx}
 pub fn add_overlapping_pair(&mut self,pair:BtBroadphasePair)->Option<usize>{
   if !pair.needs_broadphase_collision(){return None;}
   if let Some(i)=self.find_pair(pair.proxy0,pair.proxy1){return Some(i);}
   Some(self.internal_add_pair(pair))}
 pub fn clean_overlapping_pair(&mut self,index:usize){self.pairs[index].algorithm=None;}
 pub fn remove_overlapping_pair(&mut self,a:i64,b:i64)->bool{
   match self.find_pair(a,b){Some(i)=>{self.pairs.swap_remove(i);self.grow_tables();true}None=>false}}
 pub fn clean_proxy_from_pairs(&mut self,proxy:i64){
   self.pairs.retain(|p|!p.contains(proxy));self.grow_tables();}
 pub fn remove_overlapping_pairs_containing_proxy(&mut self,proxy:i64){
   self.clean_proxy_from_pairs(proxy);}
 pub fn process_all_overlapping_pairs(&mut self,cb:&mut dyn BtOverlapCallback){
   for p in self.pairs.iter_mut(){cb.process_overlap(p);}}
 pub fn sort_overlapping_pairs(&mut self){
   let mut idx:Vec<MyPairIndex>=self.pairs.iter().enumerate()
     .map(|(i,p)|MyPairIndex{index:i,key:p.key()}).collect();
   idx.sort_by(my_pair_index_sort_predicate);
   self.pairs=idx.iter().map(|m|self.pairs[m.index]).collect();
   self.grow_tables();}
}
/// Sorted cache implementation with deferred removal flag.
#[derive(Default)]
pub struct BtSortedOverlappingPairCacheImpl{
  pub pairs:Vec<BtBroadphasePair>,pub has_deferred_removal:bool}
impl BtSortedOverlappingPairCacheImpl{
 pub fn new()->Self{Self::default()}
 pub fn add_overlapping_pair(&mut self,pair:BtBroadphasePair)->Option<usize>{
   if !pair.needs_broadphase_collision(){return None;}
   match self.pairs.binary_search_by_key(&pair.key(),|p|p.key()){
     Ok(i)=>Some(i),Err(i)=>{self.pairs.insert(i,pair);Some(i)}}}
 pub fn remove_overlapping_pair(&mut self,a:i64,b:i64)->bool{
   let key=(a.min(b),a.max(b));
   match self.pairs.binary_search_by_key(&key,|p|p.key()){
     Ok(i)=>{self.pairs.remove(i);true}Err(_)=>false}}
 pub fn process_all_overlapping_pairs(&mut self,cb:&mut dyn BtOverlapCallback){
   for p in self.pairs.iter_mut(){cb.process_overlap(p);}}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn impl_cache(){let mut c=BtHashedOverlappingPairCacheImpl::new();
   for i in 0..200{c.add_overlapping_pair(BtBroadphasePair::new(i,i+1000));}
   assert_eq!(c.pairs.len(),200);assert!(c.find_pair(57,1057).is_some());
   c.sort_overlapping_pairs();assert_eq!(c.pairs[0].key(),(0,1000));
   c.remove_overlapping_pairs_containing_proxy(57);assert_eq!(c.pairs.len(),199);}}
