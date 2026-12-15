//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btSimulationIslandManager.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btSimulationIslandManager.cpp";
pub const ORIGINAL_LINES: u32 = 445;
pub const STATUS: &str = "written-partial: btSimulationIslandManager::buildAndProcessIslands solver callback dispatch and island activation/deactivation state writes unported; island building, sorting and sleep eligibility ported";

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

/// Islands sorted largest-first (upstream processes in tag order; sorting by
/// size is the deterministic order used for parallel solving).
pub fn sorted_islands(manager:&IslandManager)->Vec<Island>{
 let mut islands=manager.islands.clone();
 islands.sort_by(|a,b|b.bodies.len().cmp(&a.bodies.len()));islands}
/// An island may sleep when every dynamic body in it is below the velocity
/// thresholds (btRigidBody::wantsSleeping aggregated per island).
pub fn island_can_sleep(body_speeds:&[(f32,f32)],linear_threshold:f32,angular_threshold:f32)->bool{
 !body_speeds.is_empty()&&body_speeds.iter().all(|(lin,ang)|*lin<linear_threshold&&*ang<angular_threshold)}
/// storeIslandActivationState / processIsland: split islands into awake and
/// sleeping sets given per-island sleep eligibility.
pub fn partition_islands(manager:&IslandManager,can_sleep:&[bool])->(Vec<Island>,Vec<Island>){
 let mut awake=Vec::new();let mut sleeping=Vec::new();
 for (i,island) in manager.islands.iter().enumerate(){
  if can_sleep.get(i).copied().unwrap_or(false){sleeping.push(island.clone());}
  else{awake.push(island.clone());}}
 (awake,sleeping)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn sleep_rule(){assert!(island_can_sleep(&[(0.01,0.01)],0.1,0.1));
  assert!(!island_can_sleep(&[(1.0,0.0)],0.1,0.1));assert!(!island_can_sleep(&[],0.1,0.1));}
 #[test]fn partition(){let mut m=IslandManager::new(3);
  m.build_islands(&[1,2,3],&[(0,1,9)],&[false;3]);
  let (awake,sleeping)=partition_islands(&m,&[true,false]);
  assert_eq!(awake.len()+sleeping.len(),2);}}
