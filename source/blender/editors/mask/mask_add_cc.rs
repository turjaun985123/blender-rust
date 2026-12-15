//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_add.cc";
pub const ORIGINAL_LINES: u32 = 926;
pub const STATUS: &str = "written-partial: mouse invoke/modal handling, parent tracking, shape-key auto-key and view-lock restore";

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

pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"MASK_OT_add_vertex",name:"Add Vertex",flags:"OPTYPE_REGISTER|OPTYPE_UNDO",
  poll:"ED_maskedit_visible_splines_poll",exec:"add_vertex_exec",invoke:"add_vertex_invoke",
  props:&["location"]},
 OperatorDef{idname:"MASK_OT_add_feather_vertex",name:"Add Feather Vertex",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_mask_poll",
  exec:"add_feather_vertex_exec",invoke:"add_feather_vertex_invoke",props:&["location"]},
 OperatorDef{idname:"MASK_OT_primitive_circle_add",name:"Add Circle",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_visible_splines_poll",
  exec:"primitive_circle_add_exec",invoke:"primitive_add_invoke",props:&["size","location"]},
 OperatorDef{idname:"MASK_OT_primitive_square_add",name:"Add Square",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_maskedit_visible_splines_poll",
  exec:"primitive_square_add_exec",invoke:"primitive_add_invoke",props:&["size","location"]},
];
/// setup_vertex_point: handles start at the knot, feather weight 1.
pub fn setup_vertex_point(co:Vec2,handle_type:HandleType)->MaskPoint{
 MaskPoint{co,handle_left:co,handle_right:co,selected:true,handle_type,..Default::default()}}
/// Insert after `index` (mask_spline_add_point_at_index).
pub fn spline_add_point_at_index(s:&mut MaskSpline,index:usize,p:MaskPoint){
 let i=(index+1).min(s.points.len());s.points.insert(i,p);}
fn bezier(p0:Vec2,h0:Vec2,h1:Vec2,p1:Vec2,u:f32)->Vec2{
 let v=1.0-u;p0.scale(v*v*v).add(h0.scale(3.0*v*v*u))
  .add(h1.scale(3.0*v*u*u)).add(p1.scale(u*u*u))}
/// Subdivide: insert the curve midpoint of segment `seg`, splitting handles.
pub fn add_vertex_subdivide(s:&mut MaskSpline,seg:usize)->bool{
 if s.points.len()<2||seg>=s.points.len(){return false;}
 let a=s.points[seg];let b=s.points[(seg+1)%s.points.len()];
 if !s.cyclic&&seg+1>=s.points.len(){return false;}
 let mid=bezier(a.co,a.handle_right,b.handle_left,b.co,0.5);
 let mut p=setup_vertex_point(mid,a.handle_type);
 p.feather_offset=a.feather_offset.add(b.feather_offset).scale(0.5);
 spline_add_point_at_index(s,seg,p);true}
/// Extrude: append a point continuing from the last selected/end point.
pub fn add_vertex_extrude(s:&mut MaskSpline,co:Vec2)->usize{
 let ht=s.points.last().map(|p|p.handle_type).unwrap_or(HandleType::Free);
 s.points.push(setup_vertex_point(co,ht));s.points.len()-1}
/// New spline with a single vertex (add_vertex_new).
pub fn add_vertex_new(layer:&mut MaskLayer,co:Vec2)->usize{
 layer.splines.push(MaskSpline{points:vec![setup_vertex_point(co,HandleType::Free)],
  ..Default::default()});
 layer.splines.len()-1}
/// Feather vertex: offset the nearest point's feather toward `co`.
pub fn add_feather_vertex(s:&mut MaskSpline,co:Vec2)->Option<usize>{
 let (i,_)=s.points.iter().enumerate()
  .map(|(i,p)|(i,p.co.sub(co).len()))
  .min_by(|a,b|a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))?;
 s.points[i].feather_offset=co.sub(s.points[i].co);Some(i)}
/// Primitive points in unit space; circle uses AUTO handles, square VECTOR.
pub fn primitive_points(circle:bool)->Vec<Vec2>{
 if circle{vec![Vec2::new(0.0,1.0),Vec2::new(1.0,0.0),Vec2::new(0.0,-1.0),Vec2::new(-1.0,0.0)]}
 else{vec![Vec2::new(-1.0,-1.0),Vec2::new(1.0,-1.0),Vec2::new(1.0,1.0),Vec2::new(-1.0,1.0)]}}
/// create_primitive_from_points: scale=size/max(w,h), centred on location,
/// cyclic spline appended to the active layer.
pub fn create_primitive(layer:&mut MaskLayer,circle:bool,size:f32,
 frame:(f32,f32),location:Vec2)->usize{
 let scale=size/frame.0.max(frame.1).max(1.0);
 let ht=if circle{HandleType::Auto}else{HandleType::Vector};
 let points=primitive_points(circle).into_iter()
  .map(|p|setup_vertex_point(location.add(p.scale(scale)),ht)).collect();
 layer.splines.push(MaskSpline{points,cyclic:true,selected:true,..Default::default()});
 layer.splines.len()-1}
#[cfg(test)] mod tests{use super::*;
 #[test] fn add_ops(){let mut layer=MaskLayer::default();
  create_primitive(&mut layer,true,100.0,(200.0,100.0),Vec2::new(0.5,0.5));
  assert_eq!(layer.splines[0].points.len(),4);assert!(layer.splines[0].cyclic);
  assert!(add_vertex_subdivide(&mut layer.splines[0],0));
  assert_eq!(layer.splines[0].points.len(),5);
  assert_eq!(add_feather_vertex(&mut layer.splines[0],Vec2::new(0.5,1.5)),Some(0));}}
