//! Port of upstream Blender file `extern/gmock/src/gmock.cc` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 225 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/src/gmock.cc";
pub const ORIGINAL_LINES: u32 = 225;
pub const STATUS: &str = "written-partial: wide-char argv overload and gtest flagfile integration not ported";

#[derive(Clone,Debug)] pub struct GMockFlags{pub catch_leaked_mocks:bool,pub verbose:String,pub default_mock_behavior:i32}
impl Default for GMockFlags{fn default()->Self{Self{catch_leaked_mocks:true,verbose:"warning".into(),default_mock_behavior:1}}}
pub fn parse_flag_value<'a>(arg:&'a str,name:&str)->Option<&'a str>{
 let prefix=format!("--gmock_{}=",name); arg.strip_prefix(&prefix)}
pub fn parse_bool_flag(arg:&str,name:&str)->Option<bool>{
 parse_flag_value(arg,name).map(|v|matches!(v,"1"|"true"|"t"|"y"|"yes"))}
pub fn parse_int_flag(arg:&str,name:&str)->Option<i32>{
 parse_flag_value(arg,name).and_then(|v|v.parse().ok())}
/// InitGoogleMock: consume --gmock_* flags, return remaining argv.
pub fn init_google_mock(args:&[String],flags:&mut GMockFlags)->Vec<String>{
 let mut rest=Vec::new();
 for a in args{
  if let Some(v)=parse_bool_flag(a,"catch_leaked_mocks"){flags.catch_leaked_mocks=v;}
  else if let Some(v)=parse_flag_value(a,"verbose"){flags.verbose=v.to_string();}
  else if let Some(v)=parse_int_flag(a,"default_mock_behavior"){flags.default_mock_behavior=v;}
  else{rest.push(a.clone());} }
 rest}
pub fn default_reaction_name(behavior:i32)->&'static str{match behavior{0=>"allow",2=>"fail",_=>"warn"}}
#[cfg(test)] mod tests{use super::*;#[test]fn init(){
 let mut f=GMockFlags::default();
 let rest=init_google_mock(&["prog".into(),"--gmock_verbose=info".into(),"--gmock_catch_leaked_mocks=false".into(),"--gtest_filter=X".into()],&mut f);
 assert_eq!(rest,vec!["prog".to_string(),"--gtest_filter=X".to_string()]);
 assert_eq!(f.verbose,"info");assert!(!f.catch_leaked_mocks);}}
