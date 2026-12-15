//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBody.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans and contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBody.h";
pub const ORIGINAL_LINES: u32 = 888;
pub const STATUS: &str = "written-partial: btSerializer chunk layout, aligned allocator and collider class bodies omitted; joint/link/base types, setup_* constructors, accessors, frame transforms, force clearing and float/double data export implemented";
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

/// Joint kinds of a Featherstone articulated body (btMultiBodyLink::eJointType).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum JointType{Revolute,Prismatic,Spherical,Planar,Fixed}
impl JointType{
 pub fn dof_count(self)->usize{match self{Self::Revolute|Self::Prismatic=>1,
  Self::Spherical=>3,Self::Planar=>3,Self::Fixed=>0}}
 pub fn pos_var_count(self)->usize{match self{Self::Spherical=>4,_=>self.dof_count()}}
}
#[derive(Clone,Debug)]
pub struct MultiBodyLink{
 pub parent:Option<usize>,pub joint_type:JointType,
 pub mass:Scalar,pub inertia:Vec3,
 pub joint_axis:Vec3,pub parent_com_to_this_pivot:Vec3,pub this_pivot_to_this_com:Vec3,
 pub parent_rot_to_this:Quat,pub joint_pos:Vec<Scalar>,pub joint_vel:Vec<Scalar>,
 pub joint_lower:Vec<Scalar>,pub joint_upper:Vec<Scalar>,
 pub joint_damping:Scalar,pub joint_friction:Scalar,pub joint_motor_force:Scalar,
 pub link_force:Vec3,pub link_torque:Vec3,pub collider_id:Option<u64>,
 pub world_pos:Vec3,pub world_rot:Quat,pub velocity:Vec3,pub omega:Vec3,
 pub name:String,
}
impl MultiBodyLink{
 pub fn new(parent:Option<usize>,joint_type:JointType,mass:Scalar,inertia:Vec3)->Self{
  let n=joint_type.dof_count();let p=joint_type.pos_var_count();
  Self{parent,joint_type,mass,inertia,joint_axis:Vec3::axis(2),
   parent_com_to_this_pivot:Vec3::ZERO,this_pivot_to_this_com:Vec3::ZERO,
   parent_rot_to_this:Quat::default(),joint_pos:vec![0.0;p],joint_vel:vec![0.0;n],
   joint_lower:vec![f64::NEG_INFINITY;n],joint_upper:vec![f64::INFINITY;n],
   joint_damping:0.0,joint_friction:0.0,joint_motor_force:0.0,
   link_force:Vec3::ZERO,link_torque:Vec3::ZERO,collider_id:None,
   world_pos:Vec3::ZERO,world_rot:Quat::default(),velocity:Vec3::ZERO,omega:Vec3::ZERO,
   name:String::new()}}
 pub fn inv_mass(&self)->Scalar{if self.mass>0.0{1.0/self.mass}else{0.0}}
 pub fn clamp_joint_pos(&mut self){for i in 0..self.joint_vel.len(){
   if i<self.joint_pos.len(){self.joint_pos[i]=self.joint_pos[i]
     .clamp(self.joint_lower[i],self.joint_upper[i]);}}}
}
#[derive(Clone,Debug)]
pub struct LinkCollider{pub link:Option<usize>,pub multi_body_id:u64,pub friction:Scalar,
 pub restitution:Scalar,pub collision_group:i32,pub collision_mask:i32}
/// Serialized float/double link payloads (btMultiBodyLinkFloatData etc.).
#[derive(Clone,Debug,Default)]
pub struct LinkFloatData{pub joint_type:i32,pub mass:f32,pub inertia:[f32;3],
 pub parent:i32,pub joint_pos:[f32;4],pub joint_vel:[f32;3]}
#[derive(Clone,Debug,Default)]
pub struct LinkDoubleData{pub joint_type:i32,pub mass:f64,pub inertia:[f64;3],
 pub parent:i32,pub joint_pos:[f64;4],pub joint_vel:[f64;3]}
#[derive(Clone,Debug,Default)]
pub struct MultiBodyFloatData{pub base_mass:f32,pub base_inertia:[f32;3],pub links:Vec<LinkFloatData>}
#[derive(Clone,Debug,Default)]
pub struct MultiBodyDoubleData{pub base_mass:f64,pub base_inertia:[f64;3],pub links:Vec<LinkDoubleData>}

