//! Rust port of `extern/binreloc/binreloc.c`.
//! Third-party license: public domain (BinReloc, Hongli Lai). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/binreloc/binreloc.c";
pub const ORIGINAL_LINES: u32 = 766;
pub const STATUS: &str = "written-partial: /proc/self/maps parsing for library path and non-Linux fallbacks simplified to current_exe//proc/self/exe; path derivation logic implemented";

use std::path::{Path,PathBuf};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BrInitError { NoMem, OpenMaps, ReadMaps, InvalidMaps, Disabled }
static EXE_PATH: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);
/// br_init: locate the running executable. On Linux upstream parses
/// /proc/self/maps; here /proc/self/exe (same result) with current_exe
/// fallback. Returns 1 on success, 0 with `error` set on failure.
pub fn br_init(error:&mut Option<BrInitError>)->i32{
    let exe=std::fs::read_link("/proc/self/exe").ok()
        .or_else(||std::env::current_exe().ok());
    match exe { Some(p)=>{ *EXE_PATH.lock().unwrap()=Some(p); *error=None; 1 }
        None=>{ *error=Some(BrInitError::OpenMaps); 0 } }
}
/// br_init_lib: locate the shared library containing this code; without
/// maps parsing this falls back to the executable path.
pub fn br_init_lib(error:&mut Option<BrInitError>)->i32{ br_init(error) }
fn exe_path()->Option<PathBuf>{ EXE_PATH.lock().unwrap().clone() }
pub fn br_find_exe(default_exe:Option<&Path>)->Option<PathBuf>{
    exe_path().or_else(||default_exe.map(|p|p.to_path_buf())) }
pub fn br_dirname(path:&Path)->PathBuf{
    path.parent().map(|p|p.to_path_buf()).unwrap_or_else(||PathBuf::from("/")) }
pub fn br_find_exe_dir(default_dir:Option<&Path>)->Option<PathBuf>{
    br_find_exe(None).map(|e|br_dirname(&e)).or_else(||default_dir.map(|p|p.to_path_buf())) }
/// Prefix: parent of the bin directory containing the exe, if the exe
/// dir is named "bin"/"sbin"; otherwise the exe dir itself.
pub fn prefix_from_exe(exe:&Path)->PathBuf{
    let dir=br_dirname(exe);
    match dir.file_name().and_then(|n|n.to_str()){
        Some("bin")|Some("sbin")=>br_dirname(&dir), _=>dir }
}
pub fn br_find_prefix(default_prefix:Option<&Path>)->Option<PathBuf>{
    br_find_exe(None).map(|e|prefix_from_exe(&e)).or_else(||default_prefix.map(|p|p.to_path_buf())) }
fn find_dir(suffix:&str,default:Option<&Path>)->Option<PathBuf>{
    br_find_prefix(None).map(|p|p.join(suffix)).or_else(||default.map(|p|p.to_path_buf())) }
pub fn br_find_bin_dir(d:Option<&Path>)->Option<PathBuf>{ find_dir("bin",d) }
pub fn br_find_sbin_dir(d:Option<&Path>)->Option<PathBuf>{ find_dir("sbin",d) }
pub fn br_find_data_dir(d:Option<&Path>)->Option<PathBuf>{ find_dir("share",d) }
pub fn br_find_locale_dir(d:Option<&Path>)->Option<PathBuf>{ find_dir("share/locale",d) }
pub fn br_find_lib_dir(d:Option<&Path>)->Option<PathBuf>{ find_dir("lib",d) }
pub fn br_find_libexec_dir(d:Option<&Path>)->Option<PathBuf>{ find_dir("libexec",d) }
pub fn br_find_etc_dir(d:Option<&Path>)->Option<PathBuf>{ find_dir("etc",d) }
pub fn br_strcat(a:&str,b:&str)->String{ format!("{a}{b}") }
/// Join dir and file with exactly one separator.
pub fn br_build_path(dir:&str,file:&str)->String{
    if dir.is_empty() { return file.to_string(); }
    if dir.ends_with('/') { format!("{dir}{file}") } else { format!("{dir}/{file}") }
}
/// Parse one /proc/self/maps line, returning the pathname if present.
/// Format: addr perms offset dev inode pathname
pub fn parse_maps_line(line:&str)->Option<PathBuf>{
    let mut parts=line.split_whitespace();
    for _ in 0..5 { parts.next()?; }
    parts.next().map(PathBuf::from)
}
/// First executable mapping pathname in maps content (br_init_lib core).
pub fn find_lib_in_maps(maps:&str)->Option<PathBuf>{
    maps.lines().filter(|l| l.split_whitespace().nth(1).map(|p|p.contains('x')).unwrap_or(false))
        .find_map(parse_maps_line)
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn paths(){ assert_eq!(prefix_from_exe(Path::new("/opt/app/bin/blender")),PathBuf::from("/opt/app"));
   assert_eq!(prefix_from_exe(Path::new("/opt/app/blender")),PathBuf::from("/opt/app"));
   assert_eq!(br_build_path("/a/","b"),"/a/b"); assert_eq!(br_build_path("/a","b"),"/a/b");
   assert_eq!(br_strcat("a","b"),"ab"); assert_eq!(br_dirname(Path::new("/a/b/c")),PathBuf::from("/a/b")); }
 #[test] fn maps(){ let m="00400000-0040c000 r-xp 00000000 08:01 123 /usr/bin/app\n7f00-7f10 r--p 0 08:01 124 /lib/libc.so\n";
   assert_eq!(find_lib_in_maps(m),Some(PathBuf::from("/usr/bin/app"))); } }
