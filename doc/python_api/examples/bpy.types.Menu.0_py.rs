//! Basic select menu.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Menu.0.py";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written-partial: bpy Menu registration and wm.call_menu (draw layout over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct MenuItem{ pub operator:&'static str,
    pub text:&'static str, pub action:Option<&'static str> }
pub const BL_IDNAME:&str="OBJECT_MT_select_test"; pub const BL_LABEL:&str="Select";
pub fn draw()->Vec<MenuItem>{ vec![
    MenuItem{operator:"object.select_all",text:"Select/Deselect All",action:Some("TOGGLE")},
    MenuItem{operator:"object.select_all",text:"Inverse",action:Some("INVERT")},
    MenuItem{operator:"object.select_random",text:"Random",action:None}] }
pub const OPERATOR_CONTEXT:&str="EXEC_REGION_WIN";
#[cfg(test)] mod tests{ use super::*;
    #[test] fn menu(){ assert_eq!(draw().len(),3);
        assert_eq!(draw()[0].action,Some("TOGGLE")); } }
