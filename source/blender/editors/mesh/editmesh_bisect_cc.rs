//! Bisect operator: plane cut logic over stand-in mesh, gizmo property math.
//! Original: `source/blender/editors/mesh/editmesh_bisect.cc` (769 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_bisect.cc";
pub const ORIGINAL_LINES: u32 = 769;
pub const STATUS: &str = "written-partial: BMesh bisect/fill operators, straight-line gesture modal, gizmo drawing and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(
  self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn len(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.len();
  if l>1e-8{self.scale(1.0/l)}else{Self::default()}}
 pub fn lerp(self,o:Self,t:f32)->Self{self.add(o.sub(self).scale(t))}}
#[derive(Clone,Debug,Default)]
pub struct Mesh{pub positions:Vec<Vec3>,pub faces:Vec<Vec<usize>>}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BisectProps{pub plane_co:Vec3,pub plane_no:Vec3,
 pub use_fill:bool,pub clear_inner:bool,pub clear_outer:bool,
 pub threshold:f32}
impl Default for BisectProps{fn default()->Self{Self{
 plane_co:Vec3::default(),plane_no:Vec3::new(0.,0.,1.),
 use_fill:false,clear_inner:false,clear_outer:false,threshold:0.0001}}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{idname:"MESH_OT_bisect",
 name:"Bisect",
 description:"Cut geometry along a plane (click-drag to define plane)",
 props:"plane_co float[3] skip_save; plane_no float[3] skip_save; use_fill; clear_inner; clear_outer; threshold=0.0001 range 0..10; gesture straightline"};
pub const GIZMO_GROUP:&str="MESH_GGT_bisect";
pub const GIZMO_TYPES:&[&str]=&["GIZMO_GT_arrow_3d","GIZMO_GT_move_3d",
 "GIZMO_GT_dial_3d"];
/// Signed distance to plane; |d|<=threshold counts as on-plane.
pub fn plane_dist(p:Vec3,props:&BisectProps)->f32{
 p.sub(props.plane_co).dot(props.plane_no.normalized())}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Side{Inner,Outer,OnPlane}
pub fn side_of(p:Vec3,props:&BisectProps)->Side{
 let d=plane_dist(p,props);
 if d.abs()<=props.threshold{Side::OnPlane}
 else if d<0.0{Side::Inner}else{Side::Outer}}
/// Sutherland-Hodgman clip of one polygon against a half-space,
/// keeping `keep` side (Inner keeps d<=thr, Outer keeps d>=-thr).
pub fn clip_polygon(mesh:&Mesh,face:&[usize],props:&BisectProps,
 keep:Side)->Vec<Vec3>{
 let mut poly:Vec<Vec3>=face.iter().map(|&i|mesh.positions[i]).collect();
 let inside=|p:Vec3|{let d=plane_dist(p,props);
  match keep{Side::Inner=>d<=props.threshold,
   Side::Outer=>d>=-props.threshold,Side::OnPlane=>d.abs()<=props.threshold}};
 let mut out=Vec::new();
 if poly.is_empty(){return out;}
 let mut prev=*poly.last().unwrap();let mut prev_in=inside(prev);
 for cur in poly.drain(..){
  let cur_in=inside(cur);
  if cur_in!=prev_in{
   let (da,db)=(plane_dist(prev,props),plane_dist(cur,props));
   let t=if (da-db).abs()>1e-12{da/(da-db)}else{0.5};
   out.push(prev.lerp(cur,t.clamp(0.0,1.0)));}
  if cur_in{out.push(cur);}
  prev=cur;prev_in=cur_in;}
 out}
/// Bisect exec over stand-in mesh: split faces by plane, optionally
/// clear a side, optionally fill the cut with a cap polygon from
/// intersection points (ordered around their centroid).
pub fn mesh_bisect_exec(mesh:&Mesh,props:&BisectProps)->Mesh{
 let mut out=Mesh::default();
 let mut cap_points:Vec<Vec3>=Vec::new();
 let mut add_poly=|out:&mut Mesh,poly:Vec<Vec3>|{
  if poly.len()<3{return;}
  let base=out.positions.len();out.positions.extend(poly);
  out.faces.push((base..base+out.positions.len()-base).collect());};
 for face in &mesh.faces{
  let inner=clip_polygon(mesh,face,props,Side::Inner);
  let outer=clip_polygon(mesh,face,props,Side::Outer);
  for p in inner.iter().chain(&outer){
   if plane_dist(*p,props).abs()<=props.threshold.max(1e-6)
    &&!cap_points.iter().any(|q|q.sub(*p).len()<1e-6){
    cap_points.push(*p);}}
  if !props.clear_inner{add_poly(&mut out,inner);}
  if !props.clear_outer{add_poly(&mut out,outer);}
 }
 if props.use_fill&&cap_points.len()>=3{
  let n=props.plane_no.normalized();
  let centroid=cap_points.iter().fold(Vec3::default(),|a,&p|a.add(p))
   .scale(1.0/cap_points.len() as f32);
  let axis=if n.x.abs()<0.9{Vec3::new(1.,0.,0.)}else{Vec3::new(0.,1.,0.)};
  let u=n.cross(axis).normalized();let v=n.cross(u);
  cap_points.sort_by(|a,b|{
   let ang=|p:Vec3|{let d=p.sub(centroid);d.dot(v).atan2(d.dot(u))};
   ang(*a).partial_cmp(&ang(*b)).unwrap_or(std::cmp::Ordering::Equal)});
  add_poly(&mut out,cap_points);}
 out}
/// Interactive calc: plane from drag line + view direction.
pub fn mesh_bisect_interactive_calc(start:Vec3,end:Vec3,view_dir:Vec3)
 ->(Vec3,Vec3){
 let plane_co=start.add(end).scale(0.5);
 let plane_no=end.sub(start).cross(view_dir).normalized();
 (plane_co,plane_no)}
/// Gizmo depth property: signed offset of plane along its normal
/// relative to gizmo origin (get/set pair upstream).
pub fn gizmo_depth_get(plane_co:Vec3,plane_no:Vec3,gizmo_loc:Vec3)->f32{
 plane_no.normalized().dot(plane_co.sub(gizmo_loc))}
pub fn gizmo_depth_set(plane_co:Vec3,plane_no:Vec3,gizmo_loc:Vec3,
 depth:f32)->Vec3{
 let n=plane_no.normalized();
 plane_co.add(n.scale(depth-gizmo_depth_get(plane_co,n,gizmo_loc)))}
/// Gizmo translate: plane point follows gizmo location.
pub fn gizmo_translate_set(gizmo_loc:Vec3)->Vec3{gizmo_loc}
/// Gizmo angle: rotate plane normal around rotate axis by delta angle.
pub fn gizmo_angle_set(plane_no:Vec3,axis:Vec3,angle:f32)->Vec3{
 let a=axis.normalized();let (s,c)=(angle.sin(),angle.cos());
 plane_no.scale(c).add(a.cross(plane_no).scale(s))
  .add(a.scale(a.dot(plane_no)*(1.0-c))).normalized()}
pub fn gizmo_poll(op_idname:Option<&str>)->bool{op_idname==Some(OPERATOR.idname)}
#[cfg(test)]
mod tests{use super::*;
 fn quad()->Mesh{Mesh{
  positions:vec![Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.),
   Vec3::new(1.,1.,0.),Vec3::new(-1.,1.,0.)],
  faces:vec![vec![0,1,2,3]]}}
 #[test]fn bisect_split_and_clear(){
  let props=BisectProps{plane_no:Vec3::new(1.,0.,0.),..Default::default()};
  let out=mesh_bisect_exec(&quad(),&props);
  assert_eq!(out.faces.len(),2);
  let cleared=mesh_bisect_exec(&quad(),
   &BisectProps{clear_inner:true,..props});
  assert_eq!(cleared.faces.len(),1);
  assert!(cleared.positions.iter().all(|p|p.x>=-0.001));}
 #[test]fn fill_cap(){let props=BisectProps{
   plane_no:Vec3::new(1.,0.,0.),use_fill:true,clear_outer:true,
   ..Default::default()};
  let out=mesh_bisect_exec(&quad(),&props);
  assert_eq!(out.faces.len(),2);} // kept half + cap
 #[test]fn gizmo_depth(){
  let co=gizmo_depth_set(Vec3::default(),Vec3::new(0.,0.,1.),
   Vec3::default(),2.0);
  assert_eq!(co,Vec3::new(0.,0.,2.));}
}
