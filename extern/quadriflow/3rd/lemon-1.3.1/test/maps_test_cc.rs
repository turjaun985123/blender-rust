//! LEMON map types: ConstMap, IdentityMap, RangeMap, SparseMap, Compose/Combine/Fork and arithmetic maps.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/maps_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/maps_test.cc";
pub const ORIGINAL_LINES: u32 = 1022;
pub const STATUS: &str = "written-partial: LEMON concept-check instantiations and graph map adaptors over every graph class omitted; the map algebra (const/identity/range/sparse/compose/combine/fork/arithmetic/bool) ported";
use std::collections::BTreeMap;
use std::marker::PhantomData;
pub trait ReadMap<K>{type Value;fn get(&self,k:&K)->Self::Value;}
pub struct ConstMap<K,V>{value:V,_k:PhantomData<K>}
impl<K,V:Clone> ConstMap<K,V>{pub fn new(v:V)->Self{Self{value:v,_k:PhantomData}}}
impl<K,V:Clone> ReadMap<K> for ConstMap<K,V>{type Value=V;
 fn get(&self,_:&K)->V{self.value.clone()}}
pub struct IdentityMap<V>(PhantomData<V>);
impl<V:Clone> ReadMap<V> for IdentityMap<V>{type Value=V;
 fn get(&self,k:&V)->V{k.clone()}}
#[derive(Clone,Debug)]
pub struct RangeMap<V:Clone>{pub values:Vec<V>}
impl<V:Clone> RangeMap<V>{pub fn new(n:usize,init:V)->Self{Self{values:vec![init;n]}}}
impl<V:Clone> ReadMap<usize> for RangeMap<V>{type Value=V;
 fn get(&self,k:&usize)->V{self.values[*k].clone()}}
#[derive(Clone,Debug,Default)]
pub struct SparseMap<K:Ord,V:Clone>{pub entries:BTreeMap<K,V>,pub default:V}
impl<K:Ord,V:Clone> ReadMap<K> for SparseMap<K,V>{type Value=V;
 fn get(&self,k:&K)->V{self.entries.get(k).cloned().unwrap_or_else(||self.default.clone())}}
pub struct ComposeMap<F,G>(pub F,pub G);
impl<K,M:ReadMap<K>,N:ReadMap<M::Value>> ReadMap<K> for ComposeMap<N,M>{
 type Value=N::Value;fn get(&self,k:&K)->N::Value{self.0.get(&self.1.get(k))}}
pub struct CombineMap<F,G,H>(pub F,pub G,pub H);
impl<K,A:ReadMap<K>,B:ReadMap<K>,F:Fn(A::Value,B::Value)->R,R> ReadMap<K>
 for CombineMap<A,B,F>{type Value=R;
 fn get(&self,k:&K)->R{(self.2)(self.0.get(k),self.1.get(k))}}
pub struct ForkMap<A,B>(pub A,pub B); // pair-valued map
impl<K,A:ReadMap<K>,B:ReadMap<K>> ReadMap<K> for ForkMap<A,B>{
 type Value=(A::Value,B::Value);
 fn get(&self,k:&K)->(A::Value,B::Value){(self.0.get(k),self.1.get(k))}}
pub type AddMap<A,B>=CombineMap<A,B,fn(i64,i64)->i64>;
pub fn add_map<A,B>(a:A,b:B)->AddMap<A,B>{CombineMap(a,b,|x,y|x+y)}
pub fn sub_map<A,B>(a:A,b:B)->CombineMap<A,B,fn(i64,i64)->i64>{CombineMap(a,b,|x,y|x-y)}
pub fn mul_map<A,B>(a:A,b:B)->CombineMap<A,B,fn(i64,i64)->i64>{CombineMap(a,b,|x,y|x*y)}
pub fn neg_map<A>(a:A)->CombineMap<A,ConstMap<usize,i64>,fn(i64,i64)->i64>{
 CombineMap(a,ConstMap::new(0),|x,_|-x)}
pub struct BoolMap(pub Vec<bool>);
impl ReadMap<usize> for BoolMap{type Value=bool;fn get(&self,k:&usize)->bool{self.0[*k]}}
pub fn func(x:i64)->i64{x+1}
pub fn binc(x:i64)->bool{x>0}
pub fn main()->i32{
 let cm=ConstMap::<usize,i64>::new(10);
 let id=IdentityMap::<f64>(PhantomData);
 let mut range=RangeMap::new(10,0);range.values[5]=100;
 let mut sparse=SparseMap::<usize,i64>{entries:BTreeMap::new(),default:0};
 sparse.entries.insert(3,100);
 let composed=ComposeMap(ConstMap::<i64,i64>::new(7),IdentityMap::<i64>(PhantomData));
 let added=add_map(ConstMap::<usize,i64>::new(10),ConstMap::<usize,i64>::new(100));
 let fork=ForkMap(ConstMap::<usize,i64>::new(1),ConstMap::<usize,i64>::new(2));
 let ok=cm.get(&0)==10&&id.get(&3.14)==3.14&&range.values.len()==10
  &&range.get(&2)==0&&range.get(&5)==100&&sparse.get(&3)==100&&sparse.get(&1)==0
  &&composed.get(&42)==7&&added.get(&0)==110&&fork.get(&0)==(1,2)
  &&sub_map(ConstMap::<usize,i64>::new(10),ConstMap::<usize,i64>::new(3)).get(&0)==7
  &&mul_map(ConstMap::<usize,i64>::new(10),ConstMap::<usize,i64>::new(3)).get(&0)==30
  &&neg_map(ConstMap::<usize,i64>::new(10)).get(&0)==-10
  &&func(1)==2&&binc(1)&&!binc(0);
 if ok{0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn maps(){assert_eq!(main(),0);}}
