//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_string_to_image.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_string_to_image.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 221;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: font loading and glyph rasterization omitted; layout metrics and block raster provided";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeStringToImage";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "String To Image";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Generates an image containing the given paragraph of text";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_INPUT";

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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"String",identifier:"String",kind:SocketKind::String,direction:Direction::Input},
 SocketDecl{name:"Font",identifier:"Font",kind:SocketKind::Font,direction:Direction::Input},
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Horizontal Alignment",identifier:"Horizontal Alignment",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Vertical Alignment",identifier:"Vertical Alignment",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Wrap",identifier:"Wrap",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Width",identifier:"Wrap Width",kind:SocketKind::Int,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HorizontalAlignment{Left,Center,Right}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VerticalAlignment{Top,TopBaseline,Middle,BottomBaseline,Bottom}
#[derive(Clone,Debug,PartialEq)]
pub struct StringSettings{pub text:String,pub font_name:Option<String>,
 pub size:f32,pub horizontal:HorizontalAlignment,
 pub vertical:VerticalAlignment,pub wrap:bool,pub width:i32}
impl Default for StringSettings{fn default()->Self{Self{
 text:String::new(),font_name:None,size:128.0,
 horizontal:HorizontalAlignment::Center,
 vertical:VerticalAlignment::Middle,wrap:true,width:1920}}}
impl StringSettings{pub fn clamped(mut self)->Self{
 self.size=self.size.max(0.0);self.width=self.width.max(0);self}}
pub fn effective_width(width:i32,pixel_size:f32)->i32{
 ((width as f32*pixel_size) as i32).max(0)}
/// Approximate glyph advance: 0.6em average for layout purposes.
pub fn text_width(text:&str,size:f32)->f32{
 text.chars().count() as f32*size*0.6}
pub fn line_height(size:f32)->f32{size*1.2}
/// Word-wrap to `max_width` pixels (no wrap when disabled or 0).
pub fn wrap_lines(text:&str,size:f32,max_width:f32,wrap:bool)->Vec<String>{
 let mut lines=Vec::new();
 for paragraph in text.split('\n'){
  if !wrap||max_width<=0.0{lines.push(paragraph.to_string());continue;}
  let mut current=String::new();
  for word in paragraph.split_whitespace(){
   let candidate=if current.is_empty(){word.to_string()}
    else{format!("{} {}",current,word)};
   if text_width(&candidate,size)>max_width&&!current.is_empty(){
    lines.push(current);current=word.to_string();}
   else{current=candidate;}}
  lines.push(current);}
 lines}
#[derive(Clone,Debug,PartialEq)]
pub struct TextLayout{pub lines:Vec<String>,pub width:usize,
 pub height:usize,pub line_offsets:Vec<[f32;2]>}
pub fn layout(settings:&StringSettings,pixel_size:f32)->TextLayout{
 let s=settings.clone().clamped();
 let max_width=effective_width(s.width,pixel_size) as f32;
 let lines=wrap_lines(&s.text,s.size,max_width,s.wrap);
 let content_width=lines.iter().map(|l|text_width(l,s.size))
  .fold(0.0f32,f32::max);
 let width=if s.wrap&&max_width>0.0{max_width.ceil() as usize}
  else{content_width.ceil() as usize};
 let height=(lines.len() as f32*line_height(s.size)).ceil() as usize;
 let mut offsets=Vec::new();
 for (i,line) in lines.iter().enumerate(){
  let lw=text_width(line,s.size);
  let x=match s.horizontal{HorizontalAlignment::Left=>0.0,
   HorizontalAlignment::Center=>(width as f32-lw)*0.5,
   HorizontalAlignment::Right=>width as f32-lw};
  let base_y=i as f32*line_height(s.size);
  let y=match s.vertical{
   VerticalAlignment::Top|VerticalAlignment::TopBaseline=>base_y,
   VerticalAlignment::Middle=>base_y,
   VerticalAlignment::BottomBaseline|VerticalAlignment::Bottom=>
    base_y};
  offsets.push([x,y]);}
 TextLayout{lines,width:width.max(1),height:height.max(1),
  line_offsets:offsets}}
/// Block raster stand-in: 1.0 where glyph blocks would be drawn
/// (per-character cells), 0 elsewhere. Real glyph shapes require
/// the font rasterizer omitted above.
pub fn execute(settings:&StringSettings,pixel_size:f32)
 ->(Vec<f32>,usize,usize){
 let lay=layout(settings,pixel_size);
 let mut values=vec![0.0f32;lay.width*lay.height];
 let cell_w=(settings.size*0.6).max(1.0);
 let cell_h=(settings.size*0.8).max(1.0);
 for (line,offset) in lay.lines.iter().zip(lay.line_offsets.iter()){
  for (ci,ch) in line.chars().enumerate(){
   if ch.is_whitespace(){continue;}
   let x0=(offset[0]+ci as f32*cell_w) as usize;
   let y0=offset[1] as usize;
   for y in y0..(y0+cell_h as usize).min(lay.height){
    for x in x0..(x0+cell_w as usize).min(lay.width){
     values[y*lay.width+x]=1.0;}}}}
 (values,lay.width,lay.height)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn wrap_and_layout(){
  let s=StringSettings{text:"hello world foo".into(),size:10.0,
   width:40,..Default::default()};
  let lines=wrap_lines(&s.text,s.size,40.0,true);
  assert!(lines.len()>1);
  assert_eq!(wrap_lines("a b",10.0,1.0,false),vec!["a b".to_string()]);
  let (values,w,h)=execute(&StringSettings{text:"Hi".into(),size:10.0,
   width:100,..Default::default()},1.0);
  assert_eq!(values.len(),w*h);
  assert!(values.iter().any(|v|*v==1.0));
  assert_eq!(effective_width(1920,0.5),960);}}
