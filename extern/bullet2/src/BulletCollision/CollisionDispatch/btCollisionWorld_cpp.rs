//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionWorld.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionWorld.cpp";
pub const ORIGINAL_LINES: u32 = 1627;
pub const STATUS: &str = "written-partial: BridgeTriangleRaycast/Convexcast callbacks, btCompoundLeafCallback, LocalInfoAdder, debug-draw object rendering and serializeCollisionObjects chunk writing not ported; object registry, AABB update, overlapping pairs, ray/convex/contact queries ported over sphere/box proxies";

pub type Vec3=[f32;3];
fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
#[derive(Clone,Copy,Debug)]
pub enum WorldShape{Sphere{radius:f32},Box{half:Vec3}}
impl WorldShape{
 pub fn aabb(&self,center:Vec3)->(Vec3,Vec3){match self{
   WorldShape::Sphere{radius}=>
     (vsub(center,[*radius;3]),vadd(center,[*radius;3])),
   WorldShape::Box{half}=>(vsub(center,*half),vadd(center,*half))}}
 pub fn bounding_radius(&self)->f32{match self{
   WorldShape::Sphere{radius}=>*radius,
   WorldShape::Box{half}=>vlen(*half)}}
}
#[derive(Clone,Debug)]
pub struct WorldObject{pub id:i64,pub shape:WorldShape,pub center:Vec3,
  pub aabb_min:Vec3,pub aabb_max:Vec3,
  pub collision_filter_group:i32,pub collision_filter_mask:i32,
  pub is_static:bool,pub active:bool}
#[derive(Clone,Copy,Debug)]
pub struct RayHit{pub object:i64,pub hit_fraction:f32,
  pub hit_point:Vec3,pub hit_normal:Vec3}
#[derive(Clone,Copy,Debug)]
pub struct ContactPoint{pub object_a:i64,pub object_b:i64,
  pub point:Vec3,pub normal:Vec3,pub depth:f32}
pub trait RayResultCallback{fn add_single_result(&mut self,hit:RayHit)->f32;}
pub struct ClosestRayResultCallback{pub closest_hit_fraction:f32,
  pub collision_object:Option<i64>,pub hit_point:Vec3,pub hit_normal:Vec3}
impl ClosestRayResultCallback{
 pub fn new()->Self{Self{closest_hit_fraction:1.0,collision_object:None,
   hit_point:[0.0;3],hit_normal:[0.0;3]}}
 pub fn has_hit(&self)->bool{self.collision_object.is_some()}}
impl Default for ClosestRayResultCallback{fn default()->Self{Self::new()}}
impl RayResultCallback for ClosestRayResultCallback{
 fn add_single_result(&mut self,hit:RayHit)->f32{
   if hit.hit_fraction<self.closest_hit_fraction{
     self.closest_hit_fraction=hit.hit_fraction;
     self.collision_object=Some(hit.object);
     self.hit_point=hit.hit_point;self.hit_normal=hit.hit_normal;}
   self.closest_hit_fraction}}
pub struct AllHitsRayResultCallback{pub hits:Vec<RayHit>}
impl RayResultCallback for AllHitsRayResultCallback{
 fn add_single_result(&mut self,hit:RayHit)->f32{self.hits.push(hit);1.0}}
pub trait ContactResultCallback{fn add_single_result(&mut self,c:ContactPoint);}
pub struct BtSingleContactCallback{pub contacts:Vec<ContactPoint>}
impl ContactResultCallback for BtSingleContactCallback{
 fn add_single_result(&mut self,c:ContactPoint){self.contacts.push(c);}}
/// btCollisionWorld implementation over an object registry with a
/// simple broadphase pair list (original delegates to btBroadphaseInterface).
#[derive(Default)]
pub struct BtCollisionWorld{
  pub objects:Vec<WorldObject>,
  pub overlapping_pairs:Vec<(usize,usize)>,
  pub force_update_all_aabbs:bool,
  pub dispatch_info_time_step:f32}
