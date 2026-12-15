//! Create action slot by keyframing, list slots.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.ActionSlot.1.py";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: bpy keyframe_insert and animation_data.action slots (slot logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct ActionSlot{ pub identifier:String,
    pub name_display:String, pub target_id_type:String }
#[derive(Clone,Debug,PartialEq)] pub struct Action{ pub name:String, pub slots:Vec<ActionSlot> }
pub fn slot_lines(action:&Action)->Vec<String>{ action.slots.iter().map(|s|
    format!("Slot Identifier {:?} with name {:?} targets ID type {:?}",
        s.identifier,s.name_display,s.target_id_type)).collect() }
pub const EXAMPLE_OBJECT:&str="Suzanne";
pub fn keyframe_creates_slot()->Vec<&'static str>{ vec![
    "objects[Suzanne].keyframe_insert(location, index=0)",
    "animation_data.action created with slot automatically"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn lines(){ let a=Action{name:"A".into(),slots:vec![ActionSlot{
        identifier:"OBSuzanne".into(),name_display:"Suzanne".into(),
        target_id_type:"OBJECT".into()}]};
        assert!(slot_lines(&a)[0].contains("OBSuzanne")); } }
