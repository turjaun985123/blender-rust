//! Rust port of Bullet LinearMath `btHashMap.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btHashMap.h";
pub const ORIGINAL_LINES: u32 = 470;
pub const STATUS: &str = "written-partial: btHashKeyPtr/btHashKey template specializations and custom allocator hooks unported; open-addressing map implemented";

use std::hash::{Hash,Hasher};
/// btHashString key.
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct BtHashString(pub String);
impl BtHashString{pub fn new(s:&str)->Self{Self(s.to_owned())}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct BtHashInt(pub i32);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct BtHashPtr(pub usize);
/// FNV-1a style mixing used for bucket selection (btHashMap's hash
/// family: integer/pointer/string specializations collapse to this).
pub fn hash_key<K:Hash>(key:&K)->u64{
 struct Fnv(u64);
 impl Hasher for Fnv{
  fn finish(&self)->u64{self.0}
  fn write(&mut self,bytes:&[u8]){for &b in bytes{
   self.0^=b as u64;self.0=self.0.wrapping_mul(0x100000001b3);}}
 }
 let mut h=Fnv(0xcbf29ce484222325);key.hash(&mut h);h.finish()}
/// Open-addressing hash map with linear probing and tombstones,
/// mirroring btHashMap insert/find/remove/grow semantics.
pub struct BtHashMap<K,V>{slots:Vec<Option<Option<(K,V)>>>,len:usize,tombstones:usize}
impl<K:Hash+Eq+Clone,V:Clone> BtHashMap<K,V>{
 pub fn new()->Self{Self::with_capacity(16)}
 pub fn with_capacity(cap:usize)->Self{
  let cap=cap.max(4).next_power_of_two();
  Self{slots:vec![None;cap],len:0,tombstones:0}}
 pub fn size(&self)->usize{self.len}
 pub fn is_empty(&self)->bool{self.len==0}
 fn probe(&self,key:&K)->(Option<usize>,usize){
  let mask=self.slots.len()-1;
  let mut i=(hash_key(key) as usize)&mask;
  let mut first_tomb=None;
  loop{match &self.slots[i]{
   None=>return (None,first_tomb.unwrap_or(i)),
   Some(None)=>{if first_tomb.is_none(){first_tomb=Some(i);}}
   Some(Some((k,_)))=>if k==key{return (Some(i),i);},
  }i=(i+1)&mask;}
 }
 pub fn find(&self,key:&K)->Option<&V>{
  self.probe(key).0.map(|i|&self.slots[i].as_ref().unwrap().as_ref().unwrap().1)}
 pub fn find_mut(&mut self,key:&K)->Option<&mut V>{
  match self.probe(key).0{Some(i)=>Some(&mut self.slots[i].as_mut().unwrap().as_mut().unwrap().1),None=>None}}
 pub fn insert(&mut self,key:K,value:V)->Option<V>{
  if (self.len+self.tombstones+1)*10>self.slots.len()*7{self.grow();}
  let(found,slot)=self.probe(&key);
  if let Some(i)=found{
   return Some(std::mem::replace(&mut self.slots[i].as_mut().unwrap().as_mut().unwrap().1,value));}
  if matches!(self.slots[slot],Some(None)){self.tombstones-=1;}
  self.slots[slot]=Some(Some((key,value)));self.len+=1;None
 }
 pub fn remove(&mut self,key:&K)->Option<V>{
  let i=self.probe(key).0?;
  let old=self.slots[i].take().unwrap(); // leaves None... restore tombstone:
  self.slots[i]=Some(None);self.len-=1;self.tombstones+=1;
  old.map(|(_,v)|v)
 }
 fn grow(&mut self){
  let old=std::mem::replace(&mut self.slots,vec![None;self.slots.len()*2]);
  self.len=0;self.tombstones=0;
  for slot in old.into_iter().flatten().flatten(){self.insert(slot.0,slot.1);}
 }
 pub fn clear(&mut self){for s in &mut self.slots{*s=None;}self.len=0;self.tombstones=0;}
 pub fn iter(&self)->impl Iterator<Item=(&K,&V)>{
  self.slots.iter().flatten().flatten().map(|(k,v)|(k,v))}
 pub fn keys(&self)->Vec<K>{self.iter().map(|(k,_)|k.clone()).collect()}
}
impl<K:Hash+Eq+Clone,V:Clone> Default for BtHashMap<K,V>{fn default()->Self{Self::new()}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn insert_find_remove_grow(){
  let mut m:BtHashMap<BtHashInt,i32>=BtHashMap::new();
  for i in 0..500{m.insert(BtHashInt(i),i*2);}
  assert_eq!(m.size(),500);
  assert_eq!(m.find(&BtHashInt(42)),Some(&84));
  assert_eq!(m.insert(BtHashInt(42),1),Some(84));
  assert_eq!(m.remove(&BtHashInt(42)),Some(1));
  assert_eq!(m.find(&BtHashInt(42)),None);
  m.insert(BtHashInt(42),7);assert_eq!(m.find(&BtHashInt(42)),Some(&7));
  let mut s:BtHashMap<BtHashString,i32>=BtHashMap::new();
  s.insert(BtHashString::new("cube"),3);
  assert_eq!(s.find(&BtHashString::new("cube")),Some(&3));}}
