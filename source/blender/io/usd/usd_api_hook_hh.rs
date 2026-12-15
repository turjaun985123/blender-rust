//! Rust equivalent of upstream `source/blender/io/usd/usd_api_hook.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/usd_api_hook.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

/// Registration data for a USD IO hook (Python class backed upstream).
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct UsdHook{pub idname:String,pub name:String,pub description:String}
pub const IDNAME_MAX:usize=64; pub const NAME_MAX:usize=64; pub const DESCRIPTION_MAX:usize=1024;
impl UsdHook{pub fn new(idname:&str,name:&str,description:&str)->Self{
 Self{idname:idname.chars().take(IDNAME_MAX-1).collect(),name:name.chars().take(NAME_MAX-1).collect(),description:description.chars().take(DESCRIPTION_MAX-1).collect()}}}
#[derive(Default)]
pub struct HookRegistry{hooks:Vec<UsdHook>}
impl HookRegistry{
 pub fn register(&mut self,hook:UsdHook){self.unregister(&hook.idname.clone());self.hooks.push(hook);}
 pub fn unregister(&mut self,idname:&str)->bool{let n=self.hooks.len();self.hooks.retain(|h|h.idname!=idname);self.hooks.len()!=n}
 pub fn find(&self,idname:&str)->Option<&UsdHook>{self.hooks.iter().find(|h|h.idname==idname)}
 pub fn len(&self)->usize{self.hooks.len()} pub fn is_empty(&self)->bool{self.hooks.is_empty()}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn registry(){let mut r=HookRegistry::default();r.register(UsdHook::new("MY_HOOK","My Hook","does things"));assert!(r.find("MY_HOOK").is_some());assert!(r.unregister("MY_HOOK"));assert!(r.is_empty());}
#[test]fn truncation(){let h=UsdHook::new(&"x".repeat(100),"n","d");assert_eq!(h.idname.len(),63);}
}
