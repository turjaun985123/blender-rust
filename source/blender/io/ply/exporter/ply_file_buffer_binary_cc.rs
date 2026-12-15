//! Rust equivalent of upstream Blender file `source/blender/io/ply/exporter/ply_file_buffer_binary.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/exporter/ply_file_buffer_binary.cc";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written";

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

pub const DEFAULT_CHUNK_SIZE:usize=64*1024;
#[derive(Clone,Debug)] pub struct FileBuffer{pub filepath:String,pub chunk_size:usize,
 pub blocks:Vec<Vec<u8>>,pub closed:bool}
impl FileBuffer{
 pub fn new(filepath:&str)->Self{Self::with_chunk(filepath,DEFAULT_CHUNK_SIZE)}
 pub fn with_chunk(filepath:&str,chunk_size:usize)->Self{
  Self{filepath:filepath.into(),chunk_size:chunk_size.max(1),blocks:Vec::new(),closed:false}}
 pub fn ensure_space(&mut self,at_least:usize){
  let need_new=match self.blocks.last(){None=>true,
   Some(b)=>b.capacity()-b.len()<at_least};
  if need_new{let mut b=Vec::new();b.reserve(at_least.max(self.chunk_size));self.blocks.push(b);}}
 pub fn write_bytes(&mut self,bytes:&[u8]){self.ensure_space(bytes.len());
  self.blocks.last_mut().unwrap().extend_from_slice(bytes);}
 pub fn write_string(&mut self,s:&str){self.write_bytes(s.as_bytes());self.write_newline();}
 pub fn write_newline(&mut self){self.write_bytes(b"\n");}
 pub fn write_header_element(&mut self,name:&str,count:i32){
  self.write_bytes(format!("element {} {}\n",name,count).as_bytes());}
 pub fn write_header_scalar_property(&mut self,ty:&str,name:&str){
  self.write_bytes(format!("property {} {}\n",ty,name).as_bytes());}
 pub fn write_header_list_property(&mut self,count_ty:&str,ty:&str,name:&str){
  self.write_bytes(format!("property list {} {} {}\n",count_ty,ty,name).as_bytes());}
 pub fn buffered_bytes(&self)->Vec<u8>{self.blocks.concat()}
 pub fn write_to_file(&mut self)->std::io::Result<usize>{
  let data=self.buffered_bytes();let n=data.len();
  if !self.filepath.is_empty(){
   use std::io::Write;
   let mut f=std::fs::OpenOptions::new().create(true).append(true).open(&self.filepath)?;
   f.write_all(&data)?;}
  self.blocks.clear();Ok(n)}
 pub fn close_file(&mut self)->std::io::Result<()>{self.write_to_file()?;self.closed=true;Ok(())}
}
pub trait PlyWriter{
 fn write_vertex(&mut self,x:f32,y:f32,z:f32);
 fn write_uv(&mut self,u:f32,v:f32);
 fn write_data_f32(&mut self,v:f32);
 fn write_vertex_normal(&mut self,nx:f32,ny:f32,nz:f32);
 fn write_vertex_color(&mut self,r:u8,g:u8,b:u8,a:u8);
 fn write_vertex_end(&mut self);
 fn write_face(&mut self,indices:&[u32]);
 fn write_edge(&mut self,first:i32,second:i32);}

#[derive(Clone,Debug)] pub struct FileBufferBinary{pub buffer:FileBuffer}
impl FileBufferBinary{
 pub fn new(filepath:&str)->Self{Self{buffer:FileBuffer::new(filepath)}}
 pub fn write_data_typed(&mut self,value:f64,ty:PlyDataTypes){
  // Binary PLY export is little-endian.
  let bytes:Vec<u8>=match ty{
   PlyDataTypes::Char=>(value as i8).to_le_bytes().to_vec(),
   PlyDataTypes::UChar=>(value as u8).to_le_bytes().to_vec(),
   PlyDataTypes::Short=>(value as i16).to_le_bytes().to_vec(),
   PlyDataTypes::UShort=>(value as u16).to_le_bytes().to_vec(),
   PlyDataTypes::Int=>(value as i32).to_le_bytes().to_vec(),
   PlyDataTypes::UInt=>(value as u32).to_le_bytes().to_vec(),
   PlyDataTypes::Float=>(value as f32).to_le_bytes().to_vec(),
   PlyDataTypes::Double=>value.to_le_bytes().to_vec(),
   PlyDataTypes::None=>Vec::new()};
  self.buffer.write_bytes(&bytes);}}
impl PlyWriter for FileBufferBinary{
 fn write_vertex(&mut self,x:f32,y:f32,z:f32){for v in [x,y,z]{self.buffer.write_bytes(&v.to_le_bytes());}}
 fn write_uv(&mut self,u:f32,v:f32){for x in [u,v]{self.buffer.write_bytes(&x.to_le_bytes());}}
 fn write_data_f32(&mut self,v:f32){self.buffer.write_bytes(&v.to_le_bytes());}
 fn write_vertex_normal(&mut self,nx:f32,ny:f32,nz:f32){for v in [nx,ny,nz]{self.buffer.write_bytes(&v.to_le_bytes());}}
 fn write_vertex_color(&mut self,r:u8,g:u8,b:u8,a:u8){self.buffer.write_bytes(&[r,g,b,a]);}
 fn write_vertex_end(&mut self){}
 fn write_face(&mut self,indices:&[u32]){self.buffer.write_bytes(&[indices.len() as u8]);
  for i in indices{self.buffer.write_bytes(&i.to_le_bytes());}}
 fn write_edge(&mut self,first:i32,second:i32){
  self.buffer.write_bytes(&first.to_le_bytes());self.buffer.write_bytes(&second.to_le_bytes());}}

#[cfg(test)] mod tests{use super::*;#[test] fn binary_rows(){
 let mut b=FileBufferBinary::new("");
 b.write_vertex(1.0,0.0,0.0);b.write_vertex_color(255,0,0,255);b.write_face(&[0,1,2]);b.write_edge(1,2);
 let bytes=b.buffer.buffered_bytes();
 assert_eq!(bytes.len(),12+4+1+12+8);
 assert_eq!(&bytes[0..4],&1.0f32.to_le_bytes());
 assert_eq!(bytes[16],3);}}
