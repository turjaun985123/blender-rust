//! Rust equivalent of upstream Blender file `source/blender/io/ply/importer/ply_import_mesh.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/importer/ply_import_mesh.cc";
pub const ORIGINAL_LINES: u32 = 195;
pub const STATUS: &str = "written-partial: mesh datablock replaced by stand-in; validation/merge logic real";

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

#[derive(Clone,Debug,Default)] pub struct Mesh{pub positions:Vec<[f32;3]>,pub faces:Vec<Vec<u32>>,
 pub edges:Vec<(i32,i32)>,pub colors:Vec<[f32;4]>,pub uvs:Vec<[f32;2]>,pub warnings:Vec<String>}
pub fn convert_ply_to_mesh(data:&PlyData,merge_verts:bool)->Result<Mesh,String>{
 if data.vertices.len()>i32::MAX as usize{
  return Err("PLY mesh too large to import, exceeds max int size".into());}
 let mut mesh=Mesh{positions:data.vertices.clone(),colors:data.vertex_colors.clone(),
  uvs:data.uv_coordinates.clone(),..Default::default()};
 // Optional exact-position vertex merging with index remap.
 let mut remap:Vec<u32>=(0..data.vertices.len() as u32).collect();
 if merge_verts{
  let mut seen:std::collections::HashMap<(u32,u32,u32),u32>=std::collections::HashMap::new();
  let mut positions=Vec::new();
  for (i,p) in data.vertices.iter().enumerate(){
   let key=(p[0].to_bits(),p[1].to_bits(),p[2].to_bits());
   let idx=*seen.entry(key).or_insert_with(||{positions.push(*p);(positions.len()-1) as u32});
   remap[i]=idx;}
  mesh.positions=positions;}
 let vert_count=data.vertices.len() as i64;
 for (fi,face) in data.faces().iter().enumerate(){
  let mut valid=true;
  for (li,&idx) in face.iter().enumerate(){
   if idx as i64>=vert_count{
     mesh.warnings.push(format!("Invalid PLY vertex index in face {}/{}: {}",fi,li,idx));
     valid=false;}}
  if valid&&face.len()>=3{
   mesh.faces.push(face.iter().map(|i|remap[*i as usize]).collect());}}
 for (ei,(a,b)) in data.edges.iter().enumerate(){
  if *a<0||*a as i64>=vert_count{
   mesh.warnings.push(format!("Invalid PLY vertex index in edge {}/1: {}",ei,a));continue;}
  if *b<0||*b as i64>=vert_count{
   mesh.warnings.push(format!("Invalid PLY vertex index in edge {}/2: {}",ei,b));continue;}
  mesh.edges.push((remap[*a as usize] as i32,remap[*b as usize] as i32));}
 Ok(mesh)}
#[cfg(test)] mod tests{use super::*;#[test] fn mesh_convert(){
 let mut data=PlyData::default();
 data.vertices=vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,0.0]];
 data.face_sizes=vec![3,3];data.face_vertices=vec![0,1,2,0,1,99];
 data.edges=vec![(0,1),(0,42)];
 let mesh=convert_ply_to_mesh(&data,true).unwrap();
 assert_eq!(mesh.positions.len(),3);
 assert_eq!(mesh.faces.len(),1);
 assert_eq!(mesh.edges,vec![(0,1)]);
 assert_eq!(mesh.warnings.len(),2);}}
