//! Rust equivalent of upstream Blender file `source/blender/io/grease_pencil/intern/grease_pencil_io_export_svg.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/grease_pencil/intern/grease_pencil_io_export_svg.cc";
pub const ORIGINAL_LINES: u32 = 563;
pub const STATUS: &str = "written-partial: scene traversal replaced by stand-in layers; SVG text generation real";

pub const SVG_EXPORTER_NAME:&str="SVG Export for Grease Pencil";
pub const SVG_EXPORTER_VERSION:&str="v2.1";
#[derive(Clone,Copy,Debug,Default)] pub struct Vec2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default)] pub struct Color{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
#[derive(Clone,Debug,Default)] pub struct Stroke{pub points:Vec<Vec2>,pub color:Color,pub fill:Option<Color>,pub opacity:f32,pub width:Option<f32>,pub cyclic:bool,pub round_cap:bool}
#[derive(Clone,Debug,Default)] pub struct Layer{pub name:String,pub opacity:f32,pub strokes:Vec<Stroke>}
#[derive(Clone,Debug,Default)] pub struct GpObject{pub name:String,pub layers:Vec<Layer>}
pub fn rgb_to_hexstr(c:Color)->String{let q=|v:f32|((v.clamp(0.0,1.0)*255.0).round() as u32);
 format!("#{:02X}{:02X}{:02X}",q(c.r),q(c.g),q(c.b))}
pub fn escape_xml(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;")}
pub fn get_node_uuid_string(uuid:u64)->String{format!(".uuid_{:#x}",uuid)}
pub fn frame_name(frame:i32)->String{format!("blender_frame.{}",frame)}
pub fn write_stroke_color_attribute(out:&mut String,c:Color){out.push_str(&format!(" stroke=\"{}\"",rgb_to_hexstr(c)));}
pub fn write_fill_color_attribute(out:&mut String,fill:Option<Color>){
 match fill{Some(c)=>out.push_str(&format!(" fill=\"{}\"",rgb_to_hexstr(c))),None=>out.push_str(" fill=\"none\"")}}
pub fn write_rect(out:&mut String,x:f32,y:f32,w:f32,h:f32,fill:Color){
 out.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>\n",x,y,w,h,rgb_to_hexstr(fill)));}
pub fn write_path(out:&mut String,stroke:&Stroke){
 if stroke.points.is_empty(){return;}
 out.push_str("<path d=\"");
 for (i,p) in stroke.points.iter().enumerate(){
   if i==0{out.push_str(&format!("M {:.3} {:.3}",p.x,p.y));}
   else{out.push_str(&format!(" L {:.3} {:.3}",p.x,p.y));}}
 if stroke.cyclic{out.push_str(" Z");}
 out.push('"');write_stroke_color_attribute(out,stroke.color);write_fill_color_attribute(out,stroke.fill);
 if let Some(w)=stroke.width{out.push_str(&format!(" stroke-width=\"{:.3}\"",w));}
 out.push_str(if stroke.round_cap{" stroke-linecap=\"round\" stroke-linejoin=\"round\""}else{" stroke-linecap=\"butt\" stroke-linejoin=\"bevel\""});
 if stroke.opacity<1.0{out.push_str(&format!(" opacity=\"{:.3}\"",stroke.opacity.clamp(0.0,1.0)));}
 out.push_str("/>\n");}
pub fn write_document_header(out:&mut String,width:f32,height:f32){
 out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
 out.push_str(&format!("<!-- Generator: Blender, {} {} -->\n",SVG_EXPORTER_NAME,SVG_EXPORTER_VERSION));
 out.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",width,height,width,height));}
pub fn write_animation_node(out:&mut String,frames:&[i32],fps:f32){
 if frames.len()<2{return;}
 let dur=frames.len() as f32/fps.max(1.0);
 out.push_str(&format!("<animate attributeName=\"display\" dur=\"{:.3}s\" repeatCount=\"indefinite\"/>\n",dur));}
pub struct SvgExporter{pub width:f32,pub height:f32,pub background:Option<Color>,pub animated:bool,pub fps:f32}
impl SvgExporter{
 pub fn export_grease_pencil_layer(&self,out:&mut String,layer:&Layer){
  out.push_str(&format!("<g id=\"{}\" opacity=\"{:.3}\">\n",escape_xml(&layer.name),layer.opacity.clamp(0.0,1.0)));
  for s in &layer.strokes{write_path(out,s);}
  out.push_str("</g>\n");}
 pub fn export_grease_pencil_objects(&self,out:&mut String,objects:&[GpObject]){
  for (i,o) in objects.iter().enumerate(){
   out.push_str(&format!("<g id=\"blender_object.{}.{}\">\n",escape_xml(&o.name),i));
   for l in &o.layers{self.export_grease_pencil_layer(out,l);}
   out.push_str("</g>\n");}}
 pub fn write_main_node(&self,out:&mut String,objects:&[GpObject],frames:&[i32]){
  out.push_str("<g id=\"blender_frames\">\n");
  if self.animated{write_animation_node(out,frames,self.fps);}
  for f in frames{out.push_str(&format!("<g id=\"{}\">\n",frame_name(*f)));
    self.export_grease_pencil_objects(out,objects);out.push_str("</g>\n");}
  if frames.is_empty(){self.export_grease_pencil_objects(out,objects);}
  out.push_str("</g>\n");}
 pub fn export_scene(&self,objects:&[GpObject],frames:&[i32])->String{
  let mut out=String::new();write_document_header(&mut out,self.width,self.height);
  if let Some(bg)=self.background{write_rect(&mut out,0.0,0.0,self.width,self.height,bg);}
  self.write_main_node(&mut out,objects,frames);out.push_str("</svg>\n");out}
 pub fn write_to_file(&self,objects:&[GpObject],frames:&[i32],path:&std::path::Path)->std::io::Result<()>{
  std::fs::write(path,self.export_scene(objects,frames))}
}
pub fn export_svg(objects:&[GpObject],frames:&[i32],width:f32,height:f32)->String{
 SvgExporter{width,height,background:None,animated:frames.len()>1,fps:24.0}.export_scene(objects,frames)}
#[cfg(test)] mod tests{use super::*;#[test] fn svg_text(){assert_eq!(rgb_to_hexstr(Color{r:1.0,g:0.5,b:0.0,a:1.0}),"#FF8000");
 let s=export_svg(&[GpObject{name:"GP".into(),layers:vec![Layer{name:"L".into(),opacity:1.0,strokes:vec![Stroke{points:vec![Vec2{x:0.0,y:0.0},Vec2{x:1.0,y:1.0}],opacity:1.0,..Default::default()}]}]}],&[1],100.0,50.0);
 assert!(s.contains("<svg")&&s.contains("M 0.000 0.000"));}}
