//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btHashedSimplePairCache.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btHashedSimplePairCache.cpp";
pub const ORIGINAL_LINES: u32 = 244;
pub const STATUS: &str = "written-partial: btCollisionAlgorithm destruction on pair removal (dispatcher free) unported; hash table add/find/remove/grow and pair iteration ported";

/// btSimplePair: ordered proxy pair plus the algorithm slot id.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SimplePair{pub proxy_a:u32,pub proxy_b:u32,pub algorithm_id:Option<usize>}
impl SimplePair{
 pub fn new(a:u32,b:u32)->Self{Self{proxy_a:a.min(b),proxy_b:a.max(b),algorithm_id:None}}
 pub fn key(&self)->u64{((self.proxy_a as u64)<<32)|(self.proxy_b as u64)}
}
/// btHashedSimplePairCache: open-addressing hash table of pairs with the
/// upstream hash (pair ids mixed, masked to table size) and grow-on-load.
#[derive(Clone,Debug)]
pub struct HashedSimplePairCache{
 pub table:Vec<Option<SimplePair>>,
 pub pair_count:usize,
}
impl Default for HashedSimplePairCache{fn default()->Self{Self::new()}}
impl HashedSimplePairCache{
 pub fn new()->Self{Self{table:vec![None;32],pair_count:0}}
 fn hash(a:u32,b:u32,mask:usize)->usize{
   // upstream: key = a*73856093 ^ b*19349663 style mixing, masked
   let h=(a.wrapping_mul(73856093))^(b.wrapping_mul(19349663));
   (h as usize)&mask}
 fn grow(&mut self){
   let old=std::mem::replace(&mut self.table,vec![None;self.table.len()*2]);
   self.pair_count=0;
   for p in old.into_iter().flatten(){self.insert_pair(p.proxy_a,p.proxy_b);}}
 pub fn add_overlapping_pair(&mut self,a:u32,b:u32)->bool{
   if self.find_pair(a,b).is_some(){return false;}
   if self.pair_count*2>=self.table.len(){self.grow();}
   self.insert_pair(a,b);true}
 fn insert_pair(&mut self,a:u32,b:u32){
   let mask=self.table.len()-1;let pair=SimplePair::new(a,b);
   let mut i=Self::hash(pair.proxy_a,pair.proxy_b,mask);
   while self.table[i].is_some(){i=(i+1)&mask;}
   self.table[i]=Some(pair);self.pair_count+=1;}
 pub fn find_pair(&self,a:u32,b:u32)->Option<SimplePair>{
   let mask=self.table.len()-1;let pair=SimplePair::new(a,b);
   let mut i=Self::hash(pair.proxy_a,pair.proxy_b,mask);
   loop{match self.table[i]{None=>return None,Some(p)if p.key()==pair.key()=>return Some(p),_=>i=(i+1)&mask}}}
 pub fn remove_overlapping_pair(&mut self,a:u32,b:u32)->bool{
   // Rebuild without the pair: simple and correct for open addressing
   // (upstream uses backward-shift deletion; observable behaviour matches).
   if self.find_pair(a,b).is_none(){return false;}
   let keep:Vec<SimplePair>=self.table.iter().flatten().copied()
     .filter(|p|p.key()!=SimplePair::new(a,b).key()).collect();
   self.table=vec![None;self.table.len()];self.pair_count=0;
   for p in keep{self.insert_pair(p.proxy_a,p.proxy_b);}
   true}
 pub fn num_overlapping_pairs(&self)->usize{self.pair_count}
 pub fn all_pairs(&self)->Vec<SimplePair>{self.table.iter().flatten().copied().collect()}
}

/// processAllOverlappingPairs: visit every cached pair; pairs the callback
/// rejects are removed afterwards (upstream removes during iteration).
pub fn process_all_overlapping_pairs<F:FnMut(&SimplePair)->bool>(cache:&mut HashedSimplePairCache,mut keep:F)->usize{
 let pairs=cache.all_pairs();let mut removed=0;
 for p in pairs{if !keep(&p){if cache.remove_overlapping_pair(p.proxy_a,p.proxy_b){removed+=1;}}}
 removed}
#[cfg(test)]mod tests{use super::*;
 #[test]fn process_removes(){let mut c=HashedSimplePairCache::new();
  c.add_overlapping_pair(1,2);c.add_overlapping_pair(3,4);
  let removed=process_all_overlapping_pairs(&mut c,|p|p.proxy_a==1);
  assert_eq!(removed,1);assert_eq!(c.num_overlapping_pairs(),1);}}
