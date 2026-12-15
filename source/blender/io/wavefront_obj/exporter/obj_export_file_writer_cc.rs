//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_export_file_writer.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_export_file_writer.cc";
pub const ORIGINAL_LINES: u32 = 820;
pub const STATUS: &str = "written-partial: parallel chunked output and path_reference file copying omitted; OBJ/MTL serialization implemented as pure string functions";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2];
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct IndexOffsets{pub vertex_offset:i32,pub uv_vertex_offset:i32,pub normal_offset:i32}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshData{pub object_name:String,pub mesh_name:String,pub vertices:Vec<Vec3>,pub colors:Vec<Vec3>,
 pub faces:Vec<Vec<i32>>,pub face_uv:Vec<Vec<i32>>,pub face_normals:Vec<Vec<i32>>,pub uv_coords:Vec<Vec2>,
 pub normal_coords:Vec<Vec3>,pub edges:Vec<[i32;2]>,pub loose_edges:Vec<usize>,pub materials:Vec<Option<String>>,
 pub face_material:Vec<i32>,pub face_smooth_group:Vec<i32>,pub mirrored:bool}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct CurvesData{pub name:String,pub points:Vec<Vec3>,pub degree:i32,pub knots:Vec<f32>,pub cyclic:bool}
pub fn spaces_to_underscores(name:&str)->String{name.replace(' ',"_")}
pub fn basename(path:&str)->&str{path.rsplit(['/', '\\']).next().unwrap_or(path)}

#[derive(Clone,Debug,Default,PartialEq)]
pub struct MtlTexMap{pub translation:Vec3,pub scale:Vec3,pub image_path:String}
impl MtlTexMap{pub fn is_valid(&self)->bool{!self.image_path.is_empty()}}
#[derive(Clone,Debug,PartialEq)]
pub struct MtlMaterial{pub name:String,pub spec_exponent:f32,pub ambient_color:Vec3,pub color:Vec3,pub spec_color:Vec3,
 pub emission_color:Vec3,pub ior:f32,pub alpha:f32,pub transmit_color:Vec3,pub roughness:f32,pub metallic:f32,
 pub sheen:f32,pub cc_thickness:f32,pub cc_roughness:f32,pub aniso:f32,pub aniso_rot:f32,pub illum_mode:i32,
 pub texture_maps:Vec<MtlTexMap>,pub normal_strength:f32}
impl Default for MtlMaterial{fn default()->Self{Self{name:String::new(),spec_exponent:-1.,ambient_color:[-1.;3],color:[-1.;3],
 spec_color:[-1.;3],emission_color:[-1.;3],ior:-1.,alpha:-1.,transmit_color:[-1.;3],roughness:-1.,metallic:-1.,
 sheen:-1.,cc_thickness:-1.,cc_roughness:-1.,aniso:-1.,aniso_rot:-1.,illum_mode:-1,
 texture_maps:vec![MtlTexMap{translation:[0.;3],scale:[1.;3],image_path:String::new()};10],normal_strength:-1.}}}
pub const TEX_MAP_NAMES:&[&str]=&["map_Kd","map_Pm","map_Ks","map_Ns","map_Pr","map_Ps","map_refl","map_Ke","map_d","map_Bump"];
pub const CHUNK_SIZE:usize=32768;
pub fn calc_chunk_count(count:usize)->usize{count.div_ceil(CHUNK_SIZE)}
pub fn write_header(version:&str)->String{format!("# Blender {}\n# www.blender.org\n",version)}
pub fn write_mtllib_name(mtl_filepath:&str)->String{format!("mtllib {}\n",basename(mtl_filepath))}
pub fn write_object_name(mesh:&MeshData,object_groups:bool)->String{
 if object_groups{format!("g {}_{}\n",spaces_to_underscores(&mesh.object_name),spaces_to_underscores(&mesh.mesh_name))}
 else{format!("o {}\n",spaces_to_underscores(&mesh.object_name))}}
pub fn write_vertex_coords(mesh:&MeshData,write_colors:bool)->String{let mut s=String::new();
 for(i,v)in mesh.vertices.iter().enumerate(){
  if write_colors&&i<mesh.colors.len(){let c=mesh.colors[i];s.push_str(&format!("v {:.6} {:.6} {:.6} {:.4} {:.4} {:.4}\n",v[0],v[1],v[2],c[0],c[1],c[2]));}
  else{s.push_str(&format!("v {:.6} {:.6} {:.6}\n",v[0],v[1],v[2]));}}s}
