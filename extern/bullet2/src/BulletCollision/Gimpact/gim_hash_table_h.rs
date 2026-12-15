//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/gim_hash_table.h` (Blender upstream 7d892b4e).
//! License: GIMPACT tri-license LGPL/zlib/BSD (Francisco Leon Najera, 2006). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_hash_table.h";
pub const ORIGINAL_LINES: u32 = 857;
pub const STATUS: &str = "written-partial: macro-generated node comparators and pool-allocator backing not ported; hash table semantics ported";
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash,Hasher};
/// gim_next_prime: smallest prime >= n (table sizing).
pub fn gim_next_prime(n:usize)->usize{
 fn is_prime(x:usize)->bool{if x<2{return false;}
  let mut d=2;while d*d<=x{if x%d==0{return false;}d+=1;}true}
 let mut x=n.max(2);while !is_prime(x){x+=1;}x}
/// GIM_HASH_TABLE_NODE.
#[derive(Clone,Debug,PartialEq)]
pub struct GimHashTableNode<K,V>{pub key:K,pub value:V,pub hash:u64}
/// gim_hash_table: open-addressing (linear probe) hash table with
/// prime-sized buckets and tombstone deletion.
#[derive(Clone,Debug,PartialEq)]
pub struct GimHashTable<K,V>{slots:Vec<Option<Option<GimHashTableNode<K,V>>>>,
 size:usize,tombstones:usize}
impl<K:Hash+Eq+Clone,V:Clone> GimHashTable<K,V>{
 pub fn new(capacity:usize)->Self{let cap=gim_next_prime(capacity.max(7));
  Self{slots:vec![None;cap],size:0,tombstones:0}}
 fn hash_of(key:&K)->u64{let mut h=DefaultHasher::new();
  key.hash(&mut h);h.finish()}
 pub fn size(&self)->usize{self.size}
 pub fn capacity(&self)->usize{self.slots.len()}
 pub fn is_empty(&self)->bool{self.size==0}
 fn find_slot(&self,key:&K)->Option<usize>{
  let cap=self.slots.len();let start=(Self::hash_of(key) as usize)%cap;
  for i in 0..cap{let idx=(start+i)%cap;
   match &self.slots[idx]{None=>return None,
    Some(None)=>continue,
    Some(Some(node))=>if &node.key==key{return Some(idx);}}}
  None}
 pub fn get(&self,key:&K)->Option<&V>{
  self.find_slot(key).and_then(|i|match &self.slots[i]{
   Some(Some(n))=>Some(&n.value),_=>None})}
 pub fn contains_key(&self,key:&K)->bool{self.find_slot(key).is_some()}
 pub fn insert(&mut self,key:K,value:V)->Option<V>{
  if (self.size+self.tombstones+1)*10>self.slots.len()*7{self.rehash();}
  if let Some(idx)=self.find_slot(&key){
   if let Some(Some(node))=&mut self.slots[idx]{
    return Some(std::mem::replace(&mut node.value,value));}}
  let hash=Self::hash_of(&key);let cap=self.slots.len();
  let start=(hash as usize)%cap;
  for i in 0..cap{let idx=(start+i)%cap;
   match &self.slots[idx]{None|Some(None)=>{
     if matches!(self.slots[idx],Some(None)){self.tombstones-=1;}
     self.slots[idx]=Some(Some(GimHashTableNode{key,value,hash}));
     self.size+=1;return None;}
    _=>continue}}
  None}
 pub fn remove(&mut self,key:&K)->Option<V>{
  let idx=self.find_slot(key)?;
  let old=std::mem::replace(&mut self.slots[idx],Some(None));
  self.size-=1;self.tombstones+=1;
  match old{Some(Some(n))=>Some(n.value),_=>None}}
 fn rehash(&mut self){let entries:Vec<(K,V)>=self.slots.iter()
   .filter_map(|s|match s{Some(Some(n))=>Some((n.key.clone(),n.value.clone())),
    _=>None}).collect();
  let cap=gim_next_prime(self.slots.len()*2+1);
  self.slots=vec![None;cap];self.size=0;self.tombstones=0;
  for (k,v) in entries{self.insert(k,v);}}
 pub fn clear(&mut self){for s in &mut self.slots{*s=None;}
  self.size=0;self.tombstones=0;}
 pub fn keys(&self)->Vec<K>{self.slots.iter().filter_map(|s|match s{
  Some(Some(n))=>Some(n.key.clone()),_=>None}).collect()}}
/// gim_sort_hash_node_array: sort nodes by hash.
pub fn gim_sort_hash_node_array<K,V>(nodes:&mut [GimHashTableNode<K,V>]){
 nodes.sort_by_key(|n|n.hash);}
#[cfg(test)]mod tests{use super::*;
 #[test]fn table(){let mut t=GimHashTable::new(4);
  for i in 0..50{t.insert(i,i*2);}
  assert_eq!(t.size(),50);assert_eq!(t.get(&25),Some(&50));
  assert_eq!(t.remove(&25),Some(50));assert_eq!(t.get(&25),None);
  assert_eq!(gim_next_prime(10),11);}}
