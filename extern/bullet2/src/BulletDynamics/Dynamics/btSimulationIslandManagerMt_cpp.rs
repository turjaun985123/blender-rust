//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btSimulationIslandManagerMt.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btSimulationIslandManagerMt.cpp";
pub const ORIGINAL_LINES: u32 = 696;
pub const STATUS: &str = "written-partial: actual thread-pool execution and solver invocation omitted (callback); union-find island building, manifold/constraint assignment, merging, batching and serial/parallel dispatch order implemented";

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

/// Body record for island building.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct IslandBody{pub id:u64,pub is_static_or_kinematic:bool,pub island:i32,pub active:bool}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct IslandManifold{pub id:u64,pub body_a:u64,pub body_b:u64,pub island:i32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct IslandConstraint{pub id:u64,pub body_a:u64,pub body_b:u64,pub island:i32,pub enabled:bool}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Island{pub bodies:Vec<u64>,pub manifolds:Vec<u64>,pub constraints:Vec<u64>,pub id:i32}
impl Island{pub fn work(&self)->usize{self.manifolds.len()*4+self.constraints.len()*2+self.bodies.len()}}

struct UnionFind{parent:Vec<usize>}
impl UnionFind{
 fn new(n:usize)->Self{Self{parent:(0..n).collect()}}
 fn find(&mut self,mut x:usize)->usize{while self.parent[x]!=x{
   self.parent[x]=self.parent[self.parent[x]];x=self.parent[x];}x}
 fn union(&mut self,a:usize,b:usize){let (ra,rb)=(self.find(a),self.find(b));
  if ra!=rb{self.parent[rb]=ra;}}
}
/// buildAndProcessIslands core: union dynamic bodies linked by manifolds or
/// enabled constraints, assign island ids, collect per-island contents.
/// Static/kinematic bodies never merge islands (they get the other body's
/// island for manifold/constraint tagging, as in the original).
pub fn build_islands(bodies:&mut [IslandBody],manifolds:&mut [IslandManifold],
  constraints:&mut [IslandConstraint],split_islands:bool)->Vec<Island>{
 let index=|id:u64,bodies:&[IslandBody]|bodies.iter().position(|b|b.id==id);
 let mut uf=UnionFind::new(bodies.len());
 if split_islands{
  for m in manifolds.iter(){if let(Some(a),Some(b))=(index(m.body_a,bodies),index(m.body_b,bodies)){
   if !bodies[a].is_static_or_kinematic&&!bodies[b].is_static_or_kinematic{uf.union(a,b);}}}
  for c in constraints.iter(){if !c.enabled{continue;}
   if let(Some(a),Some(b))=(index(c.body_a,bodies),index(c.body_b,bodies)){
    if !bodies[a].is_static_or_kinematic&&!bodies[b].is_static_or_kinematic{uf.union(a,b);}}}}
 // Assign compact island ids in first-seen order over dynamic bodies.
 let mut root_to_island:Vec<(usize,i32)>=Vec::new();let mut next=0i32;
 for i in 0..bodies.len(){
  if bodies[i].is_static_or_kinematic{bodies[i].island=-1;continue;}
  let root=if split_islands{uf.find(i)}else{0};
  let id=match root_to_island.iter().find(|(r,_)|*r==root){Some((_,id))=>*id,
   None=>{root_to_island.push((root,next));next+=1;next-1}};
  bodies[i].island=id;}
 let island_of=|id:u64,bodies:&[IslandBody]|index(id,bodies).map(|i|bodies[i].island).unwrap_or(-1);
 for m in manifolds.iter_mut(){
  let (ia,ib)=(island_of(m.body_a,bodies),island_of(m.body_b,bodies));
  m.island=if ia>=0{ia}else{ib};}
 for c in constraints.iter_mut(){
  let (ia,ib)=(island_of(c.body_a,bodies),island_of(c.body_b,bodies));
  c.island=if ia>=0{ia}else{ib};}
 let mut islands:Vec<Island>=(0..next).map(|id|Island{id,..Default::default()}).collect();
 for b in bodies.iter(){if b.island>=0{islands[b.island as usize].bodies.push(b.id);}}
 for m in manifolds.iter(){if m.island>=0{islands[m.island as usize].manifolds.push(m.id);}}
 for c in constraints.iter(){if c.island>=0&&c.enabled{islands[c.island as usize].constraints.push(c.id);}}
 islands}
/// Merge small islands into batches for dispatch (largest first).
pub fn batch_islands(islands:&[Island],min_batch_work:usize)->Vec<Vec<usize>>{
 let mut order:Vec<usize>=(0..islands.len()).collect();
 order.sort_by_key(|&i|std::cmp::Reverse(islands[i].work()));
 let mut batches=Vec::new();let mut cur=Vec::new();let mut work=0usize;
 for i in order{cur.push(i);work+=islands[i].work();
  if work>=min_batch_work{batches.push(std::mem::take(&mut cur));work=0;}}
 if !cur.is_empty(){batches.push(cur);}batches}
/// Serial dispatch: solve each island through the callback in batch order.
/// Parallel dispatch in the original runs batches on the task scheduler;
/// here the same batching is exposed and executed serially.
pub fn dispatch_islands(islands:&[Island],min_batch_work:usize,
  solve:&mut dyn FnMut(&Island))->usize{
 let mut solved=0;
 for batch in batch_islands(islands,min_batch_work){
  for i in batch{solve(&islands[i]);solved+=1;}}
 solved}
#[cfg(test)] mod tests{use super::*;
 fn body(id:u64,st:bool)->IslandBody{IslandBody{id,is_static_or_kinematic:st,island:-1,active:true}}
 #[test] fn unions_through_manifold_not_static(){
  let mut bodies=vec![body(1,false),body(2,false),body(3,false),body(4,true)];
  let mut mans=vec![IslandManifold{id:10,body_a:1,body_b:2,island:-1},
                    IslandManifold{id:11,body_a:2,body_b:4,island:-1}];
  let mut cons=vec![IslandConstraint{id:20,body_a:3,body_b:4,island:-1,enabled:true}];
  let islands=build_islands(&mut bodies,&mut mans,&mut cons,true);
  assert_eq!(islands.len(),2);
  assert_eq!(bodies[0].island,bodies[1].island);
  assert_ne!(bodies[2].island,bodies[0].island);
  assert_eq!(mans[1].island,bodies[1].island);
  assert_eq!(cons[0].island,bodies[2].island);}
 #[test] fn no_split_single_island(){
  let mut bodies=vec![body(1,false),body(2,false)];
  let islands=build_islands(&mut bodies,&mut[],&mut[],false);
  assert_eq!(islands.len(),1);assert_eq!(islands[0].bodies.len(),2);}}
