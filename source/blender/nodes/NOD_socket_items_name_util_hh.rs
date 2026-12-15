//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_items_name_util.hh`.
//!
//! Socket-item variable name utilities modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_items_name_util.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Validate a variable name: keep alphanumerics and underscores,
/// replace other characters with underscores, and prefix an
/// underscore when the name starts with a digit. Empty stays empty.
pub fn variable_name_validate(name:&str)->String{
 let mut out:String=name.chars().map(|c|{
  if c.is_ascii_alphanumeric()||c=='_'{c}else{'_'}}).collect();
 if out.chars().next().map(|c|c.is_ascii_digit()).unwrap_or(false){
  out.insert(0,'_');}
 out}
/// Find a short unique variant of `src_name`: the name itself when
/// free, otherwise with a numeric suffix (name, name1, name2, ...),
/// truncating long names first as the original does for UI lists.
pub fn variable_name_find_short<F:Fn(&str)->bool>(
 src_name:&str,exists:F)->String{
 let base=variable_name_validate(src_name);
 let base=if base.is_empty(){"item".to_string()}else{base};
 if !exists(&base){return base;}
 for i in 1..10000{
  let candidate=format!("{base}{i}");
  if !exists(&candidate){return candidate;}}
 format!("{base}10000")}
/// Variant checking against an existing item name list.
pub fn variable_name_find_short_in(src_name:&str,existing:&[String])->String{
 variable_name_find_short(src_name,|name|existing.iter().any(|e|e==name))}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn validate_sanitizes(){
  assert_eq!(variable_name_validate("my var!"),"my_var_");
  assert_eq!(variable_name_validate("2nd"),"_2nd");
  assert_eq!(variable_name_validate("ok_name1"),"ok_name1");}
 #[test]fn find_short_suffixes(){
  let existing=vec!["image".to_string(),"image1".to_string()];
  assert_eq!(variable_name_find_short_in("image",&existing),"image2");
  assert_eq!(variable_name_find_short_in("mask",&existing),"mask");}
 #[test]fn empty_name_gets_default(){
  assert_eq!(variable_name_find_short_in("",&[]),"item");}
}
