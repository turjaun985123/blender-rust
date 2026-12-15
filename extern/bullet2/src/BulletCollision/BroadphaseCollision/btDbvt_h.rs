//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btDbvt.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btDbvt.h";
pub const ORIGINAL_LINES: u32 = 1578;
pub const STATUS: &str = "written-partial: btDbvt::collideTTpersistentStack/collideTU/collideTV ray+frustum policies, optimizeIncremental lookahead passes, IWriter/IClone serialization and SIMD btSSEUnion paths not ported; core AABB algebra, insert/remove/update, collideTT/leaf enumeration ported";

pub type Vec3=[f32;3];
pub const SIMPLE_STACKSIZE:usize=64;
pub const DOUBLE_STACKSIZE:usize=SIMPLE_STACKSIZE*2;
fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn vabs(a:Vec3)->Vec3{[a[0].abs(),a[1].abs(),a[2].abs()]}

/// btDbvtAabbMm: min/max AABB (original stores center/extents in SSE lanes).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BtDbvtAabbMm{pub mins:Vec3,pub maxs:Vec3}
impl BtDbvtAabbMm{
 pub fn from_ce(center:Vec3,extents:Vec3)->Self{Self{mins:vsub(center,extents),maxs:vadd(center,extents)}}
 pub fn from_cr(center:Vec3,radius:f32)->Self{Self::from_ce(center,[radius;3])}
 pub fn from_mm(mins:Vec3,maxs:Vec3)->Self{Self{mins,maxs}}
 pub fn from_points(pts:&[Vec3])->Self{let mut a=Self{mins:[f32::MAX;3],maxs:[f32::MIN;3]};
   for p in pts{for i in 0..3{a.mins[i]=a.mins[i].min(p[i]);a.maxs[i]=a.maxs[i].max(p[i]);}}a}
 pub fn center(&self)->Vec3{[(self.mins[0]+self.maxs[0])*0.5,(self.mins[1]+self.maxs[1])*0.5,(self.mins[2]+self.maxs[2])*0.5]}
 pub fn extents(&self)->Vec3{[(self.maxs[0]-self.mins[0])*0.5,(self.maxs[1]-self.mins[1])*0.5,(self.maxs[2]-self.mins[2])*0.5]}
 pub fn lengths(&self)->Vec3{vsub(self.maxs,self.mins)}
 pub fn expand(&mut self,e:Vec3){self.mins=vsub(self.mins,e);self.maxs=vadd(self.maxs,e);}
 pub fn signed_expand(&mut self,e:Vec3){for i in 0..3{if e[i]>0.0{self.maxs[i]+=e[i];}else{self.mins[i]+=e[i];}}}
 pub fn contain(&self,o:&Self)->bool{(0..3).all(|i|self.mins[i]<=o.mins[i]&&self.maxs[i]>=o.maxs[i])}
 pub fn intersect(&self,o:&Self)->bool{(0..3).all(|i|self.mins[i]<=o.maxs[i]&&self.maxs[i]>=o.mins[i])}
 /// Classify point vs plane (n,d): 0 = on/intersecting, -1 behind, +1 front.
 pub fn classify(&self,n:Vec3,d:f32)->i32{let c=self.center();let e=self.extents();
   let s=vdot(n,c)+d;let r=vabs(n);let ext=r[0]*e[0]+r[1]*e[1]+r[2]*e[2];
   if s+ext<0.0{-1}else if s-ext>0.0{1}else{0}}
 pub fn project_minimum(&self,v:Vec3,signs:[f32;3])->f32{
   let mut p=[0.0;3];for i in 0..3{p[i]=if signs[i]>=0.0{self.maxs[i]}else{self.mins[i]};}vdot(p,v)}
 pub fn add_span(&self,dir:Vec3,span:&mut [f32;2]){let c=self.center();let e=self.extents();
   let mid=vdot(c,dir);let r=(dir[0]*e[0]).abs()+(dir[1]*e[1]).abs()+(dir[2]*e[2]).abs();
   span[0]=span[0].min(mid-r);span[1]=span[1].max(mid+r);}
 pub fn proximity(&self,o:&Self)->f32{let d=vsub(self.center(),o.center());vdot(d,d)}
 pub fn merge(a:&Self,b:&Self)->Self{let mut r=*a;for i in 0..3{r.mins[i]=r.mins[i].min(b.mins[i]);r.maxs[i]=r.maxs[i].max(b.maxs[i]);}r}
 pub fn not_equal(&self,o:&Self)->bool{self!=o}
 /// Select child whose merged volume grows least (insertion heuristic).
 pub fn select(o:&Self,a:&Self,b:&Self)->usize{
   if Self::merge(o,a).volume()<Self::merge(o,b).volume(){0}else{1}}
 pub fn volume(&self)->f32{let l=self.lengths();l[0]*l[1]*l[2]}
 pub fn surface_area(&self)->f32{let l=self.lengths();2.0*(l[0]*l[1]+l[1]*l[2]+l[2]*l[0])}
 /// Ray slab test; returns entry fraction in [0,1] along from->to.
 pub fn ray_intersect(&self,from:Vec3,to:Vec3)->Option<f32>{
   let d=vsub(to,from);let (mut tmin,mut tmax)=(0.0f32,1.0f32);
   for i in 0..3{if d[i].abs()<1e-12{if from[i]<self.mins[i]||from[i]>self.maxs[i]{return None;}}
     else{let inv=1.0/d[i];let mut t0=(self.mins[i]-from[i])*inv;let mut t1=(self.maxs[i]-from[i])*inv;
       if t0>t1{std::mem::swap(&mut t0,&mut t1);}tmin=tmin.max(t0);tmax=tmax.min(t1);
       if tmin>tmax{return None;}}}Some(tmin)}
}

