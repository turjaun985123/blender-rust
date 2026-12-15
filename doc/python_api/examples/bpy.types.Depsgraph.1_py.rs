//! Access evaluated object state via depsgraph.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Depsgraph.1.py";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: bpy Operator/depsgraph evaluated_get (execute logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Object{ pub name:String, pub obj_type:String,
    pub evaluated_vertices:usize }
pub const BL_IDNAME:&str="object.evaluated_example";
pub const BL_LABEL:&str="DEG Access Evaluated Object";
pub fn execute(object:Option<&Object>)->(&'static str,String){
    match object{ Some(obj) if obj.obj_type=="MESH"=>
        ("FINISHED",format!("Number of evaluated vertices: {}",obj.evaluated_vertices)),
        _=>("CANCELLED","No active mesh object to get info from".into()) } }
pub fn register()->Vec<&'static str>{ vec!["register_class(OBJECT_OT_evaluated_example)"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn execute_paths(){ assert_eq!(execute(None).0,"CANCELLED");
        let o=Object{name:"Cube".into(),obj_type:"MESH".into(),evaluated_vertices:8};
        assert!(execute(Some(&o)).1.ends_with('8')); } }
