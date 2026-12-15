//! Object display preset menu and add/remove operator.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Menu.3.py";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written-partial: bpy Menu/AddPresetBase registration and panel prepend (preset spec/layout over stand-ins)";
pub const PRESET_SUBDIR:&str="object/display";
pub const PRESET_OPERATOR:&str="script.execute_preset";
pub const PRESET_MENU:&str="OBJECT_MT_display_presets";
pub const PRESET_LABEL:&str="Object Display Presets";
pub const PRESET_DEFINES:[&str;1]=["obj = bpy.context.object"];
pub const PRESET_VALUES:[&str;6]=["obj.display_type","obj.show_bounds",
    "obj.display_bounds_type","obj.show_name","obj.show_axis","obj.show_wire"];
pub const ADD_OPERATOR:&str="camera.object_display_preset_add";
#[derive(Clone,Debug,PartialEq)] pub struct PanelItem{ pub kind:&'static str,
    pub text:&'static str, pub icon:Option<&'static str>, pub remove_active:bool }
pub fn panel_func()->Vec<PanelItem>{ vec![
    PanelItem{kind:"menu",text:PRESET_LABEL,icon:None,remove_active:false},
    PanelItem{kind:"operator",text:"",icon:Some("ZOOM_IN"),remove_active:false},
    PanelItem{kind:"operator",text:"",icon:Some("ZOOM_OUT"),remove_active:true}] }
pub const CLASSES:[&str;2]=["OBJECT_MT_display_presets","AddPresetObjectDisplay"];
pub fn register_steps()->Vec<&'static str>{ vec![
    "register classes","OBJECT_PT_display.prepend(panel_func)"] }
pub fn unregister_steps()->Vec<&'static str>{ vec![
    "unregister classes","OBJECT_PT_display.remove(panel_func)"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn preset(){ assert_eq!(PRESET_VALUES.len(),6);
        assert!(panel_func()[2].remove_active); } }
