//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_utils.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_utils.hh";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";


use std::collections::HashSet;
/// Declaration surface; implementations live in the .cc equivalent.
pub fn is_safe_char(c:char,is_first:bool,allow_unicode:bool)->bool{
 if c=='_'{return true;}
 if allow_unicode{return if is_first{c.is_alphabetic()}else{c.is_alphanumeric()};}
 if is_first{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()}}
pub fn make_safe_name(name:&str,allow_unicode:bool)->String{
 if name.is_empty(){return "_".into();}
 let mut out=String::new();let mut first=true;
 if name.chars().next().map_or(false,|c|c.is_ascii_digit()){out.push('_');first=false;}
 for c in name.chars(){out.push(if is_safe_char(c,first,allow_unicode){c}else{'_'});first=false;}
 out}
pub fn make_safe_primvar_name(name:&str,allow_unicode:bool)->String{
 if name.is_empty(){return "_".into();}
 name.split(':').map(|t|make_safe_name(t,allow_unicode)).collect::<Vec<_>>().join(":")}
pub fn get_unique_path(existing:&HashSet<String>,path:&str)->String{
 let mut unique=path.to_string();let mut suffix=2;
 while existing.contains(&unique){unique=format!("{path}{suffix}");suffix+=1;}
 unique}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_eq!(make_safe_name("1 a-b",false),"_1_a_b");
 assert_eq!(make_safe_primvar_name("ns:my var",false),"ns:my_var");}}
