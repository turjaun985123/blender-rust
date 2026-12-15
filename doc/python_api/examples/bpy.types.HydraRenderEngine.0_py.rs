//! Custom USD Hydra render engine delegate.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.HydraRenderEngine.0.py";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: bpy HydraRenderEngine, pxr.Plug plugin registration and render passes (settings logic)";
use std::collections::BTreeMap;
pub const BL_IDNAME:&str="CUSTOM_HYDRA_RENDERER";
pub const BL_LABEL:&str="Custom Hydra Renderer";
pub const BL_DELEGATE_ID:&str="HdCustomRendererPlugin";
pub const BL_USE_MATERIALX:bool=true;
pub const PLUGIN_PATH:&str="/path/to/plugin";
#[derive(Clone,Debug,PartialEq)] pub enum Setting{ Bool(bool), Int(i64), Text(&'static str) }
pub fn get_render_settings()->BTreeMap<&'static str,Setting>{
    BTreeMap::from([("myBoolean",Setting::Bool(true)),("myValue",Setting::Int(8)),
        ("aovToken:Depth",Setting::Text("depth"))]) }
pub fn register_steps()->Vec<&'static str>{ vec![
    "expose_bundled_modules()","pxr.Plug.Registry().RegisterPlugins(['/path/to/plugin'])"] }
pub fn update_steps()->Vec<&'static str>{ vec!["super().update(data, depsgraph)"] }
pub fn update_render_passes(use_pass_z:bool)->Vec<(&'static str,u32,&'static str,&'static str)>{
    if use_pass_z{vec![("Depth",1,"Z","VALUE")]}else{vec![]} }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn settings_and_pass(){ assert_eq!(get_render_settings().len(),3);
        assert_eq!(update_render_passes(true).len(),1);
        assert!(update_render_passes(false).is_empty()); } }
