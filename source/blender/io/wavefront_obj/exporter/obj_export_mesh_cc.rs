//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_export_mesh.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_export_mesh.cc";
pub const ORIGINAL_LINES: u32 = 428;
pub const STATUS: &str = "written-partial: depsgraph evaluation, BMesh triangulation and axes-transform construction omitted; dedupe/smooth-group/face-order/deform-group logic implemented";

use std::collections::HashMap;
pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub const NOT_FOUND:i32=-1; pub const NEGATIVE_INIT:i32=-10;
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub name:String,pub vertices:Vec<Vec3>,pub edges:Vec<[i32;2]>,pub faces:Vec<Vec<i32>>,
 pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub sharp_faces:Vec<bool>,pub face_material:Vec<i32>,
 pub materials:Vec<Option<String>>,pub deform_groups:Vec<String>,pub vertex_group_weights:Vec<Vec<f32>>}
pub fn identity()->Mat4{let mut m=[[0.;4];4];for i in 0..4{m[i][i]=1.;}m}
pub fn determinant3(m:&Mat4)->f32{m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])-m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])+m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])}
#[derive(Clone,Debug)]
pub struct ObjMesh{pub object_name:String,pub mesh:Mesh,pub transform:Mat4,pub mirrored:bool,
 pub uv_coords:Vec<Vec2>,pub corner_to_uv:Vec<i32>,pub normal_coords:Vec<Vec3>,pub corner_to_normal:Vec<i32>,
 pub face_smooth_groups:Vec<i32>,pub tot_smooth_groups:i32,pub face_order:Vec<i32>}
impl ObjMesh{
 pub fn new(object_name:&str,mesh:Mesh,transform:Mat4)->Self{let mirrored=determinant3(&transform)<0.;
  Self{object_name:object_name.into(),mesh,transform,mirrored,uv_coords:Vec::new(),corner_to_uv:Vec::new(),
  normal_coords:Vec::new(),corner_to_normal:Vec::new(),face_smooth_groups:Vec::new(),tot_smooth_groups:NEGATIVE_INIT,face_order:Vec::new()}}
 pub fn clear(&mut self){self.uv_coords.clear();self.corner_to_uv.clear();self.normal_coords.clear();self.corner_to_normal.clear();self.face_order.clear();}
 pub fn tot_vertices(&self)->usize{self.mesh.vertices.len()}
 pub fn tot_faces(&self)->usize{self.mesh.faces.len()}
 pub fn tot_uv_vertices(&self)->usize{self.uv_coords.len()}
 pub fn tot_edges(&self)->usize{self.mesh.edges.len()}
 pub fn tot_materials(&self)->usize{self.mesh.materials.len()}
 pub fn tot_deform_groups(&self)->usize{self.mesh.deform_groups.len()}
 pub fn is_mirrored_transform(&self)->bool{self.mirrored}
 pub fn object_mesh_name(&self)->&str{&self.mesh.name}
 pub fn remap_face_index(&self,i:i32)->i32{if i<0||(i as usize)>=self.face_order.len(){i}else{self.face_order[i as usize]}}
 pub fn is_ith_face_smooth(&self,face:usize)->bool{!self.mesh.sharp_faces.get(face).copied().unwrap_or(false)}
 pub fn ith_smooth_group(&self,face:usize)->i32{self.face_smooth_groups.get(face).copied().unwrap_or(0)}
 pub fn calc_face_order(&mut self){let mut order:Vec<i32>=(0..self.mesh.faces.len()as i32).collect();
  order.sort_by_key(|&i|self.mesh.face_material.get(i as usize).copied().unwrap_or(0));self.face_order=order;}
 pub fn store_uv_coords_and_indices(&mut self){
  self.uv_coords.clear();self.corner_to_uv.clear();let mut map:HashMap<(i32,i32),i32>=HashMap::new();
  for uv in &self.mesh.corner_uvs{let key=((uv[0]*1e6).round()as i32,(uv[1]*1e6).round()as i32);
   let idx=*map.entry(key).or_insert_with(||{self.uv_coords.push(*uv);(self.uv_coords.len()-1)as i32});
   self.corner_to_uv.push(idx);}}
 pub fn store_normal_coords_and_indices(&mut self){
  self.normal_coords.clear();self.corner_to_normal.clear();let mut map:HashMap<(i32,i32,i32),i32>=HashMap::new();
  for n in &self.mesh.corner_normals{let r=round_float3(*n,4);let key=((r[0]*1e4)as i32,(r[1]*1e4)as i32,(r[2]*1e4)as i32);
   let idx=*map.entry(key).or_insert_with(||{self.normal_coords.push(r);(self.normal_coords.len()-1)as i32});
   self.corner_to_normal.push(idx);}}
 /// Smooth groups: connected smooth faces share a group (flood fill over
 /// shared edges); sharp faces get 0. Bitflag mode assigns powers of two.
 pub fn calc_smooth_groups(&mut self,use_bitflags:bool){
  let n=self.mesh.faces.len();let mut groups=vec![0i32;n];let mut next=1i32;
  let mut edge_faces:HashMap<(i32,i32),Vec<usize>>=HashMap::new();
  for(f,face)in self.mesh.faces.iter().enumerate(){for i in 0..face.len(){let a=face[i];let b=face[(i+1)%face.len()];
   edge_faces.entry((a.min(b),a.max(b))).or_default().push(f);}}
  for start in 0..n{if !self.is_ith_face_smooth(start)||groups[start]!=0{continue;}
   let id=if use_bitflags{1i32.checked_shl((next-1)as u32).unwrap_or(0)}else{next};next+=1;
   let mut stack=vec![start];groups[start]=id;
   while let Some(f)=stack.pop(){let face=self.mesh.faces[f].clone();
    for i in 0..face.len(){let a=face[i];let b=face[(i+1)%face.len()];
     if let Some(ns)=edge_faces.get(&(a.min(b),a.max(b))){for &nb in ns{
      if nb!=f&&self.is_ith_face_smooth(nb)&&groups[nb]==0{groups[nb]=id;stack.push(nb);}}}}}}
  self.tot_smooth_groups=next-1;self.face_smooth_groups=groups;}
 pub fn face_deform_group_index(&self,face:usize)->i32{
  if self.mesh.deform_groups.is_empty(){return NOT_FOUND;}
  let mut weights=vec![0f32;self.mesh.deform_groups.len()];
  if let Some(verts)=self.mesh.faces.get(face){for &v in verts{
   if let Some(w)=self.mesh.vertex_group_weights.get(v as usize){for(g,&x)in w.iter().enumerate(){if g<weights.len(){weights[g]+=x;}}}}}
  weights.iter().enumerate().max_by(|a,b|a.1.partial_cmp(b.1).unwrap()).map(|(i,&w)|if w>0.{i as i32}else{NOT_FOUND}).unwrap_or(NOT_FOUND)}
 pub fn triangulate(&mut self){let mut faces=Vec::new();
  for face in &self.mesh.faces{if face.len()<=3{faces.push(face.clone());}
   else{for i in 1..face.len()-1{faces.push(vec![face[0],face[i],face[i+1]]);}}}
  self.mesh.faces=faces;}
}
pub fn round_float(f:f32,digits:i32)->f32{let s=10f32.powi(digits);(f*s).round()/s}
pub fn round_float3(v:Vec3,digits:i32)->Vec3{[round_float(v[0],digits),round_float(v[1],digits),round_float(v[2],digits)]}

