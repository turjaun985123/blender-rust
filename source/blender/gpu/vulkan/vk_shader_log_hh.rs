//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader_log.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader_log.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 23;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq,Eq)] pub enum Severity{Error,Warning,Note,Unknown}
#[derive(Clone,Debug)] pub struct Cursor{pub row:i32,pub column:i32,pub file_name_and_error_line:String}
impl Default for Cursor{fn default()->Self{Self{row:-1,column:-1,file_name_and_error_line:String::new()}}}
#[derive(Clone,Debug,Default)] pub struct GpuLogItem{pub cursor:Cursor,pub severity:Option<Severity>,pub message:String}
pub struct VkLogParser;
impl VkLogParser{
  pub fn skip_name<'a>(&self,line:&'a str)->&'a str{
    match line.find(':'){Some(i)=>&line[i..],None=>""}}
  pub fn skip_severity_keyword<'a>(&self,line:&'a str,item:&mut GpuLogItem)->&'a str{
    for (word,sev) in [("error",Severity::Error),("warning",Severity::Warning),("note",Severity::Note)]{
      if let Some(rest)=line.strip_prefix(word){item.severity=Some(sev);return rest;}}
    line } }
pub fn skip_separators<'a>(mut s:&'a str,seps:&str)->&'a str{
  while let Some(c)=s.chars().next(){if seps.contains(c){s=&s[c.len_utf8()..];}else{break;}}s}
pub fn at_number(s:&str)->bool{s.chars().next().map(|c|c.is_ascii_digit()).unwrap_or(false)}
pub fn parse_number(s:&str)->(i32,&str){let end=s.find(|c:char|!c.is_ascii_digit()).unwrap_or(s.len());
  (s[..end].parse().unwrap_or(-1),&s[end..])}
#[cfg(test)] mod tests{use super::*;
 #[test] fn helpers(){let p=VkLogParser;assert_eq!(p.skip_name("shader:12: error"),":12: error");
  let mut item=GpuLogItem::default();
  assert_eq!(p.skip_severity_keyword("warning: x",&mut item),": x");
  assert_eq!(item.severity,Some(Severity::Warning));
  assert_eq!(parse_number("42: rest"),(42,": rest"));assert!(at_number("7x"));}}
