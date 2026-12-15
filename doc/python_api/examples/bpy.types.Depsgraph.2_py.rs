//! Access original object from evaluated, check selection.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Depsgraph.2.py";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: bpy depsgraph evaluated_get/original/select_get (execute logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Object{ pub name:String, pub selected:bool }
pub const BL_IDNAME:&str="object.original_example";
pub const BL_LABEL:&str="DEG Access Original Object";
pub fn check_object_selected(object_eval_original:&Object)->bool{
    object_eval_original.selected }
pub fn execute(editable:&[Object])->(&'static str,Vec<String>){
    ("FINISHED",editable.iter().filter(|o|check_object_selected(o))
        .map(|o|format!("Object is selected: {}",o.name)).collect()) }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn selected_only(){ let objs=vec![
        Object{name:"A".into(),selected:true},Object{name:"B".into(),selected:false}];
        assert_eq!(execute(&objs).1,vec!["Object is selected: A".to_string()]); } }
