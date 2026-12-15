//! Manually create an action slot with ID-type prefix.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.ActionSlot.2.py";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written-partial: bpy.data.actions.new and slots.new (identifier logic over stand-ins)";
pub fn id_prefix(id_type:&str)->&'static str{ match id_type{
    "OBJECT"=>"OB","MESH"=>"ME",_=>"" } }
#[derive(Clone,Debug,PartialEq)] pub struct ActionSlot{ pub target_id_type:String,
    pub name_display:String, pub identifier:String }
pub fn new_slot(id_type:&str,name:&str)->ActionSlot{
    ActionSlot{target_id_type:id_type.into(),name_display:name.into(),
        identifier:format!("{}{}",id_prefix(id_type),name)} }
pub const ACTION_NAME:&str="SuzanneAction";
#[cfg(test)] mod tests{ use super::*;
    #[test] fn identifier(){ let s=new_slot("OBJECT","Suzanne");
        assert_eq!(s.identifier,"OBSuzanne");
        assert_eq!(new_slot("MESH","Suzanne").identifier,"MESuzanne"); } }
