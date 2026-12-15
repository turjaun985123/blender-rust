//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_import_objects.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_import_objects.hh";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap,BTreeSet};
pub type Vec3=[f32;3]; pub type Vec2=[f32;2];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GlobalVertices{
 pub vertices:Vec<Vec3>,pub uv_vertices:Vec<Vec2>,pub vert_normals:Vec<Vec3>,
 pub vertex_colors:Vec<Vec3>,pub vertex_weights:Vec<f32>,pub mrgb_block:Vec<Vec3>}
impl GlobalVertices{
 pub fn set_vertex_color(&mut self,index:usize,color:Vec3){
  if index>=self.vertex_colors.len(){self.vertex_colors.resize(index+1,[-1.,-1.,-1.]);}
  self.vertex_colors[index]=color;}
 pub fn set_vertex_weight(&mut self,index:usize,weight:f32){
  if index>=self.vertex_weights.len(){self.vertex_weights.resize(index+1,1.0);}
  self.vertex_weights[index]=weight;}
 pub fn has_vertex_color(&self,index:usize)->bool{index<self.vertex_colors.len()&&self.vertex_colors[index][0]>=0.}
 pub fn flush_mrgb_block(&mut self){
  if self.mrgb_block.is_empty(){return;}
  let start=if self.mrgb_block.len()<=self.vertices.len(){self.vertices.len()-self.mrgb_block.len()}else{0};
  if start==0{self.vertex_colors=std::mem::take(&mut self.mrgb_block);}
  else{self.vertex_colors.resize(start,[-1.,-1.,-1.]);let block=std::mem::take(&mut self.mrgb_block);self.vertex_colors.extend(block);}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FaceCorner{pub vert_index:i32,pub uv_vert_index:i32,pub vertex_normal_index:i32}
impl Default for FaceCorner{fn default()->Self{Self{vert_index:0,uv_vert_index:-1,vertex_normal_index:-1}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FaceElem{pub vertex_group_index:i32,pub material_index:i32,pub shaded_smooth:bool,pub start_index:i64,pub corner_count:i64}
impl Default for FaceElem{fn default()->Self{Self{vertex_group_index:-1,material_index:-1,shaded_smooth:false,start_index:0,corner_count:0}}}
#[derive(Clone,Debug,PartialEq)]
pub struct NurbsElement{pub group:String,pub degree:i32,pub range:Vec2,pub curv_indices:Vec<i32>,pub parm:Vec<f32>}
impl Default for NurbsElement{fn default()->Self{Self{group:String::new(),degree:0,range:[0.,1.],curv_indices:Vec::new(),parm:Vec::new()}}}
/// OB_MESH / OB_CURVES_LEGACY values from DNA_object_types.h.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]pub enum GeometryType{Mesh=1,Curve=2}
#[derive(Clone,Debug,PartialEq)]
pub struct Geometry{
 pub geom_type:GeometryType,pub geometry_name:String,
 pub group_indices:BTreeMap<String,i32>,pub group_order:Vec<String>,
 pub material_indices:BTreeMap<String,i32>,pub material_order:Vec<String>,
 pub vertex_index_min:i32,pub vertex_index_max:i32,pub vertices:BTreeSet<i32>,
 pub global_to_local_vertices:BTreeMap<i32,i32>,pub edges:Vec<[i32;2]>,
 pub face_corners:Vec<FaceCorner>,pub face_elements:Vec<FaceElem>,
 pub has_invalid_faces:bool,pub has_vertex_groups:bool,
 pub nurbs_element:NurbsElement,pub total_corner:i64}
impl Default for Geometry{fn default()->Self{Self{
 geom_type:GeometryType::Mesh,geometry_name:String::new(),group_indices:BTreeMap::new(),group_order:Vec::new(),
 material_indices:BTreeMap::new(),material_order:Vec::new(),vertex_index_min:i32::MAX,vertex_index_max:-1,
 vertices:BTreeSet::new(),global_to_local_vertices:BTreeMap::new(),edges:Vec::new(),face_corners:Vec::new(),
 face_elements:Vec::new(),has_invalid_faces:false,has_vertex_groups:false,nurbs_element:NurbsElement::default(),total_corner:0}}}
impl Geometry{
 pub fn vertex_count(&self)->usize{self.vertices.len()}
 pub fn track_vertex_index(&mut self,index:i32){self.vertices.insert(index);self.vertex_index_min=self.vertex_index_min.min(index);self.vertex_index_max=self.vertex_index_max.max(index);}
 pub fn track_all_vertices(&mut self,count:i32){for i in 0..count{self.vertices.insert(i);}self.vertex_index_min=0;self.vertex_index_max=count-1;}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn colors_and_mrgb(){let mut g=GlobalVertices::default();g.vertices=vec![[0.;3],[0.;3]];g.mrgb_block=vec![[1.,0.,0.]];g.flush_mrgb_block();assert!(!g.has_vertex_color(0));assert!(g.has_vertex_color(1));}
#[test]fn tracking(){let mut geo=Geometry::default();geo.track_vertex_index(5);geo.track_vertex_index(2);assert_eq!((geo.vertex_index_min,geo.vertex_index_max,geo.vertex_count()),(2,5,2));}
}
