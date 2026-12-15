//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_primitive.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_primitive.cc";
pub const ORIGINAL_LINES: u32 = 1756;
pub const STATUS: &str = "written-partial: RNA/modal keymap, viewport drawing and undo-stack integration recorded as actions; primitive generation, snapping and modal transform logic implemented";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn len(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}
 pub fn dist(self,o:Self)->f32{self.sub(o).len()}
 pub fn lerp(self,o:Self,t:f32)->Self{self.add(o.sub(self).scale(t))}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PrimitiveType{Line,Polyline,Arc,Curve,Box,Circle}
impl PrimitiveType{pub fn identifier(self)->&'static str{match self{Self::Line=>"LINE",
  Self::Polyline=>"POLYLINE",Self::Arc=>"ARC",Self::Curve=>"CURVE",Self::Box=>"BOX",Self::Circle=>"CIRCLE"}}
 pub fn control_points_per_segment(self)->usize{match self{Self::Curve=>3,_=>1}}
 pub fn is_cyclic(self)->bool{matches!(self,Self::Box|Self::Circle)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum OperatorMode{Idle,Extruding,Dragging,Grabbing,Rotating,Scaling}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ControlPointType{JoinPoint,SegmentPoint,Handle}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModalKeyMode{Cancel,Confirm,Extrude,Panning,
  Grab,Rotate,Scale,Radius,Opacity}
#[derive(Clone,Debug)] pub struct Primitive{pub kind:PrimitiveType,pub control:Vec<Vec2>,
  pub radius:f32,pub opacity:f32,pub subdivisions:usize,pub mode:OperatorMode,pub actions:Vec<String>}
impl Primitive{pub fn new(kind:PrimitiveType)->Self{Self{kind,control:vec![],radius:0.01,
   opacity:1.0,subdivisions:16,mode:OperatorMode::Idle,actions:vec![]}}
  pub fn center_of_mass(&self)->Vec2{if self.control.is_empty(){return Vec2::default();}
    self.control.iter().fold(Vec2::default(),|a,p|a.add(*p)).scale(1.0/self.control.len() as f32)}
  /// Generate stroke points from control points.
  pub fn generate(&self)->Vec<Vec2>{match self.kind{
    PrimitiveType::Line|PrimitiveType::Polyline=>self.control.clone(),
    PrimitiveType::Box=>{if self.control.len()<2{return self.control.clone();}
      let (a,b)=(self.control[0],self.control[1]);
      vec![a,Vec2::new(b.x,a.y),b,Vec2::new(a.x,b.y)]},
    PrimitiveType::Circle=>{if self.control.len()<2{return self.control.clone();}
      let c=self.control[0];let r=c.dist(self.control[1]);
      (0..self.subdivisions.max(8)).map(|i|{let a=i as f32/self.subdivisions.max(8) as f32
        *std::f32::consts::TAU;c.add(Vec2::new(a.cos(),a.sin()).scale(r))}).collect()},
    PrimitiveType::Arc=>{if self.control.len()<3{return self.control.clone();}
      // Arc through start, mid, end via circumcenter.
      let (a,m,b)=(self.control[0],self.control[1],self.control[2]);
      let Some(c)=circumcenter(a,m,b)else{return self.control.clone()};
      let r=c.dist(a);let a0=(a.y-c.y).atan2(a.x-c.x);
      let mut a1=(b.y-c.y).atan2(b.x-c.x);let am=(m.y-c.y).atan2(m.x-c.x);
      // Choose sweep direction passing through mid angle.
      let norm=|mut x:f32|{while x<0.0{x+=std::f32::consts::TAU;}x};
      if norm(am-a0)>norm(a1-a0){a1-=std::f32::consts::TAU;}
      (0..=self.subdivisions.max(2)).map(|i|{let t=i as f32/self.subdivisions.max(2) as f32;
        let ang=a0+(a1-a0)*t;c.add(Vec2::new(ang.cos(),ang.sin()).scale(r))}).collect()},
    PrimitiveType::Curve=>{let mut out=Vec::new();
      for seg in self.control.windows(2){for i in 0..self.subdivisions.max(1){
        out.push(seg[0].lerp(seg[1],i as f32/self.subdivisions.max(1) as f32));}}
      if let Some(l)=self.control.last(){out.push(*l);}out}}}
  pub fn extrude(&mut self,pos:Vec2){self.control.push(pos);self.mode=OperatorMode::Extruding;}
  pub fn drag(&mut self,index:usize,pos:Vec2)->bool{
    let Some(p)=self.control.get_mut(index)else{return false};*p=pos;true}
  pub fn grab_all(&mut self,delta:Vec2){for p in &mut self.control{*p=p.add(delta);}}
  pub fn rotate_all(&mut self,angle:f32){let c=self.center_of_mass();
    let (s,co)=(angle.sin(),angle.cos());
    for p in &mut self.control{let d=p.sub(c);
      *p=c.add(Vec2::new(d.x*co-d.y*s,d.x*s+d.y*co));}}
  pub fn scale_all(&mut self,factor:f32){let c=self.center_of_mass();
    for p in &mut self.control{*p=c.add(p.sub(c).scale(factor.max(0.0)));}}
  pub fn change_radius(&mut self,delta:f32){self.radius=(self.radius+delta).clamp(0.0001,1.0);}
  pub fn change_opacity(&mut self,delta:f32){self.opacity=(self.opacity+delta).clamp(0.0,1.0);}
  pub fn status(&self)->String{format!("{} points:{} radius:{:.3} opacity:{:.2}",
    self.kind.identifier(),self.control.len(),self.radius,self.opacity)}
  pub fn confirm(&mut self)->bool{if self.control.len()<2{
      self.actions.push("report:need two points".into());return false;}
    self.mode=OperatorMode::Idle;self.actions.push("commit:primitive".into());true}
  pub fn cancel(&mut self){self.control.clear();self.mode=OperatorMode::Idle;
    self.actions.push("restore:original".into());}}
