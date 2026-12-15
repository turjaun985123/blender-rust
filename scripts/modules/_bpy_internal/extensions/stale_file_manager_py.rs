//! Stale file manager: schedule locked files for later removal.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/extensions/stale_file_manager.py";
pub const ORIGINAL_LINES: u32 = 417;
pub const STATUS: &str = "written";

use std::collections::HashMap;use std::path::{Path,PathBuf};
/// Format: one relative path per line, forward slashes, newline-terminated.
/// Paths outside the base directory are never removed; corrupt files are tolerated.
pub struct StaleFiles{base_directory:String,stale_filename:String,paths:Vec<String>,
 debug:bool,index_cache:HashMap<String,u32>,is_modified:bool}
impl StaleFiles{
 pub fn new(base_directory:&str,stale_filename:&str,debug:bool)->Self{
  assert!(!matches!(base_directory,""|"."|".."));
  let normalized=normalize_path(base_directory);
  let base=if normalized.ends_with('/') {normalized}else{format!("{normalized}/")};
  Self{base_directory:base,stale_filename:stale_filename.into(),paths:Vec::new(),
   debug,index_cache:HashMap::new(),is_modified:true}}
 pub fn is_empty(&self)->bool{self.paths.is_empty()}
 pub fn is_modified(&self)->bool{self.is_modified}
 pub fn paths(&self)->&[String]{&self.paths}
 fn stale_filepath(&self)->PathBuf{Path::new(&self.base_directory).join(&self.stale_filename)}
 pub fn state_load(&mut self,check_exists:bool){
  assert!(self.paths.is_empty());
  self.is_modified=true;
  let Ok(content)=std::fs::read_to_string(self.stale_filepath())else{
   self.is_modified=false;return};
  let mut line_count=0usize;
  for raw in content.split_inclusive('\n'){
   line_count+=1;
   if !raw.ends_with('\n'){continue;} // truncated last line
   let path=&raw[..raw.len()-1];
   if path.is_empty(){continue;}
   let path_abs=normalize_path(&format!("{}{}",self.base_directory,path));
   if check_exists&&!Path::new(&path_abs).exists(){continue;}
   if !path_abs.starts_with(&self.base_directory){continue;}
   if path_abs.trim_end_matches('/')==self.base_directory.trim_end_matches('/'){continue;}
   self.paths.push(path.to_string());}
  self.is_modified=self.paths.len()!=line_count;}
 pub fn state_store(&mut self,check_exists:bool){
  if self.paths.is_empty(){self.is_modified=false;
   match std::fs::remove_file(self.stale_filepath()){
    Ok(())=>{}Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{}
    Err(_)=>{self.is_modified=true;}}return;}
  let mut out=String::new();
  for path in &self.paths{
   if check_exists&&!Path::new(&format!("{}{}",self.base_directory,path)).exists(){continue;}
   out.push_str(path);out.push('\n');}
  match std::fs::write(self.stale_filepath(),out){
   Ok(())=>self.is_modified=false,Err(_)=>self.is_modified=true}}
 pub fn state_remove_all(&mut self)->bool{
  let mut next=Vec::new();
  for path in self.paths.clone(){
   let path_abs=normalize_path(&format!("{}{}",self.base_directory,path));
   if !path_abs.starts_with(&self.base_directory){
    eprintln!("Internal error detected attempting to remove file outside of: {}",self.base_directory);
    continue;}
   let p=Path::new(&path_abs);
   if p.is_dir(){let _=std::fs::remove_dir_all(p).or_else(|_|std::fs::remove_file(p));}
   else{let _=std::fs::remove_file(p);}
   if p.exists(){next.push(path);}}
  if next.len()==self.paths.len(){return false;}
  self.is_modified=true;self.paths=next;true}
 pub fn state_load_add_and_store(&mut self,paths:&[String])->bool{
  self.state_load(true);
  if !self.is_empty(){self.state_remove_all();}
  let mut result=false;
  for p in paths{self.filepath_add(p,true);result=true;}
  if self.is_modified(){self.state_store(false);}
  result}
 pub fn state_load_remove_and_store(&mut self,paths:&[String])->bool{
  self.state_load(false);
  if self.paths.is_empty(){return false;}
  let remove:Vec<String>=paths.iter().filter(|p|self.filepath_relative_test(p))
   .map(|p|self.filepath_relative_and_canonicalize(p)).collect();
  let next:Vec<String>=self.paths.iter().filter(|p|!remove.contains(p)).cloned().collect();
  if next.len()==self.paths.len(){return false;}
  self.paths=next;self.is_modified=true;self.state_store(false);true}
 pub fn filepath_relative_test(&self,path_abs:&str)->bool{
  let ok=path_abs.starts_with(&self.base_directory);
  if !ok&&self.debug{eprintln!("{} is not a sub-directory {}",self.base_directory,path_abs);}
  ok}
 pub fn filepath_relative_and_canonicalize(&self,path_abs:&str)->String{
  assert!(self.filepath_relative_test(path_abs));
  path_abs[self.base_directory.len()..].trim_start_matches('/').replace('\\',"/")}
 pub fn filepath_rename_to_stale(&mut self,path_abs:&str)->String{
  let dirpath=Path::new(path_abs).parent().map(|p|p.to_string_lossy().into_owned()).unwrap_or_default();
  let mut index=*self.index_cache.get(&dirpath).unwrap_or(&1);
  let stale=loop{let cand=format!("{}/{}{:04x}",dirpath,self.stale_filename,index);
   if !Path::new(&cand).exists(){break cand;}index+=1;};
  match std::fs::rename(path_abs,&stale){
   Ok(())=>{self.index_cache.insert(dirpath,index+1);stale}
   Err(_)=>path_abs.to_string()}}
 pub fn filepath_add(&mut self,path_abs:&str,rename:bool)->bool{
  if !self.filepath_relative_test(path_abs){return false;}
  let abs=if rename{self.filepath_rename_to_stale(path_abs)}else{path_abs.to_string()};
  let rel=self.filepath_relative_and_canonicalize(&abs);
  self.is_modified=true;self.paths.push(rel);true}}
pub fn normalize_path(p:&str)->String{
 let absolute=p.starts_with('/');let mut parts:Vec<&str>=Vec::new();
 for part in p.split('/'){match part{""|"." =>{},".."=>{parts.pop();}x=>parts.push(x)}}
 format!("{}{}",if absolute{"/"}else{""},parts.join("/"))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn add_and_store(){let dir=std::env::temp_dir().join("scr12_stale_test");
  std::fs::create_dir_all(&dir).unwrap();
  let victim=dir.join("locked.dll");std::fs::write(&victim,b"x").unwrap();
  let base=format!("{}/",dir.to_string_lossy());
  let mut s=StaleFiles::new(&base,".stale",false);
  assert!(s.filepath_add(&victim.to_string_lossy(),true));
  assert!(!victim.exists());s.state_store(false);
  let mut s2=StaleFiles::new(&base,".stale",false);s2.state_load(true);
  assert_eq!(s2.paths().len(),1);assert!(s2.state_remove_all());}}
