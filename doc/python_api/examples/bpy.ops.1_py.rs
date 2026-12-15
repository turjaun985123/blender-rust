//! Overriding context to delete all scene objects.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.ops.1.py";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: bpy context.temp_override and ops.object.delete (override logic over stand-ins)";
use std::collections::BTreeMap;
pub type ContextOverride=BTreeMap<String,Vec<String>>;
pub fn override_selected_with_scene(scene_objects:&[String])->ContextOverride{
    let mut ctx=ContextOverride::new(); // copy of current context as basis
    ctx.insert("selected_objects".into(),scene_objects.to_vec()); ctx }
pub fn delete_under_override(ctx:&ContextOverride)->Vec<String>{
    ctx.get("selected_objects").cloned().unwrap_or_default() }
pub const NOTES:[&str;2]=["copy actual context as basis",
    "overrides cover context members, not methods or Python functionality"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn deletes_all(){ let scene=vec!["A".to_string(),"B".to_string()];
        assert_eq!(delete_under_override(&override_selected_with_scene(&scene)),scene); } }
