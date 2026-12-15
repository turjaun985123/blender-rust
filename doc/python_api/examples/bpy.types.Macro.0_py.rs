//! Macro operator: translate then rotate active object.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Macro.0.py";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial: bpy Macro registration/define and ops call (macro steps over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct MacroStep{ pub operator:&'static str,
    pub properties:Vec<(&'static str,String)> }
pub const BL_IDNAME:&str="object.simple_macro";
pub const BL_LABEL:&str="Simple Transform Macro";
pub const BL_OPTIONS:[&str;2]=["REGISTER","UNDO"];
pub fn poll(has_active_object:bool)->bool{ has_active_object }
pub fn define_steps()->Vec<MacroStep>{ vec![
    MacroStep{operator:"transform.translate",properties:vec![
        ("value","(1.0, 0.0, 0.0)".into()),("constraint_axis","(True, False, False)".into())]},
    MacroStep{operator:"transform.rotate",properties:vec![
        ("value","0.785398".into()),("orient_axis","Z".into())]}] }
pub fn register_steps()->Vec<&'static str>{ vec![
    "register_class(OBJECT_OT_simple_macro)","define translate","define rotate"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn macro_steps(){ assert!(poll(true)); assert!(!poll(false));
        let steps=define_steps(); assert_eq!(steps.len(),2);
        assert_eq!(steps[1].properties[0].1,"0.785398"); } }
