//! Rust equivalent of upstream Blender file `source/blender/io/ply/exporter/ply_export.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/exporter/ply_export.cc";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written-partial: scene/collection lookup replaced by stand-in mesh; file writing real";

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

#[derive(Clone,Debug,Default)] pub struct MeshData{pub positions:Vec<[f32;3]>,pub faces:Vec<Vec<u32>>,pub edges:Vec<(i32,i32)>}
pub fn header_text(data:&PlyData,ascii:bool,version:&str)->String{
 let mut buf=FileBuffer::new("");
 buf.write_string("ply");
 buf.write_string(if ascii{"format ascii 1.0"}else{"format binary_little_endian 1.0"});
 buf.write_string(&format!("comment Created in Blender version {}",version));
 buf.write_header_element("vertex",data.vertices.len() as i32);
 for n in ["x","y","z"]{buf.write_header_scalar_property("float",n);}
 if !data.face_sizes.is_empty(){buf.write_header_element("face",data.face_sizes.len() as i32);
  buf.write_header_list_property("uchar","uint","vertex_indices");}
 if !data.edges.is_empty(){buf.write_header_element("edge",data.edges.len() as i32);
  buf.write_header_scalar_property("int","vertex1");buf.write_header_scalar_property("int","vertex2");}
 buf.write_string("end_header");
 String::from_utf8(buf.buffered_bytes()).unwrap()}
pub fn export_ply_bytes(data:&PlyData,ascii:bool)->Vec<u8>{
 let mut out=header_text(data,ascii,"4.2").into_bytes();
 if ascii{let mut s=String::new();
  for v in &data.vertices{s.push_str(&format!("{} {} {}\n",v[0],v[1],v[2]));}
  for face in data.faces(){s.push_str(&face.len().to_string());
   for i in face{s.push_str(&format!(" {}",i));}s.push('\n');}
  for (a,b) in &data.edges{s.push_str(&format!("{} {}\n",a,b));}
  out.extend_from_slice(s.as_bytes());}
 else{for v in &data.vertices{for x in v{out.extend_from_slice(&x.to_le_bytes());}}
  for face in data.faces(){out.push(face.len() as u8);
   for i in face{out.extend_from_slice(&i.to_le_bytes());}}
  for (a,b) in &data.edges{out.extend_from_slice(&a.to_le_bytes());out.extend_from_slice(&b.to_le_bytes());}}
 out}
pub fn exporter_main(data:&PlyData,params:&PlyExportParams)->Result<(),String>{
 if params.filepath.is_empty(){return Err("PLY Export: Cannot open file ''".into());}
 std::fs::write(&params.filepath,export_ply_bytes(data,params.ascii_format))
  .map_err(|e|format!("PLY Export: Cannot open file '{}': {}",params.filepath,e))}
#[cfg(test)] mod tests{use super::*;#[test] fn export_bytes(){
 let mut data=PlyData::default();data.vertices=vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
 data.face_sizes=vec![3];data.face_vertices=vec![0,1,2];
 let ascii=String::from_utf8(export_ply_bytes(&data,true)).unwrap();
 assert!(ascii.contains("element vertex 3")&&ascii.ends_with("3 0 1 2\n"));
 let binary=export_ply_bytes(&data,false);
 assert!(binary.len()>ascii.len()-20);}}
