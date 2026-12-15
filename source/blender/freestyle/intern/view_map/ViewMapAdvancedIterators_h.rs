//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/ViewMapAdvancedIterators.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewMapAdvancedIterators.h";
pub const ORIGINAL_LINES: u32 = 787;
pub const STATUS: &str = "written-partial: C++ iterator traits/categories become explicit cursor types over index arenas";

/// Directed view edge: (view_edge index, direction) as in
/// ViewVertex::directedViewEdge.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub struct DirectedViewEdge{pub view_edge:usize,pub direction:bool}
#[derive(Clone,Debug,Default)]
pub struct ViewVertexNode{pub directed_edges:Vec<DirectedViewEdge>,pub fedge:Option<usize>}
#[derive(Clone,Debug,Default)]
pub struct ViewEdgeNode{pub fedges:Vec<usize>,pub a:usize,pub b:usize}
/// edge_iterator_base: input iterator over directed edges of a vertex.
#[derive(Clone,Debug)]
pub struct EdgeIterator{pub items:Vec<DirectedViewEdge>,pub pos:Option<usize>}
impl EdgeIterator{
 pub fn new(items:Vec<DirectedViewEdge>)->Self{let pos=if items.is_empty(){None}else{Some(0)};Self{items,pos}}
 pub fn begin(&self)->bool{self.pos==Some(0)}
 pub fn current(&self)->Option<DirectedViewEdge>{self.pos.and_then(|i|self.items.get(i).copied())}
 pub fn increment(&mut self){self.pos=match self.pos{Some(i)if i+1<self.items.len()=>Some(i+1),_=>None};}
}
impl Iterator for EdgeIterator{type Item=DirectedViewEdge;
 fn next(&mut self)->Option<Self::Item>{let c=self.current();if c.is_some(){self.increment();}c}}
/// fedge_iterator_base: bidirectional over FEdges of a view edge;
/// decrement from end lands on last, increment past last is end (None).
#[derive(Clone,Debug)]
pub struct FEdgeIterator{pub items:Vec<usize>,pub pos:Option<usize>}
impl FEdgeIterator{
 pub fn new(items:Vec<usize>)->Self{let pos=if items.is_empty(){None}else{Some(0)};Self{items,pos}}
 pub fn end(items:Vec<usize>)->Self{Self{items,pos:None}}
 pub fn begin(&self)->bool{self.pos==Some(0)}
 pub fn current(&self)->Option<usize>{self.pos.and_then(|i|self.items.get(i).copied())}
 pub fn increment(&mut self){self.pos=match self.pos{Some(i)if i+1<self.items.len()=>Some(i+1),_=>None};}
 pub fn decrement(&mut self){self.pos=match self.pos{
  Some(0)=>Some(0),Some(i)=>Some(i-1),
  None if !self.items.is_empty()=>Some(self.items.len()-1),None=>None};}}
impl Iterator for FEdgeIterator{type Item=usize;
 fn next(&mut self)->Option<Self::Item>{let c=self.current();if c.is_some(){self.increment();}c}}
impl DoubleEndedIterator for FEdgeIterator{
 fn next_back(&mut self)->Option<Self::Item>{
  if self.items.is_empty(){return None;}
  let last=self.items.len()-1;
  match self.pos{Some(i)if i>last=>None,_=>{let v=self.items[last];self.items.truncate(last);
   if self.pos.map_or(false,|i|i>=last){self.pos=None;}Some(v)}}}}
/// vertex_iterator_base: bidirectional over vertices linked by
/// previous/next FEdges; modelled as ordered vertex indices.
#[derive(Clone,Debug)]
pub struct VertexIterator{pub vertices:Vec<usize>,pub pos:Option<usize>,
 pub previous_fedge:Option<usize>,pub next_fedge:Option<usize>}
impl VertexIterator{
 pub fn new(vertices:Vec<usize>)->Self{let pos=if vertices.is_empty(){None}else{Some(0)};
  Self{vertices,pos,previous_fedge:None,next_fedge:None}}
 pub fn current(&self)->Option<usize>{self.pos.and_then(|i|self.vertices.get(i).copied())}
 pub fn increment(&mut self){
  self.previous_fedge=self.current();
  self.pos=match self.pos{Some(i)if i+1<self.vertices.len()=>Some(i+1),_=>None};
  self.next_fedge=self.current();}
 pub fn decrement(&mut self){
  self.next_fedge=self.current();
  self.pos=match self.pos{Some(0)=>Some(0),Some(i)=>Some(i-1),
   None if !self.vertices.is_empty()=>Some(self.vertices.len()-1),None=>None};
  self.previous_fedge=self.current();}}
impl Iterator for VertexIterator{type Item=usize;
 fn next(&mut self)->Option<Self::Item>{let c=self.current();if c.is_some(){self.increment();}c}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn iterators(){
  let edges=vec![DirectedViewEdge{view_edge:1,direction:true},DirectedViewEdge{view_edge:2,direction:false}];
  assert_eq!(EdgeIterator::new(edges).count(),2);
  let mut fe=FEdgeIterator::end(vec![10,20,30]);fe.decrement();assert_eq!(fe.current(),Some(30));
  fe.decrement();assert_eq!(fe.current(),Some(20));
  let mut vi=VertexIterator::new(vec![5,6]);vi.increment();assert_eq!(vi.current(),Some(6));
  vi.increment();assert_eq!(vi.current(),None);vi.decrement();assert_eq!(vi.current(),Some(6));}}
