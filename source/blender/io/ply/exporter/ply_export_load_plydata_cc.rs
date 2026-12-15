//! Rust equivalent of upstream Blender file `source/blender/io/ply/exporter/ply_export_load_plydata.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/exporter/ply_export_load_plydata.cc";
pub const ORIGINAL_LINES: u32 = 477;
pub const STATUS: &str = "written-partial: depsgraph/mesh evaluation replaced by stand-in mesh records";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PlyDataTypes{None,Char,UChar,Short,UShort,Int,UInt,Float,Double}
pub const PLY_TYPE_COUNT:usize=9;
pub const DATA_TYPE_SIZE:[usize;9]=[0,1,1,2,2,4,4,4,8];
pub const TYPE_NAMES:[&str;9]=["","char","uchar","short","ushort","int","uint","float","double"];
impl PlyDataTypes{
 pub fn size(&self)->usize{DATA_TYPE_SIZE[*self as usize]}
 pub fn name(&self)->&'static str{TYPE_NAMES[*self as usize]}
 pub fn from_name(s:&str)->Option<Self>{match s{
  "char"|"int8"=>Some(Self::Char),"uchar"|"uint8"=>Some(Self::UChar),
  "short"|"int16"=>Some(Self::Short),"ushort"|"uint16"=>Some(Self::UShort),
  "int"|"int32"=>Some(Self::Int),"uint"|"uint32"=>Some(Self::UInt),
  "float"|"float32"=>Some(Self::Float),"double"|"float64"=>Some(Self::Double),_=>None}}
 pub fn is_float(&self)->bool{matches!(self,Self::Float|Self::Double)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PlyFormatType{Ascii,BinaryLe,BinaryBe}
impl PlyFormatType{pub fn header_name(&self)->&'static str{match self{
 Self::Ascii=>"ascii",Self::BinaryLe=>"binary_little_endian",Self::BinaryBe=>"binary_big_endian"}}
 pub fn from_name(s:&str)->Option<Self>{match s{"ascii"=>Some(Self::Ascii),
  "binary_little_endian"=>Some(Self::BinaryLe),"binary_big_endian"=>Some(Self::BinaryBe),_=>None}}}
#[derive(Clone,Debug,Default)] pub struct PlyProperty{pub name:String,pub ty:PlyDataTypes,pub count_type:PlyDataTypes}
impl Default for PlyDataTypes{fn default()->Self{Self::None}}
impl PlyProperty{pub fn is_list(&self)->bool{self.count_type!=PlyDataTypes::None}}
#[derive(Clone,Debug,Default)] pub struct PlyElement{pub name:String,pub count:i32,pub properties:Vec<PlyProperty>,pub stride:usize}
impl PlyElement{pub fn calc_stride(&mut self){
  self.stride=self.properties.iter().filter(|p|!p.is_list()).map(|p|p.ty.size()).sum();}
 pub fn property_index(&self,name:&str)->Option<usize>{self.properties.iter().position(|p|p.name==name)}}
#[derive(Clone,Debug)] pub struct PlyHeader{pub elements:Vec<PlyElement>,pub format:PlyFormatType}
impl Default for PlyHeader{fn default()->Self{Self{elements:Vec::new(),format:PlyFormatType::Ascii}}}
#[derive(Clone,Debug,Default)] pub struct PlyCustomAttribute{pub name:String,pub values:Vec<f64>,pub components:usize}
impl PlyCustomAttribute{pub fn new(name:&str,size:usize)->Self{Self{name:name.into(),values:vec![0.0;size],components:1}}
 pub fn size(&self)->usize{self.values.len()}
 pub fn resize(&mut self,new_size:usize){self.values.resize(new_size,0.0);}}
#[derive(Clone,Debug,Default)] pub struct PlyData{
 pub vertices:Vec<[f32;3]>,pub vertex_normals:Vec<[f32;3]>,pub vertex_colors:Vec<[f32;4]>,
 pub vertex_colors_are_float:bool,pub vertex_custom_attr:Vec<PlyCustomAttribute>,
 pub edges:Vec<(i32,i32)>,pub face_vertices:Vec<u32>,pub face_sizes:Vec<u32>,
 pub uv_coordinates:Vec<[f32;2]>,pub error:String,pub warning:String}
impl PlyData{pub fn faces(&self)->Vec<&[u32]>{
  let mut out=Vec::new();let mut offset=0usize;
  for size in &self.face_sizes{let s=*size as usize;
    if offset+s<=self.face_vertices.len(){out.push(&self.face_vertices[offset..offset+s]);}
    offset+=s;}
  out}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PlyVertexColorMode{None=0,SRgb=1,Linear=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum IoAxis{X,Y,Z,NegX,NegY,NegZ}
#[derive(Clone,Debug)] pub struct PlyExportParams{pub filepath:String,pub file_base_for_tests:String,
 pub blen_filepath:Option<String>,pub ascii_format:bool,pub forward_axis:IoAxis,pub up_axis:IoAxis,
 pub global_scale:f32,pub export_selected_objects:bool,pub apply_modifiers:bool,
 pub export_uv:bool,pub export_normals:bool,pub vertex_colors:PlyVertexColorMode,
 pub export_attributes:bool,pub export_triangulated_mesh:bool,pub collection:String,pub reports:Vec<String>}
impl Default for PlyExportParams{fn default()->Self{Self{filepath:String::new(),file_base_for_tests:String::new(),
 blen_filepath:None,ascii_format:false,forward_axis:IoAxis::Y,up_axis:IoAxis::Z,global_scale:1.0,
 export_selected_objects:false,apply_modifiers:true,export_uv:true,export_normals:false,
 vertex_colors:PlyVertexColorMode::SRgb,export_attributes:true,export_triangulated_mesh:false,
 collection:String::new(),reports:Vec::new()}}}
#[derive(Clone,Debug)] pub struct PlyImportParams{pub filepath:String,pub forward_axis:IoAxis,pub up_axis:IoAxis,
 pub use_scene_unit:bool,pub global_scale:f32,pub vertex_colors:PlyVertexColorMode,
 pub import_attributes:bool,pub merge_verts:bool,pub reports:Vec<String>}
