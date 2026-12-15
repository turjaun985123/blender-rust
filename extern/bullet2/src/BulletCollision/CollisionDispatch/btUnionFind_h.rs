//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btUnionFind.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btUnionFind.h";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written";

/// btUnionFind::btElement.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Element{pub id:usize,pub sz:usize,pub parent:usize}
/// btUnionFind with path compression and union by size, as upstream.
#[derive(Clone,Debug,Default)]
pub struct UnionFind{pub elements:Vec<Element>}
impl UnionFind{
 pub fn new(n:usize)->Self{Self{elements:(0..n).map(|i|Element{id:i,sz:1,parent:i}).collect()}}
 pub fn reset(&mut self,n:usize){*self=Self::new(n);}
 pub fn find(&mut self,x:usize)->usize{
   // iterative path compression (upstream find() is recursive)
   let mut root=x;while self.elements[root].parent!=root{root=self.elements[root].parent;}
   let mut cur=x;while self.elements[cur].parent!=root{let next=self.elements[cur].parent;self.elements[cur].parent=root;cur=next;}
   root}
 pub fn unite(&mut self,p:usize,q:usize){
   let (i,j)=(self.find(p),self.find(q));if i==j{return;}
   if self.elements[i].sz<self.elements[j].sz{
     self.elements[i].parent=j;self.elements[j].sz+=self.elements[i].sz;}
   else{self.elements[j].parent=i;self.elements[i].sz+=self.elements[j].sz;}}
 pub fn connected(&mut self,p:usize,q:usize)->bool{self.find(p)==self.find(q)}
 /// sortIslands: group element ids by root, groups ordered by first member.
 pub fn sort_islands(&mut self)->Vec<Vec<usize>>{
   let mut groups:Vec<(usize,Vec<usize>)>=Vec::new();
   for i in 0..self.elements.len(){let r=self.find(i);
     match groups.iter_mut().find(|(root,_)|*root==r){Some((_,g))=>g.push(i),None=>groups.push((r,vec![i]))}}
   groups.into_iter().map(|(_,g)|g).collect()}
 pub fn num_elements(&self)->usize{self.elements.len()}
}

#[cfg(test)]mod tests{use super::*;
 #[test]fn unions(){let mut uf=UnionFind::new(5);uf.unite(0,1);uf.unite(1,2);uf.unite(3,4);
  assert!(uf.connected(0,2));assert!(!uf.connected(0,3));
  let groups=uf.sort_islands();assert_eq!(groups.len(),2);assert_eq!(groups[0].len(),3);}}
