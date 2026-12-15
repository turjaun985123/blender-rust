//! Object.to_curve() with and without modifiers.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Depsgraph.7.py";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: bpy depsgraph/to_curve/to_curve_clear (execute logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Object{ pub obj_type:String,
    pub splines_without:usize, pub splines_with:usize }
pub const BL_IDNAME:&str="object.object_to_curve";
pub const CONVERTIBLE:[&str;2]=["CURVE","FONT"];
pub fn execute(object:Option<&Object>)->(&'static str,Vec<String>){
    match object{
        None=>("CANCELLED",vec!["No active object to convert to curve".into()]),
        Some(o) if !CONVERTIBLE.contains(&o.obj_type.as_str())=>
            ("CANCELLED",vec!["Object cannot be converted to curve".into()]),
        Some(o)=>("FINISHED",vec![
            format!("{} splines in a new curve without modifiers.",o.splines_without),
            "to_curve_clear".into(),
            format!("{} splines in new curve with modifiers.",o.splines_with),
            "to_curve_clear".into()]) } }
pub const NOTES:[&str;3]=["depsgraph required, apply_modifiers defaults false",
    "text objects: modifiers never applied","result owned by object, freed by to_curve_clear"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn paths(){ let o=Object{obj_type:"FONT".into(),splines_without:2,splines_with:2};
        assert_eq!(execute(Some(&o)).1.len(),4); assert_eq!(execute(None).0,"CANCELLED"); } }
