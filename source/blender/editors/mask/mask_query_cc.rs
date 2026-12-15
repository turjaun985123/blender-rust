//! Mask nearest-point, bounds, pivot and 2D-view query logic.
//! Original: `source/blender/editors/mask/mask_query.cc` (884 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_query.cc";
pub const ORIGINAL_LINES: u32 = 884;
pub const STATUS: &str = "written-partial: evaluated-mask/depsgraph lookup, space-clip/image/sequencer queries, feather UW interpolation and deform/project evaluation";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{
 pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn len_sq(self)->f32{self.x*self.x+self.y*self.y}
 pub fn len(self)->f32{self.len_sq().sqrt()}
 pub fn normalized(self)->Self{let l=self.len();if l>1e-8{self.scale(1.0/l)}else{Self::default()}}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WhichHandle{None,Left,Right,Both}
#[derive(Clone,Debug,Default)]
pub struct MaskPoint{
 pub co:Vec2,pub handle_left:Vec2,pub handle_right:Vec2,
 pub feather_offset:Vec2,pub selected:bool,pub handle_selected:bool,
 pub feather_uws:Vec<(f32,Vec2)>, // (u along segment, feather point)
}
#[derive(Clone,Debug,Default)]
pub struct MaskSpline{pub points:Vec<MaskPoint>,pub cyclic:bool,pub hidden:bool}
#[derive(Clone,Debug,Default)]
pub struct MaskLayer{pub splines:Vec<MaskSpline>,pub hide_view:bool,pub hide_select:bool}
#[derive(Clone,Debug,Default)]
pub struct Mask{pub layers:Vec<MaskLayer>}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Nearest{pub layer:usize,pub spline:usize,pub point:usize,
 pub which:WhichHandle,pub score:f32,pub u:f32,pub co:Vec2}
/// Aspect-corrected squared distance, as upstream scales by pixel-space factors.
fn dist_sq(a:Vec2,b:Vec2,scale:Vec2)->f32{
 let d=a.sub(b); (d.x*scale.x).powi(2)+(d.y*scale.y).powi(2)}
pub fn mask_point_scaled_handle(p:&MaskPoint,scale:Vec2)->(Vec2,Vec2){
 (Vec2::new(p.handle_left.x*scale.x,p.handle_left.y*scale.y),
  Vec2::new(p.handle_right.x*scale.x,p.handle_right.y*scale.y))}
/// Cubic Bezier evaluation for a spline segment (knot, handles, next knot).
pub fn bezier(p0:Vec2,h0:Vec2,h1:Vec2,p1:Vec2,u:f32)->Vec2{
 let v=1.0-u; p0.scale(v*v*v).add(h0.scale(3.0*v*v*u))
  .add(h1.scale(3.0*v*u*u)).add(p1.scale(u*u*u))}
pub fn bezier_tangent(p0:Vec2,h0:Vec2,h1:Vec2,p1:Vec2,u:f32)->Vec2{
 let v=1.0-u; h0.sub(p0).scale(3.0*v*v)
  .add(h1.sub(h0).scale(6.0*v*u)).add(p1.sub(h1).scale(3.0*u*u)).normalized()}
fn segments(s:&MaskSpline)->usize{
 if s.points.len()<2{0}else if s.cyclic{s.points.len()}else{s.points.len()-1}}
/// ED_mask_find_nearest_diff_point: nearest sampled point on spline curves
/// (or feather curves when `feather`), within threshold; returns tangent too.
pub fn ed_mask_find_nearest_diff_point(mask:&Mask,co:Vec2,threshold:f32,
 feather:bool,scale:Vec2)->Option<(Nearest,Vec2)>{
 let thr_sq=threshold*threshold; let mut best:Option<(Nearest,Vec2)>=None;
 for (li,layer) in mask.layers.iter().enumerate(){
  if layer.hide_view||layer.hide_select{continue;}
  for (si,spline) in layer.splines.iter().enumerate(){
   if spline.hidden{continue;}
   for seg in 0..segments(spline){
    let a=&spline.points[seg];
    let b=&spline.points[(seg+1)%spline.points.len()];
    let (p0,h0,h1,p1)=if feather{
      (a.co.add(a.feather_offset),a.handle_right.add(a.feather_offset),
       b.handle_left.add(b.feather_offset),b.co.add(b.feather_offset))
    }else{(a.co,a.handle_right,b.handle_left,b.co)};
    // 32 samples/segment mirrors upstream differential search granularity.
    for i in 0..=32{
     let u=i as f32/32.0; let p=bezier(p0,h0,h1,p1,u);
     let d=dist_sq(p,co,scale);
     if d<thr_sq&&best.as_ref().map_or(true,|(n,_)|d<n.score){
      best=Some((Nearest{layer:li,spline:si,point:seg,
        which:WhichHandle::None,score:d,u,co:p},
        bezier_tangent(p0,h0,h1,p1,u)));
     }
    }
   }
  }
 }
 best
}
/// ED_mask_point_find_nearest: nearest knot or handle.
pub fn ed_mask_point_find_nearest(mask:&Mask,co:Vec2,threshold:f32,scale:Vec2)
 ->Option<Nearest>{
 let thr_sq=threshold*threshold; let mut best:Option<Nearest>=None;
 for (li,layer) in mask.layers.iter().enumerate(){
  if layer.hide_view||layer.hide_select{continue;}
  for (si,spline) in layer.splines.iter().enumerate(){
   if spline.hidden{continue;}
   for (pi,p) in spline.points.iter().enumerate(){
    for (which,c) in [(WhichHandle::Both,p.co),
                      (WhichHandle::Left,p.handle_left),
                      (WhichHandle::Right,p.handle_right)]{
     let d=dist_sq(c,co,scale);
     if d<thr_sq&&best.as_ref().map_or(true,|n|d<n.score){
      best=Some(Nearest{layer:li,spline:si,point:pi,which,score:d,u:0.0,co:c});
     }
    }
   }
  }
 }
 best
}
/// ED_mask_feather_find_nearest over stored feather UW points.
pub fn ed_mask_feather_find_nearest(mask:&Mask,co:Vec2,threshold:f32,scale:Vec2)
 ->Option<Nearest>{
 let thr_sq=threshold*threshold; let mut best:Option<Nearest>=None;
 for (li,layer) in mask.layers.iter().enumerate(){
  if layer.hide_view||layer.hide_select{continue;}
  for (si,spline) in layer.splines.iter().enumerate(){
   for (pi,p) in spline.points.iter().enumerate(){
    for &(u,c) in &p.feather_uws{
     let d=dist_sq(c,co,scale);
     if d<thr_sq&&best.as_ref().map_or(true,|n|d<n.score){
      best=Some(Nearest{layer:li,spline:si,point:pi,
        which:WhichHandle::None,score:d,u,co:c});
     }
    }
   }
  }
 }
 best
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SpaceKind{Clip,Sequencer,Image,Other}
#[derive(Clone,Copy,Debug)]
pub struct View2d{pub min:Vec2,pub max:Vec2,pub region_w:f32,pub region_h:f32}
/// ED_mask_mouse_pos / point_pos conversions between region and mask space.
pub fn ed_mask_mouse_pos(view:&View2d,mval:(f32,f32))->Vec2{
 Vec2::new(view.min.x+(view.max.x-view.min.x)*mval.0/view.region_w.max(1.0),
           view.min.y+(view.max.y-view.min.y)*mval.1/view.region_h.max(1.0))}
pub fn ed_mask_point_pos(view:&View2d,co:Vec2)->(f32,f32){
 ((co.x-view.min.x)/(view.max.x-view.min.x)*view.region_w,
  (co.y-view.min.y)/(view.max.y-view.min.y)*view.region_h)}
pub fn ed_mask_point_pos_reverse(view:&View2d,px:(f32,f32))->Vec2{
 ed_mask_mouse_pos(view,px)}
fn include(min:&mut Vec2,max:&mut Vec2,c:Vec2){
 min.x=min.x.min(c.x);min.y=min.y.min(c.y);
 max.x=max.x.max(c.x);max.y=max.y.max(c.y);}
/// ED_mask_selected_minmax.
pub fn ed_mask_selected_minmax(mask:&Mask,handles_as_knot:bool,
 handles_selected_only:bool)->Option<(Vec2,Vec2)>{
 let mut min=Vec2::new(f32::MAX,f32::MAX);
 let mut max=Vec2::new(f32::MIN,f32::MIN); let mut ok=false;
 for layer in &mask.layers{
  if layer.hide_view||layer.hide_select{continue;}
  for spline in &layer.splines{
   for p in &spline.points{
    if p.selected{include(&mut min,&mut max,p.co);ok=true;}
    if handles_as_knot&&(!handles_selected_only||p.handle_selected){
     include(&mut min,&mut max,p.handle_left);
     include(&mut min,&mut max,p.handle_right);ok=true;
    }
   }
  }
 }
 ok.then_some((min,max))
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PivotMode{Cursor,Median,BoundingBox}
/// ED_mask_center_from_pivot_ex.
pub fn ed_mask_center_from_pivot(mask:&Mask,mode:PivotMode,cursor:Vec2,
 handles_selected_only:bool)->(Vec2,bool){
 let mm=ed_mask_selected_minmax(mask,false,handles_selected_only);
 match mode{
  PivotMode::Cursor=>(cursor,mm.is_some()),
  _=>match mm{Some((a,b))=>(a.add(b).scale(0.5),true),None=>(Vec2::default(),false)},
 }
}
#[derive(Clone,Copy,Debug)]
pub struct SpaceInfo{pub kind:SpaceKind,pub width:i32,pub height:i32,
 pub zoom:Vec2,pub aspect:Vec2,pub cursor:Vec2,pub view_scale:Vec2}
impl Default for SpaceInfo{fn default()->Self{Self{kind:SpaceKind::Other,
 width:0,height:0,zoom:Vec2::new(1.0,1.0),aspect:Vec2::new(1.0,1.0),
 cursor:Vec2::default(),view_scale:Vec2::new(1.0,1.0)}}}
pub fn ed_mask_get_size(s:&SpaceInfo)->(i32,i32){
 match s.kind{SpaceKind::Other=>(0,0),_=>(s.width,s.height)}}
pub fn ed_mask_zoom(s:&SpaceInfo)->Vec2{
 match s.kind{SpaceKind::Sequencer|SpaceKind::Other=>Vec2::new(1.0,1.0),_=>s.zoom}}
pub fn ed_mask_get_aspect(s:&SpaceInfo)->Vec2{
 match s.kind{SpaceKind::Sequencer|SpaceKind::Other=>Vec2::new(1.0,1.0),_=>s.aspect}}
pub fn ed_mask_pixelspace_factor(s:&SpaceInfo)->Vec2{
 match s.kind{
  SpaceKind::Clip|SpaceKind::Image=>
   Vec2::new(s.view_scale.x*s.aspect.x,s.view_scale.y*s.aspect.y),
  _=>Vec2::new(1.0,1.0)}}
pub fn ed_mask_cursor_location_get(s:&SpaceInfo)->Vec2{
 match s.kind{SpaceKind::Sequencer|SpaceKind::Other=>Vec2::default(),_=>s.cursor}}
#[cfg(test)]
mod tests{use super::*;
 fn mask()->Mask{let p=|x:f32|MaskPoint{co:Vec2::new(x,0.0),
   handle_left:Vec2::new(x-0.1,0.0),handle_right:Vec2::new(x+0.1,0.0),
   selected:true,..Default::default()};
  Mask{layers:vec![MaskLayer{splines:vec![MaskSpline{
   points:vec![p(0.0),p(1.0)],..Default::default()}],..Default::default()}]}}
 #[test]fn nearest_and_bounds(){
  let m=mask();let n=ed_mask_point_find_nearest(&m,Vec2::new(0.02,0.0),1.0,
   Vec2::new(1.0,1.0)).unwrap();assert_eq!(n.point,0);
  let (a,b)=ed_mask_selected_minmax(&m,false,false).unwrap();
  assert_eq!((a.x,b.x),(0.0,1.0));
  assert!(ed_mask_find_nearest_diff_point(&m,Vec2::new(0.5,0.01),1.0,false,
   Vec2::new(1.0,1.0)).is_some());}
 #[test]fn view_roundtrip(){let v=View2d{min:Vec2::default(),
   max:Vec2::new(2.0,1.0),region_w:200.0,region_h:100.0};
  assert_eq!(ed_mask_mouse_pos(&v,(100.0,50.0)),Vec2::new(1.0,0.5));}
}
