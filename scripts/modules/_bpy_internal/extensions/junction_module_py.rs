//! Junction module handle (submodules from scattered directories).
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/extensions/junction_module.py";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written-partial: Python sys.modules/ModuleType omitted; junction registry semantics ported over stand-in module records";

use std::collections::HashMap;
#[derive(Clone,Debug,PartialEq)] pub struct ModuleRecord{pub name:String,pub package:String,
 pub file:String,pub path:Vec<String>,pub attrs:Vec<String>}
pub fn module_file_set(module:&mut ModuleRecord,name_full:&str){
 module.name=name_full.into();module.package=name_full.into();
 module.file=format!("[{name_full}]");}
pub fn module_create(name:&str,parent_name:Option<&str>)->ModuleRecord{
 let name_full=match parent_name{Some(p)=>format!("{p}.{name}"),None=>name.into()};
 let mut m=ModuleRecord{name:name.into(),package:String::new(),file:String::new(),
  path:Vec::new(),attrs:Vec::new()};
 module_file_set(&mut m,&name_full);m}
#[derive(Default)] pub struct JunctionModuleHandle{module_name:String,
 module:Option<ModuleRecord>,submodules:HashMap<String,ModuleRecord>,
 pub sys_modules:HashMap<String,ModuleRecord>}
impl JunctionModuleHandle{
 pub fn new(module_name:&str)->Self{Self{module_name:module_name.into(),..Default::default()}}
 pub fn submodule_items(&self)->Vec<(String,ModuleRecord)>{
  let mut v:Vec<_>=self.submodules.iter().map(|(k,m)|(k.clone(),m.clone())).collect();
  v.sort_by(|a,b|a.0.cmp(&b.0));v}
 pub fn register_module(&mut self)->Result<ModuleRecord,String>{
  if self.module.is_some(){return Err(format!("Module {:?} already registered!",self.module_name));}
  if self.sys_modules.contains_key(&self.module_name){
   return Err(format!("Module {} already in 'sys.modules'!",self.module_name));}
  let module=module_create(&self.module_name,None);
  self.sys_modules.insert(self.module_name.clone(),module.clone());
  self.module=Some(module.clone());Ok(module)}
 pub fn unregister_module(&mut self){
  self.sys_modules.remove(&self.module_name);
  for name in self.submodules.keys(){
   self.sys_modules.remove(&format!("{}.{}",self.module_name,name));}
  self.submodules.clear();self.module=None;}
 pub fn register_submodule(&mut self,submodule_name:&str,dirpath:&str)->Result<ModuleRecord,String>{
  let name_full=format!("{}.{}",self.module_name,submodule_name);
  if self.module.is_none(){return Err("Module not registered, cannot register a submodule!".into());}
  if self.submodules.contains_key(submodule_name){
   return Err(format!("Module \"{submodule_name}\" already registered!"));}
  let mut sub=module_create(submodule_name,Some(&self.module_name.clone()));
  sub.path=vec![dirpath.into()];
  if let Some(m)=&mut self.module{m.attrs.push(submodule_name.into());}
  self.sys_modules.insert(name_full,sub.clone());
  self.submodules.insert(submodule_name.into(),sub.clone());Ok(sub)}
 pub fn unregister_submodule(&mut self,submodule_name:&str)->Result<(),String>{
  let name_full=format!("{}.{}",self.module_name,submodule_name);
  if self.module.is_none(){return Err("Module not registered, cannot register a submodule!".into());}
  if self.submodules.remove(submodule_name).is_none(){
   return Err(format!("Module \"{submodule_name}\" not registered!"));}
  if let Some(m)=&mut self.module{m.attrs.retain(|a|a!=submodule_name);}
  self.sys_modules.remove(&name_full);
  // Also drop nested sub-submodules so re-registration re-imports fresh.
  let prefix=format!("{name_full}.");
  self.sys_modules.retain(|k,_|!k.starts_with(&prefix));Ok(())}
 pub fn rename_submodule(&mut self,src:&str,dst:&str){
  let prev=format!("{}.{}",self.module_name,src);
  let next=format!("{}.{}",self.module_name,dst);
  let mut sub=self.submodules.remove(src).expect("submodule exists");
  if let Some(m)=&mut self.module{m.attrs.retain(|a|a!=src);m.attrs.push(dst.into());}
  module_file_set(&mut sub,&next);
  self.sys_modules.remove(&prev);
  self.sys_modules.insert(next,sub.clone());
  self.submodules.insert(dst.into(),sub);}
 pub fn rename_directory(&mut self,submodule_name:&str,dirpath:&str){
  if let Some(sub)=self.submodules.get_mut(submodule_name){sub.path=vec![dirpath.into()];}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn lifecycle(){let mut h=JunctionModuleHandle::new("bl_ext");
  h.register_module().unwrap();h.register_submodule("repo","/tmp/repo").unwrap();
  assert!(h.sys_modules.contains_key("bl_ext.repo"));
  h.rename_submodule("repo","repo2");assert!(h.sys_modules.contains_key("bl_ext.repo2"));
  h.unregister_module();assert!(h.submodule_items().is_empty());}}
