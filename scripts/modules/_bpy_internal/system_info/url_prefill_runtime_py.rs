//! Bug-report URL prefill (runtime).
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/system_info/url_prefill_runtime.py";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: bpy/gpu/platform queries omitted (values supplied via stand-in struct); bug-report URL construction ported";

#[derive(Clone,Debug,Default)] pub struct RuntimeInfo{pub platform:String,pub pointer_bits:u32,
 pub ghost_backend:String,pub gpu_renderer:String,pub gpu_vendor:String,pub gpu_version:String,
 pub gpu_backend:String,pub version_string:String,pub build_branch:String,
 pub build_commit_date:String,pub build_commit_time:String,pub build_hash:String}
pub fn percent_encode(s:&str)->String{let mut out=String::new();
 for b in s.bytes(){match b{b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'_'|b'.'|b'-'|b'~'=>out.push(b as char),
  b' '=>out.push('+'),_=>out.push_str(&format!("%{b:02X}"))}}out}
pub fn urlencode(params:&[(&str,String)])->String{
 params.iter().map(|(k,v)|format!("{}={}",percent_encode(k),percent_encode(v)))
  .collect::<Vec<_>>().join("&")}
pub fn title_case(s:&str)->String{let lower=s.to_lowercase();
 let mut c=lower.chars();match c.next(){Some(f)=>f.to_uppercase().collect::<String>()+c.as_str(),None=>String::new()}}
pub fn url_from_blender(info:&RuntimeInfo)->String{
 let mut os=format!("{} {} Bits",info.platform,info.pointer_bits);
 if info.ghost_backend!="NONE"&&info.ghost_backend!="DEFAULT"&&!info.ghost_backend.is_empty(){
  os.push_str(&format!(", {} UI",info.ghost_backend));}
 let mut gpu=format!("{} {} {}",info.gpu_renderer,info.gpu_vendor,info.gpu_version);
 if !matches!(info.gpu_backend.as_str(),"NONE"|"UNKNOWN"|"METAL"|""){
  gpu.push_str(&format!(" {} Backend",title_case(&info.gpu_backend)));}
 let broken=format!("{}, branch: {}, commit date: {} {}, hash: `{}`",
  info.version_string,info.build_branch,info.build_commit_date,info.build_commit_time,info.build_hash);
 let params=[("type","bug_report".into()),("project","blender".into()),
  ("os",os),("gpu",gpu),("broken_version",broken)];
 format!("https://redirect.blender.org/?{}",urlencode(&params))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn url(){let mut i=RuntimeInfo::default();
  i.platform="Linux".into();i.pointer_bits=64;i.version_string="5.0".into();
  assert!(url_from_blender(&i).starts_with("https://redirect.blender.org/?type=bug_report"));}}
