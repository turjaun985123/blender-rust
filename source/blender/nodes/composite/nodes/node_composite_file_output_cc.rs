//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_file_output.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_file_output.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 891;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: image encoding/disk writing and multi-layer EXR omitted; item/path/format logic over stand-ins";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeOutputFile";
/// UI name of the node.
pub const UI_NAME: &str = "File Output";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Write image file to disk";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OUTPUT";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Font,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"",identifier:"__extend__",kind:SocketKind::Extend,direction:Direction::Input},
];
/// RNA property / storage names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["file_name","format","save_as_render","use_file_extension","items"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
pub type Color=[f32;4];
#[derive(Clone,Debug,PartialEq)]
pub struct Image{pub width:usize,pub height:usize,pub pixels:Vec<Color>}
impl Image{
 pub fn new(width:usize,height:usize,fill:Color)->Self{Self{width,height,pixels:vec![fill;width*height]}}
 pub fn is_empty(&self)->bool{self.width==0||self.height==0||self.pixels.is_empty()}
 pub fn get(&self,x:i32,y:i32)->Color{
  if self.is_empty()||x<0||y<0||x>=self.width as i32||y>=self.height as i32{return [0.0;4];}
  self.pixels[y as usize*self.width+x as usize]}
 pub fn get_extend(&self,x:i32,y:i32)->Color{
  if self.is_empty(){return [0.0;4];}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.pixels[cy as usize*self.width+cx as usize]}
 pub fn set(&mut self,x:usize,y:usize,c:Color){if x<self.width&&y<self.height{self.pixels[y*self.width+x]=c;}}
 pub fn map_pixels<F:Fn(Color)->Color>(&self,f:F)->Image{
  Image{width:self.width,height:self.height,pixels:self.pixels.iter().map(|p|f(*p)).collect()}}
 pub fn sample_bilinear(&self,x:f32,y:f32)->Color{
  let x0=x.floor() as i32;let y0=y.floor() as i32;
  let fx=x-x0 as f32;let fy=y-y0 as f32;let mut out=[0.0;4];
  for (dx,dy,w) in [(0,0,(1.0-fx)*(1.0-fy)),(1,0,fx*(1.0-fy)),(0,1,(1.0-fx)*fy),(1,1,fx*fy)]{
   let c=self.get_extend(x0+dx,y0+dy);for i in 0..4{out[i]+=c[i]*w;}}out}
}
#[derive(Clone,Debug,PartialEq)]
pub struct Mask{pub width:usize,pub height:usize,pub data:Vec<f32>}
impl Mask{
 pub fn new(width:usize,height:usize,fill:f32)->Self{Self{width,height,data:vec![fill;width*height]}}
 pub fn get(&self,x:i32,y:i32)->f32{
  if x<0||y<0||x>=self.width as i32||y>=self.height as i32{0.0}
  else{self.data[y as usize*self.width+x as usize]}}
 pub fn get_extend(&self,x:i32,y:i32)->f32{
  if self.width==0||self.height==0{return 0.0;}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.data[cy as usize*self.width+cx as usize]}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketDataType{Float,Vector,Color}
/// One output item (dynamic input socket built from storage).
#[derive(Clone,Debug,PartialEq)]
pub struct OutputItem{pub name:String,pub socket_type:SocketDataType,
 pub vector_dimensions:usize,pub file_name:String,pub save_as_render:bool}
impl OutputItem{
 pub fn identifier(&self)->String{format!("item_{}",self.name)}
 pub fn socket_decl(&self)->(String,SocketKind){
  (self.name.clone(),match self.socket_type{
   SocketDataType::Float=>SocketKind::Float,
   SocketDataType::Vector=>SocketKind::Vector,
   SocketDataType::Color=>SocketKind::Color})}
}
#[derive(Clone,Debug,PartialEq)]
pub struct FileFormat{pub media_type:String,pub color_depth:i32,
 pub compression:i32,pub quality:i32,pub use_file_extension:bool}
impl Default for FileFormat{fn default()->Self{Self{
 media_type:"PNG".to_string(),color_depth:8,compression:15,quality:90,
 use_file_extension:true}}}
impl FileFormat{
 pub fn extension(&self)->&'static str{match self.media_type.as_str(){
  "PNG"=>".png","JPEG"=>".jpg","OPEN_EXR"|"OPEN_EXR_MULTILAYER"=>".exr",
  "TIFF"=>".tif","BMP"=>".bmp","TARGA"=>".tga","HDR"=>".hdr",_=>""}}
 pub fn is_multilayer(&self)->bool{self.media_type=="OPEN_EXR_MULTILAYER"}
}
#[derive(Clone,Debug,PartialEq)]
pub struct FileOutputStorage{pub file_name:String,pub format:FileFormat,
 pub items:Vec<OutputItem>}