pub fn circumcenter(a:Vec2,b:Vec2,c:Vec2)->Option<Vec2>{
  let d=2.0*(a.x*(b.y-c.y)+b.x*(c.y-a.y)+c.x*(a.y-b.y));
  if d.abs()<1e-9{return None;}
  let (a2,b2,c2)=(a.x*a.x+a.y*a.y,b.x*b.x+b.y*b.y,c.x*c.x+c.y*c.y);
  Some(Vec2::new((a2*(b.y-c.y)+b2*(c.y-a.y)+c2*(a.y-b.y))/d,
                 (a2*(c.x-b.x)+b2*(a.x-c.x)+c2*(b.x-a.x))/d))}
/// Snap direction to nearest 45-degree increment, preserving length.
pub fn snap_8_angles(origin:Vec2,pos:Vec2)->Vec2{let d=pos.sub(origin);
  if d.len()<1e-9{return pos;}
  let step=std::f32::consts::FRAC_PI_4;
  let ang=(d.y.atan2(d.x)/step).round()*step;
  origin.add(Vec2::new(ang.cos(),ang.sin()).scale(d.len()))}
pub fn snap_diagonals(origin:Vec2,pos:Vec2)->Vec2{
  // For box: force square when diagonal snap requested.
  let d=pos.sub(origin);let s=d.x.abs().max(d.y.abs());
  origin.add(Vec2::new(s*d.x.signum(),s*d.y.signum()))}
pub fn control_point_type(kind:PrimitiveType,index:usize,total:usize)->ControlPointType{
  if kind==PrimitiveType::Curve&&index%3!=0{ControlPointType::Handle}
  else if index==0||index+1==total{ControlPointType::JoinPoint}else{ControlPointType::SegmentPoint}}
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str,pub kind:PrimitiveType}
macro_rules! op{($i:expr,$n:expr,$d:expr,$k:expr)=>{OperatorDef{idname:$i,name:$n,description:$d,kind:$k}}}
pub const OPERATORS:&[OperatorDef]=&[
 op!("GREASE_PENCIL_OT_primitive_line","Grease Pencil Line Shape","Create predefined Grease Pencil stroke lines",PrimitiveType::Line),
 op!("GREASE_PENCIL_OT_primitive_polyline","Grease Pencil Polyline Shape","Create predefined Grease Pencil stroke polylines",PrimitiveType::Polyline),
 op!("GREASE_PENCIL_OT_primitive_arc","Grease Pencil Arc Shape","Create predefined Grease Pencil stroke arcs",PrimitiveType::Arc),
 op!("GREASE_PENCIL_OT_primitive_curve","Grease Pencil Curve Shape","Create predefined Grease Pencil stroke curve shapes",PrimitiveType::Curve),
 op!("GREASE_PENCIL_OT_primitive_box","Grease Pencil Box Shape","Create predefined Grease Pencil stroke boxes",PrimitiveType::Box),
 op!("GREASE_PENCIL_OT_primitive_circle","Grease Pencil Circle Shape","Create predefined Grease Pencil stroke circles",PrimitiveType::Circle)];
pub const MODAL_KEYMAP:&[(&str,ModalKeyMode)]=&[("ESC",ModalKeyMode::Cancel),("RET",ModalKeyMode::Confirm),
  ("E",ModalKeyMode::Extrude),("G",ModalKeyMode::Grab),("R",ModalKeyMode::Rotate),
  ("S",ModalKeyMode::Scale),("F",ModalKeyMode::Radius),("SHIFT_F",ModalKeyMode::Opacity)];
#[cfg(test)] mod tests{use super::*;
 #[test]fn box_corners(){let mut p=Primitive::new(PrimitiveType::Box);
   p.control=vec![Vec2::new(0.,0.),Vec2::new(2.,1.)];assert_eq!(p.generate().len(),4);}
 #[test]fn circle_radius(){let mut p=Primitive::new(PrimitiveType::Circle);p.subdivisions=8;
   p.control=vec![Vec2::new(0.,0.),Vec2::new(1.,0.)];
   assert!(p.generate().iter().all(|q|(q.len()-1.0).abs()<1e-5));}
 #[test]fn arc_through_mid(){let mut p=Primitive::new(PrimitiveType::Arc);p.subdivisions=16;
   p.control=vec![Vec2::new(1.,0.),Vec2::new(0.,1.),Vec2::new(-1.,0.)];
   let pts=p.generate();assert!(pts.iter().any(|q|q.dist(Vec2::new(0.,1.))<0.05));}
 #[test]fn snap_angles(){let s=snap_8_angles(Vec2::default(),Vec2::new(1.,0.1));
   assert!(s.y.abs()<1e-5);}
 #[test]fn rotate_scale(){let mut p=Primitive::new(PrimitiveType::Line);
   p.control=vec![Vec2::new(-1.,0.),Vec2::new(1.,0.)];
   p.rotate_all(std::f32::consts::FRAC_PI_2);
   assert!(p.control[1].dist(Vec2::new(0.,1.))<1e-5);p.scale_all(2.0);
   assert!(p.control[1].dist(Vec2::new(0.,2.))<1e-5);}}