/// Axis conversion: permute/sign-flip coordinates so Blender +Y-forward/
/// +Z-up becomes the requested forward/up axes, scaled globally.
pub fn axis_vector(axis:i32)->Vec3{match axis{0=>[1.,0.,0.],1=>[0.,1.,0.],2=>[0.,0.,1.],3=>[-1.,0.,0.],4=>[0.,-1.,0.],_=>[0.,0.,-1.]}}
pub fn transform_point(p:Vec3,forward_axis:i32,up_axis:i32,global_scale:f32)->Vec3{
 // Blender X/Y/Z map to right/forward/up directions in file space.
 let f=axis_vector(forward_axis);let u=axis_vector(up_axis);
 let r=[f[1]*u[2]-f[2]*u[1],f[2]*u[0]-f[0]*u[2],f[0]*u[1]-f[1]*u[0]];
 [(r[0]*p[0]+f[0]*p[1]+u[0]*p[2])*global_scale,
  (r[1]*p[0]+f[1]*p[1]+u[1]*p[2])*global_scale,
  (r[2]*p[0]+f[2]*p[1]+u[2]*p[2])*global_scale]}
#[cfg(test)]mod tests{use super::*;
fn quad_mesh()->Mesh{Mesh{name:"m".into(),vertices:vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],[2.,0.,0.],[2.,1.,0.]],
 faces:vec![vec![0,1,2,3],vec![1,4,5,2]],corner_uvs:vec![[0.,0.],[1.,0.],[0.,0.]],..Default::default()}}
#[test]fn uv_dedupe(){let mut m=ObjMesh::new("o",quad_mesh(),identity());m.store_uv_coords_and_indices();assert_eq!(m.tot_uv_vertices(),2);assert_eq!(m.corner_to_uv,vec![0,1,0]);}
#[test]fn smooth_groups_connected(){let mut m=ObjMesh::new("o",quad_mesh(),identity());m.calc_smooth_groups(false);assert_eq!(m.face_smooth_groups,vec![1,1]);}
#[test]fn triangulate_quad(){let mut m=ObjMesh::new("o",quad_mesh(),identity());m.triangulate();assert_eq!(m.tot_faces(),4);}
#[test]fn axis_default_obj(){assert_eq!(transform_point([1.,2.,3.],5,1,1.),[1.,3.,-2.]);}
}
