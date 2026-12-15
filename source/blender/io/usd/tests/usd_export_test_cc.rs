//! Rust equivalent of upstream `source/blender/io/usd/tests/usd_export_test.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/tests/usd_export_test.cc";
pub const ORIGINAL_LINES: u32 = 403;
pub const STATUS: &str = "written-partial: .blend fixture loading and pxr stage read-back omitted; safe-name utilities and export-comparison logic implemented as pure tests";

/// Make a USD-identifier-safe name. Non-identifier chars become `_`;
/// a leading digit (or empty result) gains a `_` prefix. With
/// `allow_unicode`, Unicode alphanumeric chars are kept.
pub fn make_safe_name(name:&str,allow_unicode:bool)->String{
 let mut out=String::new();
 for c in name.chars(){let ok=if allow_unicode{c.is_alphanumeric()||c=='_'}else{c.is_ascii_alphanumeric()||c=='_'};out.push(if ok{c}else{'_'});}
 if out.is_empty()||out.chars().next().map(|c|c.is_ascii_digit()).unwrap_or(false){out.insert(0,'_');}
 out}
/// Primvar variant: `:` namespace separators are preserved, but a
/// trailing/leading colon still needs a following identifier char.
pub fn make_safe_primvar_name(name:&str,allow_unicode:bool)->String{
 let mut out=String::new();
 for c in name.chars(){let ok=c==':'||if allow_unicode{c.is_alphanumeric()||c=='_'}else{c.is_ascii_alphanumeric()||c=='_'};out.push(if ok{c}else{'_'});}
 if out.is_empty()||out.chars().next().map(|c|c.is_ascii_digit()).unwrap_or(false){out.insert(0,'_');}
 if out.starts_with(':'){out.insert(0,'_');}
 if out.ends_with(':'){out.push('_');}
 out}

#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshPrim{pub path:String,pub points:Vec<[f32;3]>,pub face_counts:Vec<i32>,pub face_indices:Vec<i32>}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ShaderPrim{pub path:String,pub shader_id:String,pub inputs:std::collections::BTreeMap<String,f32>,pub asset_path:String}
pub fn first_child_mesh<'a>(prims:&'a [MeshPrim],parent:&str)->Option<&'a MeshPrim>{prims.iter().find(|p|p.path.starts_with(parent)&&p.path.len()>parent.len())}
pub fn compare_mesh_counts(mesh_verts:usize,mesh_faces:usize,prim:&MeshPrim)->bool{prim.points.len()==mesh_verts&&prim.face_counts.len()==mesh_faces}
pub fn compare_bsdf(base_color:[f32;3],roughness:f32,prim:&ShaderPrim)->bool{
 (prim.inputs.get("diffuseColor_r").copied().unwrap_or(-1.)-base_color[0]).abs()<1e-6
 &&(prim.inputs.get("roughness").copied().unwrap_or(-1.)-roughness).abs()<1e-6}
#[cfg(test)]mod tests{use super::*;
#[test]fn safe_names(){assert_eq!(make_safe_name("",false),"_");assert_eq!(make_safe_name("|",false),"_");assert_eq!(make_safe_name("1Test",false),"_1Test");assert_eq!(make_safe_name("test:test",false),"test_test");assert_eq!(make_safe_name("Test",true),"Test");}
#[test]fn safe_primvar(){assert_eq!(make_safe_primvar_name("test:test",false),"test:test");assert_eq!(make_safe_primvar_name("test:",false),"test:_");assert_eq!(make_safe_primvar_name("",false),"_");}
#[test]fn mesh_compare(){let p=MeshPrim{path:"/Rain".into(),points:vec![[0.;3]],face_counts:vec![3],face_indices:vec![0,0,0]};assert!(compare_mesh_counts(1,1,&p));assert!(first_child_mesh(&[p],"/").is_some());}
}
