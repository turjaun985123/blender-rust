//! Mask selection checks, set/flush, pick/box/lasso/circle/linked/more/less.
//! Original: `source/blender/editors/mask/mask_select.cc` (998 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_select.cc";
pub const ORIGINAL_LINES: u32 = 998;
pub const STATUS: &str = "written-partial: gesture/modal handling, evaluated-mask picking, view transforms and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn dist_sq(self,o:Self)->f32{(self.x-o.x).powi(2)+(self.y-o.y).powi(2)}}
#[derive(Clone,Debug,Default)]
pub struct MaskPoint{pub co:Vec2,pub handle_left:Vec2,pub handle_right:Vec2,
 pub selected:bool,pub handle_left_selected:bool,pub handle_right_selected:bool}
#[derive(Clone,Debug,Default)]
pub struct MaskSpline{pub points:Vec<MaskPoint>,pub cyclic:bool,pub hidden:bool}
#[derive(Clone,Debug,Default)]
pub struct MaskLayer{pub splines:Vec<MaskSpline>,pub hide_view:bool,pub hide_select:bool}
#[derive(Clone,Debug,Default)]
pub struct Mask{pub layers:Vec<MaskLayer>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SelectAction{Select,Deselect,Invert}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SelectOp{Set,Add,Sub,Xor}
impl SelectOp{pub fn apply(self,old:bool,hit:bool)->bool{
 match self{Self::Set=>hit,Self::Add=>old||hit,
  Self::Sub=>old&&!hit,Self::Xor=>old^hit}}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub flags:&'static str,pub props:&'static str}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"MASK_OT_select_all",name:"(De)select All",
  description:"Change selection of all curve points",
  flags:"REGISTER|UNDO",props:"action (select-all enum)"},
 OperatorDef{idname:"MASK_OT_select",name:"Select",
  description:"Select spline points",flags:"UNDO",
  props:"mouse-select props; location float[2]"},
 OperatorDef{idname:"MASK_OT_select_box",name:"Box Select",
  description:"Select curve points using box selection",flags:"UNDO",
  props:"gesture box; mode"},
 OperatorDef{idname:"MASK_OT_select_lasso",name:"Lasso Select",
  description:"Select curve points using lasso selection",
  flags:"UNDO|DEPENDS_ON_CURSOR",props:"gesture lasso; mode"},
 OperatorDef{idname:"MASK_OT_select_circle",name:"Circle Select",
  description:"Select curve points using circle selection",
  flags:"REGISTER|UNDO",props:"gesture circle; mode"},
 OperatorDef{idname:"MASK_OT_select_linked_pick",name:"Select Linked",
  description:"(De)select all points linked to the curve under the mouse cursor",
  flags:"REGISTER|UNDO",props:"deselect bool"},
 OperatorDef{idname:"MASK_OT_select_linked",name:"Select Linked All",
  description:"Select all curve points linked to already selected ones",
  flags:"REGISTER|UNDO",props:""},
 OperatorDef{idname:"MASK_OT_select_more",name:"Select More",
  description:"Select more spline points connected to initial selection",
  flags:"REGISTER|UNDO",props:""},
 OperatorDef{idname:"MASK_OT_select_less",name:"Select Less",
  description:"Deselect spline points at the boundary of each selection region",
  flags:"REGISTER|UNDO",props:""},
];
pub fn ed_mask_spline_select_check(s:&MaskSpline)->bool{
 s.points.iter().any(|p|p.selected)}
pub fn ed_mask_layer_select_check(l:&MaskLayer)->bool{
 l.splines.iter().any(ed_mask_spline_select_check)}
pub fn ed_mask_select_check(m:&Mask)->bool{
 m.layers.iter().any(ed_mask_layer_select_check)}
pub fn ed_mask_spline_select_set(s:&mut MaskSpline,sel:bool){
 for p in &mut s.points{p.selected=sel;
  p.handle_left_selected=sel;p.handle_right_selected=sel;}}
pub fn ed_mask_layer_select_set(l:&mut MaskLayer,sel:bool){
 for s in &mut l.splines{ed_mask_spline_select_set(s,sel);}}
/// ED_mask_select_toggle_all: action, or toggle when already all selected.
pub fn ed_mask_select_toggle_all(m:&mut Mask,action:SelectAction){
 let all=m.layers.iter().flat_map(|l|&l.splines).flat_map(|s|&s.points)
  .all(|p|p.selected);
 for layer in &mut m.layers{
  if layer.hide_view||layer.hide_select{continue;}
  for spline in &mut layer.splines{
   for p in &mut spline.points{
    p.selected=match action{SelectAction::Select=>true,
     SelectAction::Deselect=>false,SelectAction::Invert=>!all};
    p.handle_left_selected=p.selected;p.handle_right_selected=p.selected;
   }}}}
/// ED_mask_select_flush_all: a selected handle selects its knot and vice versa.
pub fn ed_mask_select_flush_all(m:&mut Mask){
 for layer in &mut m.layers{for spline in &mut layer.splines{
  for p in &mut spline.points{
   if p.handle_left_selected||p.handle_right_selected{p.selected=true;}
   if p.selected{p.handle_left_selected=true;p.handle_right_selected=true;}
  }}}}
pub fn ed_mask_deselect_all(m:&mut Mask){
 ed_mask_select_toggle_all(m,SelectAction::Deselect)}
fn apply_hit(m:&mut Mask,op:SelectOp,hit:impl Fn(Vec2)->bool)->usize{
 let mut changed=0;
 for layer in &mut m.layers{
  if layer.hide_view||layer.hide_select{continue;}
  for spline in &mut layer.splines{if spline.hidden{continue;}
   for p in &mut spline.points{
    let new=op.apply(p.selected,hit(p.co));
    if new!=p.selected{changed+=1;}
    p.selected=new;p.handle_left_selected=new;p.handle_right_selected=new;
   }}}
 changed}
