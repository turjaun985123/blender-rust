//! UnionFindEnum: join returns -1 when already united, component sizes.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/unionfind_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/unionfind_test.cc";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written-partial: LEMON UnionFindEnum iterator/enumeration internals omitted; join/find/size with -1-on-same-set semantics ported";
#[derive(Clone,Debug)]
pub struct UnionFindEnum{parent:Vec<usize>,size:Vec<usize>,count:usize}
impl UnionFindEnum{
 pub fn new(n:usize)->Self{Self{parent:(0..n).collect(),size:vec![1;n],count:n}}
 pub fn find(&mut self,x:usize)->usize{
  if self.parent[x]!=x{let r=self.find(self.parent[x]);self.parent[x]=r;}
  self.parent[x]}
 /// Join two sets; returns the new representative id, or -1 if already
 /// in the same set (original UnionFindEnum semantics).
 pub fn join(&mut self,a:usize,b:usize)->i64{
  let (ra,rb)=(self.find(a),self.find(b));
  if ra==rb{return -1;}
  let (big,small)=if self.size[ra]>=self.size[rb]{(ra,rb)}else{(rb,ra)};
  self.parent[small]=big;self.size[big]+=self.size[small];self.count-=1;
  big as i64}
 pub fn size(&mut self,x:usize)->usize{let r=self.find(x);self.size[r]}
 pub fn components(&self)->usize{self.count}
 pub fn same(&mut self,a:usize,b:usize)->bool{self.find(a)==self.find(b)}}
impl UnionFindEnum{
 pub fn representatives(&mut self)->Vec<usize>{
  (0..self.parent.len()).filter(|&i|self.find(i)==i).collect()}
 pub fn class_members(&mut self,x:usize)->Vec<usize>{
  let r=self.find(x);
  (0..self.parent.len()).filter(|&i|self.find(i)==r).collect()}}
pub fn check_enumeration()->bool{
 let mut u=UnionFindEnum::new(5);
 u.join(0,1);u.join(1,2);u.join(3,4);
 u.representatives().len()==2&&u.class_members(0).len()==3
  &&u.class_members(4).len()==2}
pub fn main()->i32{
 let mut u=UnionFindEnum::new(7);
 let ok=u.join(1,2)!=-1&&u.join(1,4)!=-1&&u.join(2,4)==-1
  &&u.join(3,5)!=-1&&u.join(3,6)!=-1
  &&u.size(4)==3&&u.size(5)==3&&u.components()==3
  &&u.same(1,4)&&!u.same(1,3)&&check_enumeration();
 if ok{0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn uf(){assert_eq!(main(),0);}}
