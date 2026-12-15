//! Rust mirror of `source/blender/nodes/NOD_bundle_type.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_bundle_type.hh";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written-partial: socket declaration builders reduced to name/type stand-ins";

use std::collections::{BTreeMap,BTreeSet}; use std::sync::Arc;
#[derive(Clone,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct SocketDeclaration{pub name:String,pub identifier:String,pub socket_type:String,pub in_out:InOut}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)] pub enum InOut{In,Out}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct FlatItem{pub decl:Box<SocketDeclaration>}
impl FlatItem{pub fn name(&self)->&str{&self.decl.name}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct FlatBundleType{name:String,items:Vec<FlatItem>}
impl FlatBundleType{
 pub fn new(name:String,decls:Vec<SocketDeclaration>)->Self{
  let mut seen=BTreeSet::new(); let mut items=vec![];
  for d in decls{ if seen.insert(d.name.clone()){items.push(FlatItem{decl:Box::new(d)});} }
  Self{name,items} }
 pub fn name(&self)->&str{&self.name} pub fn items(&self)->&[FlatItem]{&self.items}
 pub fn find_decl(&self,name:&str)->Option<&SocketDeclaration>{self.items.iter().find(|i|i.name()==name).map(|i|&*i.decl)}
 pub fn to_bundle_signature(&self)->Vec<(String,String)>{self.items.iter().map(|i|(i.name().into(),i.decl.socket_type.clone())).collect()}
}
pub type FlatBundleTypePtr=Arc<FlatBundleType>; pub type NestedBundleTypePtr=Arc<NestedBundleType>;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct NestedBundleType{name:String,items:Vec<FlatBundleTypePtr>}
impl NestedBundleType{pub fn new(name:String,types:Vec<FlatBundleTypePtr>)->Self{
  let mut seen=BTreeSet::new();Self{name,items:types.into_iter().filter(|t|seen.insert(t.name().to_string())).collect()}}
 pub fn name(&self)->&str{&self.name} pub fn items(&self)->&[FlatBundleTypePtr]{&self.items}}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum BundleType{Flat(FlatBundleTypePtr),Nested(NestedBundleTypePtr)}
impl BundleType{pub fn name(&self)->&str{match self{Self::Flat(t)=>t.name(),Self::Nested(t)=>t.name()}}
 pub fn hash(&self)->u64{use std::hash::{Hash,Hasher};let mut h=std::collections::hash_map::DefaultHasher::new();
  match self{Self::Flat(t)=>{0u8.hash(&mut h);Arc::as_ptr(t).hash(&mut h);}Self::Nested(t)=>{1u8.hash(&mut h);Arc::as_ptr(t).hash(&mut h);}}h.finish()}}
#[derive(Default)] pub struct FlatBundleTypeBuilder{name:String,decls:Vec<SocketDeclaration>}
impl FlatBundleTypeBuilder{pub fn new(name:String)->Self{Self{name,decls:vec![]}}
 pub fn add(&mut self,name:&str,socket_type:&str)->&mut SocketDeclaration{
  self.decls.push(SocketDeclaration{name:name.into(),identifier:name.into(),socket_type:socket_type.into(),in_out:InOut::In});
  self.decls.last_mut().unwrap()}
 pub fn build(self)->FlatBundleTypePtr{Arc::new(FlatBundleType::new(self.name,self.decls))}}
#[derive(Default)] pub struct BundleTypeRegistry{types:BTreeMap<String,BTreeSet<String>>,flat:BTreeMap<String,FlatBundleTypePtr>}
impl BundleTypeRegistry{
 pub fn register_type(&mut self,t:BundleType){self.types.entry(t.name().into()).or_default().insert(format!("{:x}",t.hash()));
  if let BundleType::Flat(f)=t{self.flat.entry(f.name().into()).or_insert(f);}}
 pub fn try_find_single_flat(&self,name:&str)->Option<FlatBundleTypePtr>{
  if self.types.get(name).map(|s|s.len())==Some(1){self.flat.get(name).cloned()}else{None}}
 pub fn get_all_flat_type_names(&self)->Vec<String>{self.flat.keys().cloned().collect()}}
#[cfg(test)] mod tests{use super::*;#[test]fn builder_registry(){
 let mut b=FlatBundleTypeBuilder::new("T".into());b.add("Value","Float");b.add("Value","Float");
 let t=b.build();assert_eq!(t.items().len(),1);assert!(t.find_decl("Value").is_some());
 let mut r=BundleTypeRegistry::default();r.register_type(BundleType::Flat(t));
 assert!(r.try_find_single_flat("T").is_some());assert_eq!(r.get_all_flat_type_names(),vec!["T"]);}}
