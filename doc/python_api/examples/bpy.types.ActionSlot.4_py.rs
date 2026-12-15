//! List users of every action slot.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.ActionSlot.4.py";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: bpy.data.actions and ActionSlot.users() (listing logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct ActionSlot{ pub identifier:String, pub users:Vec<String> }
#[derive(Clone,Debug,PartialEq)] pub struct Action{ pub name:String, pub slots:Vec<ActionSlot> }
pub fn user_lines(actions:&[Action])->Vec<String>{
    let mut lines=vec!["Action & slot users:".to_string()];
    for action in actions{ for slot in &action.slots{
        lines.push(format!("{:<20} slot={:<12} users: {:?}",
            action.name,slot.identifier,slot.users)); } }
    lines }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn lines(){ let a=vec![Action{name:"Walk".into(),slots:vec![
        ActionSlot{identifier:"OBHero".into(),users:vec!["Hero".into()]}]}];
        assert!(user_lines(&a)[1].contains("slot=OBHero")); } }
