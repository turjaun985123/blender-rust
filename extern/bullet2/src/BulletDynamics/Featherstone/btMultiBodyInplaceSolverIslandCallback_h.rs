//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyInplaceSolverIslandCallback.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Google Inc.). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyInplaceSolverIslandCallback.h";
pub const ORIGINAL_LINES: u32 = 247;
pub const STATUS: &str = "written-partial: solver invocation is a callback; island sorting predicates and per-island constraint slicing implemented";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// A constraint tagged with its island (btSortConstraintOnIslandPredicate2 /
/// btSortMultiBodyConstraintOnIslandPredicate order by island id).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct IslandConstraint{pub id:u64,pub island:i32,pub is_multi_body:bool}
pub fn sort_constraints_on_island(constraints:&mut [IslandConstraint]){
 constraints.sort_by_key(|c|c.island);}
/// Slice of sorted constraints belonging to one island: (start, count).
pub fn island_slice(sorted:&[IslandConstraint],island:i32)->(usize,usize){
 let start=sorted.iter().position(|c|c.island==island).unwrap_or(sorted.len());
 let count=sorted.iter().skip(start).take_while(|c|c.island==island).count();
 (start,count)}
/// Per-island analytics (btSolverAnalyticsData subset).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct IslandAnalytics{pub island:i32,pub num_bodies:usize,
 pub num_manifolds:usize,pub num_constraints:usize,pub num_multi_body_constraints:usize}
/// MultiBodyInplaceSolverIslandCallback: for each island, hands the solver
/// exactly that island's bodies, manifolds and constraint slices.
pub struct InplaceSolverIslandCallback{
 pub sorted_constraints:Vec<IslandConstraint>,
 pub sorted_multi_body_constraints:Vec<IslandConstraint>,
 pub analytics:Vec<IslandAnalytics>,pub debug_drawer:bool}
impl Default for InplaceSolverIslandCallback{fn default()->Self{Self::new()}}
impl InplaceSolverIslandCallback{
 pub fn new()->Self{Self{sorted_constraints:Vec::new(),
  sorted_multi_body_constraints:Vec::new(),analytics:Vec::new(),debug_drawer:false}}
 pub fn setup(&mut self,constraints:Vec<IslandConstraint>,
   multi_body_constraints:Vec<IslandConstraint>){
  self.sorted_constraints=constraints;
  self.sorted_multi_body_constraints=multi_body_constraints;
  sort_constraints_on_island(&mut self.sorted_constraints);
  sort_constraints_on_island(&mut self.sorted_multi_body_constraints);
  self.analytics.clear();}
 /// processIsland: resolve slices and invoke the solver callback.
 pub fn process_island(&mut self,island:i32,num_bodies:usize,num_manifolds:usize,
   solve:&mut dyn FnMut(i32,&[IslandConstraint],&[IslandConstraint])){
  let (s1,n1)=island_slice(&self.sorted_constraints,island);
  let (s2,n2)=island_slice(&self.sorted_multi_body_constraints,island);
  let cons:Vec<IslandConstraint>=self.sorted_constraints[s1..s1+n1].to_vec();
  let mb_cons:Vec<IslandConstraint>=self.sorted_multi_body_constraints[s2..s2+n2].to_vec();
  self.analytics.push(IslandAnalytics{island,num_bodies,num_manifolds,
   num_constraints:n1,num_multi_body_constraints:n2});
  solve(island,&cons,&mb_cons);}
 /// processConstraints: solve every island present, in island order.
 pub fn process_constraints(&mut self,
   solve:&mut dyn FnMut(i32,&[IslandConstraint],&[IslandConstraint])){
  let mut islands:Vec<i32>=self.sorted_constraints.iter().map(|c|c.island)
   .chain(self.sorted_multi_body_constraints.iter().map(|c|c.island)).collect();
  islands.sort_unstable();islands.dedup();
  for island in islands{self.process_island(island,0,0,solve);}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn slicing(){let mut cb=InplaceSolverIslandCallback::new();
  cb.setup(vec![IslandConstraint{id:1,island:2,is_multi_body:false},
                IslandConstraint{id:2,island:1,is_multi_body:false},
                IslandConstraint{id:3,island:2,is_multi_body:false}],
           vec![IslandConstraint{id:4,island:2,is_multi_body:true}]);
  let mut seen:Vec<(i32,usize,usize)>=Vec::new();
  cb.process_constraints(&mut|isl,c,mb|seen.push((isl,c.len(),mb.len())));
  assert_eq!(seen,vec![(1,1,0),(2,2,1)]);
  assert_eq!(cb.analytics.len(),2);}}
