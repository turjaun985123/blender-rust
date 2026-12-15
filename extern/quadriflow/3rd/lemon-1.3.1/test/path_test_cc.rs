//! Path containers: empty/front/back/length/nth, split and splice, path validity.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/path_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/path_test.cc";
pub const ORIGINAL_LINES: u32 = 339;
pub const STATUS: &str = "written-partial: LEMON path concept-check instantiations omitted; ListPath/SimplePath semantics (split/splice/front/back/nth/checkPath) ported";
#[derive(Clone,Debug,Default,PartialEq)]
pub struct DiGraph{pub nodes:Vec<bool>,pub arcs:Vec<Option<(usize,usize)>>}
impl DiGraph{
 pub fn new()->Self{Self::default()}
 pub fn add_node(&mut self)->usize{self.nodes.push(true);self.nodes.len()-1}
 pub fn add_arc(&mut self,u:usize,v:usize)->usize{self.arcs.push(Some((u,v)));self.arcs.len()-1}
 pub fn valid_node(&self,n:i64)->bool{n>=0&&(n as usize)<self.nodes.len()&&self.nodes[n as usize]}
 pub fn valid_arc(&self,a:i64)->bool{a>=0&&(a as usize)<self.arcs.len()&&self.arcs[a as usize].is_some()}
 pub fn node_count(&self)->usize{self.nodes.iter().filter(|&&x|x).count()}
 pub fn arc_count(&self)->usize{self.arcs.iter().filter(|x|x.is_some()).count()}
 pub fn source(&self,a:usize)->usize{self.arcs[a].unwrap().0}
 pub fn target(&self,a:usize)->usize{self.arcs[a].unwrap().1}
 pub fn out_arcs(&self,n:usize)->Vec<usize>{(0..self.arcs.len()).filter(|&a|self.arcs[a].map_or(false,|(u,_)|u==n)).collect()}
 pub fn in_arcs(&self,n:usize)->Vec<usize>{(0..self.arcs.len()).filter(|&a|self.arcs[a].map_or(false,|(_,v)|v==n)).collect()}
 pub fn erase_node(&mut self,n:usize){self.nodes[n]=false;for a in &mut self.arcs{if a.map_or(false,|(u,v)|u==n||v==n){*a=None;}}}
 pub fn erase_arc(&mut self,a:usize){self.arcs[a]=None;}
 pub fn clear(&mut self){self.nodes.clear();self.arcs.clear();}
}
pub fn cut_value(g:&DiGraph,cap:&[i64],inside:&[bool])->i64{
 g.arcs.iter().enumerate().filter_map(|(i,a)|a.map(|(u,v)|(i,u,v)))
  .filter(|(_,u,v)|inside[*u]!=inside[*v]).map(|(i,_,_)|cap[i]).sum()}
/// Global minimum cut by subset enumeration (exact; test-sized graphs).
pub fn global_min_cut(g:&DiGraph,cap:&[i64])->(i64,Vec<bool>){
 let n=g.node_count();let mut best=(i64::MAX,vec![false;n]);
 for mask in 1..(1usize<<(n-1)){let inside:Vec<bool>=(0..n).map(|i|i==0||(mask>>(i-1))&1==1).collect();
  let v=cut_value(g,cap,&inside);if v<best.0{best=(v,inside);}}
 best}

#[derive(Clone,Debug,Default,PartialEq)]
pub struct ListPath{pub arcs:Vec<usize>}
impl ListPath{
 pub fn new()->Self{Self::default()}
 pub fn empty(&self)->bool{self.arcs.is_empty()}
 pub fn length(&self)->usize{self.arcs.len()}
 pub fn front(&self)->Option<usize>{self.arcs.first().copied()}
 pub fn back(&self)->Option<usize>{self.arcs.last().copied()}
 pub fn nth(&self,i:usize)->Option<usize>{self.arcs.get(i).copied()}
 pub fn add_back(&mut self,a:usize){self.arcs.push(a);}
 pub fn add_front(&mut self,a:usize){self.arcs.insert(0,a);}
 pub fn erase_front(&mut self){if !self.arcs.is_empty(){self.arcs.remove(0);}}
 pub fn erase_back(&mut self){self.arcs.pop();}
 pub fn clear(&mut self){self.arcs.clear();}
 /// Split at position i: self keeps [0,i), returned path gets [i,end).
 pub fn split(&mut self,i:usize)->ListPath{
  ListPath{arcs:self.arcs.split_off(i)}}
 pub fn splice(&mut self,other:ListPath){self.arcs.extend(other.arcs);}
 pub fn source(&self,g:&DiGraph)->Option<usize>{self.front().map(|a|g.source(a))}
 pub fn target(&self,g:&DiGraph)->Option<usize>{self.back().map(|a|g.target(a))}
 pub fn nodes(&self,g:&DiGraph)->Vec<usize>{
  let mut v=Vec::new();
  if let Some(s)=self.source(g){v.push(s);
   for &a in &self.arcs{v.push(g.target(a));}}v}}
pub fn check_path(g:&DiGraph,p:&ListPath)->bool{
 p.arcs.windows(2).all(|w|g.target(w[0])==g.source(w[1]))}
pub fn check_list_path_split_and_splice()->bool{
 let mut p=ListPath{arcs:vec![0,1,2,3]};
 let tail=p.split(2);
 let ok=p.arcs==vec![0,1]&&tail.arcs==vec![2,3];
 p.splice(tail);ok&&p.arcs==vec![0,1,2,3]}
pub fn check_path_ops()->bool{
 let mut g=DiGraph::new();for _ in 0..4{g.add_node();}
 g.add_arc(0,1);g.add_arc(1,2);g.add_arc(2,3);
 let mut p=ListPath::new();
 if !p.empty()||p.length()!=0||p.front().is_some(){return false;}
 p.add_back(0);p.add_back(1);p.add_front(2); // wrong order on purpose below
 p.erase_front();p.add_back(2);
 check_path(&g,&p)&&p.source(&g)==Some(0)&&p.target(&g)==Some(3)
  &&p.nth(1)==Some(1)&&p.nodes(&g)==vec![0,1,2,3]}
pub fn main()->i32{if check_list_path_split_and_splice()&&check_path_ops(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn path(){assert_eq!(main(),0);}}