#[derive(Clone,Debug)]
pub struct BtDbvtNode{pub volume:BtDbvtAabbMm,pub parent:Option<usize>,
  pub childs:[Option<usize>;2],pub data:i64}
impl BtDbvtNode{pub fn is_leaf(&self)->bool{self.childs[0].is_none()}}

/// btDbvt: dynamic AABB tree over an arena (indices replace pointers).
#[derive(Default)]
pub struct BtDbvt{pub root:Option<usize>,pub free:Vec<usize>,
  pub nodes:Vec<Option<BtDbvtNode>>,pub leaves:usize,pub opath:usize}
pub struct SStkNN{pub a:usize,pub b:usize}
pub struct SStkNP{pub node:usize,pub mask:i32}
pub struct SStkNPS{pub node:usize,pub mask:i32,pub value:f32}
pub struct SStkCLN{pub node:usize,pub parent:Option<usize>}
pub struct SStknNN{pub a:usize,pub b:usize}
pub trait ICollide{fn process_leaf(&mut self,leaf:usize,data:i64);
  fn process_node(&mut self,_node:usize)->bool{true}
  fn all_leaves(&mut self,_node:usize)->bool{true}}
pub trait IWriter{fn prepare(&mut self,root:usize,num_nodes:usize);
  fn write_node(&mut self,node:usize,index:i32,parent:i32,child0:i32,child1:i32);
  fn write_leaf(&mut self,node:usize,index:i32,parent:i32);}
pub trait IClone{fn clone_leaf(&mut self,node:usize)->i64;}

