//! Temporary context override semantics (documentation only).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Context.temp_override.1.py";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: bpy Context.temp_override runtime (documented rules as data)";
pub const RULES:[&str;5]=[
    "window/area/region arguments must be consistent (region in area, area in window)",
    "overrides may be nested; members add to existing overrides",
    "members restored outside the context-manager scope",
    "exception: data no longer available leaves context as-is",
    "closing windows or loading a new file removes windowing data set before override"];
#[derive(Clone,Debug,Default,PartialEq)] pub struct OverrideStack{ pub layers:Vec<Vec<String>> }
impl OverrideStack{
    pub fn push(&mut self,members:&[&str]){
        self.layers.push(members.iter().map(|s|s.to_string()).collect()); }
    pub fn pop(&mut self){ self.layers.pop(); }
    pub fn active(&self)->Vec<String>{
        self.layers.iter().flatten().cloned().collect() } }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn nesting(){ let mut s=OverrideStack::default();
        s.push(&["window"]); s.push(&["area"]);
        assert_eq!(s.active().len(),2); s.pop(); assert_eq!(s.active(),vec!["window".to_string()]); } }
