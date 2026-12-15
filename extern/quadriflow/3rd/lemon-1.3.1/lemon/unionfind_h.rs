//! Union-find structures: UnionFind, UnionFindEnum, ExtendFindEnum, HeapUnionFind.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/unionfind.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/unionfind.h";
pub const ORIGINAL_LINES: u32 = 1824;
pub const STATUS: &str = "written-partial: intrusive linked-list/heap-tree internals of UnionFindEnum/ExtendFindEnum/HeapUnionFind (lace/splice/repair) replaced by equivalent vectors; public insert/find/join/split/erase/enumerate/priority semantics ported";
use std::collections::HashMap;
/// UnionFind: disjoint sets over items indexed through an external
/// item->index map (here a HashMap). Representative = root index,
/// negative entry at root encodes -size, as upstream.
#[derive(Clone,Debug,Default)]
pub struct UnionFind{index:HashMap<usize,usize>,items:Vec<i32>}
impl UnionFind{
    pub fn new()->Self{Self::default()}
    fn rep(&self,idx:usize)->bool{self.items[idx]<0}
    fn rep_index(&self,mut idx:usize)->usize{
        while !self.rep(idx){idx=self.items[idx] as usize;} idx}
    pub fn clear(&mut self){self.index.clear();self.items.clear();}
    pub fn insert(&mut self,a:usize)->usize{
        let n=self.items.len();self.items.push(-1);self.index.insert(a,n);n}
    pub fn find(&mut self,a:usize)->usize{
        // path halving on the way to the representative
        let mut idx=self.index[&a];
        while !self.rep(idx){let parent=self.items[idx] as usize;
            if !self.rep(parent){self.items[idx]=self.items[parent];}
            idx=parent;}
        idx}
    pub fn join(&mut self,a:usize,b:usize)->bool{
        let ka=self.rep_index(self.index[&a]);
        let kb=self.rep_index(self.index[&b]);
        if ka==kb{return false;}
        // union by size: more negative root wins
        let (big,small)=if self.items[ka]<=self.items[kb]{(ka,kb)}else{(kb,ka)};
        self.items[big]+=self.items[small];
        self.items[small]=big as i32;true}
    pub fn size(&self,a:usize)->usize{
        let k=self.rep_index(self.index[&a]);(-self.items[k]) as usize}
    pub fn class_count(&self)->usize{self.items.iter().filter(|&&x|x<0).count()}
}
/// UnionFindEnum: additionally enumerates classes and their items,
/// supports split (one item out) and erase.
#[derive(Clone,Debug,Default)]
pub struct UnionFindEnum{
    index:HashMap<usize,usize>,
    parent:Vec<i32>,          // root: ~class_id; else parent item idx
    class_size:Vec<usize>, class_first_item:Vec<Option<usize>>,
    item_next:Vec<Option<usize>>, item_prev:Vec<Option<usize>>,
    item_of:Vec<usize>, alive:Vec<bool>,
    classes_alive:Vec<bool>,
}
impl UnionFindEnum{
    pub fn new()->Self{Self::default()}
    fn rep_index(&self,mut idx:usize)->usize{
        while self.parent[idx]>=0{idx=self.parent[idx] as usize;} idx}
    fn class_index(&self,idx:usize)->usize{(!self.parent[self.rep_index(idx)]) as usize}
    pub fn clear(&mut self){*self=Self::default();}
    fn new_item(&mut self,item:usize)->usize{
        let idx=self.parent.len();
        self.parent.push(-1);self.item_next.push(None);self.item_prev.push(None);
        self.item_of.push(item);self.alive.push(true);
        self.index.insert(item,idx);idx}
    fn lace_item(&mut self,idx:usize,rep:usize){
        let cls=self.class_index(rep);
        self.parent[idx]=rep as i32;
        let first=self.class_first_item[cls];
        self.item_next[idx]=first;self.item_prev[idx]=None;
        if let Some(f)=first{self.item_prev[f]=Some(idx);}
        self.class_first_item[cls]=Some(idx);}
    fn unlace_item(&mut self,idx:usize){
        let cls=self.class_index(idx);
        if let Some(p)=self.item_prev[idx]{self.item_next[p]=self.item_next[idx];}
        else{self.class_first_item[cls]=self.item_next[idx];}
        if let Some(n)=self.item_next[idx]{self.item_prev[n]=self.item_prev[idx];}
        self.item_next[idx]=None;self.item_prev[idx]=None;}
    pub fn insert(&mut self,item:usize)->usize{
        let idx=self.new_item(item);
        let cls=self.class_size.len();
        self.class_size.push(1);self.class_first_item.push(Some(idx));
        self.classes_alive.push(true);
        self.parent[idx]=!(cls as i32);cls}
    pub fn insert_into(&mut self,item:usize,cls:usize){
        let idx=self.new_item(item);
        let rep=self.rep_index(self.class_first_item[cls].expect("nonempty class"));
        self.lace_item(idx,rep);self.class_size[cls]+=1;}
    pub fn find(&self,item:usize)->usize{self.class_index(self.index[&item])}
    pub fn join(&mut self,a:usize,b:usize)->usize{
        let (ia,ib)=(self.index[&a],self.index[&b]);
        let (ca,cb)=(self.class_index(ia),self.class_index(ib));
        if ca==cb{return ca;}
        let (big,small)=if self.class_size[ca]>=self.class_size[cb]{(ca,cb)}else{(cb,ca)};
        let small_items=self.items_of_class(small);
        let rep=self.rep_index(self.class_first_item[big].unwrap());
        for idx in small_items{self.unlace_item(idx);self.lace_item(idx,rep);}
        self.class_size[big]+=self.class_size[small];
        self.class_size[small]=0;self.classes_alive[small]=false;
        self.class_first_item[small]=None;big}
    pub fn size(&self,cls:usize)->usize{self.class_size[cls]}
    pub fn split(&mut self,cls:usize){
        // every item of cls becomes its own class
        for idx in self.items_of_class(cls){
            self.unlace_item(idx);
            let c=self.class_size.len();
            self.class_size.push(1);self.class_first_item.push(Some(idx));
            self.classes_alive.push(true);self.parent[idx]=!(c as i32);}
        self.class_size[cls]=0;self.classes_alive[cls]=false;
        self.class_first_item[cls]=None;}
    pub fn erase(&mut self,item:usize){
        let idx=self.index.remove(&item).expect("known item");
        let cls=self.class_index(idx);
        let was_rep=self.parent[idx]<0;
        self.unlace_item(idx);self.alive[idx]=false;
        self.class_size[cls]-=1;
        if self.class_size[cls]==0{self.classes_alive[cls]=false;
            self.class_first_item[cls]=None;}
        else if was_rep{
            let new_rep=self.class_first_item[cls].unwrap();
            self.parent[new_rep]=!(cls as i32);
            for i in self.items_of_class(cls){
                if i!=new_rep&&self.parent[i]==idx as i32{
                    self.parent[i]=new_rep as i32;}}}}
    pub fn item(&self,cls:usize)->usize{
        self.item_of[self.class_first_item[cls].expect("nonempty class")]}
    pub fn erase_class(&mut self,cls:usize){
        for idx in self.items_of_class(cls){
            self.index.remove(&self.item_of[idx]);self.alive[idx]=false;}
        self.class_size[cls]=0;self.classes_alive[cls]=false;
        self.class_first_item[cls]=None;}
    fn items_of_class(&self,cls:usize)->Vec<usize>{
        let mut v=Vec::new();let mut cur=self.class_first_item[cls];
        while let Some(i)=cur{v.push(i);cur=self.item_next[i];}v}
    pub fn classes(&self)->Vec<usize>{
        (0..self.class_size.len()).filter(|&c|self.classes_alive[c]).collect()}
    pub fn items(&self,cls:usize)->Vec<usize>{
        self.items_of_class(cls).iter().map(|&i|self.item_of[i]).collect()}
}
/// ExtendFindEnum: like UnionFindEnum but classes only grow by
/// inserting into an existing class (no join/split).
#[derive(Clone,Debug,Default)]
pub struct ExtendFindEnum{inner:UnionFindEnum}
impl ExtendFindEnum{
    pub fn new()->Self{Self::default()}
    pub fn clear(&mut self){self.inner.clear();}
    pub fn insert(&mut self,item:usize)->usize{self.inner.insert(item)}
    pub fn insert_into(&mut self,item:usize,cls:usize){
        self.inner.insert_into(item,cls);}
    pub fn find(&self,item:usize)->usize{self.inner.find(item)}
    pub fn item(&self,cls:usize)->usize{self.inner.item(cls)}
    pub fn erase(&mut self,item:usize){self.inner.erase(item);}
    pub fn erase_class(&mut self,cls:usize){self.inner.erase_class(cls);}
    pub fn classes(&self)->Vec<usize>{self.inner.classes()}
    pub fn items(&self,cls:usize)->Vec<usize>{self.inner.items(cls)}
    pub fn size(&self,cls:usize)->usize{self.inner.size(cls)}
}
/// HeapUnionFind: classes carry priorities; class_top is the minimum
/// priority item; join merges, split restores singletons, set/increase/
/// decrease adjust an item's priority.
#[derive(Clone,Debug,Default)]
pub struct HeapUnionFind{
    index:HashMap<usize,usize>, item_of:Vec<usize>, prio:Vec<i64>,
    class_of_item:Vec<usize>, classes:Vec<Option<Vec<usize>>>,
}
impl HeapUnionFind{
    pub fn new()->Self{Self::default()}
    pub fn clear(&mut self){*self=Self::default();}
    pub fn alive(&self,cls:usize)->bool{self.classes[cls].is_some()}
    pub fn trivial(&self,cls:usize)->bool{
        self.classes[cls].as_ref().map_or(false,|v|v.len()==1)}
    pub fn insert(&mut self,item:usize,prio:i64)->usize{
        let idx=self.item_of.len();
        self.item_of.push(item);self.prio.push(prio);
        self.index.insert(item,idx);
        let cls=self.classes.len();
        self.classes.push(Some(vec![idx]));self.class_of_item.push(cls);cls}
    pub fn find(&self,item:usize)->usize{self.class_of_item[self.index[&item]]}
    pub fn join(&mut self,items:&[usize])->usize{
        let mut members:Vec<usize>=Vec::new();
        let mut seen:Vec<usize>=Vec::new();
        for &it in items{let cls=self.find(it);
            if !seen.contains(&cls){seen.push(cls);
                members.extend(self.classes[cls].take().unwrap());}}
        let cls=self.classes.len();
        for &idx in &members{self.class_of_item[idx]=cls;}
        self.classes.push(Some(members));cls}
    pub fn split(&mut self,cls:usize)->Vec<usize>{
        let members=self.classes[cls].take().unwrap_or_default();
        let mut out=Vec::new();
        for idx in members{let c=self.classes.len();
            self.classes.push(Some(vec![idx]));
            self.class_of_item[idx]=c;out.push(c);}
        out}
    pub fn set(&mut self,item:usize,prio:i64){
        let idx=self.index[&item];self.prio[idx]=prio;}
    pub fn increase(&mut self,item:usize,prio:i64){
        let idx=self.index[&item];if prio>self.prio[idx]{self.prio[idx]=prio;}}
    pub fn decrease(&mut self,item:usize,prio:i64){
        let idx=self.index[&item];if prio<self.prio[idx]{self.prio[idx]=prio;}}
    fn top_idx(&self,cls:usize)->usize{
        *self.classes[cls].as_ref().expect("alive class").iter()
            .min_by_key(|&&idx|self.prio[idx]).unwrap()}
    pub fn class_prio(&self,cls:usize)->i64{self.prio[self.top_idx(cls)]}
    pub fn class_top(&self,cls:usize)->usize{self.item_of[self.top_idx(cls)]}
    pub fn class_rep(&self,cls:usize)->usize{self.class_top(cls)}
    pub fn classes(&self)->Vec<usize>{
        (0..self.classes.len()).filter(|&c|self.alive(c)).collect()}
    pub fn items(&self,cls:usize)->Vec<usize>{
        self.classes[cls].as_ref().map_or(Vec::new(),
            |v|v.iter().map(|&i|self.item_of[i]).collect())}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn uf(){let mut u=UnionFind::new();
  for i in 0..5{u.insert(i);}
  assert!(u.join(0,1));assert!(u.join(1,2));assert!(!u.join(0,2));
  assert_eq!(u.size(0),3);assert_eq!(u.find(0),u.find(2));
  assert_eq!(u.class_count(),3);
  let mut e=UnionFindEnum::new();
  let c0=e.insert(10);e.insert(11);e.insert_into(12,c0);
  assert_eq!(e.size(c0),2);let c=e.join(10,11);assert_eq!(e.size(c),3);
  assert_eq!(e.items(c).len(),3);e.erase(12);assert_eq!(e.size(c),2);
  e.split(c);assert_eq!(e.classes().len(),2);
  let mut h=HeapUnionFind::new();
  h.insert(1,5);h.insert(2,3);h.insert(3,9);
  let c=h.join(&[1,2,3]);assert_eq!(h.class_top(c),2);
  assert_eq!(h.class_prio(c),3);h.decrease(3,1);
  assert_eq!(h.class_top(c),3);
  assert_eq!(h.split(c).len(),3);}}
