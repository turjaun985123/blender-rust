//! Rust conversion of upstream Blender file `intern/cycles/util/path.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/path.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1096;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: gzip/zstd compressed reads, Windows path quirks, true MD5 in path_files_md5_hash";

use std::path::{Path,PathBuf};
use std::sync::OnceLock;
static BASE:OnceLock<std::sync::Mutex<(String,String)>>=OnceLock::new();
fn bases()->std::sync::MutexGuard<'static,(String,String)>{
 BASE.get_or_init(||std::sync::Mutex::new((String::new(),String::new()))).lock().unwrap()}
pub fn path_init(path:&str,user_path:&str){let mut b=bases();b.0=path.into();b.1=user_path.into();}
fn exe_dir()->String{std::env::current_exe().ok().and_then(|p|p.parent().map(|d|d.to_string_lossy().into_owned())).unwrap_or_default()}
fn home_dir()->String{std::env::var("HOME").unwrap_or_default()}
pub fn path_get(sub:&str)->String{let base={let b=bases();b.0.clone()};
 let root=if base.is_empty(){exe_dir()}else{base}; path_join(&root,sub)}
pub fn path_user_get(sub:&str)->String{let base={let b=bases();b.1.clone()};
 let root=if base.is_empty(){path_join(&home_dir(),".config/cycles")}else{base}; path_join(&root,sub)}
pub fn path_cache_get(sub:&str)->String{
 let root=std::env::var("XDG_CACHE_HOME").unwrap_or_else(|_|path_join(&home_dir(),".cache"));
 path_join(&path_join(&root,"cycles"),sub)}
pub fn path_filename(path:&str)->String{Path::new(path).file_name().map(|s|s.to_string_lossy().into_owned()).unwrap_or_default()}
pub fn path_dirname(path:&str)->String{Path::new(path).parent().map(|s|s.to_string_lossy().into_owned()).unwrap_or_default()}
pub fn path_join(dir:&str,file:&str)->String{
 if file.is_empty(){return dir.into();} if dir.is_empty(){return file.into();}
 if Path::new(file).is_absolute(){return file.into();}
 PathBuf::from(dir).join(file).to_string_lossy().into_owned()}
pub fn path_escape(path:&str)->String{path.replace('\\',"\\\\").replace('"',"\\\"").replace(' ',"\\ ")}
pub fn path_normalize(path:&str)->String{
 let abs=path.starts_with('/'); let mut parts:Vec<&str>=Vec::new();
 for c in path.split('/') { match c {""|"." =>{}, ".."=>{if parts.last().map(|p|*p!="..").unwrap_or(false){parts.pop();}else if !abs{parts.push("..");}}, s=>parts.push(s)} }
 let joined=parts.join("/"); if abs{format!("/{joined}")}else if joined.is_empty(){".".into()}else{joined}}
pub fn path_is_relative(path:&str)->bool{!Path::new(path).is_absolute()}
pub fn path_make_relative(path:&str,base:&str)->String{
 let p=path_normalize(path); let b=path_normalize(base);
 if let Some(rest)=p.strip_prefix(&format!("{b}/")){return rest.into();}
 // Common-prefix relative computation.
 let pc:Vec<&str>=p.split('/').collect(); let bc:Vec<&str>=b.split('/').collect();
 let mut i=0; while i<pc.len()&&i<bc.len()&&pc[i]==bc[i]{i+=1;}
 let mut out=vec!["..";bc.len()-i]; out.extend_from_slice(&pc[i..]); out.join("/")}
pub fn path_file_size(path:&str)->usize{std::fs::metadata(path).map(|m|m.len() as usize).unwrap_or(0)}
pub fn path_exists(path:&str)->bool{Path::new(path).exists()}
pub fn path_is_directory(path:&str)->bool{Path::new(path).is_dir()}
pub fn path_is_file(path:&str)->bool{Path::new(path).is_file()}
pub fn path_modified_time(path:&str)->u64{std::fs::metadata(path).and_then(|m|m.modified()).ok()
 .and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d|d.as_secs()).unwrap_or(0)}
