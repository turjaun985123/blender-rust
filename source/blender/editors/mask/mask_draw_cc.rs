//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_draw.cc";
pub const ORIGINAL_LINES: u32 = 832;
pub const STATUS: &str = "written-partial: GPU immediate-mode drawing, rasterised overlay texture and theme colour lookup";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn len(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HandleType{Free,Auto,Vector,Aligned,AutoClamped}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MaskPoint{pub co:Vec2,pub handle_left:Vec2,pub handle_right:Vec2,
 pub feather_offset:Vec2,pub feather_weight:f32,pub selected:bool,pub handle_type:HandleType}
impl Default for MaskPoint{fn default()->Self{Self{co:Vec2::default(),
 handle_left:Vec2::default(),handle_right:Vec2::default(),feather_offset:Vec2::default(),
 feather_weight:1.0,selected:false,handle_type:HandleType::Free}}}
#[derive(Clone,Debug,Default)]
pub struct MaskSpline{pub points:Vec<MaskPoint>,pub cyclic:bool,pub hidden:bool,
 pub no_fill:bool,pub selected:bool}
#[derive(Clone,Debug,Default)]
pub struct MaskLayer{pub name:String,pub splines:Vec<MaskSpline>,pub hide_view:bool,
 pub hide_select:bool,pub alpha:f32}
#[derive(Clone,Debug,Default)]
pub struct Mask{pub name:String,pub layers:Vec<MaskLayer>,pub active_layer:usize}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub flags:&'static str,
 pub poll:&'static str,pub exec:&'static str,pub invoke:&'static str,
 pub props:&'static [&'static str]}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DrawType{Outline,Black,White,Dash}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OverlayMode{AlphaChannel,Combined}
pub const DRAWFLAG_OVERLAY:u32=1;
pub const DRAWFLAG_SPLINE:u32=2;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Rgba{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
impl Rgba{pub const BLACK:Self=Self{r:0.0,g:0.0,b:0.0,a:1.0};
 pub const WHITE:Self=Self{r:1.0,g:1.0,b:1.0,a:1.0};}
/// mask_spline_color_get: selected splines take the theme select colour.
pub fn mask_spline_color(selected:bool,theme_select:Rgba,theme_normal:Rgba)->Rgba{
 if selected{theme_select}else{theme_normal}}
/// Feather colour is the spline colour at reduced alpha.
pub fn mask_spline_feather_color(c:Rgba)->Rgba{Rgba{a:c.a*0.5,..c}}
/// mask_color_active_tint: inactive layers are dimmed toward grey.
pub fn mask_color_active_tint(c:Rgba,is_active:bool)->Rgba{
 if is_active{c}else{let g=(c.r+c.g+c.b)/3.0;
  Rgba{r:(c.r+g)*0.5,g:(c.g+g)*0.5,b:(c.b+g)*0.5,a:c.a*0.6}}}
/// Colour pair per draw type (dash alternates spline/black).
pub fn draw_type_colors(dt:DrawType,spline:Rgba,is_active:bool)->Vec<Rgba>{
 match dt{DrawType::Outline=>vec![mask_color_active_tint(spline,is_active)],
  DrawType::Black=>vec![mask_color_active_tint(Rgba::BLACK,is_active)],
  DrawType::White=>vec![mask_color_active_tint(Rgba::WHITE,is_active)],
  DrawType::Dash=>vec![mask_color_active_tint(spline,is_active),
   mask_color_active_tint(Rgba::BLACK,is_active)]}}
fn bezier(p0:Vec2,h0:Vec2,h1:Vec2,p1:Vec2,u:f32)->Vec2{
 let v=1.0-u;p0.scale(v*v*v).add(h0.scale(3.0*v*v*u))
  .add(h1.scale(3.0*v*u*u)).add(p1.scale(u*u*u))}
/// Sampled polyline for one spline (draw_spline_curve), feather variant included.
pub fn spline_polyline(s:&MaskSpline,feather:bool,samples_per_seg:usize)->Vec<Vec2>{
 let n=s.points.len();if n<2{return s.points.iter().map(|p|p.co).collect();}
 let segs=if s.cyclic{n}else{n-1};let mut out=Vec::new();
 for seg in 0..segs{let a=&s.points[seg];let b=&s.points[(seg+1)%n];
  let off=|p:&MaskPoint|if feather{p.feather_offset}else{Vec2::default()};
  for i in 0..samples_per_seg.max(1){
   out.push(bezier(a.co.add(off(a)),a.handle_right.add(off(a)),
    b.handle_left.add(off(b)),b.co.add(off(b)),i as f32/samples_per_seg.max(1) as f32));}}
 if !s.cyclic{out.push(s.points[n-1].co);} out}
/// Which handle sticks out for drawing (draw_single_handle decision).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WhichHandle{None,Left,Right,Stick}
pub fn visible_handles(p:&MaskPoint,show_handles:bool)->Vec<(WhichHandle,Vec2)>{
 if !show_handles||!p.selected{return Vec::new();}
 vec![(WhichHandle::Left,p.handle_left),(WhichHandle::Right,p.handle_right)]}
/// Layers/splines actually drawn: skip hidden layers and hidden splines.
pub fn drawable_splines(mask:&Mask)->Vec<(usize,usize)>{
 let mut out=Vec::new();
 for (li,l) in mask.layers.iter().enumerate(){if l.hide_view{continue;}
  for (si,s) in l.splines.iter().enumerate(){if !s.hidden{out.push((li,si));}}}
 out}
/// Overlay blend colour for the rasterised mask (alpha/combined modes).
pub fn overlay_blend(mode:OverlayMode,blend_factor:f32)->Rgba{
 match mode{OverlayMode::AlphaChannel=>Rgba{r:0.0,g:0.0,b:0.0,a:blend_factor},
  OverlayMode::Combined=>Rgba{r:blend_factor,g:blend_factor,b:blend_factor,a:blend_factor}}}
/// Frame-strip geometry for ED_mask_draw_frames.
pub fn frame_strip_x(frame:i32,start:i32,end:i32,region_width:f32)->f32{
 let framelen=region_width/((end-start+1).max(1) as f32);
 (frame-start) as f32*framelen}
#[cfg(test)] mod tests{use super::*;
 #[test] fn draw_logic(){let mut s=MaskSpline::default();
  s.points=vec![setup_pt(0.0,0.0),setup_pt(1.0,0.0)];
  assert_eq!(spline_polyline(&s,false,4).len(),5);
  assert_eq!(draw_type_colors(DrawType::Dash,Rgba::WHITE,true).len(),2);
  assert!(mask_color_active_tint(Rgba::WHITE,false).a<1.0);}
 fn setup_pt(x:f32,y:f32)->MaskPoint{MaskPoint{co:Vec2::new(x,y),
  handle_left:Vec2::new(x,y),handle_right:Vec2::new(x,y),selected:true,..Default::default()}}}
