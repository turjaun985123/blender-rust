//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader_log.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader_log.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 66;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq,Eq)] pub enum Severity{Error,Warning,Note}
#[derive(Clone,Debug)] pub struct LogItem{pub row:i32,pub column:i32,
  pub file_name_and_error_line:String,pub severity:Option<Severity>}
impl Default for LogItem{fn default()->Self{Self{row:-1,column:-1,
  file_name_and_error_line:String::new(),severity:None}}}
fn skip_until<'a>(s:&'a str,c:char)->&'a str{match s.find(c){Some(i)=>&s[i..],None=>""}}
fn skip_separators<'a>(mut s:&'a str,seps:&str)->&'a str{
  while let Some(c)=s.chars().next(){if seps.contains(c){s=&s[c.len_utf8()..];}else{break;}}s}
fn at_number(s:&str)->bool{s.starts_with(|c:char|c.is_ascii_digit())}
fn parse_number(s:&str)->(i32,&str){let e=s.find(|c:char|!c.is_ascii_digit()).unwrap_or(s.len());
  (s[..e].parse().unwrap_or(-1),&s[e..])}
pub fn line_start_get(source:&str,row:i32)->usize{
  if row<=1{return 0;}let mut seen=1;
  for(i,c)in source.char_indices(){if c=='\n'{seen+=1;if seen==row{return i+1;}}}
  source.len() }
pub fn filename_get(source:&str,line_start:usize)->String{
  // Combined sources carry `#line <n> "<file>"` markers before each chunk;
  // scan backwards for the nearest marker.
  let before=&source[..line_start.min(source.len())];
  if let Some(pos)=before.rfind("#line "){
    let rest=&before[pos+6..];
    if let Some(q1)=rest.find('"'){if let Some(q2)=rest[q1+1..].find('"'){
      return rest[q1+1..q1+1+q2].to_string();}}}
  String::new() }
pub fn source_line_get(source:&str,line_start:usize)->usize{
  let before=&source[..line_start.min(source.len())];
  if let Some(pos)=before.rfind("#line "){
    let rest=before[pos+6..].trim_start();
    let num:String=rest.chars().take_while(|c|c.is_ascii_digit()).collect();
    if let Ok(base)=num.parse::<usize>(){
      let marker_line_end=before[pos..].find('\n').map(|i|pos+i+1).unwrap_or(before.len());
      let extra=before[marker_line_end..].matches('\n').count();
      return base+extra;}}
  before.matches('\n').count()+1 }
pub struct VkLogParser;
impl VkLogParser{
  pub fn skip_name<'a>(&self,line:&'a str)->&'a str{skip_until(line,':')}
  pub fn skip_severity_keyword<'a>(&self,line:&'a str,item:&mut LogItem)->&'a str{
    for(word,sev)in[("error",Severity::Error),("warning",Severity::Warning),("note",Severity::Note)]{
      if let Some(r)=line.strip_prefix(word){item.severity=Some(sev);return r;}}line}
  pub fn parse_line<'a>(&self,source_combined:&str,log_line:&'a str,item:&mut LogItem)->&'a str{
    let mut line=self.skip_name(log_line);
    line=skip_separators(line,":");
    if at_number(line){let(n,rest)=parse_number(line);item.row=n;line=skip_separators(rest,": ");}
    if at_number(line){let(n,rest)=parse_number(line);item.column=n;line=rest;}
    line=skip_separators(line,": ");
    line=self.skip_severity_keyword(line,item);
    line=skip_separators(line,": ");
    if item.row!=-1{
      let start=line_start_get(source_combined,item.row);
      let filename=filename_get(source_combined,start);
      let number=source_line_get(source_combined,start);
      item.file_name_and_error_line=format!("{}:{}",filename,number);
      if item.column!=-1{item.file_name_and_error_line+=&format!(":{}",item.column+1);}}
    line } }
#[cfg(test)] mod tests{use super::*;
 #[test] fn parses_shaderc_line(){let src="#line 10 \"foo.glsl\"\nvoid main(){}\nbad;\n";
  let p=VkLogParser;let mut item=LogItem::default();
  let msg=p.parse_line(src,"shader:3:5: error: undeclared identifier",&mut item);
  assert_eq!(msg,"undeclared identifier");assert_eq!(item.row,3);assert_eq!(item.column,5);
  assert_eq!(item.severity,Some(Severity::Error));
  assert!(item.file_name_and_error_line.starts_with("foo.glsl:"));}
 #[test] fn no_location(){let p=VkLogParser;let mut item=LogItem::default();
  let msg=p.parse_line("","shader: warning: unused",&mut item);
  assert_eq!(msg,"unused");assert_eq!(item.row,-1);}}
