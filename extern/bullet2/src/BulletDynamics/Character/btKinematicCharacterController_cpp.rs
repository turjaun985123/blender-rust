//! Rust port of `extern/bullet2/src/BulletDynamics/Character/btKinematicCharacterController.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Character/btKinematicCharacterController.cpp";
pub const ORIGINAL_LINES: u32 = 996;
pub const STATUS: &str = "written-partial: btGhostObject convex-sweep/manifold internals abstracted behind CharacterWorld queries; exact sweep margin and contact-normal averaging not ported";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:Scalar)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
pub fn clamp(v:Scalar,lo:Scalar,hi:Scalar)->Scalar{v.max(lo).min(hi)}

#[derive(Clone,Debug,PartialEq)]
pub struct KinematicCharacterController{
 pub up_axis:i32,pub walk_direction:Vec3,pub velocity_for_time_interval:Vec3,
 pub velocity_time_interval:Scalar,pub vertical_velocity:Scalar,
 pub vertical_offset:Scalar,pub fall_speed:Scalar,pub jump_speed:Scalar,
 pub max_jump_height:Scalar,pub max_slope_radians:Scalar,
 pub max_slope_cosine:Scalar,pub gravity:Scalar,pub turn_angle:Scalar,
 pub step_height:Scalar,pub added_margin:Scalar,pub current_position:Vec3,
 pub target_position:Vec3,pub touching_contact:bool,pub on_ground_flag:bool,
 pub was_on_ground:bool,pub use_ghost_sweep_test:bool,
 pub use_walk_direction:bool,pub interpolate_up:bool,
 pub max_penetration_recovery_iterations:u32,pub collision_object:u64,
 pub jump_axis:Vec3,pub normalized_direction:Vec3}
impl Default for KinematicCharacterController{fn default()->Self{Self::new(0,0.35,1)}}
impl KinematicCharacterController{
 pub fn new(collision_object:u64,step_height:Scalar,up_axis:i32)->Self{Self{
  up_axis,walk_direction:Vec3::ZERO,velocity_for_time_interval:Vec3::ZERO,
  velocity_time_interval:0.0,vertical_velocity:0.0,vertical_offset:0.0,
  fall_speed:55.0,jump_speed:10.0,max_jump_height:0.0,
  max_slope_radians:std::f64::consts::FRAC_PI_4,
  max_slope_cosine:std::f64::consts::FRAC_PI_4.cos(),gravity:29.4,
  turn_angle:0.0,step_height,added_margin:0.02,
  current_position:Vec3::ZERO,target_position:Vec3::ZERO,
  touching_contact:false,on_ground_flag:false,was_on_ground:false,
  use_ghost_sweep_test:true,use_walk_direction:false,interpolate_up:true,
  max_penetration_recovery_iterations:4,collision_object,
  jump_axis:Vec3::ZERO,normalized_direction:Vec3::ZERO}}
 pub fn up(&self)->Vec3{match self.up_axis{0=>Vec3::new(1.0,0.0,0.0),
  2=>Vec3::new(0.0,0.0,1.0),_=>Vec3::new(0.0,1.0,0.0)}}
 pub fn set_up_axis(&mut self,axis:i32){if (0..=2).contains(&axis){self.up_axis=axis;}}
 pub fn set_walk_direction(&mut self,dir:Vec3){self.walk_direction=dir;
  self.use_walk_direction=true;
  self.normalized_direction=dir.normalized();}
 pub fn set_velocity_for_time_interval(&mut self,v:Vec3,t:Scalar){
  self.velocity_for_time_interval=v;self.velocity_time_interval=t.max(0.0);
  self.use_walk_direction=false;}
 pub fn set_fall_speed(&mut self,s:Scalar){self.fall_speed=s.max(0.0);}
 pub fn set_jump_speed(&mut self,s:Scalar){self.jump_speed=s.max(0.0);}
 pub fn set_max_jump_height(&mut self,h:Scalar){self.max_jump_height=h.max(0.0);}
 pub fn set_max_slope(&mut self,radians:Scalar){
  self.max_slope_radians=radians;self.max_slope_cosine=radians.cos();}
 pub fn set_gravity(&mut self,g:Scalar){self.gravity=g;}
 pub fn set_step_height(&mut self,h:Scalar){self.step_height=h.max(0.0);}
 pub fn set_use_ghost_sweep_test(&mut self,u:bool){self.use_ghost_sweep_test=u;}
 pub fn on_ground(&self)->bool{self.on_ground_flag}
 pub fn can_jump(&self)->bool{self.on_ground_flag}
 pub fn warp(&mut self,origin:Vec3){self.current_position=origin;
  self.target_position=origin;self.vertical_velocity=0.0;}
 pub fn reset(&mut self){self.vertical_velocity=0.0;self.vertical_offset=0.0;
  self.touching_contact=false;self.on_ground_flag=false;
  self.was_on_ground=false;}
 /// A contact normal is walkable when within max slope of up.
 pub fn is_walkable(&self,normal:Vec3)->bool{
  normal.normalized().dot(self.up())>=self.max_slope_cosine}}

