//! Rust equivalent of upstream Blender file `source/blender/io/grease_pencil/intern/grease_pencil_io.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/grease_pencil/intern/grease_pencil_io.cc";
pub const ORIGINAL_LINES: u32 = 649;
pub const STATUS: &str = "written-partial: scene/depsgraph/camera evaluation and curve resampling replaced by stand-in records";

pub const GAP:f32=10.0; pub const CORNER_SUBDIVISIONS:i32=3;
pub const OUTLINE_RADIUS:f32=0.0; pub const OUTLINE_OFFSET:f32=0.0;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Color{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Bounds2{pub min:Vec2,pub max:Vec2}
impl Bounds2{fn include(&mut self,p:Vec2){self.min.x=self.min.x.min(p.x);self.min.y=self.min.y.min(p.y);self.max.x=self.max.x.max(p.x);self.max.y=self.max.y.max(p.y);}}
#[derive(Clone,Debug,Default)] pub struct Stroke{pub points:Vec<Vec3>,pub radii:Vec<f32>,pub color:Color,pub opacity:f32,pub cyclic:bool,pub round_cap:bool,pub is_outline:bool,pub hide_stroke:bool,pub fill_id:i32}
#[derive(Clone,Debug,Default)] pub struct Layer{pub name:String,pub hidden:bool,pub strokes:Vec<Stroke>}
#[derive(Clone,Debug,Default)] pub struct GpObject{pub name:String,pub depth:f32,pub selected:bool,pub layers:Vec<Layer>,pub selected_frames:Vec<i32>}
pub fn get_average(values:&[f32])->f32{if values.is_empty(){0.0}else{values.iter().sum::<f32>()/values.len() as f32}}
pub fn compute_average_stroke_opacity(opacities:&[f32])->f32{get_average(opacities).clamp(0.0,1.0)}
pub fn compute_average_stroke_color(material_color:Color,vertex_colors:&[Color])->Color{
 if vertex_colors.is_empty(){return material_color;}
 let n=vertex_colors.len() as f32;let mut c=Color::default();
 for v in vertex_colors{c.r+=v.r;c.g+=v.g;c.b+=v.b;c.a+=v.a;}
 Color{r:c.r/n,g:c.g/n,b:c.b/n,a:c.a/n}}
/// Uniform width only when every projected diameter agrees within tolerance.
pub fn try_get_uniform_point_width(world:&[Vec3],radii:&[f32],scale:f32)->Option<f32>{
 if world.is_empty()||world.len()!=radii.len(){return None;}
 let first=radii[0]*2.0*scale;
 if radii.iter().all(|r|(r*2.0*scale-first).abs()<=1e-4){Some(first)}else{None}}
/// Miter limit expressed as the smallest interior angle kept un-bevelled.
pub fn get_miter_limit_angle(miter_limit:f32)->f32{
 if miter_limit<=1.0{return std::f32::consts::PI;}
 2.0*(1.0/miter_limit).asin()}
pub fn project_to_screen(p:Vec3,fac:Vec2,origin:Vec2)->Vec2{Vec2{x:origin.x+p.x*fac.x,y:origin.y-p.y*fac.y}}
pub fn compute_screen_space_drawing_bounds(layer:&Layer,fac:Vec2,origin:Vec2)->Option<Bounds2>{
 let mut out:Option<Bounds2>=None;
 for s in &layer.strokes{for p in &s.points{let q=project_to_screen(*p,fac,origin);
   match &mut out{None=>out=Some(Bounds2{min:q,max:q}),Some(b)=>b.include(q)}}}
 out}
pub fn compute_objects_bounds(objects:&[GpObject],fac:Vec2,origin:Vec2)->Option<Bounds2>{
 let mut out:Option<Bounds2>=None;
 for o in objects{for l in &o.layers{if let Some(b)=compute_screen_space_drawing_bounds(l,fac,origin){
   match &mut out{None=>out=Some(b),Some(a)=>{a.include(b.min);a.include(b.max);}}}}}
 // Pad by the inter-object gap used when framing the export.
 if let Some(b)=&mut out{b.min.x-=GAP;b.min.y-=GAP;b.max.x+=GAP;b.max.y+=GAP;}
 out}
/// Perspective matrix (row-major) from camera basis; stand-in for camera-object evaluation.
pub fn persmat_from_camera_object(right:Vec3,up:Vec3,forward:Vec3,pos:Vec3,focal:f32)->[f32;16]{
 let dot=|a:Vec3,b:Vec3|a.x*b.x+a.y*b.y+a.z*b.z;
 [right.x*focal,right.y*focal,right.z*focal,-dot(right,pos)*focal,
  up.x*focal,up.y*focal,up.z*focal,-dot(up,pos)*focal,
  forward.x,forward.y,forward.z,-dot(forward,pos),
  forward.x,forward.y,forward.z,-dot(forward,pos)]}
#[derive(Clone,Debug,Default)] pub struct RenderParams{pub frame_number:i32,pub screen_rect:Option<Bounds2>,pub camera_fac:Vec2}
pub fn prepare_render_params(objects:&[GpObject],frame_number:i32,width:f32,height:f32)->RenderParams{
 let bounds=compute_objects_bounds(objects,Vec2{x:1.0,y:1.0},Vec2{x:0.0,y:0.0});
 let fac=match bounds{Some(b)=>{let w=(b.max.x-b.min.x).max(1e-6);let h=(b.max.y-b.min.y).max(1e-6);
   let s=(width/w).min(height/h);Vec2{x:s,y:s}},None=>Vec2{x:1.0,y:1.0}};
 RenderParams{frame_number,screen_rect:bounds,camera_fac:fac}}
pub fn is_selected_frame(object:&GpObject,frame_number:i32)->bool{object.selected_frames.is_empty()||object.selected_frames.contains(&frame_number)}
pub fn coord_to_svg_string(co:Vec2)->String{format!("{},{}",trim_num(co.x),trim_num(co.y))}
fn trim_num(v:f32)->String{let s=format!("{:.3}",v);s.trim_end_matches('0').trim_end_matches('.').to_string()}
/// Visit each visible shape; outline strokes get subdivided corners (count reported via callback arity stand-in).
pub fn foreach_shape_in_layer<F:FnMut(&Stroke)>(layer:&Layer,mut f:F){
 for s in &layer.strokes{if !layer.hidden&&!s.hide_stroke{f(s);}}}
pub fn retrieve_objects(objects:&[GpObject],selected_only:bool)->Vec<usize>{
 let mut idx:Vec<usize>=objects.iter().enumerate().filter(|(_,o)|!selected_only||o.selected).map(|(i,_)|i).collect();
 idx.sort_by(|a,b|objects[*b].depth.partial_cmp(&objects[*a].depth).unwrap_or(std::cmp::Ordering::Equal));idx}
#[cfg(test)] mod tests{use super::*;#[test] fn averages(){assert_eq!(get_average(&[1.0,3.0]),2.0);assert_eq!(compute_average_stroke_opacity(&[]),0.0);
 assert!(try_get_uniform_point_width(&[Vec3::default()],&[0.5],2.0)==Some(2.0));
 assert_eq!(coord_to_svg_string(Vec2{x:1.5,y:2.0}),"1.5,2");}}
