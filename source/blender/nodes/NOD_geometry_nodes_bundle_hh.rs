//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_bundle.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_bundle.hh";
pub const ORIGINAL_LINES: u32 = 532;
pub const STATUS: &str = "written-partial: typed socket conversion, internal values, memory counting and implicit sharing omitted";

use std::collections::BTreeMap; use std::sync::Arc;
#[derive(Clone,Debug,PartialEq)] pub enum SocketValue{Float(f32),Int(i32),Bool(bool),String(String),Bundle(BundlePtr),List(Vec<SocketValue>),None}
#[derive(Clone,Debug,PartialEq)] pub struct BundleItemSocketValue{pub type_name:String,pub value:SocketValue}
#[derive(Clone,Debug,PartialEq)] pub struct BundleItemInternalValue{pub type_name:String,pub repr:String}
#[derive(Clone,Debug,PartialEq)] pub enum BundleItemValue{Socket(BundleItemSocketValue),Internal(BundleItemInternalValue)}
impl BundleItemValue{
 pub fn socket(type_name:&str,value:SocketValue)->Self{Self::Socket(BundleItemSocketValue{type_name:type_name.into(),value})}
 pub fn as_socket_value(&self,dst_type:&str)->Option<SocketValue>{match self{
  Self::Socket(s) if s.type_name==dst_type=>Some(s.value.clone()),
  Self::Socket(s)=>convert(&s.value,dst_type),Self::Internal(_)=>None}}
 pub fn type_name(&self)->&str{match self{Self::Socket(s)=>&s.type_name,Self::Internal(i)=>&i.type_name}}}
fn convert(v:&SocketValue,dst:&str)->Option<SocketValue>{match(v,dst){
 (SocketValue::Int(i),"Float")=>Some(SocketValue::Float(*i as f32)),
 (SocketValue::Float(f),"Int")=>Some(SocketValue::Int(*f as i32)),
 (SocketValue::Bool(b),"Float")=>Some(SocketValue::Float(if *b{1.0}else{0.0})),_=>None}}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)] pub struct BundleKey(String);
impl BundleKey{
 pub const FORBIDDEN_KEY_CHARS:&'static str="/*&|\"^~!,{}()+$#@[];:?<>.-%\\=";
 pub fn from_str(key:&str)->Option<Self>{if Self::is_valid_key(key){Some(Self(key.into()))}else{None}}
 pub fn is_valid_key(key:&str)->bool{!key.is_empty()&&!key.chars().any(|c|Self::FORBIDDEN_KEY_CHARS.contains(c)||c.is_whitespace())}
 pub fn as_str(&self)->&str{&self.0}
 pub fn hash(&self)->u64{use std::hash::{Hash,Hasher};let mut h=std::collections::hash_map::DefaultHasher::new();self.0.hash(&mut h);h.finish()}}
