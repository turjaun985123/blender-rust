//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_import_mesh.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_import_mesh.cc";
pub const ORIGINAL_LINES: u32 = 506;
pub const STATUS: &str = "written-partial: BKE mesh/object/material creation and validation omitted; geometry-to-mesh assembly implemented";

use std::collections::{BTreeMap,BTreeSet};
pub type Vec3=[f32;3]; pub type Vec2=[f32;2];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GlobalVertices{pub vertices:Vec<Vec3>,pub uv_vertices:Vec<Vec2>,pub vert_normals:Vec<Vec3>,pub vertex_colors:Vec<Vec3>}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct FaceCorner{pub vert_index:i32,pub uv_vert_index:i32,pub vertex_normal_index:i32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FaceElem{pub vertex_group_index:i32,pub material_index:i32,pub shaded_smooth:bool,pub start_index:i64,pub corner_count:i64}
impl Default for FaceElem{fn default()->Self{Self{vertex_group_index:-1,material_index:-1,shaded_smooth:false,start_index:0,corner_count:0}}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Geometry{pub name:String,pub group_order:Vec<String>,pub material_order:Vec<String>,
 pub vertices:BTreeSet<i32>,pub edges:Vec<[i32;2]>,pub face_corners:Vec<FaceCorner>,
 pub face_elements:Vec<FaceElem>,pub has_invalid_faces:bool}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub name:String,pub vertices:Vec<Vec3>,pub faces:Vec<Vec<i32>>,pub edges:Vec<[i32;2]>,
 pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub vertex_colors:Vec<[f32;4]>,
 pub material_indices:Vec<i32>,pub sharp_faces:Vec<bool>,pub materials:Vec<String>,
 pub vertex_groups:Vec<(String,Vec<(i32,f32)>)>}

/// Build a local mesh from parsed geometry: remap global vertex indices
/// to dense local ones, collect UVs/normals/colors/materials/groups.
pub fn create_mesh(geom:&Geometry,global:&GlobalVertices,use_vertex_groups:bool)->Mesh{
 let mut mesh=Mesh{name:geom.name.clone(),..Default::default()};
 let mut global_to_local:BTreeMap<i32,i32>=BTreeMap::new();
 for &gv in &geom.vertices{let local=mesh.vertices.len()as i32;global_to_local.insert(gv,local);
  mesh.vertices.push(global.vertices.get(gv as usize).copied().unwrap_or([0.;3]));
  let c=global.vertex_colors.get(gv as usize).copied().unwrap_or([-1.;3]);
  mesh.vertex_colors.push(if c[0]>=0.{[c[0],c[1],c[2],1.]}else{[1.,1.,1.,1.]});}
 for elem in &geom.face_elements{
  let corners=&geom.face_corners[elem.start_index as usize..(elem.start_index+elem.corner_count)as usize];
  mesh.faces.push(corners.iter().map(|c|global_to_local.get(&c.vert_index).copied().unwrap_or(0)).collect());
  for c in corners{
   mesh.corner_uvs.push(if c.uv_vert_index>=0{global.uv_vertices.get(c.uv_vert_index as usize).copied().unwrap_or([0.;2])}else{[0.;2]});
   mesh.corner_normals.push(if c.vertex_normal_index>=0{global.vert_normals.get(c.vertex_normal_index as usize).copied().unwrap_or([0.;3])}else{[0.;3]});}
  mesh.material_indices.push(elem.material_index.max(0));
  mesh.sharp_faces.push(!elem.shaded_smooth);
  if use_vertex_groups&&elem.vertex_group_index>=0{
   if let Some(name)=geom.group_order.get(elem.vertex_group_index as usize){
    let gi=match mesh.vertex_groups.iter().position(|(n,_)|n==name){Some(i)=>i,None=>{mesh.vertex_groups.push((name.clone(),Vec::new()));mesh.vertex_groups.len()-1}};
    let entry=&mut mesh.vertex_groups[gi];
    for c in corners{let local=global_to_local.get(&c.vert_index).copied().unwrap_or(0);
     if !entry.1.iter().any(|(v,_)|*v==local){entry.1.push((local,1.0));}}}}}
 mesh.materials=geom.material_order.clone();
 let mut edge_set:BTreeSet<(i32,i32)>=BTreeSet::new();
 for face in &mesh.faces{for i in 0..face.len(){let a=face[i];let b=face[(i+1)%face.len()];edge_set.insert((a.min(b),a.max(b)));}}
 for e in &geom.edges{if let (Some(&a),Some(&b))=(global_to_local.get(&e[0]),global_to_local.get(&e[1])){edge_set.insert((a.min(b),a.max(b)));}}
 mesh.edges=edge_set.into_iter().map(|(a,b)|[a,b]).collect();
 mesh}
pub fn has_normals(geom:&Geometry)->bool{geom.face_corners.iter().any(|c|c.vertex_normal_index>=0)}
/// Material name collision handling on import.
pub fn resolve_material_name(name:&str,existing:&[String],make_unique:bool)->String{
 if !existing.iter().any(|e|e==name)||!make_unique{return name.to_string();}
 let mut i=1;loop{let cand=format!("{}.{:03}",name,i);if !existing.iter().any(|e|e==&cand){return cand;}i+=1;}}

/// Drop degenerate faces (repeated vertex) before mesh creation.
pub fn fixup_invalid_faces(mesh:&mut Mesh)->usize{
 let before=mesh.faces.len();let mut keep=Vec::new();
 for(i,face)in mesh.faces.iter().enumerate(){
  let unique:BTreeSet<i32>=face.iter().copied().collect();
  if face.len()>=3&&unique.len()==face.len(){keep.push(i);}}
 mesh.faces=keep.iter().map(|&i|mesh.faces[i].clone()).collect();
 mesh.material_indices=keep.iter().map(|&i|mesh.material_indices.get(i).copied().unwrap_or(0)).collect();
 mesh.sharp_faces=keep.iter().map(|&i|mesh.sharp_faces.get(i).copied().unwrap_or(false)).collect();
 before-mesh.faces.len()}
#[cfg(test)]mod tests{use super::*;
fn sample()->(Geometry,GlobalVertices){
 let global=GlobalVertices{vertices:vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],[9.,9.,9.]],
  uv_vertices:vec![[0.,0.]],vert_normals:vec![[0.,0.,1.]],vertex_colors:vec![[1.,0.,0.]]};
 let geom=Geometry{name:"Tri".into(),group_order:vec!["grp".into()],material_order:vec!["Mat".into()],
  vertices:[0,1,2].into_iter().collect(),edges:vec![],
  face_corners:vec![FaceCorner{vert_index:0,uv_vert_index:0,vertex_normal_index:0},
   FaceCorner{vert_index:1,uv_vert_index:0,vertex_normal_index:0},
   FaceCorner{vert_index:2,uv_vert_index:0,vertex_normal_index:0}],
  face_elements:vec![FaceElem{vertex_group_index:0,material_index:0,shaded_smooth:true,start_index:0,corner_count:3}],
  has_invalid_faces:false};
 (geom,global)}
#[test]fn builds_local_mesh(){let(g,global)=sample();let m=create_mesh(&g,&global,true);
 assert_eq!(m.vertices.len(),3);assert_eq!(m.faces,vec![vec![0,1,2]]);assert_eq!(m.edges.len(),3);
 assert_eq!(m.vertex_groups.len(),1);assert!(!m.sharp_faces[0]);assert!(has_normals(&g));}
#[test]fn material_collision(){assert_eq!(resolve_material_name("Mat",&["Mat".into()],true),"Mat.001");
 assert_eq!(resolve_material_name("Mat",&["Mat".into()],false),"Mat");}
#[test]fn degenerate_dropped(){let mut m=Mesh{faces:vec![vec![0,1,2],vec![0,0,1]],material_indices:vec![0,0],sharp_faces:vec![false,false],..Default::default()};
 assert_eq!(fixup_invalid_faces(&mut m),1);assert_eq!(m.faces.len(),1);}
}
