//! Fit Edge Loops to Annotation operator.
//! Original: `source/blender/editors/mesh/editmesh_fit_edge_loops_to_annotation.cc` (206 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_fit_edge_loops_to_annotation.cc";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written-partial: annotation stroke retrieval, BMesh loop walking and RNA registration";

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
  if l>1e-8{self.scale(1.0/l)}else{Self::default()}}}
/// Rodrigues rotation of point around axis through center.
pub fn rotate_around(p:Vec3,center:Vec3,axis:Vec3,angle:f32)->Vec3{
 let a=axis.normalized();let v=p.sub(center);
 let (s,c)=(angle.sin(),angle.cos());
 center.add(v.scale(c)).add(a.cross(v).scale(s))
  .add(a.scale(a.dot(v)*(1.0-c)))}
#[derive(Clone,Debug,Default)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,
 pub faces:Vec<Vec<usize>>,pub vert_select:Vec<bool>}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FitMethod{Spread,SpreadEvenly,Project}
pub const METHOD_ITEMS:&[(&str,&str,&str)]=&[
 ("SPREAD","Spread","Distribute vertices along the full stroke, retaining relative distances between the vertices"),
 ("SPREAD_EVENLY","Spread Evenly","Distribute vertices at regular distances along the full stroke"),
 ("PROJECT","Project","Project vertices onto the stroke using vertex normals and connected edges. Requires more exact annotation placement, otherwise it may do nothing")];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FitProps{pub factor:f32,pub delete_strokes:bool,
 pub method:FitMethod,pub lock:[bool;3]}
impl Default for FitProps{fn default()->Self{Self{factor:1.0,
 delete_strokes:false,method:FitMethod::Spread,lock:[false;3]}}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{
 idname:"MESH_OT_fit_edge_loops_to_annotation",
 name:"Fit Edge Loops To Annotation",
 description:"Stretch selected vertices to active stroke",
 props:"factor=1; delete_strokes; method enum; lock bool[3]"};
pub fn polyline_lengths(stroke:&[Vec3])->(Vec<f32>,f32){
 let mut cum=vec![0.0];let mut total=0.0;
 for w in stroke.windows(2){total+=w[1].sub(w[0]).len();cum.push(total);}
 (cum,total)}
pub fn point_at_distance(stroke:&[Vec3],dist:f32)->Vec3{
 if stroke.is_empty(){return Vec3::default();}
 let (cum,total)=polyline_lengths(stroke);
 let d=dist.clamp(0.0,total);
 for i in 1..stroke.len(){
  if d<=cum[i]{
   let seg=cum[i]-cum[i-1];
   let t=if seg>1e-8{(d-cum[i-1])/seg}else{0.0};
   return stroke[i-1].add(stroke[i].sub(stroke[i-1]).scale(t));}}
 *stroke.last().unwrap()}
/// Closest point on stroke polyline to p.
pub fn closest_on_stroke(stroke:&[Vec3],p:Vec3)->Vec3{
 let mut best=stroke.first().copied().unwrap_or_default();
 let mut best_d=f32::MAX;
 for w in stroke.windows(2){
  let ab=w[1].sub(w[0]);let denom=ab.dot(ab);
  let t=if denom>1e-12{(p.sub(w[0]).dot(ab)/denom).clamp(0.0,1.0)}
   else{0.0};
  let c=w[0].add(ab.scale(t));let d=p.sub(c).len();
  if d<best_d{best_d=d;best=c;}}
 best}
/// Exec over ordered selected verts and one annotation stroke.
pub fn fit_to_annotation(verts:&[Vec3],stroke:&[Vec3],props:&FitProps)
 ->Vec<Vec3>{
 if verts.is_empty()||stroke.len()<2{return verts.to_vec();}
 let (_,stroke_len)=polyline_lengths(stroke);
 // Relative distances along original verts for SPREAD.
 let mut rel=vec![0.0];let mut total=0.0;
 for w in verts.windows(2){total+=w[1].sub(w[0]).len();rel.push(total);}
 verts.iter().enumerate().map(|(i,&p)|{
  let target=match props.method{
   FitMethod::Spread=>{
    let frac=if total>1e-8{rel[i]/total}else{0.0};
    point_at_distance(stroke,frac*stroke_len)}
   FitMethod::SpreadEvenly=>{
    let frac=if verts.len()>1{i as f32/(verts.len()-1) as f32}else{0.0};
    point_at_distance(stroke,frac*stroke_len)}
   FitMethod::Project=>closest_on_stroke(stroke,p),
  };
  let mut result=p.add(target.sub(p).scale(props.factor.clamp(0.0,1.0)));
  if props.lock[0]{result.x=p.x;}
  if props.lock[1]{result.y=p.y;}
  if props.lock[2]{result.z=p.z;}
  result}).collect()}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn spread_evenly(){
  let stroke=vec![Vec3::new(0.,0.,0.),Vec3::new(10.,0.,0.)];
  let verts=vec![Vec3::new(0.,1.,0.),Vec3::new(1.,1.,0.),Vec3::new(2.,1.,0.)];
  let out=fit_to_annotation(&verts,&stroke,&FitProps{
   method:FitMethod::SpreadEvenly,..Default::default()});
  assert_eq!(out[1],Vec3::new(5.,0.,0.));}
 #[test]fn project_and_lock(){
  let stroke=vec![Vec3::new(0.,0.,0.),Vec3::new(10.,0.,0.)];
  let out=fit_to_annotation(&[Vec3::new(3.,2.,5.)],&stroke,&FitProps{
   method:FitMethod::Project,lock:[false,false,true],..Default::default()});
  assert_eq!(out[0],Vec3::new(3.,0.,5.));}
}