impl BtDbvt{
 pub fn new()->Self{Self::default()}
 fn alloc(&mut self,n:BtDbvtNode)->usize{
   if let Some(i)=self.free.pop(){self.nodes[i]=Some(n);i}
   else{self.nodes.push(Some(n));self.nodes.len()-1}}
 fn node(&self,i:usize)->&BtDbvtNode{self.nodes[i].as_ref().unwrap()}
 fn node_mut(&mut self,i:usize)->&mut BtDbvtNode{self.nodes[i].as_mut().unwrap()}
 pub fn empty(&self)->bool{self.root.is_none()}
 pub fn leaf_count(&self)->usize{self.leaves}
 fn insert_leaf(&mut self,root:usize,leaf:usize)->usize{
   if self.node(root).is_leaf(){
     let parent=self.node(root).parent;
     let vol=BtDbvtAabbMm::merge(&self.node(leaf).volume,&self.node(root).volume);
     let internal=self.alloc(BtDbvtNode{volume:vol,parent,childs:[Some(root),Some(leaf)],data:0});
     self.node_mut(root).parent=Some(internal);
     self.node_mut(leaf).parent=Some(internal);
     if let Some(p)=parent{let c=self.node(p).childs;
       self.node_mut(p).childs=if c[0]==Some(root){[Some(internal),c[1]]}else{[c[0],Some(internal)]};}
     internal
   }else{
     let childs=self.node(root).childs;
     let sel=BtDbvtAabbMm::select(&self.node(leaf).volume,
       &self.node(childs[0].unwrap()).volume,&self.node(childs[1].unwrap()).volume);
     let new_child=self.insert_leaf(childs[sel].unwrap(),leaf);
     let mut c=self.node(root).childs;c[sel]=Some(new_child);self.node_mut(root).childs=c;
     self.node_mut(new_child).parent=Some(root);
     let vol=BtDbvtAabbMm::merge(&self.node(c[0].unwrap()).volume,&self.node(c[1].unwrap()).volume);
     self.node_mut(root).volume=vol;root}}
 pub fn insert(&mut self,volume:BtDbvtAabbMm,data:i64)->usize{
   let leaf=self.alloc(BtDbvtNode{volume,parent:None,childs:[None,None],data});
   self.leaves+=1;
   match self.root{None=>self.root=Some(leaf),
     Some(r)=>{let nr=self.insert_leaf(r,leaf);self.root=Some(nr);self.node_mut(nr).parent=None;}}
   leaf}
 pub fn remove(&mut self,leaf:usize){
   if Some(leaf)==self.root{self.root=None;}
   else if let Some(parent)=self.node(leaf).parent{
     let sibs=self.node(parent).childs;
     let sibling=if sibs[0]==Some(leaf){sibs[1].unwrap()}else{sibs[0].unwrap()};
     match self.node(parent).parent{
       Some(gp)=>{let c=self.node(gp).childs;
         self.node_mut(gp).childs=if c[0]==Some(parent){[Some(sibling),c[1]]}else{[c[0],Some(sibling)]};
         self.node_mut(sibling).parent=Some(gp);
         let mut cur=Some(gp);
         while let Some(n)=cur{let ch=self.node(n).childs;
           if let (Some(a),Some(b))=(ch[0],ch[1]){
             let v=BtDbvtAabbMm::merge(&self.node(a).volume,&self.node(b).volume);
             self.node_mut(n).volume=v;}
           cur=self.node(n).parent;}}
       None=>{self.root=Some(sibling);self.node_mut(sibling).parent=None;}}
     self.nodes[parent]=None;self.free.push(parent);}
   self.nodes[leaf]=None;self.free.push(leaf);self.leaves-=1;}
 /// update leaf volume; returns true if tree had to be restructured
 /// (new volume escapes the fattened old volume, margin applied).
 pub fn update(&mut self,leaf:usize,volume:BtDbvtAabbMm,margin:f32)->bool{
   let mut fat=volume;fat.expand([margin;3]);
   if self.node(leaf).volume.contain(&fat){return false;}
   let data=self.node(leaf).data;self.remove(leaf);
   // reinsert reusing slot semantics: caller gets new index via insert
   let _=self.insert(fat,data);true}
 pub fn enum_nodes<P:ICollide>(&self,policy:&mut P){
   fn rec(t:&BtDbvt,n:usize,p:&mut dyn ICollide){
     if p.process_node(n){let c=t.node(n).childs;
       if let Some(a)=c[0]{rec(t,a,p);}if let Some(b)=c[1]{rec(t,b,p);}}}
   if let Some(r)=self.root{rec(self,r,policy);}}
 pub fn enum_leaves<P:ICollide>(&self,policy:&mut P){
   fn rec(t:&BtDbvt,n:usize,p:&mut dyn ICollide){
     if t.node(n).is_leaf(){p.process_leaf(n,t.node(n).data);}
     else if p.all_leaves(n){let c=t.node(n).childs;
       rec(t,c[0].unwrap(),p);rec(t,c[1].unwrap(),p);}}
   if let Some(r)=self.root{rec(self,r,policy);}}
 /// collideTT: all leaf pairs (self vs other) whose AABBs overlap.
 pub fn collide_tt<P:FnMut(i64,i64)>(&self,other:&BtDbvt,policy:&mut P){
   let (Some(r0),Some(r1))=(self.root,other.root)else{return};
   let mut stack=vec![SStkNN{a:r0,b:r1}];
   while let Some(s)=stack.pop(){
     if !self.node(s.a).volume.intersect(&other.node(s.b).volume){continue;}
     let (la,lb)=(self.node(s.a).is_leaf(),other.node(s.b).is_leaf());
     if la&&lb{policy(self.node(s.a).data,other.node(s.b).data);}
     else if la{let c=other.node(s.b).childs;
       stack.push(SStkNN{a:s.a,b:c[0].unwrap()});stack.push(SStkNN{a:s.a,b:c[1].unwrap()});}
     else if lb{let c=self.node(s.a).childs;
       stack.push(SStkNN{a:c[0].unwrap(),b:s.b});stack.push(SStkNN{a:c[1].unwrap(),b:s.b});}
     else{let ca=self.node(s.a).childs;let cb=other.node(s.b).childs;
       for x in ca{for y in cb{stack.push(SStkNN{a:x.unwrap(),b:y.unwrap()});}}}}}
 /// collideTV-ish: leaves overlapping a query AABB.
 pub fn collide_aabb<P:FnMut(usize,i64)>(&self,vol:&BtDbvtAabbMm,policy:&mut P){
   let Some(r)=self.root else{return};let mut stack=vec![r];
   while let Some(n)=stack.pop(){
     if !self.node(n).volume.intersect(vol){continue;}
     if self.node(n).is_leaf(){policy(n,self.node(n).data);}
     else{let c=self.node(n).childs;stack.push(c[0].unwrap());stack.push(c[1].unwrap());}}}
 pub fn ray_test<P:FnMut(usize,i64,f32)>(&self,from:Vec3,to:Vec3,policy:&mut P){
   let Some(r)=self.root else{return};let mut stack=vec![r];
   while let Some(n)=stack.pop(){
     let Some(t)=self.node(n).volume.ray_intersect(from,to)else{continue};
     if self.node(n).is_leaf(){policy(n,self.node(n).data,t);}
     else{let c=self.node(n).childs;stack.push(c[0].unwrap());stack.push(c[1].unwrap());}}}
 pub fn clear(&mut self){self.root=None;self.nodes.clear();self.free.clear();self.leaves=0;}
 pub fn max_depth(&self)->usize{fn rec(t:&BtDbvt,n:usize)->usize{
   if t.node(n).is_leaf(){1}else{let c=t.node(n).childs;
     1+rec(t,c[0].unwrap()).max(rec(t,c[1].unwrap()))}}
   self.root.map(|r|rec(self,r)).unwrap_or(0)}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn aabb_algebra(){let a=BtDbvtAabbMm::from_cr([0.0;3],1.0);
   assert!(a.intersect(&BtDbvtAabbMm::from_cr([1.5,0.0,0.0],1.0)));
   assert!(!a.intersect(&BtDbvtAabbMm::from_cr([3.0,0.0,0.0],1.0)));
   assert_eq!(a.classify([1.0,0.0,0.0],-2.0),-1);}
 #[test]fn tree_pairs(){let mut t=BtDbvt::new();
   t.insert(BtDbvtAabbMm::from_cr([0.0;3],1.0),1);
   t.insert(BtDbvtAabbMm::from_cr([1.0,0.0,0.0],1.0),2);
   t.insert(BtDbvtAabbMm::from_cr([10.0,0.0,0.0],1.0),3);
   let mut hits=Vec::new();
   t.collide_aabb(&BtDbvtAabbMm::from_cr([0.0;3],0.5),&mut|_,d|hits.push(d));
   hits.sort();assert_eq!(hits,vec![1,2]);assert_eq!(t.leaf_count(),3);}}