/// Collision queries the controller needs from the world (the ghost
/// object sweep + manifold recovery in upstream). Implementations
/// return the deepest penetration push-out, and sweep fractions.
pub trait CharacterWorld{
 /// Push-out vector if the capsule at `pos` penetrates, else None.
 fn penetration_push(&self,pos:Vec3)->Option<Vec3>;
 /// Sweep from `from` to `to`; returns (fraction, normal) of first hit.
 fn sweep(&self,from:Vec3,to:Vec3)->Option<(Scalar,Vec3)>;
 /// Ground normal under `pos` within `reach`, if any.
 fn ground_normal(&self,pos:Vec3,reach:Scalar)->Option<Vec3>;}
impl KinematicCharacterController{
 /// recoverFromPenetration: iteratively push out along manifold
 /// normals, bounded by max_penetration_recovery_iterations.
 pub fn recover_from_penetration<W:CharacterWorld>(&mut self,world:&W)->bool{
  let mut recovered=false;
  for _ in 0..self.max_penetration_recovery_iterations{
   match world.penetration_push(self.current_position){
    Some(push) if push.length2()>1e-12=>{
     self.current_position+=push;self.target_position=self.current_position;
     self.touching_contact=true;recovered=true;}
    _=>break;}}
  recovered}
 /// stepUp: raise target by step height (plus vertical velocity move).
 pub fn step_up(&mut self,dt:Scalar){
  let up=self.up();
  self.vertical_offset=self.vertical_velocity*dt;
  if self.vertical_offset>0.0&&self.vertical_offset>self.step_height{
   self.vertical_offset=self.step_height;}
  self.target_position=self.current_position+up*(self.step_height
   +if self.vertical_offset>0.0{self.vertical_offset}else{0.0});}
 /// updateTargetPositionBasedOnCollision: sweep horizontally, slide
 /// along hit normals (projecting out the into-surface component),
 /// a few iterations as upstream.
 pub fn move_horizontally<W:CharacterWorld>(&mut self,world:&W,dt:Scalar){
  let displacement=if self.use_walk_direction{self.walk_direction}
   else if self.velocity_time_interval>0.0{
    let d=self.velocity_for_time_interval*dt.min(self.velocity_time_interval);
    self.velocity_time_interval=(self.velocity_time_interval-dt).max(0.0);d}
   else{Vec3::ZERO};
  let mut remaining=displacement;
  let mut pos=self.target_position;
  for _ in 0..4{
   if remaining.length2()<1e-12{break;}
   match world.sweep(pos,pos+remaining){
    None=>{pos+=remaining;remaining=Vec3::ZERO;}
    Some((fraction,normal))=>{
     let f=clamp(fraction,0.0,1.0);
     pos+=remaining*f;
     let rest=remaining*(1.0-f);
     // slide: remove component into the surface, unless walkable
     // ground (then keep full horizontal motion).
     remaining=if self.is_walkable(normal){rest}
      else{rest-normal.normalized()*rest.dot(normal.normalized())};
     self.touching_contact=true;}}}
  self.target_position=pos;}
 /// stepDownAndStrafe / stepDown: move down by step height plus fall,
 /// landing on walkable ground sets on_ground and zeroes fall speed.
 pub fn step_down<W:CharacterWorld>(&mut self,world:&W,dt:Scalar){
  let up=self.up();
  let down_distance=self.step_height
   +if self.vertical_velocity<0.0{-self.vertical_velocity*dt}else{0.0};
  let target=self.target_position-up*down_distance;
  self.was_on_ground=self.on_ground_flag;
  match world.sweep(self.target_position,target){
   Some((fraction,normal))=>{
    let f=clamp(fraction,0.0,1.0);
    self.current_position=self.target_position-up*(down_distance*f);
    if self.is_walkable(normal){
     self.on_ground_flag=true;
     if self.vertical_velocity<0.0{self.vertical_velocity=0.0;}}
    else{self.on_ground_flag=false;}}
   None=>{self.current_position=target;self.on_ground_flag=false;}}
  // Ground snap: stay glued when walking down gentle slopes.
  if !self.on_ground_flag&&self.was_on_ground&&self.vertical_velocity<=0.0{
   if let Some(n)=world.ground_normal(self.current_position,
     self.step_height+self.added_margin){
    if self.is_walkable(n){self.on_ground_flag=true;
     self.vertical_velocity=0.0;}}}
  self.target_position=self.current_position;}
 /// preStep: apply gravity/jump vertical velocity integration.
 pub fn pre_step(&mut self,dt:Scalar){
  if self.on_ground_flag&&self.vertical_velocity<0.0{
   self.vertical_velocity=0.0;}
  self.vertical_velocity-=self.gravity*dt;
  if self.vertical_velocity<-self.fall_speed{
   self.vertical_velocity=-self.fall_speed;}
  if self.max_jump_height>0.0&&self.vertical_velocity>0.0{
   // cap rise so jump apex respects max height: v^2 <= 2 g h remaining
   let vmax=(2.0*self.gravity*self.max_jump_height).sqrt();
   if self.vertical_velocity>vmax{self.vertical_velocity=vmax;}}}
 pub fn jump(&mut self){self.jump_with(Vec3::ZERO);}
 pub fn jump_with(&mut self,dir:Vec3){
  if !self.can_jump(){return;}
  self.vertical_velocity=self.jump_speed;
  self.jump_axis=dir;
  if dir.length2()>1e-12{
   self.set_velocity_for_time_interval(
    dir.normalized()*self.jump_speed,0.0);}
  self.on_ground_flag=false;}
 /// playerStep: recover, step up, strafe, step down (upstream order).
 pub fn player_step<W:CharacterWorld>(&mut self,world:&W,dt:Scalar){
  self.recover_from_penetration(world);
  self.step_up(dt);
  self.move_horizontally(world,dt);
  self.step_down(world,dt);
  self.recover_from_penetration(world);}
 /// updateAction entry point.
 pub fn update_action<W:CharacterWorld>(&mut self,world:&W,dt:Scalar){
  if dt<=0.0{return;}
  self.pre_step(dt);
  self.player_step(world,dt);}
 pub fn debug_draw(&self)->Vec<(Vec3,Vec3)>{
  vec![(self.current_position,self.current_position+self.up())]}}
