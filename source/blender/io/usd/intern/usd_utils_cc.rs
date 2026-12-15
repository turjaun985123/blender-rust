//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_utils.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_utils.cc";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written";


use std::collections::HashSet;
/// Underscore always allowed. Unicode mode uses XID start/continue
/// (approximated by alphabetic/alphanumeric); ASCII mode letters, plus
/// digits after the first character.
pub fn is_safe_char(c:char,is_first:bool,allow_unicode:bool)->bool{
 if c=='_'{return true;}
 if allow_unicode{
  // XID_Start ~ alphabetic; XID_Continue also admits digits and marks.
  return if is_first{c.is_alphabetic()}else{c.is_alphanumeric()};
 }
 if is_first{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()}}
fn make_safe_identifier(name:&str,allow_unicode:bool)->String{
 if name.is_empty(){return "_".to_string();}
 let mut out=String::with_capacity(name.len()+1);
 let mut first=true;
 if name.chars().next().map_or(false,|c|c.is_ascii_digit()){
  out.push('_');first=false;
 }
 for c in name.chars(){
  out.push(if is_safe_char(c,first,allow_unicode){c}else{'_'});
  first=false;
 }
 out}
pub fn make_safe_name(name:&str,allow_unicode:bool)->String{make_safe_identifier(name,allow_unicode)}
/// Primvar names may be namespaced with colons; each token sanitized alone.
pub fn make_safe_primvar_name(name:&str,allow_unicode:bool)->String{
 let tokens:Vec<&str>=name.split(':').collect();
 if tokens.is_empty(){return "_".to_string();}
 tokens.iter().map(|t|make_safe_identifier(t,allow_unicode)).collect::<Vec<_>>().join(":")}
/// Append 2, 3, ... until the path is unused on the stage.
pub fn get_unique_path(existing:&HashSet<String>,path:&str)->String{
 let mut unique=path.to_string();let mut suffix=2;
 while existing.contains(&unique){unique=format!("{path}{suffix}");suffix+=1;}
 unique}
#[cfg(test)] mod tests{use super::*;
 #[test] fn safe_names(){
  assert_eq!(make_safe_name("",false),"_");
  assert_eq!(make_safe_name("9lives",false),"_9lives");
  assert_eq!(make_safe_name("a b-c.d",false),"a_b_c_d");
  assert_eq!(make_safe_name("_ok1",false),"_ok1");
  assert_eq!(make_safe_name("café",false),"caf_");
  assert_eq!(make_safe_name("café",true),"café");}
 #[test] fn primvar_names(){
  assert_eq!(make_safe_primvar_name("ns1:ns2:my var",false),"ns1:ns2:my_var");
  assert_eq!(make_safe_primvar_name("",false),"_");}
 #[test] fn unique_paths(){
  let existing:HashSet<String>=["/a","/a2","/a3"].iter().map(|s|s.to_string()).collect();
  assert_eq!(get_unique_path(&existing,"/a"),"/a4");
  assert_eq!(get_unique_path(&existing,"/b"),"/b");}}