#[derive(Clone,Debug)]
pub struct MultiBody{
 pub links:Vec<MultiBodyLink>,pub base_mass:Scalar,pub base_inertia:Vec3,
 pub base_pos:Vec3,pub world_to_base_rot:Quat,pub base_vel:Vec3,pub base_omega:Vec3,
 pub base_force:Vec3,pub base_torque:Vec3,pub gravity:Vec3,
 pub linear_damping:Scalar,pub angular_damping:Scalar,
 pub can_sleep:bool,pub use_self_collision:bool,pub fixed_base:bool,
 pub base_collider:Option<LinkCollider>,pub user_id:u64,
}
impl MultiBody{
 pub fn new(base_mass:Scalar,base_inertia:Vec3,fixed_base:bool)->Self{Self{
  links:Vec::new(),base_mass,base_inertia,base_pos:Vec3::ZERO,
  world_to_base_rot:Quat::default(),base_vel:Vec3::ZERO,base_omega:Vec3::ZERO,
  base_force:Vec3::ZERO,base_torque:Vec3::ZERO,gravity:Vec3::new(0.0,-9.81,0.0),
  linear_damping:0.0,angular_damping:0.0,can_sleep:true,use_self_collision:false,
  fixed_base,base_collider:None,user_id:0}}
 fn push(&mut self,link:MultiBodyLink)->usize{self.links.push(link);self.links.len()-1}
 pub fn setup_fixed(&mut self,parent:Option<usize>,mass:Scalar,inertia:Vec3,
   parent_com_to_pivot:Vec3,this_pivot_to_com:Vec3,rot:Quat)->usize{
  let mut l=MultiBodyLink::new(parent,JointType::Fixed,mass,inertia);
  l.parent_com_to_this_pivot=parent_com_to_pivot;l.this_pivot_to_this_com=this_pivot_to_com;
  l.parent_rot_to_this=rot;self.push(l)}
 pub fn setup_revolute(&mut self,parent:Option<usize>,mass:Scalar,inertia:Vec3,
   axis:Vec3,parent_com_to_pivot:Vec3,this_pivot_to_com:Vec3,rot:Quat)->usize{
  let mut l=MultiBodyLink::new(parent,JointType::Revolute,mass,inertia);
  l.joint_axis=axis.normalized();l.parent_com_to_this_pivot=parent_com_to_pivot;
  l.this_pivot_to_this_com=this_pivot_to_com;l.parent_rot_to_this=rot;self.push(l)}
 pub fn setup_prismatic(&mut self,parent:Option<usize>,mass:Scalar,inertia:Vec3,
   axis:Vec3,parent_com_to_pivot:Vec3,this_pivot_to_com:Vec3,rot:Quat)->usize{
  let mut l=MultiBodyLink::new(parent,JointType::Prismatic,mass,inertia);
  l.joint_axis=axis.normalized();l.parent_com_to_this_pivot=parent_com_to_pivot;
  l.this_pivot_to_this_com=this_pivot_to_com;l.parent_rot_to_this=rot;self.push(l)}
 pub fn setup_spherical(&mut self,parent:Option<usize>,mass:Scalar,inertia:Vec3,
   parent_com_to_pivot:Vec3,this_pivot_to_com:Vec3,rot:Quat)->usize{
  let mut l=MultiBodyLink::new(parent,JointType::Spherical,mass,inertia);
  l.parent_com_to_this_pivot=parent_com_to_pivot;l.this_pivot_to_this_com=this_pivot_to_com;
  l.parent_rot_to_this=rot;l.joint_pos=vec![0.0,0.0,0.0,1.0];self.push(l)}
 pub fn setup_planar(&mut self,parent:Option<usize>,mass:Scalar,inertia:Vec3,
   axis:Vec3,parent_com_to_pivot:Vec3,this_pivot_to_com:Vec3,rot:Quat)->usize{
  let mut l=MultiBodyLink::new(parent,JointType::Planar,mass,inertia);
  l.joint_axis=axis.normalized();l.parent_com_to_this_pivot=parent_com_to_pivot;
  l.this_pivot_to_this_com=this_pivot_to_com;l.parent_rot_to_this=rot;self.push(l)}
 pub fn num_links(&self)->usize{self.links.len()}
 pub fn num_dofs(&self)->usize{self.links.iter().map(|l|l.joint_type.dof_count()).sum()}
 pub fn num_pos_vars(&self)->usize{self.links.iter().map(|l|l.joint_type.pos_var_count()).sum()}
 pub fn total_mass(&self)->Scalar{self.base_mass+self.links.iter().map(|l|l.mass).sum::<Scalar>()}
 pub fn parent_of(&self,i:usize)->Option<usize>{self.links.get(i).and_then(|l|l.parent)}
 pub fn children_of(&self,parent:Option<usize>)->Vec<usize>{
  self.links.iter().enumerate().filter(|(_,l)|l.parent==parent).map(|(i,_)|i).collect()}
 pub fn set_base_mass(&mut self,m:Scalar){self.base_mass=m.max(0.0);}
 pub fn set_base_inertia(&mut self,i:Vec3){self.base_inertia=i;}
 pub fn set_link_mass(&mut self,i:usize,m:Scalar){if let Some(l)=self.links.get_mut(i){l.mass=m.max(0.0);}}
 pub fn set_base_pos(&mut self,p:Vec3){self.base_pos=p;}
 pub fn set_base_vel(&mut self,v:Vec3){self.base_vel=v;}
 pub fn set_base_omega(&mut self,w:Vec3){self.base_omega=w;}
 pub fn set_world_to_base_rot(&mut self,q:Quat){self.world_to_base_rot=q.normalized();}
 pub fn base_world_rot(&self)->Quat{self.world_to_base_rot.conjugate()}
 pub fn get_joint_pos(&self,i:usize)->Scalar{self.links.get(i)
   .and_then(|l|l.joint_pos.first().copied()).unwrap_or(0.0)}
 pub fn get_joint_vel(&self,i:usize)->Scalar{self.links.get(i)
   .and_then(|l|l.joint_vel.first().copied()).unwrap_or(0.0)}
 pub fn set_joint_pos(&mut self,i:usize,v:Scalar){if let Some(l)=self.links.get_mut(i){
   if !l.joint_pos.is_empty(){l.joint_pos[0]=v;l.clamp_joint_pos();}}}
 pub fn set_joint_vel(&mut self,i:usize,v:Scalar){if let Some(l)=self.links.get_mut(i){
   if !l.joint_vel.is_empty(){l.joint_vel[0]=v;}}}
 pub fn set_joint_pos_multi_dof(&mut self,i:usize,vals:&[Scalar]){
  if let Some(l)=self.links.get_mut(i){for (d,&v) in l.joint_pos.iter_mut().zip(vals){*d=v;}
   l.clamp_joint_pos();}}
 pub fn set_joint_vel_multi_dof(&mut self,i:usize,vals:&[Scalar]){
  if let Some(l)=self.links.get_mut(i){for (d,&v) in l.joint_vel.iter_mut().zip(vals){*d=v;}}}
 pub fn set_joint_limits(&mut self,i:usize,lower:Scalar,upper:Scalar){
  if let Some(l)=self.links.get_mut(i){for v in &mut l.joint_lower{*v=lower;}
   for v in &mut l.joint_upper{*v=upper;}l.clamp_joint_pos();}}
 pub fn local_pos_to_world(&self,link:Option<usize>,p:Vec3)->Vec3{match link{
  None=>self.base_pos+self.base_world_rot().rotate(p),
  Some(i)=>{let l=&self.links[i];l.world_pos+l.world_rot.rotate(p)}}}
 pub fn local_dir_to_world(&self,link:Option<usize>,d:Vec3)->Vec3{match link{
  None=>self.base_world_rot().rotate(d),Some(i)=>self.links[i].world_rot.rotate(d)}}
 pub fn world_pos_to_local(&self,link:Option<usize>,p:Vec3)->Vec3{match link{
  None=>self.world_to_base_rot.rotate(p-self.base_pos),
  Some(i)=>{let l=&self.links[i];l.world_rot.conjugate().rotate(p-l.world_pos)}}}
 pub fn world_dir_to_local(&self,link:Option<usize>,d:Vec3)->Vec3{match link{
  None=>self.world_to_base_rot.rotate(d),
  Some(i)=>self.links[i].world_rot.conjugate().rotate(d)}}
 pub fn clear_forces_and_torques(&mut self){self.base_force=Vec3::ZERO;
  self.base_torque=Vec3::ZERO;for l in &mut self.links{l.link_force=Vec3::ZERO;l.link_torque=Vec3::ZERO;}}
 pub fn clear_velocities(&mut self){self.base_vel=Vec3::ZERO;self.base_omega=Vec3::ZERO;
  for l in &mut self.links{for v in &mut l.joint_vel{*v=0.0;}l.velocity=Vec3::ZERO;l.omega=Vec3::ZERO;}}
 pub fn add_base_force(&mut self,f:Vec3){self.base_force+=f;}
 pub fn add_base_torque(&mut self,t:Vec3){self.base_torque+=t;}
 pub fn add_link_force(&mut self,i:usize,f:Vec3){if let Some(l)=self.links.get_mut(i){l.link_force+=f;}}
 pub fn add_link_torque(&mut self,i:usize,t:Vec3){if let Some(l)=self.links.get_mut(i){l.link_torque+=t;}}
 pub fn add_gravity(&mut self){self.base_force+=self.gravity*self.base_mass;
  for l in &mut self.links{l.link_force+=self.gravity*l.mass;}}
 pub fn center_of_mass(&self)->Vec3{let mut m=self.base_mass;let mut c=self.base_pos*self.base_mass;
  for l in &self.links{c+=l.world_pos*l.mass;m+=l.mass;}
  if m>0.0{c*(1.0/m)}else{Vec3::ZERO}}
 pub fn kinetic_energy(&self)->Scalar{let mut e=0.5*self.base_mass*self.base_vel.length2()
   +0.5*self.base_omega.component_mul(self.base_inertia).dot(self.base_omega);
  for l in &self.links{e+=0.5*l.mass*l.velocity.length2()
   +0.5*l.omega.component_mul(l.inertia).dot(l.omega);}e}
 pub fn to_float_data(&self)->MultiBodyFloatData{MultiBodyFloatData{
  base_mass:self.base_mass as f32,
  base_inertia:[self.base_inertia.x as f32,self.base_inertia.y as f32,self.base_inertia.z as f32],
  links:self.links.iter().map(|l|{let mut d=LinkFloatData::default();
   d.mass=l.mass as f32;d.parent=l.parent.map(|p|p as i32).unwrap_or(-1);
   d.inertia=[l.inertia.x as f32,l.inertia.y as f32,l.inertia.z as f32];
   for (i,&v) in l.joint_pos.iter().take(4).enumerate(){d.joint_pos[i]=v as f32;}
   for (i,&v) in l.joint_vel.iter().take(3).enumerate(){d.joint_vel[i]=v as f32;}d}).collect()}}
 pub fn to_double_data(&self)->MultiBodyDoubleData{MultiBodyDoubleData{
  base_mass:self.base_mass,base_inertia:[self.base_inertia.x,self.base_inertia.y,self.base_inertia.z],
  links:self.links.iter().map(|l|{let mut d=LinkDoubleData::default();
   d.mass=l.mass;d.parent=l.parent.map(|p|p as i32).unwrap_or(-1);
   d.inertia=[l.inertia.x,l.inertia.y,l.inertia.z];
   for (i,&v) in l.joint_pos.iter().take(4).enumerate(){d.joint_pos[i]=v;}
   for (i,&v) in l.joint_vel.iter().take(3).enumerate(){d.joint_vel[i]=v;}d}).collect()}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn dof_counts(){let mut mb=MultiBody::new(1.0,Vec3::new(1.0,1.0,1.0),false);
  mb.setup_revolute(None,1.0,Vec3::axis(0),Vec3::axis(2),Vec3::ZERO,Vec3::ZERO,Quat::default());
  mb.setup_spherical(Some(0),1.0,Vec3::axis(0),Vec3::ZERO,Vec3::ZERO,Quat::default());
  assert_eq!(mb.num_dofs(),4);assert_eq!(mb.num_pos_vars(),5);assert_eq!(mb.total_mass(),3.0);}
 #[test]fn limits_clamp(){let mut mb=MultiBody::new(1.0,Vec3::axis(0),true);
  mb.setup_revolute(None,1.0,Vec3::axis(0),Vec3::axis(2),Vec3::ZERO,Vec3::ZERO,Quat::default());
  mb.set_joint_limits(0,-0.5,0.5);mb.set_joint_pos(0,2.0);assert_eq!(mb.get_joint_pos(0),0.5);}
}
