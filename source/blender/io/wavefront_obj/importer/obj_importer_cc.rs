//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_importer.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_importer.cc";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: Main/collection/object creation omitted; geometry dispatch and collection naming modelled";

#[derive(Clone,Debug,Default,PartialEq)]
pub struct ParsedGeometry{pub name:String,pub is_curve:bool,pub vertex_count:usize,pub face_count:usize}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ImportPlan{pub mesh_objects:Vec<String>,pub curve_objects:Vec<String>,pub collections:Vec<String>}
pub fn collection_path(geometry_name:&str,separator:char)->Vec<String>{
 if separator=='\0'{return Vec::new();}
 match geometry_name.rfind(separator){Some(pos)=>geometry_name[..pos].split(separator)
  .filter(|s|!s.is_empty()).map(|s|s.to_string()).collect(),None=>Vec::new()}}
pub fn importer_geometry(geometries:&[ParsedGeometry])->Vec<ParsedGeometry>{geometries.to_vec()}
pub fn importer_main(geometries:&[ParsedGeometry],separator:char)->ImportPlan{
 let mut plan=ImportPlan::default();
 for g in geometries{
  if g.is_curve{plan.curve_objects.push(g.name.clone());}else{plan.mesh_objects.push(g.name.clone());}
  for col in collection_path(&g.name,separator){
   if !plan.collections.contains(&col){plan.collections.push(col);}}}
 plan}
/// Clamp-size scaling: scale so the largest dimension equals clamp_size
/// (0 disables clamping).
pub fn clamp_scale(max_dimension:f32,clamp_size:f32)->f32{
 if clamp_size<=0.||max_dimension<=0.{1.0}else{clamp_size/max_dimension}}
#[cfg(test)]mod tests{use super::*;
#[test]fn plan(){let gs=vec![ParsedGeometry{name:"Col/Cube".into(),..Default::default()},
 ParsedGeometry{name:"Curve".into(),is_curve:true,..Default::default()}];
 let plan=importer_main(&gs,'/');assert_eq!(plan.mesh_objects.len(),1);assert_eq!(plan.curve_objects.len(),1);
 assert_eq!(plan.collections,vec!["Col"]);}
#[test]fn clamp(){assert_eq!(clamp_scale(4.,2.),0.5);assert_eq!(clamp_scale(4.,0.),1.);}
}
