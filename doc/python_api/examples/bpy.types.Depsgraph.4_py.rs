//! Object.to_mesh() original vs evaluated.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Depsgraph.4.py";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written-partial: bpy depsgraph/to_mesh/to_mesh_clear (execute logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Object{ pub obj_type:String,
    pub verts_without_modifiers:usize, pub verts_with_modifiers:usize }
pub const BL_IDNAME:&str="object.object_to_mesh";
pub const CONVERTIBLE:[&str;5]=["MESH","CURVE","SURFACE","FONT","META"];
pub fn execute(object:Option<&Object>)->(&'static str,Vec<String>){
    match object{
        None=>("CANCELLED",vec!["No active mesh object to convert to mesh".into()]),
        Some(o) if !CONVERTIBLE.contains(&o.obj_type.as_str())=>
            ("CANCELLED",vec!["Object cannot be converted to mesh".into()]),
        Some(o)=>("FINISHED",vec![
            format!("{} in new mesh without modifiers.",o.verts_without_modifiers),
            "to_mesh_clear (original)".into(),
            format!("{} in new mesh with modifiers.",o.verts_with_modifiers),
            "to_mesh_clear (evaluated)".into()]) } }
pub const NOTES:[&str;3]=["result mesh owned by object, freed by to_mesh_clear",
    "temporary: cannot reference from main database (use new_from_object to persist)",
    "no geometry (camera) returns None"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn paths(){ assert_eq!(execute(None).0,"CANCELLED");
        let cam=Object{obj_type:"CAMERA".into(),verts_without_modifiers:0,verts_with_modifiers:0};
        assert_eq!(execute(Some(&cam)).0,"CANCELLED");
        let cube=Object{obj_type:"MESH".into(),verts_without_modifiers:8,verts_with_modifiers:26};
        assert_eq!(execute(Some(&cube)).1.len(),4); } }
