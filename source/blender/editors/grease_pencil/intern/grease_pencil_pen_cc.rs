//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_pen.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_pen.cc";
pub const ORIGINAL_LINES: u32 = 333;
pub const STATUS: &str = "written-partial: RNA/modal keymap registration and viewport drawing recorded as actions; pen spline construction/editing logic implemented";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn dist(self,o:Self)->f32{self.sub(o).len()} pub fn len(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum HandleType{Auto,Vector,Aligned,Free}
#[derive(Clone,Debug,PartialEq)] pub struct ControlPoint{pub pos:Vec2,pub handle_left:Vec2,
  pub handle_right:Vec2,pub handle_type:HandleType,pub radius:f32,pub opacity:f32}
impl ControlPoint{pub fn new(pos:Vec2)->Self{Self{pos,handle_left:pos,handle_right:pos,
  handle_type:HandleType::Auto,radius:0.01,opacity:1.0}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PenState{Idle,Placing,DraggingHandle,MovingPoint,Finished,Cancelled}
#[derive(Clone,Copy,Debug,PartialEq)] pub enum PenEvent{Click(Vec2),Drag(Vec2),Release,Confirm,Cancel,Close,UndoPoint}
#[derive(Clone,Debug,Default)] pub struct PenOperation{pub points:Vec<ControlPoint>,
  pub state:PenState,pub cyclic:bool,pub active:Option<usize>,pub actions:Vec<String>}
impl Default for PenState{fn default()->Self{Self::Idle}}
impl PenOperation{
 pub fn invoke(&mut self)->bool{self.state=PenState::Placing;self.actions.push("cursor:pen".into());true}
 pub fn click(&mut self,pos:Vec2,close_threshold:f32)->bool{
   if self.points.len()>=3&&pos.dist(self.points[0].pos)<=close_threshold{
     self.cyclic=true;self.state=PenState::Finished;self.actions.push("commit:cyclic".into());return true;}
   self.points.push(ControlPoint::new(pos));self.active=Some(self.points.len()-1);
   self.state=PenState::DraggingHandle;self.recompute_auto_handles();true}
 pub fn drag(&mut self,pos:Vec2){
   if self.state!=PenState::DraggingHandle{return;}
   let Some(i)=self.active else{return};
   let p=self.points[i].pos;let offset=pos.sub(p);
   self.points[i].handle_right=p.add(offset);
   self.points[i].handle_left=p.sub(offset);
   self.points[i].handle_type=if offset.len()<1e-6{HandleType::Vector}else{HandleType::Aligned};}
 pub fn release(&mut self){if self.state==PenState::DraggingHandle{self.state=PenState::Placing;}}
 pub fn move_point(&mut self,index:usize,pos:Vec2)->bool{
   let Some(p)=self.points.get_mut(index)else{return false};
   let delta=pos.sub(p.pos);p.pos=pos;p.handle_left=p.handle_left.add(delta);
   p.handle_right=p.handle_right.add(delta);self.recompute_auto_handles();true}
 pub fn recompute_auto_handles(&mut self){let n=self.points.len();
   for i in 0..n{if self.points[i].handle_type!=HandleType::Auto{continue;}
     let prev=self.points[i.saturating_sub(1)].pos;
     let next=self.points[(i+1).min(n-1)].pos;
     let tangent=next.sub(prev).scale(1.0/6.0);
     self.points[i].handle_left=self.points[i].pos.sub(tangent);
     self.points[i].handle_right=self.points[i].pos.add(tangent);}}
 pub fn undo_point(&mut self)->bool{if self.points.pop().is_some(){
   self.active=self.points.len().checked_sub(1);true}else{false}}
 pub fn confirm(&mut self)->bool{if self.points.len()<2{
     self.actions.push("report:need at least two points".into());return false;}
   self.state=PenState::Finished;self.actions.push("commit:stroke".into());
   self.actions.push("undo:Grease Pencil Pen".into());true}
 pub fn cancel(&mut self){self.state=PenState::Cancelled;self.points.clear();
   self.actions.push("restore:original drawing".into());}
 pub fn modal(&mut self,event:PenEvent)->bool{match event{
   PenEvent::Click(p)=>self.click(p,0.02),PenEvent::Drag(p)=>{self.drag(p);true},
   PenEvent::Release=>{self.release();true},PenEvent::Confirm=>self.confirm(),
   PenEvent::Cancel=>{self.cancel();true},
   PenEvent::Close=>{self.cyclic=true;self.confirm()},
   PenEvent::UndoPoint=>self.undo_point()}}
 /// Sample cubic Bezier segments between control points.
 pub fn sample(&self,per_segment:usize)->Vec<Vec2>{let mut out=Vec::new();
   if self.points.is_empty(){return out;}
   let segs=if self.cyclic{self.points.len()}else{self.points.len().saturating_sub(1)};
   for s in 0..segs{let a=&self.points[s];let b=&self.points[(s+1)%self.points.len()];
     for i in 0..per_segment.max(1){let t=i as f32/per_segment.max(1) as f32;
       out.push(cubic(a.pos,a.handle_right,b.handle_left,b.pos,t));}}
   if !self.cyclic{out.push(self.points.last().unwrap().pos);}out}
 pub fn exit(&mut self){self.actions.push("cursor:restore".into());}
}
pub fn cubic(p0:Vec2,p1:Vec2,p2:Vec2,p3:Vec2,t:f32)->Vec2{
  let u=1.0-t;p0.scale(u*u*u).add(p1.scale(3.0*u*u*t)).add(p2.scale(3.0*u*t*t)).add(p3.scale(t*t*t))}
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str}
pub const OPERATORS:&[OperatorDef]=&[OperatorDef{idname:"GREASE_PENCIL_OT_pen",
  name:"Grease Pencil Pen",description:"Construct and edit splines"}];
pub const MODAL_KEYMAP:&[(&str,&str)]=&[("LEFTMOUSE","place point"),("RET","confirm"),
  ("ESC","cancel"),("C","close spline"),("BACK_SPACE","undo point")];
#[cfg(test)] mod tests{use super::*;
 #[test]fn place_and_confirm(){let mut p=PenOperation::default();p.invoke();
   p.click(Vec2::new(0.,0.),0.01);p.release();p.click(Vec2::new(1.,0.),0.01);
   assert!(p.confirm());assert_eq!(p.state,PenState::Finished);}
 #[test]fn drag_sets_aligned_handles(){let mut p=PenOperation::default();
   p.click(Vec2::new(0.,0.),0.01);p.drag(Vec2::new(0.5,0.5));
   assert_eq!(p.points[0].handle_type,HandleType::Aligned);
   assert_eq!(p.points[0].handle_left,Vec2::new(-0.5,-0.5));}
 #[test]fn close_by_clicking_start(){let mut p=PenOperation::default();
   for x in [0.,1.,2.]{p.click(Vec2::new(x,x),0.01);p.release();}
   p.click(Vec2::new(0.001,0.),0.02);assert!(p.cyclic);}
 #[test]fn sample_endpoints(){let mut p=PenOperation::default();
   p.click(Vec2::new(0.,0.),0.01);p.release();p.click(Vec2::new(1.,0.),0.01);
   let s=p.sample(4);assert_eq!(s[0],Vec2::new(0.,0.));assert_eq!(*s.last().unwrap(),Vec2::new(1.,0.));}}
