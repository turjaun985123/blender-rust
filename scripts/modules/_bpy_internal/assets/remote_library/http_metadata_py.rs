//! Extra-file HTTP metadata provider wrapper (safe/unsafe filenames).
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/http_metadata.py";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";

use std::path::{Path,PathBuf};
#[derive(Clone,Debug,PartialEq)] pub struct HttpMetadata{pub etag:String,pub last_modified:String,pub size_on_disk:u64}
pub trait MetadataProvider{
 fn save(&mut self,url:&str,meta:&HttpMetadata);
 fn load(&self,url:&str)->Option<HttpMetadata>;
 fn is_valid(&self,meta:&HttpMetadata,url:&str,local_path:&Path)->bool;
 fn forget(&mut self,url:&str);}
/// Wraps another provider; validity also checks the "safe" filename so a fresh
/// validated file enables conditional download to the "unsafe" location.
pub struct ExtraFileMetadataProvider<P:MetadataProvider>{pub wrapped:P,pub log:Vec<String>}
impl<P:MetadataProvider> ExtraFileMetadataProvider<P>{
 pub fn new(wrapped:P)->Self{Self{wrapped,log:Vec::new()}}}
impl<P:MetadataProvider> MetadataProvider for ExtraFileMetadataProvider<P>{
 fn save(&mut self,url:&str,meta:&HttpMetadata){self.wrapped.save(url,meta)}
 fn load(&self,url:&str)->Option<HttpMetadata>{self.wrapped.load(url)}
 fn forget(&mut self,url:&str){self.wrapped.forget(url)}
 fn is_valid(&self,meta:&HttpMetadata,url:&str,local_path:&Path)->bool{
  if self.wrapped.is_valid(meta,url,local_path){return true;}
  let safe=unsafe_to_safe_filename(local_path);
  if safe==local_path{return false;}
  self.wrapped.is_valid(meta,url,&safe)}}
/// `some_file.unsafe-json` -> `some_file.json` (suffix change keeps `*.json` globs clean).
pub fn unsafe_to_safe_filename(p:&Path)->PathBuf{
 let ext=p.extension().map(|e|e.to_string_lossy().replace("unsafe-","")).unwrap_or_default();
 p.with_extension(ext)}
/// `some_file.json` -> `some_file.unsafe-json`.
pub fn safe_to_unsafe_filename(p:&Path)->PathBuf{
 let ext=p.extension().map(|e|e.to_string_lossy().into_owned()).unwrap_or_default();
 p.with_extension(format!("unsafe-{ext}"))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn names(){assert_eq!(safe_to_unsafe_filename(Path::new("a/b.json")),PathBuf::from("a/b.unsafe-json"));
  assert_eq!(unsafe_to_safe_filename(Path::new("a/b.unsafe-json")),PathBuf::from("a/b.json"));}}
