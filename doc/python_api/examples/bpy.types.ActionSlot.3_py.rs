//! Assign first suitable action slot.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.ActionSlot.3.py";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written-partial: bpy animation_data_create/action assignment (suitability logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct ActionSlot{ pub identifier:String, pub target_id_type:String }
pub fn suitable_slots<'a>(slots:&'a [ActionSlot],owner_id_type:&str)->Vec<&'a ActionSlot>{
    slots.iter().filter(|s|s.target_id_type==owner_id_type).collect() }
pub fn assign_first_suitable(slots:&[ActionSlot],owner_id_type:&str)->Result<String,String>{
    suitable_slots(slots,owner_id_type).first().map(|s|s.identifier.clone())
        .ok_or_else(||"expecting at least one suitable slot".to_string()) }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn first_compatible(){ let slots=vec![
        ActionSlot{identifier:"MESuzanne".into(),target_id_type:"MESH".into()},
        ActionSlot{identifier:"OBSuzanne".into(),target_id_type:"OBJECT".into()}];
        assert_eq!(assign_first_suitable(&slots,"OBJECT").unwrap(),"OBSuzanne");
        assert!(assign_first_suitable(&slots,"CAMERA").is_err()); } }