pub type BundlePtr=Arc<Bundle>;
#[derive(Clone,Debug,Default,PartialEq)] pub struct Bundle{items:BTreeMap<BundleKey,BundleItemValue>}
impl Bundle{
 pub fn create()->BundlePtr{Arc::new(Self::default())}
 pub fn type_item_name()->BundleKey{BundleKey::from_str("Type").unwrap()}
 pub fn add(&mut self,key:BundleKey,value:BundleItemValue)->bool{
  if self.items.contains_key(&key){false}else{self.items.insert(key,value);true}}
 pub fn add_new(&mut self,key:BundleKey,value:BundleItemValue){assert!(self.add(key,value),"duplicate bundle key");}
 pub fn add_override(&mut self,key:BundleKey,value:BundleItemValue){self.items.insert(key,value);}
 pub fn add_path(&mut self,path:&str,value:BundleItemValue)->bool{
  let Some(keys)=Self::split_path(path) else{return false};
  if self.contains_path_keys(&keys){return false;}self.add_path_override_keys(&keys,value);true}
 pub fn add_path_new(&mut self,path:&str,value:BundleItemValue){assert!(self.add_path(path,value));}
 pub fn add_path_override(&mut self,path:&str,value:BundleItemValue){
  if let Some(keys)=Self::split_path(path){self.add_path_override_keys(&keys,value);}}
 fn add_path_override_keys(&mut self,keys:&[BundleKey],value:BundleItemValue){
  if keys.len()==1{self.add_override(keys[0].clone(),value);return;}
  let nested=self.ensure_nested_bundle_keys(&keys[..keys.len()-1]);
  nested.add_override(keys[keys.len()-1].clone(),value);}
 pub fn remove(&mut self,key:&BundleKey)->bool{self.items.remove(key).is_some()}
 pub fn remove_path(&mut self,path:&str)->bool{Self::split_path(path).map(|k|self.remove_path_keys(&k)).unwrap_or(false)}
 fn remove_path_keys(&mut self,keys:&[BundleKey])->bool{
  if keys.len()==1{return self.remove(&keys[0]);}
  match self.items.get_mut(&keys[0]){Some(BundleItemValue::Socket(s))=>match &mut s.value{
   SocketValue::Bundle(b)=>Arc::make_mut(b).remove_path_keys(&keys[1..]),_=>false},_=>false}}
 pub fn contains(&self,key:&BundleKey)->bool{self.items.contains_key(key)}
 pub fn contains_path(&self,path:&str)->bool{Self::split_path(path).map(|k|self.contains_path_keys(&k)).unwrap_or(false)}
 fn contains_path_keys(&self,keys:&[BundleKey])->bool{self.lookup_path_keys(keys).is_some()}
 pub fn lookup(&self,key:&BundleKey)->Option<&BundleItemValue>{self.items.get(key)}
 pub fn lookup_mut(&mut self,key:&BundleKey)->Option<&mut BundleItemValue>{self.items.get_mut(key)}
 pub fn lookup_path(&self,path:&str)->Option<&BundleItemValue>{let keys=Self::split_path(path)?;self.lookup_path_keys(&keys)}
 fn lookup_path_keys(&self,keys:&[BundleKey])->Option<&BundleItemValue>{
  let first=self.items.get(&keys[0])?;if keys.len()==1{return Some(first);}
  match first{BundleItemValue::Socket(s)=>match &s.value{
   SocketValue::Bundle(b)=>b.lookup_path_keys(&keys[1..]),_=>None},_=>None}}
 pub fn ensure_nested_bundle(&mut self,path:&str)->&mut Bundle{
  let keys=Self::split_path(path).expect("valid bundle path");self.ensure_nested_bundle_keys(&keys)}
 fn ensure_nested_bundle_keys(&mut self,keys:&[BundleKey])->&mut Bundle{
  let entry=self.items.entry(keys[0].clone()).or_insert_with(||
   BundleItemValue::socket("Bundle",SocketValue::Bundle(Arc::new(Bundle::default()))));
  let bundle=match entry{BundleItemValue::Socket(s)=>match &mut s.value{
   SocketValue::Bundle(b)=>Arc::make_mut(b),_=>panic!("path element is not a bundle")},
   _=>panic!("path element is not a bundle")};
  if keys.len()==1{bundle}else{bundle.ensure_nested_bundle_keys(&keys[1..])}}
 pub fn merge(&mut self,other:&Bundle){for(k,v)in&other.items{self.add(k.clone(),v.clone());}}
 pub fn merge_override(&mut self,other:&Bundle){for(k,v)in&other.items{self.add_override(k.clone(),v.clone());}}
 pub fn is_empty(&self)->bool{self.items.is_empty()} pub fn size(&self)->i64{self.items.len() as i64}
 pub fn clear(&mut self){self.items.clear();}
 pub fn type_name(&self)->Option<&str>{match self.lookup(&Self::type_item_name()){
  Some(BundleItemValue::Socket(s))=>match &s.value{SocketValue::String(t)=>Some(t),_=>None},_=>None}}
 pub fn items(&self)->impl Iterator<Item=(&BundleKey,&BundleItemValue)>{self.items.iter()}
 pub fn copy(&self)->BundlePtr{Arc::new(self.clone())}
 pub fn gather_paths(&self,filter:&dyn Fn(&Bundle)->bool)->Vec<String>{
  let mut out=vec![];self.gather_into("",filter,&mut out);out}
 fn gather_into(&self,prefix:&str,filter:&dyn Fn(&Bundle)->bool,out:&mut Vec<String>){
  if filter(self)&&!prefix.is_empty(){out.push(prefix.into());}
  for(k,v)in&self.items{let p=if prefix.is_empty(){k.as_str().into()}else{format!("{prefix}/{}",k.as_str())};
   if let BundleItemValue::Socket(s)=v{if let SocketValue::Bundle(b)=&s.value{b.gather_into(&p,filter,out);}}}}
 pub fn combine_path(parts:&[&str])->String{parts.join("/")}
 pub fn is_valid_path(path:&str)->bool{Self::split_path(path).is_some()}
 pub fn split_path(path:&str)->Option<Vec<BundleKey>>{
  if path.is_empty(){return None;}
  path.split('/').map(BundleKey::from_str).collect()}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BundlePathsGatherFilterResult{None,Recurse,Take}
pub fn gather_bundle_paths_by_bundle_type(bundle:&Bundle,filter:&dyn Fn(&str)->bool)->Vec<String>{
 bundle.gather_paths(&|b|b.type_name().map(filter).unwrap_or(false))}
pub fn gather_bundle_paths_by_data_type(bundle:&Bundle,data_type:&str)->Vec<String>{
 let mut out=vec![];foreach_nested_bundle_item(bundle,&mut|path,v|{
  if v.type_name()==data_type{out.push(path.join("/"));}});out}
pub fn foreach_nested_bundle_item(bundle:&Bundle,f:&mut dyn FnMut(Vec<String>,&BundleItemValue)){
 fn walk(b:&Bundle,prefix:&mut Vec<String>,f:&mut dyn FnMut(Vec<String>,&BundleItemValue)){
  for(k,v)in b.items(){prefix.push(k.as_str().into());f(prefix.clone(),v);
   if let BundleItemValue::Socket(s)=v{if let SocketValue::Bundle(n)=&s.value{walk(n,prefix,f);}}
   prefix.pop();}}
 walk(bundle,&mut vec![],f)}
#[cfg(test)] mod tests{use super::*;#[test]fn paths(){
 assert!(BundleKey::from_str("Good").is_some());assert!(BundleKey::from_str("bad-key").is_none());
 let mut b=Bundle::default();
 b.add_path_override("A/B",BundleItemValue::socket("Float",SocketValue::Float(1.0)));
 assert!(b.contains_path("A/B"));assert!(!b.add_path("A/B",BundleItemValue::socket("Float",SocketValue::Float(2.0))));
 assert_eq!(gather_bundle_paths_by_data_type(&b,"Float"),vec!["A/B"]);
 assert!(b.remove_path("A/B"));assert!(!b.contains_path("A/B"));}}
