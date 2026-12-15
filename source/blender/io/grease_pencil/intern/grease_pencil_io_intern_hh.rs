//! Rust equivalent of upstream Blender file `source/blender/io/grease_pencil/intern/grease_pencil_io_intern.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/grease_pencil/intern/grease_pencil_io_intern.hh";
pub const ORIGINAL_LINES: u32 = 126;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Color{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Bounds2{pub min:Vec2,pub max:Vec2}
impl Bounds2{pub fn new(p:Vec2)->Self{Self{min:p,max:p}}
 pub fn include(&mut self,p:Vec2){self.min.x=self.min.x.min(p.x);self.min.y=self.min.y.min(p.y);self.max.x=self.max.x.max(p.x);self.max.y=self.max.y.max(p.y);}
 pub fn size(&self)->Vec2{Vec2{x:self.max.x-self.min.x,y:self.max.y-self.min.y}}
 pub fn center(&self)->Vec2{Vec2{x:(self.min.x+self.max.x)*0.5,y:(self.min.y+self.max.y)*0.5}}}
#[derive(Clone,Debug,Default)] pub struct IoContext{pub scene_name:String,pub frame_current:i32,pub has_camera:bool}
#[derive(Clone,Debug)] pub struct ImportParams{pub scale:f32,pub resolution:f32}
impl Default for ImportParams{fn default()->Self{Self{scale:1.0,resolution:1.0}}}
#[derive(Clone,Debug)] pub struct ExportParams{pub selected_only:bool,pub use_fill:bool,pub frame_mode:i32}
impl Default for ExportParams{fn default()->Self{Self{selected_only:false,use_fill:true,frame_mode:0}}}
#[derive(Clone,Debug,Default)] pub struct GpObject{pub name:String,pub depth:f32,pub selected:bool,pub layers:Vec<GpLayer>}
#[derive(Clone,Debug,Default)] pub struct GpLayer{pub name:String,pub hidden:bool,pub opacity:f32,pub frames:Vec<GpFrame>}
#[derive(Clone,Debug,Default)] pub struct GpFrame{pub frame_number:i32,pub selected:bool,pub strokes:Vec<Stroke>}
#[derive(Clone,Debug,Default)] pub struct Stroke{pub points:Vec<Vec3>,pub radii:Vec<f32>,pub color:Color,pub opacity:f32,pub cyclic:bool,pub round_cap:bool,pub is_outline:bool,pub material_index:i32}
#[derive(Clone,Debug)] pub struct ObjectInfo{pub object_index:usize,pub depth:f32}
pub struct GreasePencilImporter{pub context:IoContext,pub params:ImportParams,pub object:Option<GpObject>,pub materials:Vec<String>}
impl GreasePencilImporter{
 pub fn new(context:IoContext,params:ImportParams)->Self{Self{context,params,object:None,materials:Vec::new()}}
 pub fn create_object(&mut self,name:&str)->&mut GpObject{self.object=Some(GpObject{name:name.to_string(),..Default::default()});self.object.as_mut().unwrap()}
 pub fn create_material(&mut self,name:&str)->i32{if let Some(i)=self.materials.iter().position(|m|m==name){return i as i32;}self.materials.push(name.to_string());(self.materials.len()-1) as i32}
}
pub struct GreasePencilExporter{pub context:IoContext,pub params:ExportParams,pub camera_persmat:Option<[f32;16]>,pub camera_rect:Option<Bounds2>,pub camera_fac:Vec2,pub screen_rect:Option<Bounds2>}
impl GreasePencilExporter{
 pub fn new(context:IoContext,params:ExportParams)->Self{Self{context,params,camera_persmat:None,camera_rect:None,camera_fac:Vec2{x:1.0,y:1.0},screen_rect:None}}
 pub fn is_selected_frame(&self,frame:&GpFrame,frame_number:i32)->bool{frame.selected||frame.frame_number==frame_number}
 pub fn coord_to_svg_string(&self,co:Vec2)->String{format!("{:.3},{:.3}",co.x,co.y)}
 pub fn project_to_screen(&self,p:Vec3)->Vec2{ // orthographic stand-in; persmat applied if present (row-major, w divide)
   if let Some(m)=self.camera_persmat{let w=m[12]*p.x+m[13]*p.y+m[14]*p.z+m[15];let w=if w.abs()<1e-8{1.0}else{w};
     return Vec2{x:(m[0]*p.x+m[1]*p.y+m[2]*p.z+m[3])/w*self.camera_fac.x,y:(m[4]*p.x+m[5]*p.y+m[6]*p.z+m[7])/w*self.camera_fac.y};}
   Vec2{x:p.x*self.camera_fac.x,y:p.y*self.camera_fac.y}}
 pub fn retrieve_objects(&self,objects:&[GpObject])->Vec<ObjectInfo>{let mut v:Vec<_>=objects.iter().enumerate().filter(|(_,o)|!self.params.selected_only||o.selected).map(|(i,o)|ObjectInfo{object_index:i,depth:o.depth}).collect();v.sort_by(|a,b|b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal));v}
}
#[cfg(test)] mod tests{use super::*;#[test] fn bounds_and_material(){let mut b=Bounds2::new(Vec2{x:0.0,y:1.0});b.include(Vec2{x:2.0,y:-1.0});assert_eq!(b.size(),Vec2{x:2.0,y:2.0});
 let mut i=GreasePencilImporter::new(IoContext::default(),ImportParams::default());assert_eq!(i.create_material("Ink"),0);assert_eq!(i.create_material("Ink"),0);}}
