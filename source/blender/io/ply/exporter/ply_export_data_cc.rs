//! Rust equivalent of upstream Blender file `source/blender/io/ply/exporter/ply_export_data.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/exporter/ply_export_data.cc";
pub const ORIGINAL_LINES: u32 = 131;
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AttrType{Bool,Int8,Int16_2D,Int32,Int32_2D,Float,Float2,Float3,Quaternion,ColorByte,ColorFloat,Other}
#[derive(Clone,Debug)] pub struct PlyCustomAttributeLayout{pub scalar_type:PlyDataTypes,pub suffixes:&'static [&'static str]}
pub fn custom_attribute_layout(ty:AttrType)->Option<PlyCustomAttributeLayout>{
 let scalar:&'static[&'static str]=&[""];let xy:&'static[&'static str]=&["_x","_y"];
 let xyz:&'static[&'static str]=&["_x","_y","_z"];let xyzw:&'static[&'static str]=&["_x","_y","_z","_w"];
 let rgba:&'static[&'static str]=&["_r","_g","_b","_a"];
 Some(match ty{
  AttrType::Bool=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::UChar,suffixes:scalar},
  AttrType::Int8=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Char,suffixes:scalar},
  AttrType::Int32=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Int,suffixes:scalar},
  AttrType::Int16_2D=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Short,suffixes:xy},
  AttrType::Int32_2D=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Int,suffixes:xy},
  AttrType::Float=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Float,suffixes:scalar},
  AttrType::Float2=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Float,suffixes:xy},
  AttrType::Float3=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Float,suffixes:xyz},
  AttrType::Quaternion=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Float,suffixes:xyzw},
  AttrType::ColorByte=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::UChar,suffixes:rgba},
  AttrType::ColorFloat=>PlyCustomAttributeLayout{scalar_type:PlyDataTypes::Float,suffixes:rgba},
  AttrType::Other=>return None})}
#[derive(Clone,Debug)] pub struct PlyCustomAttributeProperty{pub name:String,pub ty:PlyDataTypes,pub attr_index:usize,pub component:usize}
pub fn custom_attribute_properties(ply_data:&PlyData)->Vec<PlyCustomAttributeProperty>{
 let mut out=Vec::new();
 for (ai,attr) in ply_data.vertex_custom_attr.iter().enumerate(){
  let suffixes:&[&str]=match attr.components{0|1=>&[""],2=>&["_x","_y"],3=>&["_x","_y","_z"],_=>&["_x","_y","_z","_w"]};
  for (ci,suffix) in suffixes.iter().enumerate(){
   out.push(PlyCustomAttributeProperty{name:format!("{}{}",attr.name,suffix),
    ty:PlyDataTypes::Float,attr_index:ai,component:ci});}}
 out}
fn srgb_to_linear(c:f32)->f32{if c<=0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)}}
pub fn write_vertices<W:PlyWriter>(buffer:&mut W,ply_data:&PlyData){
 let properties=custom_attribute_properties(ply_data);
 for (i,v) in ply_data.vertices.iter().enumerate(){
  buffer.write_vertex(v[0],v[1],v[2]);
  if let Some(n)=ply_data.vertex_normals.get(i){buffer.write_vertex_normal(n[0],n[1],n[2]);}
  if let Some(c)=ply_data.vertex_colors.get(i){
   if ply_data.vertex_colors_are_float{for x in c{buffer.write_data_f32(*x);}}
   else{let q=|x:f32|(x.clamp(0.0,1.0)*255.0).round() as u8;
     buffer.write_vertex_color(q(c[0]),q(c[1]),q(c[2]),q(c[3]));}}
  if let Some(uv)=ply_data.uv_coordinates.get(i){buffer.write_uv(uv[0],uv[1]);}
  for prop in &properties{
   let attr=&ply_data.vertex_custom_attr[prop.attr_index];
   let idx=i*attr.components.max(1)+prop.component;
   buffer.write_data_f32(attr.values.get(idx).copied().unwrap_or(0.0) as f32);}
  buffer.write_vertex_end();}}
pub fn write_faces<W:PlyWriter>(buffer:&mut W,ply_data:&PlyData){
 for face in ply_data.faces(){buffer.write_face(face);}}
pub fn write_edges<W:PlyWriter>(buffer:&mut W,ply_data:&PlyData){
 for (a,b) in &ply_data.edges{buffer.write_edge(*a,*b);}}
#[cfg(test)] mod tests{use super::*;
 #[derive(Default)] struct Capture{rows:Vec<String>,cur:Vec<String>}
 impl PlyWriter for Capture{
  fn write_vertex(&mut self,x:f32,y:f32,z:f32){self.cur.push(format!("{} {} {}",x,y,z));}
  fn write_uv(&mut self,u:f32,v:f32){self.cur.push(format!("{} {}",u,v));}
  fn write_data_f32(&mut self,v:f32){self.cur.push(v.to_string());}
  fn write_vertex_normal(&mut self,_:f32,_:f32,_:f32){}
  fn write_vertex_color(&mut self,r:u8,g:u8,b:u8,a:u8){self.cur.push(format!("{} {} {} {}",r,g,b,a));}
  fn write_vertex_end(&mut self){self.rows.push(self.cur.join(" "));self.cur.clear();}
  fn write_face(&mut self,idx:&[u32]){self.rows.push(format!("{} {:?}",idx.len(),idx));}
  fn write_edge(&mut self,a:i32,b:i32){self.rows.push(format!("{} {}",a,b));}}
 #[test] fn layouts_and_write(){
  assert_eq!(custom_attribute_layout(AttrType::Float3).unwrap().suffixes,&["_x","_y","_z"]);
  assert!(custom_attribute_layout(AttrType::Other).is_none());
  assert!((srgb_to_linear(1.0)-1.0).abs()<1e-6);
  let mut data=PlyData::default();data.vertices=vec![[1.0,2.0,3.0]];
  data.vertex_colors=vec![[1.0,0.5,0.0,1.0]];
  let mut cap=Capture::default();write_vertices(&mut cap,&data);
  assert_eq!(cap.rows[0],"1 2 3 255 128 0 255");}}
