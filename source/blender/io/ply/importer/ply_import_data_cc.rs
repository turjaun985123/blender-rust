//! Rust equivalent of upstream Blender file `source/blender/io/ply/importer/ply_import_data.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/importer/ply_import_data.cc";
pub const ORIGINAL_LINES: u32 = 882;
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

pub fn is_whitespace(b:u8)->bool{b==b' '||b==b'\t'||b==b'\r'||b==b'\n'}
pub fn drop_whitespace(s:&str)->&str{s.trim_start()}
pub fn parse_int(s:&str)->Option<i64>{s.trim().parse().ok()}
pub fn endian_switch_bytes(bytes:&mut [u8]){bytes.reverse();}
pub fn get_index(element:&PlyElement,name:&str)->Option<usize>{element.property_index(name)}
pub fn calc_stride(element:&mut PlyElement){element.calc_stride();}
/// Normalization factor turning integer color channels into 0..1 floats.
pub fn normalization_factor(ty:PlyDataTypes)->f64{match ty{
 PlyDataTypes::UChar=>1.0/255.0,PlyDataTypes::Char=>1.0/127.0,
 PlyDataTypes::UShort=>1.0/65535.0,PlyDataTypes::Short=>1.0/32767.0,
 PlyDataTypes::UInt=>1.0/4294967295.0,PlyDataTypes::Int=>1.0/2147483647.0,_=>1.0}}
pub fn parse_ascii_value(tok:&str,ty:PlyDataTypes)->Result<f64,String>{
 match ty{PlyDataTypes::Float|PlyDataTypes::Double=>tok.parse::<f64>().map_err(|_|format!("Could not read row of ASCII property: {}",tok)),
  _=>tok.parse::<i64>().map(|v|v as f64)
    .or_else(|_|tok.parse::<f64>()).map_err(|_|format!("Could not read row of ASCII property: {}",tok))}}
pub fn get_binary_value(bytes:&[u8],ty:PlyDataTypes,big_endian:bool)->Option<f64>{
 if bytes.len()<ty.size(){return None;}
 let b=&bytes[..ty.size()];
 let le=|b:&[u8]|->Vec<u8>{if big_endian{b.iter().rev().copied().collect()}else{b.to_vec()}};
 let v=le(b);
 Some(match ty{
  PlyDataTypes::Char=>v[0] as i8 as f64,PlyDataTypes::UChar=>v[0] as f64,
  PlyDataTypes::Short=>i16::from_le_bytes([v[0],v[1]]) as f64,
  PlyDataTypes::UShort=>u16::from_le_bytes([v[0],v[1]]) as f64,
  PlyDataTypes::Int=>i32::from_le_bytes([v[0],v[1],v[2],v[3]]) as f64,
  PlyDataTypes::UInt=>u32::from_le_bytes([v[0],v[1],v[2],v[3]]) as f64,
  PlyDataTypes::Float=>f32::from_le_bytes([v[0],v[1],v[2],v[3]]) as f64,
  PlyDataTypes::Double=>f64::from_le_bytes([v[0],v[1],v[2],v[3],v[4],v[5],v[6],v[7]]),
  PlyDataTypes::None=>0.0})}
pub fn float_to_value(v:f64,ty:PlyDataTypes)->f64{
 if ty.is_float(){v}else{v*normalization_factor(ty)}}
fn row_ascii(line:&str,element:&PlyElement)->Result<Vec<f64>,String>{
 let toks:Vec<&str>=line.split_whitespace().collect();
 let mut out=Vec::new();let mut ti=0;
 for prop in &element.properties{
  if prop.is_list(){let count=parse_ascii_value(toks.get(ti).ok_or("Could not read face size")?,prop.count_type)? as usize;ti+=1;
    out.push(count as f64);
    for _ in 0..count{out.push(parse_ascii_value(toks.get(ti).ok_or("Could not read face vertex indices")?,prop.ty)?);ti+=1;}}
  else{out.push(parse_ascii_value(toks.get(ti).ok_or("Could not read row of ASCII property")?,prop.ty)?);ti+=1;}}
 Ok(out)}
fn row_binary(buffer:&mut PlyReadBuffer,element:&PlyElement,big_endian:bool)->Result<Vec<f64>,String>{
 let mut out=Vec::new();
 for prop in &element.properties{
  if prop.is_list(){
   let cb=buffer.read_bytes(prop.count_type.size()).ok_or("Could not read face size")?;
   let count=get_binary_value(&cb,prop.count_type,big_endian).unwrap_or(0.0) as usize;
   out.push(count as f64);
   for _ in 0..count{let b=buffer.read_bytes(prop.ty.size()).ok_or("Could not read face vertex indices")?;
     out.push(get_binary_value(&b,prop.ty,big_endian).unwrap_or(0.0));}}
  else{let b=buffer.read_bytes(prop.ty.size()).ok_or("Could not read row of binary property")?;
    out.push(get_binary_value(&b,prop.ty,big_endian).unwrap_or(0.0));}}
 Ok(out)}