pub fn write_uv_coords(mesh:&MeshData)->String{mesh.uv_coords.iter().map(|u|format!("vt {:.6} {:.6}\n",u[0],u[1])).collect()}
pub fn write_normals(mesh:&MeshData)->String{mesh.normal_coords.iter().map(|n|format!("vn {:.4} {:.4} {:.4}\n",n[0],n[1],n[2])).collect()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum FaceWriterKind{VertUvNormal,VertNormal,VertUv,Vert}
pub fn face_writer_kind(has_uv:bool,has_normals:bool)->FaceWriterKind{match(has_uv,has_normals){
 (true,true)=>FaceWriterKind::VertUvNormal,(false,true)=>FaceWriterKind::VertNormal,
 (true,false)=>FaceWriterKind::VertUv,(false,false)=>FaceWriterKind::Vert}}
fn ordered<T:Copy>(v:&[T],flip:bool)->Vec<T>{if flip{v.iter().rev().copied().collect()}else{v.to_vec()}}
pub fn write_face(off:&IndexOffsets,verts:&[i32],uvs:&[i32],normals:&[i32],flip:bool,kind:FaceWriterKind)->String{
 let vs=ordered(verts,flip);let us=ordered(uvs,flip);let ns=ordered(normals,flip);let mut s="f".to_string();
 for(i,&v)in vs.iter().enumerate(){let v=v+off.vertex_offset+1;
  match kind{FaceWriterKind::VertUvNormal=>s.push_str(&format!(" {}/{}/{}",v,us.get(i).copied().unwrap_or(0)+off.uv_vertex_offset+1,ns.get(i).copied().unwrap_or(0)+off.normal_offset+1)),
  FaceWriterKind::VertNormal=>s.push_str(&format!(" {}//{}",v,ns.get(i).copied().unwrap_or(0)+off.normal_offset+1)),
  FaceWriterKind::VertUv=>s.push_str(&format!(" {}/{}",v,us.get(i).copied().unwrap_or(0)+off.uv_vertex_offset+1)),
  FaceWriterKind::Vert=>s.push_str(&format!(" {}",v))}}
 s.push('\n');s}
/// Faces with smooth/material group changes emitted on transitions.
pub fn write_face_elements(mesh:&MeshData,off:&IndexOffsets,export_materials:bool,export_smooth_groups:bool)->String{
 let kind=face_writer_kind(!mesh.uv_coords.is_empty(),!mesh.normal_coords.is_empty());
 let mut s=String::new();let mut prev_smooth:Option<i32>=None;let mut prev_mat:Option<i32>=None;
 for(i,face)in mesh.faces.iter().enumerate(){
  if export_smooth_groups{let g=mesh.face_smooth_group.get(i).copied().unwrap_or(0);
   if prev_smooth!=Some(g){s.push_str(&format!("s {}\n",g));prev_smooth=Some(g);}}
  if export_materials&&!mesh.materials.is_empty(){let m=mesh.face_material.get(i).copied().unwrap_or(0).max(0);
   if prev_mat!=Some(m){if let Some(Some(name))=mesh.materials.get(m as usize){s.push_str(&format!("usemtl {}\n",spaces_to_underscores(name)));}prev_mat=Some(m);}}
  s.push_str(&write_face(off,face,mesh.face_uv.get(i).map(|v|v.as_slice()).unwrap_or(&[]),
   mesh.face_normals.get(i).map(|v|v.as_slice()).unwrap_or(&[]),mesh.mirrored,kind));}
 s}
pub fn write_edges_indices(mesh:&MeshData,off:&IndexOffsets)->String{
 mesh.loose_edges.iter().filter_map(|&i|mesh.edges.get(i)).map(|e|format!("l {} {}\n",e[0]+off.vertex_offset+1,e[1]+off.vertex_offset+1)).collect()}
pub fn write_nurbs_curve(curves:&CurvesData,vertex_offset:i32)->String{
 let mut s=String::new();
 s.push_str(&format!("o {}\n",spaces_to_underscores(&curves.name)));
 s.push_str("cstype bspline\n");s.push_str(&format!("deg {}\n",curves.degree));
 s.push_str("curv");
 if let (Some(&first),Some(&last))=(curves.knots.first(),curves.knots.last()){s.push_str(&format!(" {:.6} {:.6}",first,last));}
 for i in 0..curves.points.len(){s.push_str(&format!(" {}",i as i32+vertex_offset+1));}
 s.push('\n');s.push_str("parm u");
 for k in &curves.knots{s.push_str(&format!(" {:.6}",k));}
 s.push_str("\nend\n");s}
fn f3(tag:&str,v:Vec3)->String{format!("{} {:.6} {:.6} {:.6}\n",tag,v[0],v[1],v[2])}
fn f1(tag:&str,v:f32)->String{format!("{} {:.6}\n",tag,v)}
pub fn write_bsdf_properties(m:&MtlMaterial,write_pbr:bool)->String{let mut s=String::new();
 let valid=|i:usize|m.texture_maps.get(i).map(|t|t.is_valid()).unwrap_or(false);
 if !write_pbr{if !valid(3){s.push_str(&f1("Ns",m.spec_exponent));}s.push_str(&f3("Ka",m.ambient_color));}
 if !valid(0){s.push_str(&f3("Kd",m.color));}
 if !valid(2){s.push_str(&f3("Ks",m.spec_color));}
 if !valid(7){s.push_str(&f3("Ke",m.emission_color));}
 s.push_str(&f1("Ni",m.ior));
 if !valid(8){s.push_str(&f1("d",m.alpha));}
 s.push_str(&format!("illum {}\n",m.illum_mode));
 if write_pbr{
  if !valid(4)&&m.roughness>=0.{s.push_str(&f1("Pr",m.roughness));}
  if !valid(1)&&m.metallic>=0.{s.push_str(&f1("Pm",m.metallic));}
  if !valid(5)&&m.sheen>=0.{s.push_str(&f1("Ps",m.sheen));}
  if m.cc_thickness>=0.{s.push_str(&f1("Pc",m.cc_thickness));}
  if m.cc_roughness>=0.{s.push_str(&f1("Pcr",m.cc_roughness));}
  if m.aniso>=0.{s.push_str(&f1("aniso",m.aniso));}
  if m.aniso_rot>=0.{s.push_str(&f1("anisor",m.aniso_rot));}
  if m.transmit_color.iter().any(|&v|v>0.){s.push_str(&f3("Tf",m.transmit_color));}}
 s}
pub fn is_pbr_map(key:usize)->bool{matches!(key,1|4|5)}
pub fn is_non_pbr_map(key:usize)->bool{matches!(key,3|6)}
pub fn write_texture_map(m:&MtlMaterial,key:usize)->String{
 let tex=&m.texture_maps[key];let mut options=String::new();
 if tex.translation!=[0.;3]{options.push_str(&format!(" -o {} {} {}",tex.translation[0],tex.translation[1],tex.translation[2]));}
 if tex.scale!=[1.;3]{options.push_str(&format!(" -s {} {} {}",tex.scale[0],tex.scale[1],tex.scale[2]));}
 if key==9&&m.normal_strength>0.0001{options.push_str(&format!(" -bm {}",m.normal_strength));}
 format!("{}{} {}\n",TEX_MAP_NAMES[key],options,tex.image_path.replace('\\',"/"))}
pub fn write_materials(materials:&[MtlMaterial],blen_filepath:&str,version:&str,write_pbr:bool)->String{
 if materials.is_empty(){return String::new();}
 let mut sorted:Vec<&MtlMaterial>=materials.iter().collect();sorted.sort_by(|a,b|a.name.cmp(&b.name));
 let mut s=format!("# Blender {} MTL File: '{}'\n# www.blender.org\n",version,basename(blen_filepath));
 for m in sorted{s.push('\n');s.push_str(&format!("newmtl {}\n",m.name));s.push_str(&write_bsdf_properties(m,write_pbr));
  for key in 0..10{if !m.texture_maps[key].is_valid(){continue;}
   if !write_pbr&&is_pbr_map(key){continue;} if write_pbr&&is_non_pbr_map(key){continue;}
   s.push_str(&write_texture_map(m,key));}}
 s}
/// De-duplicating material collection; returns per-slot indices (-1 empty).
pub fn add_materials(existing:&mut Vec<MtlMaterial>,slots:&[Option<MtlMaterial>])->Vec<i32>{
 slots.iter().map(|slot|match slot{None=>-1,Some(m)=>{
  if let Some(i)=existing.iter().position(|e|e.name==m.name){i as i32}
  else{existing.push(m.clone());(existing.len()-1)as i32}}}).collect()}
#[cfg(test)]mod tests{use super::*;
#[test]fn header_and_mtllib(){assert_eq!(write_header("4.2"),"# Blender 4.2\n# www.blender.org\n");assert_eq!(write_mtllib_name("/tmp/x.mtl"),"mtllib x.mtl\n");}
#[test]fn face_flip(){let off=IndexOffsets::default();assert_eq!(write_face(&off,&[0,1,2],&[],&[],true,FaceWriterKind::Vert),"f 3 2 1\n");}
#[test]fn chunks(){assert_eq!(calc_chunk_count(32768),1);assert_eq!(calc_chunk_count(32769),2);}
#[test]fn mtl_sorted_and_pbr_filter(){let mut a=MtlMaterial{name:"b".into(),color:[1.,0.,0.],..Default::default()};a.texture_maps[1].image_path="m.png".into();
 let out=write_materials(&[a],"scene.blend","4.2",false);assert!(out.contains("newmtl b"));assert!(!out.contains("map_Pm"));assert!(out.contains("Kd 1.000000"));}
}
