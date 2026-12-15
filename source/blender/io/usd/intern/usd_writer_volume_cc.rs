//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_volume.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_volume.cc";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written-partial: OpenVDB load/save and pxr UsdVol authoring omitted; animated check, VDB path construction and relative-path logic implemented";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ModifierType{Nodes,VolumeDisplace,MeshToVolume,Other}
#[derive(Clone,Debug,Default)]
pub struct Volume{pub name:String,pub filepath:String,pub is_sequence:bool,pub grids:Vec<String>,pub bounds_min:[f32;3],pub bounds_max:[f32;3]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct VolumePrim{pub path:String,pub extent:([f32;3],[f32;3]),pub field_name:String,pub file_path:String}
pub fn has_varying_modifiers(mods:&[ModifierType])->bool{mods.iter().any(|m|matches!(m,ModifierType::Nodes|ModifierType::VolumeDisplace|ModifierType::MeshToVolume))}
pub fn check_is_animated(v:&Volume,mods:&[ModifierType])->bool{v.is_sequence||has_varying_modifiers(mods)}
pub fn integer_digits(mut n:i64)->usize{let mut d=1;while n.abs()>=10{n/=10;d+=1;}d}
/// `<usd_dir>/volumes/<name>[frame].vdb`; frame padded to at least 2 digits
/// or the width of the scene end frame.
pub fn construct_vdb_file_path(usd_filepath:&str,volume_name:&str,frame:Option<i32>,scene_end_frame:i32)->Option<String>{
 let (dir,file)=usd_filepath.rsplit_once('/')?;if dir.is_empty()||file.is_empty(){return None;}
 let mut name=volume_name.to_string();
 if let Some(f)=frame{let width=integer_digits(scene_end_frame as i64).max(2);name.push_str(&format!("{:0width$}",f,width=width));}
 Some(format!("{}/volumes/{}.vdb",dir,name))}
/// Blender-style `//relative` path to USD relative path (`./...`).
pub fn construct_vdb_relative_file_path(blender_rel:&str)->Option<String>{
 let rest=blender_rel.strip_prefix("//")?;
 let norm=normalize_path(&rest.replace('\\',"/"));
 if norm.starts_with('.'){Some(norm)}else{Some(format!("./{}",norm))}}
pub fn normalize_path(p:&str)->String{
 let mut parts:Vec<&str>=Vec::new();
 for seg in p.split('/'){match seg{""|"." =>{}, ".."=>{if parts.last().map(|s|*s!="..").unwrap_or(false){parts.pop();}else{parts.push(seg);}} s=>parts.push(s)}}
 parts.join("/")}
pub fn resolve_vdb_file(v:&Volume,has_modifiers:bool,usd_filepath:&str,frame:Option<i32>,end_frame:i32,frame_filepath:&str)->Option<String>{
 if v.filepath.is_empty()||has_modifiers{construct_vdb_file_path(usd_filepath,&v.name,frame,end_frame)}
 else if frame_filepath.is_empty(){None}else{Some(frame_filepath.to_string())}}
pub fn do_write(v:&Volume,mods:&[ModifierType],usd_filepath:&str,relative_paths:bool,frame:Option<i32>,end_frame:i32,frame_filepath:&str)->Option<VolumePrim>{
 let mut path=resolve_vdb_file(v,has_varying_modifiers(mods),usd_filepath,frame,end_frame,frame_filepath)?;
 if relative_paths{if let Some(rel)=construct_vdb_relative_file_path(&path){path=rel;}}
 Some(VolumePrim{path:format!("/{}",v.name),extent:(v.bounds_min,v.bounds_max),field_name:v.grids.first().cloned().unwrap_or_else(||"density".into()),file_path:path})}
#[cfg(test)]mod tests{use super::*;
#[test]fn varying(){assert!(has_varying_modifiers(&[ModifierType::MeshToVolume]));assert!(!has_varying_modifiers(&[ModifierType::Other]));}
#[test]fn vdb_path(){assert_eq!(construct_vdb_file_path("/tmp/out.usd","smoke",Some(3),250).unwrap(),"/tmp/volumes/smoke003.vdb");assert_eq!(construct_vdb_file_path("/tmp/out.usd","smoke",None,10).unwrap(),"/tmp/volumes/smoke.vdb");}
#[test]fn relative(){assert_eq!(construct_vdb_relative_file_path("//volumes/a.vdb").unwrap(),"./volumes/a.vdb");assert_eq!(construct_vdb_relative_file_path("//../a.vdb").unwrap(),"../a.vdb");assert!(construct_vdb_relative_file_path("/abs/a.vdb").is_none());}
}
