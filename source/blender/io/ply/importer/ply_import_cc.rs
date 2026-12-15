//! Rust equivalent of upstream Blender file `source/blender/io/ply/importer/ply_import.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/importer/ply_import.cc";
pub const ORIGINAL_LINES: u32 = 513;
pub const STATUS: &str = "written-partial: scene/object creation replaced by stand-in records; header parse + gsplat detection real";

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

pub const DEFAULT_READ_BUFFER_SIZE:usize=64*1024;
pub fn is_newline(b:u8)->bool{b==b'\n'||b==b'\r'}
#[derive(Clone,Debug)] pub struct PlyReadBuffer{data:Vec<u8>,pos:usize,pub is_binary:bool,pub read_buffer_size:usize}
impl PlyReadBuffer{
 pub fn from_bytes(data:Vec<u8>)->Self{Self{data,pos:0,is_binary:false,read_buffer_size:DEFAULT_READ_BUFFER_SIZE}}
 pub fn from_file(path:&std::path::Path)->std::io::Result<Self>{
  Ok(Self::from_bytes(std::fs::read(path)?))}
 pub fn after_header(&mut self,is_binary:bool){self.is_binary=is_binary;}
 pub fn remaining(&self)->usize{self.data.len()-self.pos}
 pub fn try_read_line(&mut self)->Option<Vec<u8>>{
  if self.pos>=self.data.len(){return None;}
  let start=self.pos;
  while self.pos<self.data.len()&&!is_newline(self.data[self.pos]){self.pos+=1;}
  let line=self.data[start..self.pos].to_vec();
  // Consume \r\n or \n.
  if self.pos<self.data.len()&&self.data[self.pos]==b'\r'{self.pos+=1;}
  if self.pos<self.data.len()&&self.data[self.pos]==b'\n'{self.pos+=1;}
  Some(line)}
 pub fn read_line(&mut self)->Result<Vec<u8>,String>{
  if self.is_binary{return Err("PLY read_line should not be used in binary mode".into());}
  self.try_read_line().ok_or_else(||"PLY text line did not fit into the read buffer".to_string())}
 pub fn read_bytes(&mut self,size:usize)->Option<Vec<u8>>{
  if self.remaining()<size{return None;}
  let out=self.data[self.pos..self.pos+size].to_vec();self.pos+=size;Some(out)}
 pub fn refill_buffer(&mut self)->bool{self.remaining()>0}}

pub const GSPLAT_REQUIRED_ATTRS:&[&str]=&["f_dc_0","f_dc_1","f_dc_2","opacity",
 "scale_0","scale_1","scale_2","rot_0","rot_1","rot_2","rot_3"];
pub fn parse_keyword(line:&str)->(&str,&str){
 let line=line.trim();
 match line.find(char::is_whitespace){Some(i)=>(line[..i].trim(),line[i..].trim()),None=>(line,"")}}
pub fn type_from_string(s:&str)->Option<PlyDataTypes>{PlyDataTypes::from_name(s)}
pub fn read_header(buffer:&mut PlyReadBuffer)->Result<PlyHeader,String>{
 let first=buffer.try_read_line().ok_or("Invalid PLY header.")?;
 if String::from_utf8_lossy(&first).trim()!="ply"{return Err("Invalid PLY header.".into());}
 let mut header=PlyHeader::default();let mut saw_format=false;
 loop{
  let line=buffer.try_read_line().ok_or("No end_header.")?;
  let line=String::from_utf8_lossy(&line).trim().to_string();
  let (keyword,rest)=parse_keyword(&line);
  match keyword{
   "format"=>{let mut parts=rest.split_whitespace();
     let name=parts.next().ok_or("Unknown format.")?;
     header.format=PlyFormatType::from_name(name).ok_or("Unknown format.")?;
     saw_format=true;}
   "comment"|"obj_info"=>{}
   "element"=>{let mut parts=rest.split_whitespace();
     let name=parts.next().ok_or("Invalid element count.")?.to_string();
     let count:i32=parts.next().and_then(|v|v.parse().ok()).ok_or("Invalid element count.")?;
     if count<0{return Err("Invalid element count.".into());}
     header.elements.push(PlyElement{name,count,properties:Vec::new(),stride:0});}
   "property"=>{
     let element=header.elements.last_mut().ok_or("Property without element.")?;
     let parts:Vec<&str>=rest.split_whitespace().collect();
     if parts.first()==Some(&"list"){
       if parts.len()<4{return Err("Invalid PLY header.".into());}
       element.properties.push(PlyProperty{name:parts[3].into(),
         ty:type_from_string(parts[2]).ok_or("Unknown property type")?,
         count_type:type_from_string(parts[1]).ok_or("Unknown property type")?});}
     else{if parts.len()<2{return Err("Invalid PLY header.".into());}
       element.properties.push(PlyProperty{name:parts[1].into(),
         ty:type_from_string(parts[0]).ok_or("Unknown property type")?,
         count_type:PlyDataTypes::None});}}
   "end_header"=>break,
   ""=>{}
   _=>return Err("Invalid PLY header.".into())}}
 if !saw_format{return Err("Unknown format.".into());}
 for element in &mut header.elements{element.calc_stride();}
 Ok(header)}
