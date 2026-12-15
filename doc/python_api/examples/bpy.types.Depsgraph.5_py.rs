//! meshes.new_from_object() persistent evaluated mesh.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Depsgraph.5.py";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written-partial: bpy depsgraph/new_from_object (execute logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Object{ pub obj_type:String, pub evaluated_vertices:usize }
pub const BL_IDNAME:&str="object.mesh_from_object";
pub const CONVERTIBLE:[&str;5]=["MESH","CURVE","SURFACE","FONT","META"];
pub fn execute(object:Option<&Object>)->(&'static str,String){
    match object{
        None=>("CANCELLED","No active mesh object to convert to mesh".into()),
        Some(o) if !CONVERTIBLE.contains(&o.obj_type.as_str())=>
            ("CANCELLED","Object cannot be converted to mesh".into()),
        Some(o)=>("FINISHED",format!(
            "{} in new mesh, and is ready for use!",o.evaluated_vertices)) } }
pub const NOTES:[&str;2]=["mesh added to main database, references remapped to original",
    "no geometry returns None"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn paths(){ let o=Object{obj_type:"CURVE".into(),evaluated_vertices:12};
        assert!(execute(Some(&o)).1.contains("12")); } }
