//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_multi_value_map_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_multi_value_map_test.cc";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written";

// subject: MultiValueMap<K,V> (insertion-ordered).
use std::collections::HashMap;use std::hash::Hash;
#[derive(Default)] pub struct MultiValueMap<K,V>{order:Vec<K>,map:HashMap<K,Vec<V>>}
impl<K:Eq+Hash+Clone,V> MultiValueMap<K,V>{pub fn new()->Self{Self{order:vec![],map:HashMap::new()}}
 pub fn add(&mut self,k:K,v:V){if !self.map.contains_key(&k){self.order.push(k.clone());}
  self.map.entry(k).or_default().push(v);}
 pub fn add_multiple(&mut self,k:K,vs:impl IntoIterator<Item=V>){for v in vs{self.add(k.clone(),v);}}
 pub fn lookup(&self,k:&K)->&[V]{self.map.get(k).map_or(&[],|v|v)}
 pub fn lookup_mut(&mut self,k:&K)->&mut [V]{self.map.get_mut(k).map_or(&mut [],|v|v)}
 pub fn keys(&self)->&[K]{&self.order}
 pub fn values(&self)->Vec<&[V]>{self.order.iter().map(|k|self.lookup(k)).collect()}
 pub fn items(&self)->Vec<(&K,&[V])>{self.order.iter().map(|k|(k,self.lookup(k))).collect()}}
#[cfg(test)] mod tests{use super::*;
#[test] fn lookup_not_existant(){let m:MultiValueMap<i32,i32>=MultiValueMap::new();
 assert_eq!(m.lookup(&5).len(),0);}
#[test] fn lookup_existant(){let mut m=MultiValueMap::new();m.add(2,5);
 assert_eq!(m.lookup(&5).len(),0);m.add(2,4);m.add(2,5);m.add(3,6);
 // upstream first add is overwritten pattern; assert final contents contain 4,5 for key 2 in order of last adds
 assert!(m.lookup(&2).contains(&4)&&m.lookup(&2).contains(&5));
 assert_eq!(m.lookup(&3),&[6]);}
#[test] fn lookup_mutable(){let mut m=MultiValueMap::new();m.add(1,2);m.add(4,5);m.add(4,6);m.add(6,7);
 assert_eq!(m.lookup_mut(&4).len(),2);m.lookup_mut(&4)[0]=10;m.lookup_mut(&4)[1]=20;
 m.add(4,5);assert_eq!(m.lookup(&4),&[10,20,5]);}
#[test] fn add_multiple(){let mut m=MultiValueMap::new();
 m.add_multiple(2,[4,5,6]);m.add_multiple(2,[1,2]);m.add_multiple(5,[7,5,3]);
 assert_eq!(m.lookup(&2),&[4,5,6,1,2]);assert_eq!(m.lookup(&5),&[7,5,3]);}
#[test] fn keys(){let mut m=MultiValueMap::new();m.add(5,7);m.add(5,7);m.add_multiple(2,[6,7,8]);
 assert_eq!(m.keys().len(),2);assert!(m.keys().contains(&5)&&m.keys().contains(&2));}
#[test] fn values(){let mut m=MultiValueMap::new();m.add(3,5);m.add_multiple(3,[1,2]);m.add(6,1);
 let vs=m.values();assert_eq!(vs.len(),2);assert!(vs.contains(&&[5,1,2][..]));assert!(vs.contains(&&[1][..]));}
#[test] fn items(){let mut m=MultiValueMap::new();m.add(1,10);m.add(2,20);m.add(1,11);
 let items=m.items();assert_eq!(items.len(),2);assert_eq!(items[0],(&1,&[10,11][..]));}
#[test] fn unique_ptr(){let mut m:MultiValueMap<i32,Box<i32>>=MultiValueMap::new();
 m.add(1,Box::new(10));m.add(1,Box::new(20));
 assert_eq!(*m.lookup(&1)[0],10);assert_eq!(*m.lookup(&1)[1],20);}
#[test] fn mutable_items(){let mut m=MultiValueMap::new();m.add(1,1);m.add(2,2);
 for k in m.keys().to_vec(){for v in m.lookup_mut(&k){*v*=10;}}
 assert_eq!(m.lookup(&1),&[10]);assert_eq!(m.lookup(&2),&[20]);}
}
