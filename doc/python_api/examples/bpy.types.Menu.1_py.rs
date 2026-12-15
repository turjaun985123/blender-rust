//! Select submenu with enum expansion and existing menu.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Menu.1.py";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: bpy Menu registration and wm.call_menu (draw layout over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub enum LayoutItem{
    Operator{operator:&'static str,text:&'static str,action:Option<&'static str>},
    OperatorMenuEnum{operator:&'static str,property:&'static str,text:&'static str},
    OperatorEnum{operator:&'static str,property:&'static str},
    Separator, Menu(&'static str) }
pub const BL_IDNAME:&str="OBJECT_MT_select_submenu"; pub const BL_LABEL:&str="Select";
pub fn draw()->Vec<LayoutItem>{ vec![
    LayoutItem::Operator{operator:"object.select_all",text:"Select/Deselect All",action:Some("TOGGLE")},
    LayoutItem::Operator{operator:"object.select_all",text:"Inverse",action:Some("INVERT")},
    LayoutItem::Operator{operator:"object.select_random",text:"Random",action:None},
    LayoutItem::OperatorMenuEnum{operator:"object.select_by_type",property:"type",text:"Select All by Type"},
    LayoutItem::Separator,
    LayoutItem::OperatorEnum{operator:"object.light_add",property:"type"},
    LayoutItem::Separator,
    LayoutItem::Menu("VIEW3D_MT_transform")] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn submenu(){ let items=draw(); assert_eq!(items.len(),8);
        assert_eq!(items[7],LayoutItem::Menu("VIEW3D_MT_transform")); } }
