//! Heap sort order, priority increase/decrease, and heap-driven Dijkstra.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/heap_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/heap_test.cc";
pub const ORIGINAL_LINES: u32 = 310;
pub const STATUS: &str = "written-partial: LEMON heap concept instantiations (BinHeap/FibHeap/PairingHeap) omitted; binary heap with increase/decrease and Dijkstra use ported";
#[derive(Clone,Debug)]
pub struct BinHeap{items:Vec<(i64,usize)>,pos:Vec<Option<usize>>}
impl BinHeap{
 pub fn new(n:usize)->Self{Self{items:Vec::new(),pos:vec![None;n]}}
 pub fn empty(&self)->bool{self.items.is_empty()}
 pub fn prio(&self)->i64{self.items[0].0}
 pub fn top(&self)->usize{self.items[0].1}
 fn swap(&mut self,i:usize,j:usize){self.items.swap(i,j);
  self.pos[self.items[i].1]=Some(i);self.pos[self.items[j].1]=Some(j);}
 fn up(&mut self,mut i:usize){while i>0{let p=(i-1)/2;
  if self.items[p].0<=self.items[i].0{break;}self.swap(p,i);i=p;}}
 fn down(&mut self,mut i:usize){loop{let (l,r)=(2*i+1,2*i+2);let mut m=i;
  if l<self.items.len()&&self.items[l].0<self.items[m].0{m=l;}
  if r<self.items.len()&&self.items[r].0<self.items[m].0{m=r;}
  if m==i{break;}self.swap(i,m);i=m;}}
 pub fn push(&mut self,prio:i64,id:usize){self.pos[id]=Some(self.items.len());
  self.items.push((prio,id));let i=self.items.len()-1;self.up(i);}
 pub fn pop(&mut self)->(i64,usize){let top=self.items[0];self.pos[top.1]=None;
  let last=self.items.pop().unwrap();
  if !self.items.is_empty(){self.items[0]=last;self.pos[last.1]=Some(0);self.down(0);}top}
 pub fn set(&mut self,id:usize,prio:i64){ // increase or decrease key
  match self.pos[id]{None=>self.push(prio,id),
   Some(i)=>{let old=self.items[i].0;self.items[i].0=prio;
    if prio<old{self.up(i);}else{self.down(i);}}}}
 pub fn erase(&mut self,id:usize){if let Some(i)=self.pos[id]{
  self.set(id,i64::MIN);let _=i;self.pop();}}
}
pub fn heap_sort_test()->bool{
 let mut v=vec![5,1,9,3,3,7,0,-4];let mut h=BinHeap::new(v.len());
 for (i,&p) in v.iter().enumerate(){h.push(p,i);}
 let mut out=Vec::new();while !h.empty(){out.push(h.pop().0);}
 v.sort();out==v}
pub fn heap_increase_test()->bool{
 let mut h=BinHeap::new(4);for (i,p) in [10,20,30,40].iter().enumerate(){h.push(*p,i);}
 h.set(3,5); // decrease key: id 3 becomes minimum
 let first=h.pop();h.set(0,100); // increase key
 first==(5,3)&&h.top()==1&&h.prio()==20}
pub fn dijkstra_heap_test()->bool{
 // arcs (u,v,len); shortest 0->4 is 0-1-2-4 = 1+2+1 = 4
 let arcs=[(0,1,1),(1,2,2),(0,3,5),(3,2,1),(2,4,1),(1,4,9)];
 let mut dist=vec![i64::MAX;5];dist[0]=0;let mut h=BinHeap::new(5);h.push(0,0);
 let mut done=vec![false;5];
 while !h.empty(){let (d,u)=h.pop();if done[u]{continue;}done[u]=true;
  for &(a,b,w) in &arcs{if a==u&&d+w<dist[b]{dist[b]=d+w;h.set(b,dist[b]);}}}
 dist==vec![0,1,3,5,4]
  &&arcs.iter().all(|&(u,v,w)|dist[v]-dist[u]<=w)}
pub fn main()->i32{if heap_sort_test()&&heap_increase_test()&&dijkstra_heap_test(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn heap(){assert_eq!(main(),0);}}
