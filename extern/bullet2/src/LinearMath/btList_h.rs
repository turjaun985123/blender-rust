//! Rust port of Bullet LinearMath `btList.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btList.h";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

/// btGEN_List: intrusive doubly-linked list, modeled with an arena of
/// nodes and index links (safe equivalent of next/prev pointers).
pub struct BtGenList<T>{
 nodes:Vec<Option<Node<T>>>,head:Option<usize>,tail:Option<usize>,len:usize}
struct Node<T>{value:T,next:Option<usize>,prev:Option<usize>}
impl<T> BtGenList<T>{
 pub fn new()->Self{Self{nodes:vec![],head:None,tail:None,len:0}}
 pub fn len(&self)->usize{self.len}
 pub fn is_empty(&self)->bool{self.len==0}
 pub fn add_tail(&mut self,value:T)->usize{
  let id=self.nodes.len();
  self.nodes.push(Some(Node{value,next:None,prev:self.tail}));
  match self.tail{Some(t)=>self.nodes[t].as_mut().unwrap().next=Some(id),
                  None=>self.head=Some(id)}
  self.tail=Some(id);self.len+=1;id}
 pub fn add_head(&mut self,value:T)->usize{
  let id=self.nodes.len();
  self.nodes.push(Some(Node{value,next:self.head,prev:None}));
  match self.head{Some(h)=>self.nodes[h].as_mut().unwrap().prev=Some(id),
                  None=>self.tail=Some(id)}
  self.head=Some(id);self.len+=1;id}
 pub fn remove(&mut self,id:usize)->Option<T>{
  let node=self.nodes.get_mut(id)?.take()?;
  match node.prev{Some(p)=>self.nodes[p].as_mut().unwrap().next=node.next,
                  None=>self.head=node.next}
  match node.next{Some(n)=>self.nodes[n].as_mut().unwrap().prev=node.prev,
                  None=>self.tail=node.prev}
  self.len-=1;Some(node.value)}
 pub fn get(&self,id:usize)->Option<&T>{
  self.nodes.get(id).and_then(|n|n.as_ref()).map(|n|&n.value)}
 pub fn first(&self)->Option<&T>{self.head.and_then(|h|self.get(h))}
 pub fn last(&self)->Option<&T>{self.tail.and_then(|t|self.get(t))}
 pub fn iter(&self)->Vec<&T>{
  let mut out=Vec::with_capacity(self.len);let mut cur=self.head;
  while let Some(id)=cur{let node=self.nodes[id].as_ref().unwrap();
   out.push(&node.value);cur=node.next;}
  out}
 pub fn clear(&mut self){self.nodes.clear();self.head=None;self.tail=None;self.len=0;}
}
impl<T> Default for BtGenList<T>{fn default()->Self{Self::new()}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn order_and_remove(){
  let mut l=BtGenList::new();
  let a=l.add_tail(1);l.add_tail(2);l.add_head(0);
  assert_eq!(l.iter(),vec![&0,&1,&2]);
  assert_eq!(l.remove(a),Some(1));
  assert_eq!(l.iter(),vec![&0,&2]);
  assert_eq!(l.first(),Some(&0));assert_eq!(l.last(),Some(&2));}}