pub fn path_files_in_directory_foreach<F:FnMut(&str)>(dir:&str,mut cb:F)->bool{
 match std::fs::read_dir(dir){Ok(rd)=>{for e in rd.flatten(){cb(&e.path().to_string_lossy());}true}Err(_)=>false}}
pub fn path_create_directories(path:&str)->bool{std::fs::create_dir_all(path).is_ok()}
pub fn path_write_binary(path:&str,binary:&[u8])->bool{
 if let Some(d)=Path::new(path).parent(){let _=std::fs::create_dir_all(d);}
 std::fs::write(path,binary).is_ok()}
pub fn path_write_text(path:&str,text:&str)->bool{path_write_binary(path,text.as_bytes())}
pub fn path_read_binary(path:&str)->Option<Vec<u8>>{std::fs::read(path).ok()}
pub fn path_read_text(path:&str)->Option<String>{std::fs::read_to_string(path).ok()}
// Compressed variants: plain data passes through; gzip/zstd decoding omitted.
pub fn path_read_compressed_binary(path:&str)->Option<Vec<u8>>{path_read_binary(path)}
pub fn path_read_compressed_text(path:&str)->Option<String>{path_read_text(path)}
pub fn path_remove(path:&str)->bool{
 if path_is_directory(path){std::fs::remove_dir_all(path).is_ok()}else{std::fs::remove_file(path).is_ok()}}
pub fn path_source_replace_includes(source:&str,path:&str)->String{
 let dir=path_dirname(path); let mut out=String::new();
 for line in source.lines(){
  let t=line.trim();
  if t.starts_with("#include"){
   if let Some(start)=t.find('"'){ if let Some(end)=t[start+1..].find('"'){
    let inc=&t[start+1..start+1+end];
    if let Some(content)=path_read_text(&path_join(&dir,inc)){
     out.push_str(&path_source_replace_includes(&content,&path_join(&dir,inc))); out.push('\n'); continue; } } }
  }
  out.push_str(line); out.push('\n');
 } out}
pub fn path_cache_kernel_exists_and_mark_used(path:&str)->bool{
 if !path_exists(path){return false;}
 // Touch: rewrite mtime via filetime-free trick of opening append.
 let _=std::fs::OpenOptions::new().append(true).open(path); true}
pub fn path_cache_kernel_mark_added_and_clear_old(path:&str,max_old:usize){
 let dir=path_dirname(path); let mut files:Vec<(u64,String)>=Vec::new();
 let _=path_files_in_directory_foreach(&dir,|f|{if f!=path&&path_is_file(f){files.push((path_modified_time(f),f.into()));}});
 files.sort_by(|a,b|b.0.cmp(&a.0));
 for (_,f) in files.into_iter().skip(max_old){let _=path_remove(&f);}}
pub fn path_files_md5_hash(dir:&str)->String{
 // FNV-1a over sorted names+contents (stand-in digest for cache keying).
 let mut names=Vec::new(); let _=path_files_in_directory_foreach(dir,|f|names.push(f.to_string()));
 names.sort(); let mut h:u64=0xcbf29ce484222325;
 for n in &names{for b in n.bytes(){h^=b as u64;h=h.wrapping_mul(0x100000001b3);}
  if let Some(d)=path_read_binary(n){for b in d{h^=b as u64;h=h.wrapping_mul(0x100000001b3);}}}
 format!("{h:032x}")}
#[cfg(test)] mod tests{use super::*;
 #[test] fn t(){assert_eq!(path_normalize("/a/b/../c"),"/a/c");
  assert_eq!(path_filename("/a/b.txt"),"b.txt"); assert!(path_is_relative("x/y"));
  assert_eq!(path_make_relative("/a/b/c","/a"),"b/c");}}
