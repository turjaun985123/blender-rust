//! Rust port of `source/blender/freestyle/intern/system/StringUtils.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/StringUtils.cpp";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written-partial: BLI_path_normalize approximated";
#[cfg(windows)] pub const DIR_SEP:&str="\\"; #[cfg(not(windows))] pub const DIR_SEP:&str="/";
#[cfg(windows)] pub const PATH_SEP:char=';'; #[cfg(not(windows))] pub const PATH_SEP:char=':';
pub fn normalize_path(p:&str)->String{let mut parts:Vec<&str>=Vec::new();for part in p.split('/'){match part{""|"." if !parts.is_empty()=>{}, ".."=>{parts.pop();}, _=>parts.push(part)}}parts.join("/")}
pub fn get_path_name(path:&str,base:&str)->Vec<String>{let mut out=vec![base.to_string()];
 for dir in path.split(PATH_SEP){let mut res=normalize_path(dir);if !base.is_empty(){res.push_str(DIR_SEP);res.push_str(base);}out.push(res);}out}
pub fn lt_str(a:&str,b:&str)->bool{a<b}
#[cfg(test)] mod tests{use super::*;#[test] fn paths(){assert_eq!(get_path_name("/a:/b","x").len(),3);}}