impl Default for FileOutputStorage{fn default()->Self{Self{
 file_name:String::new(),format:FileFormat::default(),items:Vec::new()}}}
impl FileOutputStorage{
 pub fn copy_from(&mut self,other:&Self){*self=other.clone();}
 pub fn free(&mut self){self.items.clear();}
 /// Insert-link: a linked color/float/vector socket creates an item.
 pub fn insert_link(&mut self,name:&str,kind:SocketKind){
  let socket_type=match kind{SocketKind::Float=>SocketDataType::Float,
   SocketKind::Vector=>SocketDataType::Vector,_=>SocketDataType::Color};
  if !self.items.iter().any(|i|i.name==name){
   self.items.push(OutputItem{name:name.to_string(),socket_type,
    vector_dimensions:3,file_name:String::new(),save_as_render:false});}}
 pub fn extra_info(&self)->String{
  format!("{} ({} items)",self.format.media_type,self.items.len())}
}
/// Resolve an output path: base + item name + #### frame + extension.
pub fn output_path(storage:&FileOutputStorage,item:&OutputItem,frame:i32)->String{
 let base=if item.file_name.is_empty(){&storage.file_name}else{&item.file_name};
 let mut path=base.clone();
 if path.contains('#'){
  let hashes=path.chars().filter(|c|*c=='#').count();
  let frame_str=format!("{:0width$}",frame,width=hashes);
  let mut replaced=String::new();let mut done=false;
  for c in path.chars(){
   if c=='#'&&!done{replaced.push_str(&frame_str);done=true;}
   else if c!='#'{replaced.push(c);}}
  path=replaced;
 }else{
  path=format!("{}{:04}",path,frame);
 }
 if storage.format.use_file_extension{
  let ext=storage.format.extension();
  if !ext.is_empty()&&!path.to_lowercase().ends_with(ext){path.push_str(ext);}}
 path
}
/// Planned writes for one frame (the operation's work list).
#[derive(Clone,Debug,PartialEq)]
pub struct PlannedWrite{pub path:String,pub item_name:String,pub multilayer:bool}
pub fn execute(storage:&FileOutputStorage,frame:i32)->Vec<PlannedWrite>{
 if storage.format.is_multilayer(){
  let item=OutputItem{name:String::new(),socket_type:SocketDataType::Color,
   vector_dimensions:0,file_name:String::new(),save_as_render:false};
  return vec![PlannedWrite{path:output_path(storage,&item,frame),
   item_name:String::new(),multilayer:true}];}
 storage.items.iter().map(|item|PlannedWrite{
  path:output_path(storage,item,frame),item_name:item.name.clone(),
  multilayer:false}).collect()
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn paths_and_items(){
  let mut s=FileOutputStorage{file_name:"/tmp/render_####".to_string(),
   ..Default::default()};
  s.insert_link("Image",SocketKind::Color);
  s.insert_link("Image",SocketKind::Color);
  assert_eq!(s.items.len(),1);
  let writes=execute(&s,7);
  assert_eq!(writes[0].path,"/tmp/render_0007.png");}}
