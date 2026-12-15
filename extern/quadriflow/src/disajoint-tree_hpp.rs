//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/disajoint-tree.hpp";
pub const ORIGINAL_LINES: u32 = 151;
pub const STATUS: &str = "written";

#[derive(Default)] pub struct DisajointTree{pub compact_num:i32,pub parent:Vec<i32>,pub indices:Vec<i32>,pub indices_to_parent:Vec<i32>,pub rank:Vec<i32>}
impl DisajointTree{pub fn new(n:usize)->Self{Self{compact_num:0,parent:(0..n as i32).collect(),indices:vec![0;n],indices_to_parent:vec![0;n],rank:vec![0;n]}}
 pub fn parent(&mut self,x:i32)->i32{if self.parent[x as usize]==x{x}else{let p=self.parent(self.parent[x as usize]);self.parent[x as usize]=p;p}}
 pub fn index(&self,x:usize)->i32{self.indices[x]} pub fn index_to_parent(&self,x:usize)->i32{self.indices_to_parent[x]}
 pub fn merge_from_to(&mut self,x:i32,y:i32){let(px,py)=(self.parent(x),self.parent(y));if px!=py{self.parent[px as usize]=py}}
 pub fn merge(&mut self,x:i32,y:i32){let(px,py)=(self.parent(x),self.parent(y));if px==py{return}if self.rank[px as usize]<self.rank[py as usize]{self.parent[px as usize]=py}else{self.parent[py as usize]=px;if self.rank[px as usize]==self.rank[py as usize]{self.rank[px as usize]+=1}}}
 pub fn build_compact_parent(&mut self){let mut map=std::collections::HashMap::new();let mut next=0;for i in 0..self.parent.len(){let p=self.parent(i as i32);let id=*map.entry(p).or_insert_with(||{let v=next;next+=1;v});self.indices[i]=id;self.indices_to_parent[i]=p}self.compact_num=next}
 pub fn compact_num(&self)->i32{self.compact_num}}
#[derive(Default)] pub struct DisajointOrientTree{pub compact_num:i32,pub parent:Vec<(i32,i32)>,pub indices:Vec<i32>,pub rank:Vec<i32>}
impl DisajointOrientTree{pub fn new(n:usize)->Self{Self{compact_num:0,parent:(0..n as i32).map(|i|(i,0)).collect(),indices:vec![0;n],rank:vec![0;n]}}
 pub fn parent(&mut self,j:i32)->i32{let(p,o)=self.parent[j as usize];if p==j{j}else{let r=self.parent(p);let po=self.parent[p as usize].1;self.parent[j as usize]=(r,(o+po)%4);r}}
 pub fn orient(&mut self,j:i32)->i32{self.parent(j);self.parent[j as usize].1}
 pub fn index(&self,x:usize)->i32{self.indices[x]}
 pub fn merge_from_to(&mut self,v0:i32,v1:i32,o0:i32,o1:i32){let(p0,p1)=(self.parent(v0),self.parent(v1));if p0==p1{return}let rel=(self.orient(v1)+o1-o0-self.orient(v0)).rem_euclid(4);self.parent[p0 as usize]=(p1,rel)}
 pub fn merge(&mut self,v0:i32,v1:i32,o0:i32,o1:i32){self.merge_from_to(v0,v1,o0,o1)}
 pub fn build_compact_parent(&mut self){let mut map=std::collections::HashMap::new();let mut next=0;for i in 0..self.parent.len(){let p=self.parent(i as i32);self.indices[i]=*map.entry(p).or_insert_with(||{let v=next;next+=1;v})}self.compact_num=next}
 pub fn compact_num(&self)->i32{self.compact_num}}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let mut t=DisajointTree::new(3);t.merge(0,1);t.build_compact_parent();assert_eq!(t.compact_num(),2);let mut o=DisajointOrientTree::new(2);o.merge_from_to(0,1,0,1);assert_eq!(o.parent(0),1);}}
