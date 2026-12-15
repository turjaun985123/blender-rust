// Rust equivalent of upstream Blender file `source/blender/io/grease_pencil/intern/grease_pencil_io_export_pdf.cc`.
// Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/grease_pencil/intern/grease_pencil_io_export_pdf.cc";
pub const ORIGINAL_LINES: u32 = 361;
pub const STATUS: &str = "written-partial: libharu replaced by minimal PDF text generation; scene traversal stand-in";

pub const METER_TO_INCHES_FACTOR:f64=1000.0/25.4;
pub const DEFAULT_PDF_PPI:f64=72.0;
#[derive(Clone,Copy,Debug,Default)] pub struct Vec2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default)] pub struct Color{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
#[derive(Clone,Debug,Default)] pub struct Stroke{pub points:Vec<Vec2>,pub color:Color,pub fill:Option<Color>,pub opacity:f32,pub width:f32,pub cyclic:bool}
#[derive(Clone,Debug,Default)] pub struct Layer{pub name:String,pub strokes:Vec<Stroke>}
#[derive(Clone,Debug,Default)] pub struct GpObject{pub name:String,pub layers:Vec<Layer>}
pub fn meters_to_points(m:f64)->f64{m*METER_TO_INCHES_FACTOR*DEFAULT_PDF_PPI}
pub fn mm_to_points(mm:f64)->f64{mm/25.4*DEFAULT_PDF_PPI}
fn esc(s:&str)->String{s.replace('\\',"\\\\").replace('(',"\\(").replace(')',"\\)")}
pub struct PdfExporter{pub page_width:f32,pub page_height:f32,pages:Vec<String>}
impl PdfExporter{
 pub fn new(page_width:f32,page_height:f32)->Self{Self{page_width,page_height,pages:Vec::new()}}
 pub fn add_page(&mut self){self.pages.push(String::new());}
 fn content(&mut self)->&mut String{if self.pages.is_empty(){self.add_page();}self.pages.last_mut().unwrap()}
 pub fn write_path(&mut self,stroke:&Stroke){
  if stroke.points.is_empty(){return;}
  let mut s=String::new();
  s.push_str(&format!("{:.3} {:.3} {:.3} RG\n",stroke.color.r,stroke.color.g,stroke.color.b));
  if let Some(f)=stroke.fill{s.push_str(&format!("{:.3} {:.3} {:.3} rg\n",f.r,f.g,f.b));}
  s.push_str(&format!("{:.3} w 1 J 1 j\n",stroke.width.max(0.0)));
  for (i,p) in stroke.points.iter().enumerate(){
    // PDF origin is bottom-left; flip Y against page height.
    let y=self.page_height-p.y;
    s.push_str(&format!("{:.3} {:.3} {}\n",p.x,y,if i==0{"m"}else{"l"}));}
  if stroke.cyclic{s.push_str("h\n");}
  s.push_str(if stroke.fill.is_some(){"B\n"}else{"S\n"});
  self.content().push_str(&s);}
 pub fn export_grease_pencil_layer(&mut self,layer:&Layer){for s in &layer.strokes{self.write_path(s);}}
 pub fn export_grease_pencil_objects(&mut self,objects:&[GpObject]){
  for o in objects{for l in &o.layers{self.export_grease_pencil_layer(l);}}}
 /// Assemble a minimal multi-page PDF with correct xref offsets.
 pub fn create_document(&self,title:&str)->Vec<u8>{
  let mut objs:Vec<String>=Vec::new();
  let page_ids:Vec<usize>=(0..self.pages.len().max(1)).map(|i|3+i*2).collect();
  objs.push("<< /Type /Catalog /Pages 2 0 R >>".into());
  objs.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>",
    page_ids.iter().map(|i|format!("{} 0 R",i)).collect::<Vec<_>>().join(" "),page_ids.len()));
  for (i,content) in self.pages.iter().enumerate(){
    objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Contents {} 0 R >>",
      self.page_width,self.page_height,4+i*2));
    objs.push(format!("<< /Length {} >>\nstream\n{}endstream",content.len(),content));}
  if self.pages.is_empty(){objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] >>",self.page_width,self.page_height));}
  objs.push(format!("<< /Title ({}) /Creator (Blender Grease Pencil PDF Export) >>",esc(title)));
  let mut out=String::from("%PDF-1.4\n");let mut offsets=Vec::new();
  for (i,obj) in objs.iter().enumerate(){offsets.push(out.len());
    out.push_str(&format!("{} 0 obj\n{}\nendobj\n",i+1,obj));}
  let xref=out.len();
  out.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n",objs.len()+1));
  for off in &offsets{out.push_str(&format!("{:010} 00000 n \n",off));}
  out.push_str(&format!("trailer\n<< /Size {} /Root 1 0 R /Info {} 0 R >>\nstartxref\n{}\n%%EOF\n",objs.len()+1,objs.len(),xref));
  out.into_bytes()}
 pub fn export_scene(&mut self,objects:&[GpObject],selected_frames:&[i32])->Vec<u8>{
  if selected_frames.is_empty(){self.add_page();self.export_grease_pencil_objects(objects);}
  else{for _ in selected_frames{self.add_page();self.export_grease_pencil_objects(objects);}}
  self.create_document("Selected Frames")}
 pub fn write_to_file(&mut self,objects:&[GpObject],frames:&[i32],path:&std::path::Path)->std::io::Result<()>{
  std::fs::write(path,self.export_scene(objects,frames))}
}
pub fn export_pdf(objects:&[GpObject],frames:&[i32],w:f32,h:f32)->Vec<u8>{PdfExporter::new(w,h).export_scene(objects,frames)}
#[cfg(test)] mod tests{use super::*;#[test] fn pdf_bytes(){assert!((mm_to_points(25.4)-72.0).abs()<1e-9);
 let pdf=export_pdf(&[GpObject{name:"GP".into(),layers:vec![Layer{name:"L".into(),strokes:vec![Stroke{points:vec![Vec2{x:0.0,y:0.0},Vec2{x:10.0,y:10.0}],width:1.0,opacity:1.0,..Default::default()}]}]}],&[1],612.0,792.0);
 let s=String::from_utf8_lossy(&pdf);assert!(s.starts_with("%PDF-1.4")&&s.contains("%%EOF")&&s.contains("\nS\n") /* stroke operator on its own line */);}}
