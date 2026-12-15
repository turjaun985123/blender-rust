//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btSimulationIslandManagerMt.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btSimulationIslandManagerMt.h";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: thread-pool dispatch types reduced to parameters; Island/SolverParams and manager interface implemented";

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

/// One simulation island (btSimulationIslandManagerMt::Island).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Island{pub bodies:Vec<u64>,pub manifolds:Vec<u64>,pub constraints:Vec<u64>,
 pub id:i32,pub batch_size:usize}
impl Island{
 pub fn new(id:i32)->Self{Self{bodies:Vec::new(),manifolds:Vec::new(),
  constraints:Vec::new(),id,batch_size:0}}
 pub fn append(&mut self,other:Island){self.bodies.extend(other.bodies);
  self.manifolds.extend(other.manifolds);self.constraints.extend(other.constraints);
  self.batch_size=self.bodies.len()+self.manifolds.len()+self.constraints.len();}
 pub fn is_empty(&self)->bool{self.bodies.is_empty()&&self.manifolds.is_empty()&&self.constraints.is_empty()}
 pub fn work_estimate(&self)->usize{self.manifolds.len()*4+self.constraints.len()*2+self.bodies.len()}
}
/// SolverParams passed to island solving.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverParams{pub iterations:u32,pub split_impulse:bool,pub erp:Scalar,
 pub global_cfm:Scalar,pub warmstarting_factor:Scalar,pub num_tasks:i32}
impl Default for SolverParams{fn default()->Self{Self{iterations:10,split_impulse:false,
 erp:0.2,global_cfm:0.0,warmstarting_factor:0.85,num_tasks:0}}}
/// Multithreaded island manager interface/state.
pub struct SimulationIslandManagerMt{
 pub islands:Vec<Island>,pub split_islands:bool,pub num_tasks:i32,
 pub minimum_solver_batch_size:usize,pub solver_params:SolverParams}
impl Default for SimulationIslandManagerMt{fn default()->Self{Self::new()}}
impl SimulationIslandManagerMt{
 pub fn new()->Self{Self{islands:Vec::new(),split_islands:true,num_tasks:0,
  minimum_solver_batch_size:128,solver_params:SolverParams::default()}}
 pub fn set_split_islands(&mut self,v:bool){self.split_islands=v;}
 pub fn set_num_tasks(&mut self,n:i32){self.num_tasks=n.max(0);}
 /// Batch islands for parallel dispatch: greedy packing so each batch reaches
 /// at least minimum_solver_batch_size work units (IslandBatchSizeSortPredicate
 /// orders largest first).
 pub fn make_batches(&self)->Vec<Vec<usize>>{
  let mut order:Vec<usize>=(0..self.islands.len()).collect();
  order.sort_by_key(|&i|std::cmp::Reverse(self.islands[i].work_estimate()));
  let mut batches:Vec<Vec<usize>>=Vec::new();let mut cur:Vec<usize>=Vec::new();
  let mut cur_work=0usize;
  for i in order{cur.push(i);cur_work+=self.islands[i].work_estimate();
   if cur_work>=self.minimum_solver_batch_size{batches.push(std::mem::take(&mut cur));cur_work=0;}}
  if !cur.is_empty(){batches.push(cur);}
  batches}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn batches_pack(){let mut m=SimulationIslandManagerMt::new();
  m.minimum_solver_batch_size=10;
  for i in 0..3{let mut isl=Island::new(i);isl.bodies=(0..6).collect();m.islands.push(isl);}
  let b=m.make_batches();assert_eq!(b.iter().map(|x|x.len()).sum::<usize>(),3);
  assert!(b.len()<=2);}
 #[test] fn append_merges(){let mut a=Island::new(0);a.bodies.push(1);
  let mut b=Island::new(1);b.manifolds.push(9);a.append(b);
  assert_eq!(a.bodies.len(),1);assert_eq!(a.manifolds.len(),1);}}
