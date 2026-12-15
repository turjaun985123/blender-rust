//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_string_pattern.hh`.
//!
//! String pattern predicate modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_string_pattern.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 89;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Pattern mode.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StringPatternMode{Exact,Wildcard}
impl StringPatternMode{
 pub fn from_int(v:i32)->Self{if v==1{Self::Wildcard}else{Self::Exact}}
 pub fn to_int(self)->i32{match self{Self::Exact=>0,Self::Wildcard=>1}}
}
/// Enum items for the mode (string_pattern_mode_items).
pub const STRING_PATTERN_MODE_ITEMS:&[(i32,&str,&str)]=&[
 (0,"EXACT","Exact"),(1,"WILDCARD","Wildcard")];
#[derive(Clone,Debug,PartialEq,Eq)]
enum PatternVariant{Exact(String),Wildcard{prefix:String,suffix:String}}
/// A predicate for strings: exact match, or a single `*` wildcard.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct StringPattern{full_pattern:String,variant:PatternVariant}
impl StringPattern{
 /// Create a pattern; invalid patterns return an error message.
 pub fn from_str(mode:StringPatternMode,pattern:&str)
  ->Result<Self,String>{
  match mode{
   StringPatternMode::Exact=>Ok(Self{
    full_pattern:pattern.to_string(),
    variant:PatternVariant::Exact(pattern.to_string())}),
   StringPatternMode::Wildcard=>{
    let parts:Vec<&str>=pattern.split('*').collect();
    if parts.len()>2{
     return Err("Only a single wildcard (*) is allowed".to_string());}
    if parts.len()==1{
     return Ok(Self{full_pattern:pattern.to_string(),
      variant:PatternVariant::Exact(pattern.to_string())});}
    Ok(Self{full_pattern:pattern.to_string(),
     variant:PatternVariant::Wildcard{
      prefix:parts[0].to_string(),suffix:parts[1].to_string()}})}}}
 pub fn match_str(&self,query:&str)->bool{
  match &self.variant{
   PatternVariant::Exact(pattern)=>pattern==query,
   PatternVariant::Wildcard{prefix,suffix}=>
    query.len()>=prefix.len()+suffix.len()
     &&query.starts_with(prefix.as_str())
     &&query.ends_with(suffix.as_str())}}
 /// The exact string when this is an exact pattern.
 pub fn exact_pattern(&self)->Option<&str>{
  match &self.variant{PatternVariant::Exact(p)=>Some(p),_=>None}}
 pub fn full_pattern(&self)->&str{&self.full_pattern}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn exact_match(){
  let p=StringPattern::from_str(StringPatternMode::Exact,"color").unwrap();
  assert!(p.match_str("color"));assert!(!p.match_str("color2"));
  assert_eq!(p.exact_pattern(),Some("color"));}
 #[test]fn wildcard_match(){
  let p=StringPattern::from_str(StringPatternMode::Wildcard,"col*or").unwrap();
  assert!(p.match_str("color"));assert!(p.match_str("colXYZor"));
  assert!(!p.match_str("col"));assert_eq!(p.exact_pattern(),None);}
 #[test]fn double_wildcard_rejected(){
  assert!(StringPattern::from_str(StringPatternMode::Wildcard,"a*b*c").is_err());}
 #[test]fn mode_round_trip(){
  assert_eq!(StringPatternMode::from_int(1).to_int(),1);
  assert_eq!(STRING_PATTERN_MODE_ITEMS.len(),2);}
}
