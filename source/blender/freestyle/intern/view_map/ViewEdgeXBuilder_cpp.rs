//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/ViewEdgeXBuilder.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewEdgeXBuilder.cpp";
pub const ORIGINAL_LINES: u32 = 801;
pub const STATUS: &str = "written-partial: WXShape face-layer traversal simplified to ordered edge chains; nature/face-mark rules ported";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

use std::collections::HashMap;
#[derive(Clone,Copy,Debug,Default)]
pub struct WXEdgeInfo{pub a:Vec3,pub b:Vec3,pub nature:u32,pub face_marks:[bool;2],
 pub materials:[u32;2],pub smooth:bool,pub next:Option<usize>,pub stop:bool}
#[derive(Clone,Debug,Default)]
pub struct BuiltFEdge{pub a:usize,pub b:usize,pub id:i32,pub nature:u32,pub smooth:bool,
 pub face_mark:bool,pub previous:Option<usize>,pub next:Option<usize>}
#[derive(Clone,Debug,Default)]
pub struct BuiltViewEdge{pub id:i32,pub fedges:Vec<usize>,pub nature:u32,pub smooth:bool}
#[derive(Clone,Debug,Default)]
pub struct Builder{pub current_view_id:i32,pub current_f_id:i32,pub current_svertex_id:i32,
 pub svertices:Vec<Vec3>,pub map:HashMap<(i64,i64,i64),usize>,
 pub fedges:Vec<BuiltFEdge>,pub view_edges:Vec<BuiltViewEdge>,pub view_vertices:Vec<usize>}
impl Builder{
 pub fn init(&mut self){self.map.clear();}
 pub fn make_svertex(&mut self,p:Vec3,shared:bool)->usize{
  let key=((p[0]*1e6).round()as i64,(p[1]*1e6).round()as i64,(p[2]*1e6).round()as i64);
  if shared{if let Some(i)=self.map.get(&key){return *i;}}
  let i=self.svertices.len();self.svertices.push(p);self.current_svertex_id+=1;
  if shared{self.map.insert(key,i);}
  if !self.view_vertices.contains(&i){self.view_vertices.push(i);}
  i}
 pub fn retrieve_face_marks(e:&WXEdgeInfo)->i32{
  (if e.face_marks[0]{1}else{0})+(if e.face_marks[1]{2}else{0})}
 pub fn stop_sharp_view_edge(e:&WXEdgeInfo)->bool{e.stop||e.next.is_none()}
 pub fn stop_smooth_view_edge(e:&WXEdgeInfo)->bool{e.stop||!e.smooth||e.next.is_none()}
 fn build_chain(&mut self,edges:&[WXEdgeInfo],start:usize,smooth:bool)->usize{
  let view_id=self.current_view_id;self.current_view_id+=1;
  let mut ve=BuiltViewEdge{id:view_id,fedges:Vec::new(),nature:0,smooth};
  let mut cur=Some(start);let mut prev:Option<usize>=None;let mut guard=0;
  while let Some(i)=cur{
   guard+=1;if guard>edges.len()+1{break;}
   let e=edges[i];
   let a=self.make_svertex(e.a,true);let b=self.make_svertex(e.b,true);
   let fid=self.current_f_id;self.current_f_id+=1;
   let idx=self.fedges.len();
   self.fedges.push(BuiltFEdge{a,b,id:fid,nature:e.nature,smooth,
    face_mark:e.face_marks[0]||e.face_marks[1],previous:prev,next:None});
   if let Some(p)=prev{self.fedges[p].next=Some(idx);}
   ve.fedges.push(idx);ve.nature|=e.nature;prev=Some(idx);
   if if smooth{Self::stop_smooth_view_edge(&e)}else{Self::stop_sharp_view_edge(&e)}{break;}
   cur=e.next;}
  let idx=self.view_edges.len();self.view_edges.push(ve);idx}
 pub fn build_smooth_view_edge(&mut self,edges:&[WXEdgeInfo],start:usize)->usize{self.build_chain(edges,start,true)}
 pub fn build_sharp_view_edge(&mut self,edges:&[WXEdgeInfo],start:usize)->usize{self.build_chain(edges,start,false)}
 /// Build all chains not already consumed as a `next` of another edge.
 pub fn build_view_edges(&mut self,edges:&[WXEdgeInfo]){
  let mut is_next=vec![false;edges.len()];
  for e in edges{if let Some(n)=e.next{if n<edges.len(){is_next[n]=true;}}}
  for i in 0..edges.len(){if !is_next[i]{
   if edges[i].smooth{self.build_smooth_view_edge(edges,i);}
   else{self.build_sharp_view_edge(edges,i);}}}}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn builds_chain(){let e=|a,b,next|WXEdgeInfo{a:[a,0.0,0.0],b:[b,0.0,0.0],nature:1,next,..Default::default()};
  let edges=vec![e(0.0,1.0,Some(1)),e(1.0,2.0,None)];
  let mut b=Builder::default();b.build_view_edges(&edges);
  assert_eq!(b.view_edges.len(),1);assert_eq!(b.view_edges[0].fedges.len(),2);
  assert_eq!(b.svertices.len(),3);assert_eq!(Builder::retrieve_face_marks(&edges[0]),0);}}