pub fn import_ply_data(buffer:&mut PlyReadBuffer,header:&PlyHeader)->PlyData{
 let mut data=PlyData::default();
 let big_endian=header.format==PlyFormatType::BinaryBe;
 let ascii=header.format==PlyFormatType::Ascii;
 buffer.after_header(!ascii);
 let mut seen_vertex=false;
 for element in &header.elements{
  let mut rows:Vec<Vec<f64>>=Vec::new();
  for _ in 0..element.count.max(0){
   let row=if ascii{match buffer.try_read_line(){
      Some(line)=>row_ascii(&String::from_utf8_lossy(&line),element),
      None=>Err(format!("Could not read element {}",element.name))}}
    else{row_binary(buffer,element,big_endian)};
   match row{Ok(r)=>rows.push(r),Err(e)=>{data.error=e;return data;}}}
  match element.name.as_str(){
   "vertex"=>{
    if seen_vertex{data.error="Multiple vertex elements are not supported".into();return data;}
    seen_vertex=true;
    let idx=|n:&str|get_index(element,n);
    if idx("x").is_none()||idx("y").is_none()||idx("z").is_none(){
      data.error="Vertex positions are not present in the file".into();return data;}
    let standard=["x","y","z","nx","ny","nz","red","green","blue","alpha","s","t","u","v"];
    for row in &rows{
     let get=|n:&str|idx(n).and_then(|i|row.get(i).copied());
     data.vertices.push([get("x").unwrap_or(0.0) as f32,get("y").unwrap_or(0.0) as f32,get("z").unwrap_or(0.0) as f32]);
     if idx("nx").is_some(){data.vertex_normals.push([get("nx").unwrap_or(0.0) as f32,get("ny").unwrap_or(0.0) as f32,get("nz").unwrap_or(0.0) as f32]);}
     if idx("red").is_some(){
       let ty=element.properties[idx("red").unwrap()].ty;
       data.vertex_colors.push([float_to_value(get("red").unwrap_or(0.0),ty) as f32,
         float_to_value(get("green").unwrap_or(0.0),ty) as f32,
         float_to_value(get("blue").unwrap_or(0.0),ty) as f32,
         get("alpha").map(|a|float_to_value(a,ty) as f32).unwrap_or(1.0)]);}
     let (u,v)=(get("s").or_else(||get("u")),get("t").or_else(||get("v")));
     if let (Some(u),Some(v))=(u,v){data.uv_coordinates.push([u as f32,v as f32]);}}
    for (pi,prop) in element.properties.iter().enumerate(){
     if standard.contains(&prop.name.as_str())||prop.is_list(){continue;}
     data.vertex_custom_attr.push(PlyCustomAttribute{name:prop.name.clone(),components:1,
       values:rows.iter().map(|r|r.get(pi).copied().unwrap_or(0.0)).collect()});}}
   "face"=>{
    let list_idx=element.properties.iter().position(|p|p.is_list()&&(p.name=="vertex_indices"||p.name=="vertex_index"));
    let Some(li)=list_idx else{data.error="Face element does not contain vertex indices property".into();return data;};
    for row in &rows{
     // Row layout: scalar props before list, then count, then indices.
     let count_pos=li;let count=row.get(count_pos).copied().unwrap_or(0.0) as usize;
     if count==0||count>255{data.warning=format!("PLY Importer: ignoring face ({} vertices)",count);continue;}
     let indices:Vec<u32>=(0..count).filter_map(|i|row.get(count_pos+1+i).map(|v|*v as u32)).collect();
     if indices.len()!=count{data.warning="PLY Importer: ignoring face (missing vertex indices)".into();continue;}
     data.face_sizes.push(count as u32);data.face_vertices.extend_from_slice(&indices);}}
   "edge"=>{
    let (Some(a),Some(b))=(get_index(element,"vertex1"),get_index(element,"vertex2")) else{
      data.error="Edge element does not contain vertex1 and vertex2 properties".into();return data;};
    for row in &rows{data.edges.push((row.get(a).copied().unwrap_or(0.0) as i32,row.get(b).copied().unwrap_or(0.0) as i32));}}
   "tristrips"=>{
    for row in &rows{
     let count=row.first().copied().unwrap_or(0.0) as usize;
     let indices:Vec<i64>=(0..count).filter_map(|i|row.get(1+i).map(|v|*v as i64)).collect();
     // Split strip on -1 restart markers into triangles.
     let mut strip:Vec<u32>=Vec::new();
     for idx in indices.iter().copied().chain(std::iter::once(-1)){
       if idx<0{for w in strip.windows(3){data.face_sizes.push(3);data.face_vertices.extend_from_slice(w);}strip.clear();}
       else{strip.push(idx as u32);}}}}
   _=>{data.warning=format!("skipping element {}",element.name);}}}
 data}

#[cfg(test)] mod tests{use super::*;
 fn header(format:PlyFormatType)->PlyHeader{PlyHeader{format,elements:vec![
  PlyElement{name:"vertex".into(),count:3,stride:0,properties:["x","y","z"].iter().map(|n|PlyProperty{name:n.to_string(),ty:PlyDataTypes::Float,count_type:PlyDataTypes::None}).collect()},
  PlyElement{name:"face".into(),count:1,stride:0,properties:vec![PlyProperty{name:"vertex_indices".into(),ty:PlyDataTypes::UInt,count_type:PlyDataTypes::UChar}]}]}}
 #[test] fn ascii_data(){
  let mut buf=PlyReadBuffer::from_bytes(b"0 0 0\n1 0 0\n0 1 0\n3 0 1 2\n".to_vec());
  let data=import_ply_data(&mut buf,&header(PlyFormatType::Ascii));
  assert!(data.error.is_empty(),"{:?}",data.error);
  assert_eq!(data.vertices.len(),3);assert_eq!(data.face_vertices,vec![0,1,2]);}
 #[test] fn binary_be_data(){
  let mut bytes=Vec::new();
  for v in [0.0f32,0.0,0.0, 1.0,0.0,0.0, 0.0,1.0,0.0]{bytes.extend_from_slice(&v.to_be_bytes());}
  bytes.push(3);for i in [0u32,1,2]{bytes.extend_from_slice(&i.to_be_bytes());}
  let mut buf=PlyReadBuffer::from_bytes(bytes);
  let data=import_ply_data(&mut buf,&header(PlyFormatType::BinaryBe));
  assert_eq!(data.vertices[1],[1.0,0.0,0.0]);assert_eq!(data.face_sizes,vec![3]);}}
