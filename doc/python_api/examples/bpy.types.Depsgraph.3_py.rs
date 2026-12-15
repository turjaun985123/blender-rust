//! Iterate depsgraph object instances with matrices.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Depsgraph.3.py";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written-partial: bpy depsgraph.object_instances (iteration/formatting over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Instance{ pub name:String, pub is_instance:bool,
    pub matrix_world:String }
pub const BL_IDNAME:&str="object.object_instances";
pub fn execute(instances:&[Instance])->(&'static str,Vec<String>){
    ("FINISHED",instances.iter().map(|i|if i.is_instance{
        format!("Instance of {} at {}",i.name,i.matrix_world)
    }else{ format!("Object {} at {}",i.name,i.matrix_world) }).collect()) }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn lines(){ let inst=vec![
        Instance{name:"Cube".into(),is_instance:false,matrix_world:"I".into()},
        Instance{name:"Cube".into(),is_instance:true,matrix_world:"T".into()}];
        let lines=execute(&inst).1;
        assert!(lines[0].starts_with("Object")); assert!(lines[1].starts_with("Instance")); } }
