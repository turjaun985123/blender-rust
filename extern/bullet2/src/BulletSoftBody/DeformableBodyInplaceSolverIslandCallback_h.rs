//! Rust port of `extern/bullet2/src/BulletSoftBody/DeformableBodyInplaceSolverIslandCallback.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/DeformableBodyInplaceSolverIslandCallback.h";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";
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
 pub fn component_mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}
 pub fn axis(i:usize)->Self{match i%3{0=>Self::new(1.0,0.0,0.0),1=>Self::new(0.0,1.0,0.0),_=>Self::new(0.0,0.0,1.0)}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Default for Quat{fn default()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}}
impl Quat{
 pub fn axis_angle(axis:Vec3,angle:Scalar)->Self{let a=axis.normalized();let s=(angle*0.5).sin();
  Self{x:a.x*s,y:a.y*s,z:a.z*s,w:(angle*0.5).cos()}}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();
  if l>1e-12{Self{x:self.x/l,y:self.y/l,z:self.z/l,w:self.w/l}}else{Self::default()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn mul(self,o:Self)->Self{Self{
  x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}.normalized()}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);
  v+q.cross(v)* (2.0*self.w)+q.cross(q.cross(v))*2.0}
}

/// Constraint record processed per island.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct IslandConstraint{pub body_a:usize,pub body_b:usize,
 pub impulse:Scalar,pub is_deformable:bool}
/// DeformableBodyInplaceSolverIslandCallback: groups constraints into
/// islands (union-find over bodies) and processes each island in place,
/// deformable constraints after rigid ones within an island.
#[derive(Clone,Debug,Default)]
pub struct DeformableBodyInplaceSolverIslandCallback{
 pub processed_islands:usize,pub processed_constraints:usize,
 pub deformable_first:bool}
impl DeformableBodyInplaceSolverIslandCallback{
 pub fn new()->Self{Self::default()}
 pub fn find_islands(&self,num_bodies:usize,constraints:&[IslandConstraint])
   ->Vec<Vec<usize>>{
  let mut parent:Vec<usize>=(0..num_bodies).collect();
  fn find(parent:&mut [usize],mut x:usize)->usize{
   while parent[x]!=x{parent[x]=parent[parent[x]];x=parent[x];}x}
  for c in constraints{if c.body_a<num_bodies&&c.body_b<num_bodies{
   let (ra,rb)=(find(&mut parent,c.body_a),find(&mut parent,c.body_b));
   if ra!=rb{parent[ra]=rb;}}}
  let mut islands:Vec<Vec<usize>>=Vec::new();
  let mut roots:Vec<usize>=Vec::new();
  for i in 0..num_bodies{let r=find(&mut parent,i);
   if let Some(pos)=roots.iter().position(|&x|x==r){islands[pos].push(i);}
   else{roots.push(r);islands.push(vec![i]);}}
  islands}
 /// processConstraints: invoke `solve` once per island with that island's
 /// constraint indices, ordered deformable/rigid per configuration.
 pub fn process_constraints<F:FnMut(&[usize],&[usize])>(
   &mut self,num_bodies:usize,constraints:&[IslandConstraint],mut solve:F){
  let islands=self.find_islands(num_bodies,constraints);
  for island in &islands{
   let mut idx:Vec<usize>=constraints.iter().enumerate()
    .filter(|(_,c)|island.contains(&c.body_a)).map(|(i,_)|i).collect();
   if idx.is_empty(){continue;}
   idx.sort_by_key(|&i|{
    let d=constraints[i].is_deformable;
    if self.deformable_first{!d}else{d}});
   self.processed_islands+=1;self.processed_constraints+=idx.len();
   solve(island,&idx);}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn islands_grouped(){let mut cb=DeformableBodyInplaceSolverIslandCallback::new();
  let cons=vec![IslandConstraint{body_a:0,body_b:1,impulse:0.0,is_deformable:false},
   IslandConstraint{body_a:2,body_b:3,impulse:0.0,is_deformable:true}];
  let mut seen=0;cb.process_constraints(4,&cons,|_,idx|{seen+=idx.len();});
  assert_eq!(seen,2);assert_eq!(cb.processed_islands,2);}
}
