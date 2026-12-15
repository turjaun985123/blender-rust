//! Rust equivalent of upstream Blender file `source/blender/io/ply/importer/ply_import_gsplat.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/importer/ply_import_gsplat.cc";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: point-cloud datablock replaced by stand-in; SH attribute logic real";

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

pub const MAX_SH_DEGREE:i32=4;
pub const MAX_REST_ATTRIBUTES:usize=24*3;
pub fn find_custom_attribute<'a>(data:&'a PlyData,name:&str)->Option<&'a PlyCustomAttribute>{
 data.vertex_custom_attr.iter().find(|a|a.name==name)}
pub fn is_builtin_gsplat_attribute(name:&str)->bool{
 matches!(name,"f_dc_0"|"f_dc_1"|"f_dc_2"|"opacity"|"scale_0"|"scale_1"|"scale_2"
  |"rot_0"|"rot_1"|"rot_2"|"rot_3")||name.starts_with("f_rest_")}
pub fn get_rest_custom_attributes(data:&PlyData)->Vec<&PlyCustomAttribute>{
 let mut rest:Vec<&PlyCustomAttribute>=data.vertex_custom_attr.iter()
  .filter(|a|a.name.starts_with("f_rest_")).collect();
 rest.sort_by_key(|a|a.name.trim_start_matches("f_rest_").parse::<usize>().unwrap_or(usize::MAX));
 rest}
/// SH degree from rest-coefficient count: rest = 3*((degree+1)^2-1), capped.
pub fn sh_degree_from_rest_count(rest:usize)->i32{
 for degree in 0..=MAX_SH_DEGREE{
  if rest==3*(((degree+1)*(degree+1)-1) as usize){return degree;}}
 -1}
#[derive(Clone,Debug,Default)] pub struct GsplatPointCloud{pub positions:Vec<[f32;3]>,
 pub dc:Vec<[f32;3]>,pub opacity:Vec<f32>,pub scale:Vec<[f32;3]>,pub rotation:Vec<[f32;4]>,
 pub rest:Vec<Vec<f64>>,pub sh_degree:i32,pub warnings:Vec<String>,pub point_cloud_type:String}
pub fn convert_gsplat_ply_to_point_cloud(data:&PlyData)->Result<GsplatPointCloud,String>{
 let n=data.vertices.len();
 let column=|name:&str|->Result<Vec<f32>,String>{
  let attr=find_custom_attribute(data,name)
   .ok_or_else(||format!("missing gaussian splat attribute {}",name))?;
  Ok((0..n).map(|i|attr.values.get(i).copied().unwrap_or(0.0) as f32).collect())};
 let dc=[column("f_dc_0")?,column("f_dc_1")?,column("f_dc_2")?];
 let scale=[column("scale_0")?,column("scale_1")?,column("scale_2")?];
 let rot=[column("rot_0")?,column("rot_1")?,column("rot_2")?,column("rot_3")?];
 let rest_attrs=get_rest_custom_attributes(data);
 let mut warnings=Vec::new();
 let degree=sh_degree_from_rest_count(rest_attrs.len());
 if degree<0{warnings.push(format!("{} rest coefficients are not imported",rest_attrs.len()));}
 if rest_attrs.len()>MAX_REST_ATTRIBUTES{
  warnings.push("higher spherical harmonics are not imported".into());}
 Ok(GsplatPointCloud{positions:data.vertices.clone(),
  dc:(0..n).map(|i|[dc[0][i],dc[1][i],dc[2][i]]).collect(),
  opacity:column("opacity")?,
  scale:(0..n).map(|i|[scale[0][i],scale[1][i],scale[2][i]]).collect(),
  rotation:(0..n).map(|i|{let q=[rot[0][i],rot[1][i],rot[2][i],rot[3][i]];
    let len=(q.iter().map(|v|v*v).sum::<f32>()).sqrt();
    if len>0.0{q.map(|v|v/len)}else{[1.0,0.0,0.0,0.0]}}).collect(),
  rest:rest_attrs.iter().take(MAX_REST_ATTRIBUTES).map(|a|a.values.clone()).collect(),
  sh_degree:degree.max(0),warnings,point_cloud_type:"3D Gaussian Splat".into()})}
#[cfg(test)] mod tests{use super::*;#[test] fn gsplat(){
 assert_eq!(sh_degree_from_rest_count(0),0);
 assert_eq!(sh_degree_from_rest_count(9),1);
 assert_eq!(sh_degree_from_rest_count(24),2);
 let mut data=PlyData::default();data.vertices=vec![[0.0;3]];
 for name in ["f_dc_0","f_dc_1","f_dc_2","opacity","scale_0","scale_1","scale_2","rot_0","rot_1","rot_2","rot_3"]{
  data.vertex_custom_attr.push(PlyCustomAttribute{name:name.into(),values:vec![1.0],components:1});}
 let pc=convert_gsplat_ply_to_point_cloud(&data).unwrap();
 assert_eq!(pc.rotation[0],[0.5,0.5,0.5,0.5]);}}
