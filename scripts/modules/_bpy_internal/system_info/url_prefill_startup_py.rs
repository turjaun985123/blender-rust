//! Bug-report URL prefill (startup, standalone).
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/system_info/url_prefill_startup.py";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: subprocess blender --version and webbrowser omitted (output supplied as stand-in); parsing and URL construction ported";

use std::path::PathBuf;
pub const GPU_GUIDE:&str="Follow our guide to collect this information:\nhttps://developer.blender.org/docs/handbook/bug_reports/making_good_bug_reports/collect_system_information/";
pub const UNKNOWN:&str="<unknown>";
pub fn blender_bin_relative(os_type:&str)->PathBuf{match os_type{
 "Darwin"=>PathBuf::from("../../../../../../MacOS/Blender"),
 "Windows"=>PathBuf::from("../../../../../Blender.exe"),
 _=>PathBuf::from("../../../../../blender")}}
pub fn re_group_or_unknown(m:Option<&str>)->String{m.unwrap_or(UNKNOWN).to_string()}
fn search_line<'a>(text:&'a str,prefix:&str)->Option<&'a str>{
 text.lines().find_map(|l|l.trim_start().strip_prefix(prefix))}
#[derive(Clone,Debug,PartialEq)] pub struct VersionValues{pub version:String,pub branch:String,
 pub commit_date:String,pub commit_time:String,pub build_hash:String}
pub fn parse_version_output(text:&str)->VersionValues{VersionValues{
 version:re_group_or_unknown(search_line(text,"Blender ")),
 branch:re_group_or_unknown(search_line(text,"build branch: ")),
 commit_date:re_group_or_unknown(search_line(text,"build commit date: ")),
 commit_time:re_group_or_unknown(search_line(text,"build commit time: ")),
 build_hash:re_group_or_unknown(search_line(text,"build hash: "))}}
pub fn percent_encode(s:&str)->String{let mut out=String::new();
 for b in s.bytes(){match b{b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'_'|b'.'|b'-'|b'~'=>out.push(b as char),
  b' '=>out.push('+'),_=>out.push_str(&format!("%{b:02X}"))}}out}
pub fn url_from_blender(platform:&str,pointer_bits:u32,blender_output:&str)->String{
 let values=parse_version_output(blender_output);
 if [&values.version,&values.branch,&values.commit_date,&values.commit_time,&values.build_hash]
  .iter().all(|v|*v==UNKNOWN){return String::new();}
 let broken=format!("{}, branch: {}, commit date: {} {}, hash `{}`",
  values.version,values.branch,values.commit_date,values.commit_time,values.build_hash);
 let params=[("type","bug_report".to_string()),("project","blender".into()),
  ("os",format!("{platform} {pointer_bits} Bits")),("gpu",GPU_GUIDE.into()),
  ("broken_version",broken)];
 let query=params.iter().map(|(k,v)|format!("{}={}",percent_encode(k),percent_encode(v)))
  .collect::<Vec<_>>().join("&");
 format!("https://redirect.blender.org/?{query}")}
pub fn main_exit_code(url:&str)->i32{if url.is_empty(){1}else{0}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn parse(){let text="Blender 5.0.0\n\tbuild branch: main\n\tbuild hash: abc\n";
  let v=parse_version_output(text);assert_eq!(v.version,"5.0.0");assert_eq!(v.build_hash,"abc");
  assert_eq!(url_from_blender("Linux",64,""),"");}}