impl Default for PlyImportParams{fn default()->Self{Self{filepath:String::new(),forward_axis:IoAxis::Y,
 up_axis:IoAxis::Z,use_scene_unit:false,global_scale:1.0,vertex_colors:PlyVertexColorMode::SRgb,
 import_attributes:true,merge_verts:false,reports:Vec::new()}}}

#[derive(Clone,Debug,Default)] pub struct MeshData{pub positions:Vec<[f32;3]>,pub faces:Vec<Vec<u32>>,
 pub edges:Vec<(i32,i32)>,pub normals:Vec<[f32;3]>,pub colors:Vec<[f32;4]>,pub uvs:Vec<[f32;2]>,
 pub custom_attributes:Vec<PlyCustomAttribute>}
pub fn do_triangulation(faces:&[Vec<u32>])->Vec<Vec<u32>>{
 let mut out=Vec::new();
 for face in faces{if face.len()<3{continue;}
  for i in 1..face.len()-1{out.push(vec![face[0],face[i],face[i+1]]);}}
 out}
/// Axis conversion: permute/sign coordinates per forward/up selection (simplified mapping).
pub fn set_world_axes_transform(forward:IoAxis,up:IoAxis)->[[f32;3];3]{
 let axis_vec=|a:IoAxis|match a{IoAxis::X=>[1.0,0.0,0.0],IoAxis::Y=>[0.0,1.0,0.0],IoAxis::Z=>[0.0,0.0,1.0],
  IoAxis::NegX=>[-1.0,0.0,0.0],IoAxis::NegY=>[0.0,-1.0,0.0],IoAxis::NegZ=>[0.0,0.0,-1.0]};
 let f=axis_vec(forward);let u=axis_vec(up);
 let r=[u[1]*f[2]-u[2]*f[1],u[2]*f[0]-u[0]*f[2],u[0]*f[1]-u[1]*f[0]];
 [r,f,u]}
pub fn apply_transform(m:&[[f32;3];3],p:[f32;3],scale:f32)->[f32;3]{
 [0,1,2].map(|i|(m[i][0]*p[0]+m[i][1]*p[1]+m[i][2]*p[2])*scale)}
pub const RESERVED_PROPERTY_NAMES:&[&str]=&["x","y","z","nx","ny","nz","red","green","blue","alpha","s","t","vertex_indices","vertex1","vertex2"];
pub fn property_name_is_used(name:&str,existing:&[String])->bool{
 RESERVED_PROPERTY_NAMES.contains(&name)||existing.iter().any(|e|e==name)}
pub fn remove_custom_attributes_clashing_with_standard(attrs:&mut Vec<PlyCustomAttribute>)->Vec<String>{
 let mut removed=Vec::new();let mut seen:Vec<String>=Vec::new();
 attrs.retain(|a|{if property_name_is_used(&a.name,&seen){removed.push(a.name.clone());false}
  else{seen.push(a.name.clone());true}});
 removed}
pub fn load_custom_attributes(mesh:&MeshData,export_attributes:bool)->Vec<PlyCustomAttribute>{
 if !export_attributes{return Vec::new();}
 let mut attrs=mesh.custom_attributes.clone();
 remove_custom_attributes_clashing_with_standard(&mut attrs);attrs}
/// UV seams duplicate vertices: key is (vertex, uv bits).
pub fn uv_vertex_key(vertex:u32,uv:[f32;2])->(u32,u32,u32){(vertex,uv[0].to_bits(),uv[1].to_bits())}
pub fn load_plydata(mesh:&MeshData,params:&PlyExportParams)->PlyData{
 let transform=set_world_axes_transform(params.forward_axis,params.up_axis);
 let mut data=PlyData::default();
 data.vertices=mesh.positions.iter().map(|p|apply_transform(&transform,*p,params.global_scale)).collect();
 if params.export_normals{data.vertex_normals=mesh.normals.iter().map(|n|apply_transform(&transform,*n,1.0)).collect();}
 if params.vertex_colors!=PlyVertexColorMode::None{data.vertex_colors=mesh.colors.clone();
  data.vertex_colors_are_float=data.vertex_colors.iter().flatten().any(|c|*c<0.0||*c>1.0);}
 if params.export_uv{data.uv_coordinates=mesh.uvs.clone();}
 data.vertex_custom_attr=load_custom_attributes(mesh,params.export_attributes);
 let faces=if params.export_triangulated_mesh{do_triangulation(&mesh.faces)}else{mesh.faces.clone()};
 for face in &faces{data.face_sizes.push(face.len() as u32);data.face_vertices.extend_from_slice(face);}
 data.edges=mesh.edges.clone();
 data}
#[cfg(test)] mod tests{use super::*;#[test] fn load(){
 assert_eq!(do_triangulation(&[vec![0,1,2,3]]).len(),2);
 let mesh=MeshData{positions:vec![[1.0,2.0,3.0]],faces:vec![vec![0,0,0]],
  custom_attributes:vec![PlyCustomAttribute::new("x",1),PlyCustomAttribute::new("density",1)],..Default::default()};
 let data=load_plydata(&mesh,&PlyExportParams::default());
 assert_eq!(data.vertex_custom_attr.len(),1);
 assert_eq!(data.face_sizes,vec![3]);}}
