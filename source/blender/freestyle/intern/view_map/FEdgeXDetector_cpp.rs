//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/FEdgeXDetector.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/FEdgeXDetector.cpp";
pub const ORIGINAL_LINES: u32 = 802;
pub const STATUS: &str = "written-partial: OGF curvature-tensor estimation and exact ridge/suggestive zero-crossing subdivision omitted; sign tests ported";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Copy,Debug,Default)]
pub struct WVertex{pub pos:Vec3,pub normal:Vec3,pub k1:f64,pub kr:f64,pub dkr:f64}
#[derive(Clone,Copy,Debug)]
pub struct WFace{pub verts:[usize;3],pub normal:Vec3,pub material:u32,pub face_mark:bool,pub front:bool}
#[derive(Clone,Copy,Debug)]
pub struct WEdge{pub a:usize,pub b:usize,pub faces:[Option<usize>;2],pub edge_mark:bool,pub smooth:bool}
#[derive(Clone,Debug,Default)]
pub struct WXShape{pub vertices:Vec<WVertex>,pub faces:Vec<WFace>,pub edges:Vec<WEdge>,pub view_independent:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Nature{Silhouette,Border,Crease,Ridge,Valley,SuggestiveContour,MaterialBoundary,EdgeMark,Smooth}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Detected{pub edge:usize,pub nature:Nature,pub t:f64}
#[derive(Clone,Debug)]
pub struct Detector{pub viewpoint:Vec3,pub orthographic:bool,pub crease_angle:f64,
 pub ridges:bool,pub suggestive:bool,pub material_boundaries:bool,pub kr_epsilon:f64,
 pub mean_edge_size:f64,pub bbox_diagonal:f64,pub changes:bool}
impl Default for Detector{fn default()->Self{Self{viewpoint:[0.0;3],orthographic:false,crease_angle:0.7,ridges:false,suggestive:false,material_boundaries:false,kr_epsilon:0.0,mean_edge_size:0.0,bbox_diagonal:1.0,changes:false}}}
impl Detector{
 pub fn view_dir(&self,p:Vec3)->Vec3{if self.orthographic{normalize3(self.viewpoint)}else{normalize3(sub3(self.viewpoint,p))}}
 pub fn pre_process(&mut self,s:&mut WXShape){
  let mut total=0.0;let mut count=0usize;
  for f in &mut s.faces{
   let c=scale3(add3(add3(s.vertices[f.verts[0]].pos,s.vertices[f.verts[1]].pos),s.vertices[f.verts[2]].pos),1.0/3.0);
   f.front=dot3(normalize3(f.normal),self.view_dir(c))>0.0;}
  for e in &s.edges{total+=norm3(sub3(s.vertices[e.a].pos,s.vertices[e.b].pos));count+=1;}
  if count>0{self.mean_edge_size=total/count as f64;}
  let(mut lo,mut hi)=([f64::MAX;3],[f64::MIN;3]);
  for v in &s.vertices{for i in 0..3{lo[i]=lo[i].min(v.pos[i]);hi[i]=hi[i].max(v.pos[i]);}}
  if !s.vertices.is_empty(){self.bbox_diagonal=norm3(sub3(hi,lo));}}
 fn zero_crossing(x:f64,y:f64)->Option<f64>{
  if x==0.0{Some(0.0)}else if x*y<0.0{Some(x/(x-y))}else{None}}
 pub fn process(&mut self,s:&mut WXShape)->Vec<Detected>{
  self.pre_process(s);let mut out=Vec::new();
  for(i,e)in s.edges.iter().enumerate(){
   let(fa,fb)=(e.faces[0],e.faces[1]);
   match(fa,fb){
    (Some(x),None)|(None,Some(x))=>{let _=x;out.push(Detected{edge:i,nature:Nature::Border,t:0.5});}
    (Some(x),Some(y))=>{
     if s.faces[x].front^s.faces[y].front{out.push(Detected{edge:i,nature:Nature::Silhouette,t:0.5});}
     if dot3(normalize3(s.faces[x].normal),normalize3(s.faces[y].normal))<=self.crease_angle{
      out.push(Detected{edge:i,nature:Nature::Crease,t:0.5});}
     if self.material_boundaries&&s.faces[x].material!=s.faces[y].material{
      out.push(Detected{edge:i,nature:Nature::MaterialBoundary,t:0.5});}
    }
    (None,None)=>{}}
   if e.edge_mark{out.push(Detected{edge:i,nature:Nature::EdgeMark,t:0.5});}
   if e.smooth{out.push(Detected{edge:i,nature:Nature::Smooth,t:0.5});}
   let(va,vb)=(s.vertices[e.a],s.vertices[e.b]);
   if self.ridges{if let Some(t)=Self::zero_crossing(va.k1,vb.k1){
     out.push(Detected{edge:i,nature:if va.k1>0.0{Nature::Ridge}else{Nature::Valley},t});}}
   if self.suggestive{if let Some(t)=Self::zero_crossing(va.kr,vb.kr){
     if va.dkr.abs()>self.kr_epsilon||vb.dkr.abs()>self.kr_epsilon{
      out.push(Detected{edge:i,nature:Nature::SuggestiveContour,t});}}}
  }
  self.changes=!out.is_empty();out}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn silhouette_and_border(){
  let mut s=WXShape{vertices:vec![WVertex{pos:[-1.0,0.0,0.0],normal:[0.0,0.0,1.0],..Default::default()},
   WVertex{pos:[1.0,0.0,0.0],normal:[0.0,0.0,1.0],..Default::default()},
   WVertex{pos:[0.0,1.0,0.0],normal:[0.0,0.0,1.0],..Default::default()},
   WVertex{pos:[0.0,-1.0,0.0],normal:[0.0,0.0,-1.0],..Default::default()}],
   faces:vec![WFace{verts:[0,1,2],normal:[0.0,0.0,1.0],material:0,face_mark:false,front:false},
              WFace{verts:[1,0,3],normal:[0.0,0.0,-1.0],material:0,face_mark:false,front:false}],
   edges:vec![WEdge{a:0,b:1,faces:[Some(0),Some(1)],edge_mark:false,smooth:false},
              WEdge{a:1,b:2,faces:[Some(0),None],edge_mark:false,smooth:false}],view_independent:true};
  let mut d=Detector{viewpoint:[0.0,0.0,10.0],..Default::default()};
  let out=d.process(&mut s);
  assert!(out.iter().any(|x|x.nature==Nature::Silhouette));
  assert!(out.iter().any(|x|x.nature==Nature::Border));}}
