//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_mesh.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_mesh.cc";
pub const ORIGINAL_LINES: u32 = 922;
pub const STATUS: &str = "written-partial: pxr UsdGeomMesh/subset authoring, BMesh triangulation, evaluated-mesh/modifier access, generic attribute and UV primvar authoring, skel binding authoring";


use std::collections::HashMap;
pub const SUBSURF_TYPE_CATMULL_CLARK:i32=0;
pub const SUBSURF_TYPE_SIMPLE:i32=1;
pub const SUBSURF_UV_SMOOTH_NONE:i32=0;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS:i32=1;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS:i32=2;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE:i32=3;
pub const SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES:i32=4;
pub const SUBSURF_UV_SMOOTH_ALL:i32=5;
pub const SUBSURF_BOUNDARY_SMOOTH_ALL:i32=0;
pub const SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS:i32=1;
pub fn crease_to_sharpness(crease:f32)->f32{crease*crease*10.0}
#[derive(Clone,Debug,Default)] pub struct Mesh{
 pub name:String,pub positions:Vec<[f32;3]>,pub face_offsets:Vec<usize>,
 pub corner_verts:Vec<i32>,pub edges:Vec<[i32;2]>,pub material_indices:Vec<i32>,
 pub crease_edge:Vec<f32>,pub crease_vert:Vec<f32>,
 pub normals:Vec<[f32;3]>,pub normals_domain:String,
 pub velocities:Vec<[f32;3]>,pub attributes:Vec<(String,String)>}
impl Mesh{pub fn faces_num(&self)->usize{self.face_offsets.len().saturating_sub(1)}}
#[derive(Clone,Copy,Debug,Default)] pub struct Subsurf{
 pub subdiv_type:i32,pub uv_smooth:i32,pub boundary_smooth:i32,pub disabled_temporary:bool}
#[derive(Clone,Copy,Debug,Default)] pub struct ExportParams{
 pub triangulate_meshes:bool,pub export_normals:bool,pub export_materials:bool,
 pub export_uvmaps:bool,pub export_armatures:bool,pub export_shapekeys:bool,
 pub subdiv_match:bool,pub rename_uvmaps:bool}
#[derive(Clone,Debug,Default,PartialEq)] pub struct UsdMeshData{
 pub points:Vec<[f32;3]>,pub face_vertex_counts:Vec<i32>,pub face_indices:Vec<i32>,
 pub crease_lengths:Vec<i32>,pub crease_vertex_indices:Vec<i32>,pub crease_sharpnesses:Vec<f32>,
 pub corner_indices:Vec<i32>,pub corner_sharpnesses:Vec<f32>,
 pub face_groups:HashMap<i16,Vec<i32>>}
pub fn get_geometry_data(mesh:&Mesh,need_face_groups:bool)->UsdMeshData{
 let mut data=UsdMeshData{points:mesh.positions.clone(),..Default::default()};
 for f in 0..mesh.faces_num(){
  data.face_vertex_counts.push((mesh.face_offsets[f+1]-mesh.face_offsets[f]) as i32);
 }
 data.face_indices=mesh.corner_verts.clone();
 for (i,edge) in mesh.edges.iter().enumerate(){
  let crease=mesh.crease_edge.get(i).copied().unwrap_or(0.0).clamp(0.0,1.0);
  if crease!=0.0{
   data.crease_vertex_indices.extend_from_slice(edge);
   data.crease_lengths.push(2);
   data.crease_sharpnesses.push(crease_to_sharpness(crease));
  }
 }
 for (i,&c) in mesh.crease_vert.iter().enumerate(){
  let crease=c.clamp(0.0,1.0);
  if crease!=0.0{
   data.corner_indices.push(i as i32);
   data.corner_sharpnesses.push(crease_to_sharpness(crease));
  }
 }
 if need_face_groups{
  for (face,&slot) in mesh.material_indices.iter().enumerate(){
   data.face_groups.entry(slot as i16).or_default().push(face as i32);
  }
 }
 data}
/// Fan triangulation of every face (stand-in for BMesh triangulation).
pub fn triangulate(mesh:&Mesh)->Mesh{
 let mut out=mesh.clone();out.face_offsets=vec![0];out.corner_verts=Vec::new();
 out.material_indices=Vec::new();
 for f in 0..mesh.faces_num(){
  let corners=&mesh.corner_verts[mesh.face_offsets[f]..mesh.face_offsets[f+1]];
  if corners.len()<3{continue;}
  for i in 1..corners.len()-1{
   out.corner_verts.extend_from_slice(&[corners[0],corners[i],corners[i+1]]);
   out.face_offsets.push(out.corner_verts.len());
   out.material_indices.push(mesh.material_indices.get(f).copied().unwrap_or(0));
  }
 }
 out}
pub fn get_subdiv_scheme(subsurf:Option<&Subsurf>,params:ExportParams)->&'static str{
 if let Some(s)=subsurf{
  if params.subdiv_match{
   return match s.subdiv_type{
    SUBSURF_TYPE_CATMULL_CLARK=>"catmullClark",
    SUBSURF_TYPE_SIMPLE=>"bilinear",_=>"none"};
  }
 }
 "none"}
