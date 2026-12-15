//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_exporter.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_exporter.cc";
pub const ORIGINAL_LINES: u32 = 439;
pub const STATUS: &str = "written-partial: depsgraph evaluation, legacy-curve conversion and file streaming omitted; object classification, frame naming and export orchestration modelled";

#[derive(Clone,Debug,Default,PartialEq)]
pub struct ExportObject{pub name:String,pub kind:String,pub selected:bool,pub is_curve:bool,pub curve_is_nurbs_compatible:bool}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ExportPlan{pub mesh_objects:Vec<String>,pub nurbs_objects:Vec<String>,pub material_names:Vec<String>}
pub fn is_curve_nurbs_compatible(spline_kinds:&[&str])->bool{
 !spline_kinds.is_empty()&&spline_kinds.iter().all(|k|*k=="NURBS"||*k=="POLY")}
/// Classify scene objects into mesh-exportable vs NURBS-exportable,
/// honoring selection and the curves-as-nurbs option.
pub fn export_objects(objects:&[ExportObject],selected_only:bool,curves_as_nurbs:bool,export_materials:bool)->ExportPlan{
 let mut plan=ExportPlan::default();
 for o in objects{if selected_only&&!o.selected{continue;}
  if o.is_curve&&curves_as_nurbs&&o.curve_is_nurbs_compatible{plan.nurbs_objects.push(o.name.clone());}
  else{plan.mesh_objects.push(o.name.clone());}}
 if export_materials{plan.material_names=plan.mesh_objects.clone();}
 plan}
pub fn append_frame_to_filename(filepath:&str,frame:i32)->Option<String>{
 if filepath.is_empty(){return None;}
 let (base,ext)=filepath.rsplit_once('.').unwrap_or((filepath,"obj"));
 Some(format!("{}_{:04}.{}",base,frame,ext))}
pub fn export_frame_filename(filepath:&str,frame:i32,export_animation:bool)->String{
 if export_animation{append_frame_to_filename(filepath,frame).unwrap_or_else(||filepath.to_string())}
 else{filepath.to_string()}}
pub fn print_exception_error(message:&str)->String{format!("OBJ export failed: {}",message)}
#[cfg(test)]mod tests{use super::*;
#[test]fn classify(){let objs=vec![ExportObject{name:"Cube".into(),selected:true,..Default::default()},
 ExportObject{name:"Curve".into(),selected:true,is_curve:true,curve_is_nurbs_compatible:true,..Default::default()}];
 let plan=export_objects(&objs,false,true,true);assert_eq!(plan.mesh_objects,vec!["Cube"]);assert_eq!(plan.nurbs_objects,vec!["Curve"]);}
#[test]fn frame_names(){assert_eq!(export_frame_filename("a.obj",3,true),"a_0003.obj");assert_eq!(export_frame_filename("a.obj",3,false),"a.obj");}
#[test]fn nurbs_compat(){assert!(is_curve_nurbs_compatible(&["NURBS","POLY"]));assert!(!is_curve_nurbs_compatible(&["BEZIER"]));}
}