pub fn box_select(m:&mut Mask,min:Vec2,max:Vec2,op:SelectOp)->usize{
 apply_hit(m,op,|c|c.x>=min.x&&c.x<=max.x&&c.y>=min.y&&c.y<=max.y)}
pub fn circle_select(m:&mut Mask,center:Vec2,radius:f32,op:SelectOp)->usize{
 let r2=radius*radius;apply_hit(m,op,|c|c.dist_sq(center)<=r2)}
/// Point-in-polygon (even-odd) for lasso; ellipse test mirrors upstream helper.
pub fn point_in_polygon(c:Vec2,poly:&[Vec2])->bool{
 if poly.len()<3{return false;} let mut inside=false; let mut j=poly.len()-1;
 for i in 0..poly.len(){
  let (a,b)=(poly[i],poly[j]);
  if (a.y>c.y)!=(b.y>c.y)&&c.x<(b.x-a.x)*(c.y-a.y)/(b.y-a.y)+a.x{
   inside=!inside;}
  j=i;}
 inside}
pub fn lasso_select(m:&mut Mask,poly:&[Vec2],op:SelectOp)->usize{
 apply_hit(m,op,|c|point_in_polygon(c,poly))}
pub fn point_inside_ellipse(c:Vec2,center:Vec2,rad:Vec2)->bool{
 if rad.x==0.0||rad.y==0.0{return false;}
 ((c.x-center.x)/rad.x).powi(2)+((c.y-center.y)/rad.y).powi(2)<=1.0}
/// Pick nearest point within threshold; extend keeps existing selection.
pub fn select_pick(m:&mut Mask,co:Vec2,threshold:f32,extend:bool)->bool{
 let mut best:Option<(usize,usize,usize,f32)>=None;
 for (li,l) in m.layers.iter().enumerate(){
  if l.hide_view||l.hide_select{continue;}
  for (si,s) in l.splines.iter().enumerate(){
   for (pi,p) in s.points.iter().enumerate(){
    let d=p.co.dist_sq(co);
    if d<threshold*threshold&&best.map_or(true,|b|d<b.3){
     best=Some((li,si,pi,d));}}}}
 let Some((li,si,pi,_))=best else{return false};
 if !extend{ed_mask_deselect_all(m);}
 let p=&mut m.layers[li].splines[si].points[pi];
 p.selected=true;p.handle_left_selected=true;p.handle_right_selected=true;true}
/// Select whole splines containing a selected point (linked), or the
/// spline under the cursor for linked-pick.
pub fn select_linked(m:&mut Mask,deselect:bool)->usize{
 let mut n=0;
 for layer in &mut m.layers{for spline in &mut layer.splines{
  if ed_mask_spline_select_check(spline){
   ed_mask_spline_select_set(spline,!deselect);n+=1;}}}}
 n}
pub fn select_linked_pick(m:&mut Mask,co:Vec2,threshold:f32,deselect:bool)->bool{
 let mut best:Option<(usize,usize,f32)>=None;
 for (li,l) in m.layers.iter().enumerate(){
  for (si,s) in l.splines.iter().enumerate(){
   for p in &s.points{let d=p.co.dist_sq(co);
    if d<threshold*threshold&&best.map_or(true,|b|d<b.2){best=Some((li,si,d));}}}}
 let Some((li,si,_))=best else{return false};
 ed_mask_spline_select_set(&mut m.layers[li].splines[si],!deselect);true}
/// More/less: expand/shrink selection by one neighbour along each spline,
/// honouring cyclic wrap.
pub fn select_more_less(m:&mut Mask,more:bool)->usize{
 let mut changed=0;
 for layer in &mut m.layers{for spline in &mut layer.splines{
  let n=spline.points.len(); if n==0{continue;}
  let old:Vec<bool>=spline.points.iter().map(|p|p.selected).collect();
  for i in 0..n{
   let prev=if i==0{if spline.cyclic{old[n-1]}else{false}}else{old[i-1]};
   let next=if i+1==n{if spline.cyclic{old[0]}else{false}}else{old[i+1]};
   let new=if more{old[i]||prev||next}else{old[i]&&prev&&next};
   if new!=old[i]{changed+=1;}
   spline.points[i].selected=new;
   spline.points[i].handle_left_selected=new;
   spline.points[i].handle_right_selected=new;
  }}}}
 changed}
#[cfg(test)]
mod tests{use super::*;
 fn mask()->Mask{let p=|x:f32|MaskPoint{co:Vec2::new(x,0.0),..Default::default()};
  Mask{layers:vec![MaskLayer{splines:vec![MaskSpline{
   points:vec![p(0.0),p(1.0),p(2.0)],..Default::default()}],
   ..Default::default()}]}}
 #[test]fn ops(){let mut m=mask();
  assert_eq!(box_select(&mut m,Vec2::new(-0.5,-1.0),Vec2::new(1.5,1.0),
   SelectOp::Set),2);
  assert!(ed_mask_select_check(&m));
  select_more_less(&mut m,true);
  assert!(m.layers[0].splines[0].points[2].selected);
  select_more_less(&mut m,false);
  assert!(!m.layers[0].splines[0].points[0].selected);
  assert_eq!(lasso_select(&mut m,&[Vec2::new(-1.0,-1.0),Vec2::new(3.0,-1.0),
   Vec2::new(3.0,1.0),Vec2::new(-1.0,1.0)],SelectOp::Set),3);}
}