pub fn face_varying_linear_interpolation(uv_smooth:i32)->Option<&'static str>{
 Some(match uv_smooth{
  SUBSURF_UV_SMOOTH_NONE=>"all",
  SUBSURF_UV_SMOOTH_PRESERVE_CORNERS=>"cornersOnly",
  SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS=>"cornersPlus1",
  SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE=>"cornersPlus2",
  SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES=>"boundaries",
  SUBSURF_UV_SMOOTH_ALL=>"none",_=>return None})}
pub fn interpolate_boundary(boundary_smooth:i32)->Option<&'static str>{
 Some(match boundary_smooth{
  SUBSURF_BOUNDARY_SMOOTH_ALL=>"edgeOnly",
  SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS=>"edgeAndCorner",_=>return None})}
pub fn convert_domain_to_usd(domain:&str)->Option<&'static str>{
 Some(match domain{"Corner"=>"faceVarying","Point"=>"vertex","Face"=>"uniform",_=>return None})}
pub const EXCLUDED_ATTRS:[&str;6]=["position","material_index","velocity","crease_vert","custom_normal","sharp_face"];
pub fn is_excluded_attr(name:&str,export_armatures:bool)->bool{
 if name.starts_with('.'){return true;}
 if EXCLUDED_ATTRS.contains(&name){return true;}
 if export_armatures&&name.starts_with("skel:"){return true;}
 false}
#[derive(Clone,Debug,Default,PartialEq)] pub struct UsdMesh{
 pub points:Vec<[f32;3]>,pub face_vertex_counts:Vec<i32>,pub face_vertex_indices:Vec<i32>,
 pub crease_lengths:Vec<i32>,pub crease_indices:Vec<i32>,pub crease_sharpnesses:Vec<f32>,
 pub corner_indices:Vec<i32>,pub corner_sharpnesses:Vec<f32>,
 pub extent:Option<([f32;3],[f32;3])>,pub subdivision_scheme:String,
 pub face_varying_linear_interpolation:Option<String>,pub interpolate_boundary:Option<String>,
 pub normals:Vec<[f32;3]>,pub normals_interpolation:Option<String>,
 pub velocities:Vec<[f32;3]>,pub material_binding:Option<String>,
 pub subsets:Vec<(String,Vec<i32>,String)>,pub double_sided:bool}
#[derive(Clone,Debug,Default)] pub struct UsdGenericMeshWriter{
 pub usd_path:String,pub params:ExportParams,pub frame_has_been_written:bool}
impl UsdGenericMeshWriter{
 pub fn new(usd_path:String,params:ExportParams)->Self{
  Self{usd_path,params,frame_has_been_written:false}}
 pub fn is_supported(visible:bool)->bool{visible}
 pub fn write_normals(&self,mesh:&Mesh,out:&mut UsdMesh){
  out.normals=mesh.normals.clone();
  out.normals_interpolation=Some(match mesh.normals_domain.as_str(){
   "Point"=>"vertex","Face"=>"uniform",_=>"faceVarying"}.into());}
 pub fn write_surface_velocity(&self,mesh:&Mesh,out:&mut UsdMesh){
  if !mesh.velocities.is_empty(){out.velocities=mesh.velocities.clone();}}
 pub fn assign_materials(&self,out:&mut UsdMesh,materials:&[Option<(String,bool)>],
  face_groups:&HashMap<i16,Vec<i32>>){
  if materials.is_empty(){return;}
  let mut bound:Option<String>=None;
  for m in materials.iter().flatten(){
   bound=Some(m.0.clone());out.double_sided=!m.1;
  }
  out.material_binding=bound;
  if face_groups.len()<2{return;}
  let mut slots:Vec<i16>=face_groups.keys().copied().collect();slots.sort();
  for slot in slots{
   if let Some(Some((name,_)))=materials.get(slot as usize){
    out.subsets.push((name.clone(),face_groups[&slot].clone(),name.clone()));
   }
  }}
 pub fn write_mesh(&mut self,mesh:&Mesh,subsurf:Option<&Subsurf>,
  materials:&[Option<(String,bool)>])->UsdMesh{
  let data=get_geometry_data(mesh,self.params.export_materials);
  let mut out=UsdMesh{
   points:data.points,face_vertex_counts:data.face_vertex_counts,
   face_vertex_indices:data.face_indices,
   crease_lengths:data.crease_lengths,crease_indices:data.crease_vertex_indices,
   crease_sharpnesses:data.crease_sharpnesses,
   corner_indices:data.corner_indices,corner_sharpnesses:data.corner_sharpnesses,
   ..Default::default()};
  if !out.points.is_empty(){
   let mut min=[f32::INFINITY;3];let mut max=[f32::NEG_INFINITY;3];
   for p in &out.points{for k in 0..3{min[k]=min[k].min(p[k]);max[k]=max[k].max(p[k]);}}
   out.extent=Some((min,max));
  }
  self.write_surface_velocity(mesh,&mut out);
  let scheme=get_subdiv_scheme(subsurf,self.params);
  out.subdivision_scheme=scheme.into();
  if self.params.export_normals&&scheme=="none"{self.write_normals(mesh,&mut out);}
  if !self.frame_has_been_written{
   if let Some(s)=subsurf{
    out.face_varying_linear_interpolation=
     face_varying_linear_interpolation(s.uv_smooth).map(|v|v.into());
    out.interpolate_boundary=interpolate_boundary(s.boundary_smooth).map(|v|v.into());
   }
   if self.params.export_materials{self.assign_materials(&mut out,materials,&data.face_groups);}
  }
  out}
 pub fn do_write(&mut self,mesh:Option<&Mesh>,subsurf:Option<&Subsurf>,
  materials:&[Option<(String,bool)>])->Option<UsdMesh>{
  let mesh=mesh?;
  let owned;
  let mesh=if self.params.triangulate_meshes{owned=triangulate(mesh);&owned}else{mesh};
  let out=self.write_mesh(mesh,subsurf,materials);
  self.frame_has_been_written=true;
  Some(out)}
}
#[derive(Clone,Debug,Default)] pub struct UsdMeshWriter{
 pub generic:UsdGenericMeshWriter,pub write_skinned_mesh:bool,pub write_blend_shapes:bool,
 pub skinning_method:Option<String>,pub blend_weight_samples:Vec<(f64,Vec<f32>)>,
 pub warnings:Vec<String>}
