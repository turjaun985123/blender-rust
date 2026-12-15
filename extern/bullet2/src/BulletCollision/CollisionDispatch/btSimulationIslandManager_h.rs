//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btSimulationIslandManager.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btSimulationIslandManager.h";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";

/// btSimulationIslandManager::Island: bodies + manifolds of one island.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Island{pub bodies:Vec<u32>,pub manifolds:Vec<usize>}
/// Union-find over body indices, as btSimulationIslandManager uses btUnionFind
/// to group bodies connected by contact manifolds / constraints.
#[derive(Clone,Debug)]
pub struct IslandManager{
 pub parent:Vec<usize>,pub rank:Vec<usize>,
 pub islands:Vec<Island>,
}
impl IslandManager{
 pub fn new(num_bodies:usize)->Self{Self{parent:(0..num_bodies).collect(),rank:vec![0;num_bodies],islands:Vec::new()}}
 pub fn find(&mut self,x:usize)->usize{
   if self.parent[x]!=x{let r=self.find(self.parent[x]);self.parent[x]=r;}self.parent[x]}
 pub fn unite(&mut self,a:usize,b:usize){
   let (ra,rb)=(self.find(a),self.find(b));if ra==rb{return;}
   if self.rank[ra]<self.rank[rb]{self.parent[ra]=rb;}
   else if self.rank[ra]>self.rank[rb]{self.parent[rb]=ra;}
   else{self.parent[rb]=ra;self.rank[ra]+=1;}}
 /// buildIslands: unite manifold pairs (skipping static-static and sleeping
 /// pairs as upstream does via island tags), then collect islands.
 /// `is_static_or_sleeping[i]` bodies do not merge islands through manifolds
 /// unless the other side is awake and dynamic.
 pub fn build_islands(&mut self,body_ids:&[u32],manifolds:&[(usize,usize,usize)],is_static_or_sleeping:&[bool]){
  self.parent=(0..body_ids.len()).collect();self.rank=vec![0;body_ids.len()];
  for &(a,b,_id) in manifolds{
   if is_static_or_sleeping[a]&&is_static_or_sleeping[b]{continue;}
   self.unite(a,b);}
  let mut roots:Vec<usize>=Vec::new();
  for i in 0..body_ids.len(){let r=self.find(i);if !roots.contains(&r){roots.push(r);}}
  let mut islands=Vec::new();
  for &root in &roots{
   let bodies:Vec<u32>=(0..body_ids.len()).filter(|&i|self.find(i)==root).map(|i|body_ids[i]).collect();
   let mans:Vec<usize>=manifolds.iter().filter(|&&(a,_,_)|self.find(a)==root).map(|&(_,_,id)|id).collect();
   islands.push(Island{bodies,manifolds:mans});}
  self.islands=islands;}
 pub fn num_islands(&self)->usize{self.islands.len()}
}

#[cfg(test)]mod tests{use super::*;
 #[test]fn islands_group(){let mut m=IslandManager::new(4);
  m.build_islands(&[10,11,12,13],&[(0,1,100),(2,3,101)],&[false;4]);
  assert_eq!(m.num_islands(),2);}
 #[test]fn static_pair_not_merged(){let mut m=IslandManager::new(2);
  m.build_islands(&[1,2],&[(0,1,7)],&[true,true]);assert_eq!(m.num_islands(),2);}}
