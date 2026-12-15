//! Port of upstream Blender file `extern/gtest/include/gtest/internal/gtest-filepath.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 233 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/gtest-filepath.h";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: FilePath filesystem stat/mkdir/remove bodies simplified to path-string logic";

use std::path::{Path,PathBuf};
#[derive(Clone,Debug,PartialEq,Eq)] pub struct FilePath{path:String}
impl FilePath{
 pub fn new(p:&str)->Self{Self{path:p.into()}}
 pub fn is_empty(&self)->bool{self.path.is_empty()}
 pub fn as_str(&self)->&str{&self.path}
 pub fn to_path_buf(&self)->PathBuf{PathBuf::from(&self.path)}
 pub fn directory_name(&self)->String{
  Path::new(&self.path).parent().map(|p|p.to_string_lossy().into_owned()).unwrap_or_default()}
 pub fn base_name(&self)->String{
  Path::new(&self.path).file_name().map(|p|p.to_string_lossy().into_owned()).unwrap_or_default()}
 pub fn remove_extension(&self)->String{
  let p=Path::new(&self.path);
  match p.file_stem(){Some(stem)=>{let mut d=p.parent().map(|x|x.to_path_buf()).unwrap_or_default();
    d.push(stem);d.to_string_lossy().into_owned()}None=>self.path.clone()}}
 pub fn extension(&self)->String{
  Path::new(&self.path).extension().map(|e|format!(".{}",e.to_string_lossy())).unwrap_or_default()}
 pub fn concat_paths(&self,other:&FilePath)->FilePath{
  FilePath::new(&Path::new(&self.path).join(&other.path).to_string_lossy())}
 pub fn is_absolute(&self)->bool{Path::new(&self.path).is_absolute()}
 pub fn exists(&self)->bool{Path::new(&self.path).exists()}
 pub fn is_directory(&self)->bool{Path::new(&self.path).is_dir()}
 pub fn file_size(&self)->Option<u64>{std::fs::metadata(&self.path).ok().map(|m|m.len())}
}
pub fn make_unique_file_name(dir:&str,base:&str,number:i32,extension:&str)->String{
 format!("{}/{}_{}{}",dir.trim_end_matches('/'),base,number,extension)}
pub fn normalize_path(p:&str)->String{p.replace('\\',"/")}
#[cfg(test)] mod tests{use super::*;#[test]fn filepath(){
 let f=FilePath::new("/a/b/test.cc");
 assert_eq!(f.directory_name(),"/a/b");assert_eq!(f.base_name(),"test.cc");
 assert_eq!(f.remove_extension(),"/a/b/test");assert_eq!(f.extension(),".cc");
 assert!(f.is_absolute());assert_eq!(make_unique_file_name("/tmp","out",3,".xml"),"/tmp/out_3.xml");}}

impl FilePath{
 pub fn make_directory(&self)->std::io::Result<()>{std::fs::create_dir_all(&self.path)}
 pub fn remove(&self)->std::io::Result<()>{
  if self.is_directory(){std::fs::remove_dir_all(&self.path)}
  else{std::fs::remove_file(&self.path)}}
 pub fn generate_unique_name(&self,number:i32)->FilePath{
  FilePath::new(&format!("{}{}_{}{}",self.directory_name(),
   if self.directory_name().is_empty(){""}else{"/"},
   self.remove_extension().rsplit('/').next().unwrap_or(""),number))}
}
pub fn current_directory()->FilePath{
 FilePath::new(&std::env::current_dir().map(|p|p.to_string_lossy().into_owned()).unwrap_or_default())}
pub fn is_path_separator(c:char)->bool{c=='/'||c=='\\'}