impl UsdMeshWriter{
 pub fn new(usd_path:String,params:ExportParams)->Self{
  Self{generic:UsdGenericMeshWriter::new(usd_path,params),..Default::default()}}
 pub fn set_skel_export_flags(&mut self,has_shape_keys:bool,has_armature_modifier:bool){
  self.write_blend_shapes=self.generic.params.export_shapekeys&&has_shape_keys;
  self.write_skinned_mesh=self.generic.params.export_armatures&&has_armature_modifier;}
 pub fn init_skinned_mesh(&mut self,armature_bones:&[String],dual_quaternion:bool)->bool{
  if armature_bones.is_empty(){
   self.warnings.push("No armature bones for skinned mesh".into());return false;}
  if dual_quaternion{self.skinning_method=Some("dualQuaternion".into());}
  true}
 pub fn add_shape_key_weights_sample(&mut self,time:f64,weights:Vec<f32>){
  self.blend_weight_samples.push((time,weights));}
 /// Skinned/blend-shape meshes write the rest mesh once; later frames only
 /// update blend-shape weights.
 pub fn do_write(&mut self,mesh:Option<&Mesh>,subsurf:Option<&Subsurf>,
  materials:&[Option<(String,bool)>],shape_weights:Option<(f64,Vec<f32>)>)->Option<UsdMesh>{
  if self.generic.frame_has_been_written&&(self.write_skinned_mesh||self.write_blend_shapes){
   if self.write_blend_shapes{
    if let Some((t,w))=shape_weights{self.add_shape_key_weights_sample(t,w);}
   }
   return None;
  }
  let out=self.generic.do_write(mesh,subsurf,materials);
  if self.write_blend_shapes{
   if let Some((t,w))=shape_weights{self.add_shape_key_weights_sample(t,w);}
  }
  out}
}
#[cfg(test)] mod tests{use super::*;
 fn quad()->Mesh{Mesh{positions:vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
  face_offsets:vec![0,4],corner_verts:vec![0,1,2,3],edges:vec![[0,1],[1,2]],
  crease_edge:vec![0.5,0.0],crease_vert:vec![1.0,0.0,0.0,0.0],
  material_indices:vec![0],normals:vec![[0.0,0.0,1.0];4],normals_domain:"Point".into(),
  ..Default::default()}}
 #[test] fn geometry_and_creases(){let d=get_geometry_data(&quad(),true);
  assert_eq!(d.face_vertex_counts,vec![4]);
  assert_eq!(d.crease_lengths,vec![2]);
  assert!((d.crease_sharpnesses[0]-2.5).abs()<1e-6);
  assert_eq!(d.corner_indices,vec![0]);}
 #[test] fn triangulated(){let t=triangulate(&quad());assert_eq!(t.faces_num(),2);}
 #[test] fn subdiv_tokens(){let s=Subsurf{subdiv_type:SUBSURF_TYPE_CATMULL_CLARK,
   uv_smooth:SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES,..Default::default()};
  let p=ExportParams{subdiv_match:true,..Default::default()};
  assert_eq!(get_subdiv_scheme(Some(&s),p),"catmullClark");
  assert_eq!(face_varying_linear_interpolation(s.uv_smooth),Some("boundaries"));}
 #[test] fn rest_mesh_once(){let p=ExportParams{export_shapekeys:true,..Default::default()};
  let mut w=UsdMeshWriter::new("/M".into(),p);w.set_skel_export_flags(true,false);
  assert!(w.do_write(Some(&quad()),None,&[],Some((1.0,vec![0.5]))).is_some());
  assert!(w.do_write(Some(&quad()),None,&[],Some((2.0,vec![0.75]))).is_none());
  assert_eq!(w.blend_weight_samples.len(),2);}}