impl BtCollisionWorld{
 pub fn new()->Self{Self::default()}
 pub fn num_collision_objects(&self)->usize{self.objects.len()}
 pub fn add_collision_object(&mut self,id:i64,shape:WorldShape,center:Vec3,
     group:i32,mask:i32,is_static:bool){
   let (aabb_min,aabb_max)=shape.aabb(center);
   self.objects.push(WorldObject{id,shape,center,aabb_min,aabb_max,
     collision_filter_group:group,collision_filter_mask:mask,
     is_static,active:true});
   self.compute_overlapping_pairs();}
 pub fn remove_collision_object(&mut self,id:i64){
   self.objects.retain(|o|o.id!=id);self.compute_overlapping_pairs();}
 pub fn update_single_aabb(&mut self,index:usize){
   let o=&mut self.objects[index];
   let (mn,mx)=o.shape.aabb(o.center);o.aabb_min=mn;o.aabb_max=mx;}
 pub fn update_aabbs(&mut self){
   for i in 0..self.objects.len(){
     if self.force_update_all_aabbs||self.objects[i].active{
       self.update_single_aabb(i);}}
   self.compute_overlapping_pairs();}
 pub fn refresh_broadphase_proxy(&mut self,index:usize){
   self.update_single_aabb(index);self.compute_overlapping_pairs();}
 pub fn compute_overlapping_pairs(&mut self){
   self.overlapping_pairs.clear();
   for i in 0..self.objects.len(){for j in i+1..self.objects.len(){
     let (a,b)=(&self.objects[i],&self.objects[j]);
     if (a.collision_filter_group&b.collision_filter_mask)==0
       ||(b.collision_filter_group&a.collision_filter_mask)==0{continue;}
     if (0..3).all(|k|a.aabb_min[k]<=b.aabb_max[k]&&a.aabb_max[k]>=b.aabb_min[k]){
       self.overlapping_pairs.push((i,j));}}}}
 /// performDiscreteCollisionDetection: update AABBs + pairs, return
 /// narrowphase contacts for overlapping pairs.
 pub fn perform_discrete_collision_detection(&mut self)->Vec<ContactPoint>{
   self.update_aabbs();
   let mut contacts=Vec::new();
   for &(i,j) in &self.overlapping_pairs{
     if let Some(c)=self.contact_pair(i,j){contacts.push(c);}}
   contacts}
 fn contact_pair(&self,i:usize,j:usize)->Option<ContactPoint>{
   let (a,b)=(&self.objects[i],&self.objects[j]);
   let d=vsub(b.center,a.center);let dist=vlen(d);
   let reach=a.shape.bounding_radius()+b.shape.bounding_radius();
   // Exact for spheres; conservative bound for boxes (AABB already hit).
   let both_spheres=matches!(a.shape,WorldShape::Sphere{..})
     &&matches!(b.shape,WorldShape::Sphere{..});
   if both_spheres&&dist>reach{return None;}
   let normal=if dist>1e-9{vscale(d,1.0/dist)}else{[1.0,0.0,0.0]};
   Some(ContactPoint{object_a:a.id,object_b:b.id,
     point:vadd(a.center,vscale(normal,a.shape.bounding_radius())),
     normal,depth:(reach-dist).max(0.0)})}
 pub fn contact_pair_test(&self,id_a:i64,id_b:i64,
     cb:&mut dyn ContactResultCallback){
   let ia=self.objects.iter().position(|o|o.id==id_a);
   let ib=self.objects.iter().position(|o|o.id==id_b);
   if let (Some(i),Some(j))=(ia,ib){
     if let Some(c)=self.contact_pair(i,j){cb.add_single_result(c);}}}
 pub fn contact_test(&self,id:i64,cb:&mut dyn ContactResultCallback){
   if let Some(i)=self.objects.iter().position(|o|o.id==id){
     for j in 0..self.objects.len(){if j!=i{
       if let Some(c)=self.contact_pair(i,j){cb.add_single_result(c);}}}}}
 fn ray_vs_object(&self,o:&WorldObject,from:Vec3,to:Vec3)->Option<RayHit>{
   let d=vsub(to,from);
   match o.shape{
     WorldShape::Sphere{radius}=>{
       let oc=vsub(from,o.center);
       let a=vdot(d,d);let b=2.0*vdot(oc,d);
       let c=vdot(oc,oc)-radius*radius;
       let disc=b*b-4.0*a*c;if disc<0.0||a<1e-12{return None;}
       let t=(-b-disc.sqrt())/(2.0*a);
       if !(0.0..=1.0).contains(&t){return None;}
       let point=vadd(from,vscale(d,t));
       let normal=vscale(vsub(point,o.center),1.0/radius);
       Some(RayHit{object:o.id,hit_fraction:t,hit_point:point,hit_normal:normal})}
     WorldShape::Box{..}=>{
       let (mut tmin,mut tmax)=(0.0f32,1.0f32);
       let mut normal=[0.0;3];
       for k in 0..3{
         if d[k].abs()<1e-12{
           if from[k]<o.aabb_min[k]||from[k]>o.aabb_max[k]{return None;}}
         else{let inv=1.0/d[k];
           let mut t0=(o.aabb_min[k]-from[k])*inv;
           let mut t1=(o.aabb_max[k]-from[k])*inv;
           let mut sign=-1.0;
           if t0>t1{std::mem::swap(&mut t0,&mut t1);sign=1.0;}
           if t0>tmin{tmin=t0;normal=[0.0;3];normal[k]=sign;}
           tmax=tmax.min(t1);
           if tmin>tmax{return None;}}}
       Some(RayHit{object:o.id,hit_fraction:tmin,
         hit_point:vadd(from,vscale(d,tmin)),hit_normal:normal})}}}
 pub fn ray_test_single(&self,index:usize,from:Vec3,to:Vec3,
     cb:&mut dyn RayResultCallback){
   if let Some(hit)=self.ray_vs_object(&self.objects[index],from,to){
     cb.add_single_result(hit);}}
 pub fn ray_test(&self,from:Vec3,to:Vec3,cb:&mut dyn RayResultCallback){
   for i in 0..self.objects.len(){self.ray_test_single(i,from,to,cb);}}
 /// convexSweepTest: sphere swept from->to against all objects
 /// (expanded by sweep radius).
 pub fn convex_sweep_test(&self,radius:f32,from:Vec3,to:Vec3,
     cb:&mut dyn RayResultCallback){
   for o in &self.objects{
     let expanded=match o.shape{
       WorldShape::Sphere{radius:r}=>WorldShape::Sphere{radius:r+radius},
       WorldShape::Box{half}=>WorldShape::Box{
         half:[half[0]+radius,half[1]+radius,half[2]+radius]}};
     let probe=WorldObject{shape:expanded,..o.clone()};
     let (mn,mx)=expanded.aabb(o.center);
     let probe=WorldObject{aabb_min:mn,aabb_max:mx,..probe};
     if let Some(hit)=self.ray_vs_object(&probe,from,to){
       cb.add_single_result(hit);}}}
 pub fn object_query_single(&self,index:usize,center:Vec3,radius:f32)->bool{
   let o=&self.objects[index];
   vlen(vsub(o.center,center))<=radius+o.shape.bounding_radius()}
 pub fn debug_draw_world(&self)->Vec<(Vec3,Vec3)>{
   self.objects.iter().map(|o|(o.aabb_min,o.aabb_max)).collect()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn world_queries(){let mut w=BtCollisionWorld::new();
   w.add_collision_object(1,WorldShape::Sphere{radius:1.0},[0.0;3],1,-1,false);
   w.add_collision_object(2,WorldShape::Sphere{radius:1.0},[1.5,0.0,0.0],1,-1,false);
   w.add_collision_object(3,WorldShape::Box{half:[1.0;3]},[10.0,0.0,0.0],1,-1,true);
   assert_eq!(w.overlapping_pairs.len(),1);
   let contacts=w.perform_discrete_collision_detection();
   assert_eq!(contacts.len(),1);
   assert!((contacts[0].depth-0.5).abs()<1e-5);
   let mut cb=ClosestRayResultCallback::new();
   w.ray_test([-5.0,0.0,0.0],[5.0,0.0,0.0],&mut cb);
   assert!(cb.has_hit());assert_eq!(cb.collision_object,Some(1));
   let mut sweep=ClosestRayResultCallback::new();
   w.convex_sweep_test(0.5,[-5.0,0.0,0.0],[5.0,0.0,0.0],&mut sweep);
   assert!(sweep.has_hit());
   w.remove_collision_object(2);
   assert_eq!(w.num_collision_objects(),2);}}