pub fn is_data_gaussian_splat(header:&PlyHeader)->bool{
 let Some(vertex)=header.elements.iter().find(|e|e.name=="vertex") else{return false;};
 GSPLAT_REQUIRED_ATTRS.iter().all(|name|vertex.property_index(name).is_some())}
pub fn get_datablock_name(filepath:&str)->String{
 let base=filepath.rsplit('/').next().unwrap_or(filepath);
 base.strip_suffix(".ply").or_else(||base.strip_suffix(".PLY")).unwrap_or(base).to_string()}
#[derive(Clone,Debug,Default)] pub struct ImportResult{pub name:String,pub is_gsplat:bool,pub vertex_count:usize,pub header:PlyHeader}
pub fn read_ply_to_data(bytes:&[u8])->Result<(PlyHeader,PlyReadBuffer),String>{
 let mut buffer=PlyReadBuffer::from_bytes(bytes.to_vec());
 let header=read_header(&mut buffer)?;
 Ok((header,buffer))}
pub fn importer_main_impl(bytes:&[u8],params:&PlyImportParams)->Result<ImportResult,String>{
 let (header,_buffer)=read_ply_to_data(bytes)
  .map_err(|e|format!("PLY Importer: {}: {}",params.filepath,e))?;
 let vertex_count=header.elements.iter().find(|e|e.name=="vertex").map(|e|e.count.max(0) as usize).unwrap_or(0);
 if vertex_count==0{return Err(format!("PLY Importer: file {} contains no vertices",params.filepath));}
 Ok(ImportResult{name:get_datablock_name(&params.filepath),
  is_gsplat:is_data_gaussian_splat(&header),vertex_count,header})}
pub fn import_mesh(bytes:&[u8],params:&PlyImportParams)->Result<ImportResult,String>{importer_main_impl(bytes,params)}
pub fn import_point_cloud(bytes:&[u8],params:&PlyImportParams)->Result<ImportResult,String>{importer_main_impl(bytes,params)}
pub fn import_geometry_set(bytes:&[u8],params:&PlyImportParams)->Result<&'static str,String>{
 Ok(if importer_main_impl(bytes,params)?.is_gsplat{"3D Gaussian Splat"}else{"Mesh"})}
#[cfg(test)] mod tests{use super::*;#[test] fn header_parse(){
 let text=b"ply\nformat ascii 1.0\ncomment hi\nelement vertex 2\nproperty float x\nproperty float y\nproperty float z\nelement face 1\nproperty list uchar uint vertex_indices\nend_header\n0 0 0\n1 0 0\n";
 let (header,_)=read_ply_to_data(text).unwrap();
 assert_eq!(header.elements.len(),2);assert_eq!(header.elements[0].stride,12);
 assert!(!is_data_gaussian_splat(&header));
 assert_eq!(get_datablock_name("/tmp/cube.ply"),"cube");
 assert!(read_ply_to_data(b"nope\n").is_err());}}