#[cfg(test)]mod tests{use super::*;
 struct FlatGround;
 impl CharacterWorld for FlatGround{
  fn penetration_push(&self,pos:Vec3)->Option<Vec3>{
   if pos.y<0.0{Some(Vec3::new(0.0,-pos.y,0.0))}else{None}}
  fn sweep(&self,from:Vec3,to:Vec3)->Option<(Scalar,Vec3)>{
   if from.y>=0.0&&to.y<0.0{Some((from.y/(from.y-to.y),Vec3::new(0.0,1.0,0.0)))}
   else{None}}
  fn ground_normal(&self,pos:Vec3,reach:Scalar)->Option<Vec3>{
   if pos.y<=reach{Some(Vec3::new(0.0,1.0,0.0))}else{None}}}
 #[test]fn falls_and_lands(){let mut c=KinematicCharacterController::default();
  c.warp(Vec3::new(0.0,2.0,0.0));
  for _ in 0..240{c.update_action(&FlatGround,1.0/60.0);}
  assert!(c.on_ground());assert!(c.current_position.y.abs()<0.4,
   "{}",c.current_position.y);}
 #[test]fn jump_only_from_ground(){let mut c=KinematicCharacterController::default();
  c.jump();assert_eq!(c.vertical_velocity,0.0);
  c.on_ground_flag=true;c.jump();assert!(c.vertical_velocity>0.0);}
 #[test]fn walks_on_flat(){let mut c=KinematicCharacterController::default();
  c.warp(Vec3::new(0.0,0.0,0.0));c.on_ground_flag=true;
  c.set_walk_direction(Vec3::new(0.1,0.0,0.0));
  for _ in 0..10{c.update_action(&FlatGround,1.0/60.0);}
  assert!(c.current_position.x>0.5,"{}",c.current_position.x);}}
