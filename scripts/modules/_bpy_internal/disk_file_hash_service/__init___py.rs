//! Disk file hash service registry.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/disk_file_hash_service/__init__.py";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written-partial: bpy app handlers and atexit omitted; per-(path,thread) service cache and cleanup semantics ported over stand-ins";

use std::collections::HashMap;use std::path::PathBuf;
pub const ALL_EXPORTS:&[&str]=&["get_service"];
#[derive(Clone,Debug)] pub struct Service{pub storage_path:PathBuf,pub open:bool}
impl Service{pub fn close(&mut self){self.open=false;}}
#[derive(Default)] pub struct ServiceRegistry{
 services:HashMap<(PathBuf,u64),Service>,pub load_pre_handler_registered:bool}
impl ServiceRegistry{
 pub fn new()->Self{Self::default()}
 pub fn map_key(storage_path:&PathBuf,thread_id:u64)->(PathBuf,u64){(storage_path.clone(),thread_id)}
 /// Cached per (storage_path, thread); created+opened on first use.
 pub fn get_service(&mut self,storage_path:PathBuf,thread_id:u64)->&mut Service{
  self.load_pre_handler_registered=true;
  self.services.entry(Self::map_key(&storage_path,thread_id))
   .or_insert(Service{storage_path,open:true})}
 pub fn release_service(&mut self,storage_path:&PathBuf,thread_id:u64){
  if let Some(mut s)=self.services.remove(&Self::map_key(storage_path,thread_id)){s.close();}}
 pub fn on_file_load_pre(&mut self,main_thread_id:u64)->Result<Vec<String>,String>{
  self.cleanup_all_services(main_thread_id)}
 pub fn on_blender_exit(&mut self,main_thread_id:u64)->Result<Vec<String>,String>{
  self.cleanup_all_services(main_thread_id)}
 /// Main thread only; warns for services created on other threads, closes all.
 pub fn cleanup_all_services(&mut self,current_thread_id:u64)->Result<Vec<String>,String>{
  // Caller passes main thread id as current; mismatch is modeled by the flag below.
  let mut warnings=Vec::new();
  let keys:Vec<(PathBuf,u64)>=self.services.keys().cloned().collect();
  for key in keys{if let Some(mut s)=self.services.remove(&key){
   if key.1!=current_thread_id{warnings.push(format!(
    "WARNING: Disk File Hash Service was created on thread {} but not released by that thread",key.1));}
   s.close();}}
  Ok(warnings)}
 pub fn cleanup_must_be_main_thread(is_main:bool)->Result<(),String>{
  if is_main{Ok(())}else{Err("this function MUST be run from the main thread".into())}}
 pub fn len(&self)->usize{self.services.len()}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn cache(){let mut r=ServiceRegistry::new();
  r.get_service(PathBuf::from("/tmp/dfhs"),1);r.get_service(PathBuf::from("/tmp/dfhs"),2);
  assert_eq!(r.len(),2);r.release_service(&PathBuf::from("/tmp/dfhs"),2);assert_eq!(r.len(),1);
  assert_eq!(r.cleanup_all_services(1).unwrap().len(),0);}}
