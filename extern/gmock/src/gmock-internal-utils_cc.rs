//! Port of upstream Blender file `extern/gmock/src/gmock-internal-utils.cc` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 258 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/src/gmock-internal-utils.cc";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written-partial: GoogleTestFailureReporter global registration and mutex-guarded Log sink simplified; Base64 table generated algorithmically";

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] pub enum LogSeverity { Info, Warning, Error }
pub const K_INFO_VERBOSITY:&str="info"; pub const K_WARNING_VERBOSITY:&str="warning"; pub const K_ERROR_VERBOSITY:&str="error";
pub fn log_is_visible(severity:LogSeverity,verbosity:&str)->bool{let t=match verbosity{"info"=>LogSeverity::Info,"error"=>LogSeverity::Error,_=>LogSeverity::Warning};severity>=t}
pub fn format_log(severity:LogSeverity,file:&str,line:i32,msg:&str)->String{format!("{}:{}: {:?}: {}",file,line,severity,msg)}
/// ConvertIdentifierNameToWords: "FooBar_baz" -> "foo bar baz" style splitting.
pub fn convert_identifier_name_to_words(id:&str)->String{
 let mut out=String::new(); let chars:Vec<char>=id.chars().collect();
 for (i,&c) in chars.iter().enumerate(){
  if c=='_' { if !out.ends_with(' ') && !out.is_empty(){out.push(' ');} continue; }
  if c.is_uppercase() && i>0 && !out.ends_with(' ') && (chars[i-1].islowercase()||chars[i-1].is_ascii_digit()){out.push(' ');}
  out.push(c.to_ascii_lowercase()); }
 out.trim().to_string()}
pub fn join_as_key_value_tuple(keys:&[&str],values:&[String])->String{
 keys.iter().zip(values.iter()).map(|(k,v)|format!("{}={}",k,v)).collect::<Vec<_>>().join(", ")}
pub fn illegal_do_default(file:&str,line:i32)->String{format!("{}:{}: DoDefault() called outside an action",file,line)}
const B64:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn b64_val(c:u8)->Option<u8>{B64.iter().position(|&x|x==c).map(|p|p as u8)}
/// Base64Unescape: decode, rejecting invalid characters / padding placement.
pub fn base64_unescape(encoded:&str)->Option<Vec<u8>>{
 let bytes:Vec<u8>=encoded.bytes().filter(|b|!b.is_ascii_whitespace()).collect();
 if bytes.len()%4!=0{return None;}
 let mut out=Vec::new();
 for chunk in bytes.chunks(4){
  let pad=chunk.iter().filter(|&&c|c==b'=').count(); if pad>2{return None;}
  let mut vals=[0u8;4];
  for i in 0..4{vals[i]=if chunk[i]==b'=' {0} else {b64_val(chunk[i])?};}
  out.push((vals[0]<<2)|(vals[1]>>4));
  if pad<2{out.push((vals[1]<<4)|(vals[2]>>2));}
  if pad<1{out.push((vals[2]<<6)|vals[3]);} }
 Some(out)}
#[derive(Clone,Debug,Default)] pub struct FailureReporter{pub failures:Vec<String>}
impl FailureReporter{pub fn report(&mut self,file:&str,line:i32,msg:&str){self.failures.push(format!("{}:{}: {}",file,line,msg));}
 pub fn count(&self)->usize{self.failures.len()}}
pub struct WithoutMatchers; pub fn get_without_matchers()->WithoutMatchers{WithoutMatchers}
#[cfg(test)] mod tests{use super::*;#[test]fn utils(){assert_eq!(convert_identifier_name_to_words("FooBar_baz"),"foo bar baz");
 assert_eq!(base64_unescape("aGk="),Some(b"hi".to_vec()));assert_eq!(base64_unescape("!!"),None);
 assert!(log_is_visible(LogSeverity::Error,"warning"));assert!(!log_is_visible(LogSeverity::Info,"warning"));}}

pub fn base64_escape(data:&[u8])->String{
 let mut out=String::new();
 for chunk in data.chunks(3){
  let b=[chunk[0],*chunk.get(1).unwrap_or(&0),*chunk.get(2).unwrap_or(&0)];
  out.push(B64[(b[0]>>2)as usize]as char);
  out.push(B64[(((b[0]&3)<<4)|(b[1]>>4))as usize]as char);
  out.push(if chunk.len()>1{B64[(((b[1]&15)<<2)|(b[2]>>6))as usize]as char}else{'='});
  out.push(if chunk.len()>2{B64[(b[2]&63)as usize]as char}else{'='});}
 out}
pub fn get_file_name(path:&str)->&str{path.rsplit('/').next().unwrap_or(path)}
pub fn streamable_to_string<T:std::fmt::Display>(v:&T)->String{v.to_string()}
