//! Persistent contact manifold declaration
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btPersistentManifold.h";
pub const ORIGINAL_LINES: u32 = 374;
pub const STATUS: &str = "written-partial: btSerializer float/double data structs declared as plain data; binary serialization layout not ported";
pub type Scalar = f32;

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn splat(v:Scalar)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn lerp(self,o:Self,t:Scalar)->Self{self+(o-self)*t}
 pub fn reflect(self,n:Self)->Self{self-n*(2.0*self.dot(n))}
 pub fn project_on(self,n:Self)->Self{let d=n.length2();if d>1e-12{n*(self.dot(n)/d)}else{Self::ZERO}}
 pub fn perpendicular(self,n:Self)->Self{self-self.project_on(n)}
 pub fn max_axis(self)->usize{let a=self.abs();if a.x>=a.y&&a.x>=a.z{0}else if a.y>=a.z{1}else{2}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn any_perpendicular(self)->Self{let a=if self.x.abs()<0.9{Self::new(1.0,0.0,0.0)}else{Self::new(0.0,1.0,0.0)};self.cross(a).normalized()}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Transform{pub basis:[Vec3;3],pub origin:Vec3} // basis rows
impl Transform{
 pub fn identity()->Self{Self{basis:[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)],origin:Vec3::ZERO}}
 pub fn from_origin(o:Vec3)->Self{Self{origin:o,..Self::identity()}}
 pub fn apply(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].dot(p),self.basis[1].dot(p),self.basis[2].dot(p))+self.origin}
 pub fn apply_dir(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].dot(p),self.basis[1].dot(p),self.basis[2].dot(p))}
 pub fn inverse_apply(&self,p:Vec3)->Vec3{let d=p-self.origin;Vec3::new(self.basis[0].x*d.x+self.basis[1].x*d.y+self.basis[2].x*d.z,self.basis[0].y*d.x+self.basis[1].y*d.y+self.basis[2].y*d.z,self.basis[0].z*d.x+self.basis[1].z*d.y+self.basis[2].z*d.z)}
 pub fn inverse_dir(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].x*p.x+self.basis[1].x*p.y+self.basis[2].x*p.z,self.basis[0].y*p.x+self.basis[1].y*p.y+self.basis[2].y*p.z,self.basis[0].z*p.x+self.basis[1].z*p.y+self.basis[2].z*p.z)}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum BtContactPointFlags{None=0,LateralFrictionInitialized=1,HasContactCfm=2,HasContactErp=4,ContactStiffnessDamping=8,FrictionAnchor=16,HasCombinedRollingFriction=32,HasCombinedSpinningFriction=64,HasCombinedFriction=128}
#[derive(Clone,Copy,Debug)]
pub struct BtManifoldPoint{
 pub local_point_a:Vec3,pub local_point_b:Vec3,pub position_world_on_a:Vec3,pub position_world_on_b:Vec3,
 pub normal_world_on_b:Vec3,pub distance1:Scalar,pub combined_friction:Scalar,pub combined_restitution:Scalar,
 pub part_id0:i32,pub part_id1:i32,pub index0:i32,pub index1:i32,
 pub applied_impulse:Scalar,pub applied_impulse_lateral1:Scalar,pub applied_impulse_lateral2:Scalar,
 pub lateral_friction_dir1:Vec3,pub lateral_friction_dir2:Vec3,pub life_time:i32,
 pub contact_point_flags:i32,pub prev_rhs:Scalar,pub contact_cfm:Scalar,pub contact_erp:Scalar,
 pub combined_rolling_friction:Scalar,pub combined_spinning_friction:Scalar,pub user_persistent_data:Option<u64>}
impl Default for BtManifoldPoint{fn default()->Self{Self{local_point_a:Vec3::ZERO,local_point_b:Vec3::ZERO,position_world_on_a:Vec3::ZERO,position_world_on_b:Vec3::ZERO,normal_world_on_b:Vec3::ZERO,distance1:0.0,combined_friction:0.0,combined_restitution:0.0,part_id0:0,part_id1:0,index0:0,index1:0,applied_impulse:0.0,applied_impulse_lateral1:0.0,applied_impulse_lateral2:0.0,lateral_friction_dir1:Vec3::ZERO,lateral_friction_dir2:Vec3::ZERO,life_time:0,contact_point_flags:0,prev_rhs:0.0,contact_cfm:0.0,contact_erp:0.0,combined_rolling_friction:0.0,combined_spinning_friction:0.0,user_persistent_data:None}}}
impl BtManifoldPoint{
 pub fn new(point_a:Vec3,point_b:Vec3,normal:Vec3,distance:Scalar)->Self{Self{local_point_a:point_a,local_point_b:point_b,position_world_on_a:point_a,position_world_on_b:point_b,normal_world_on_b:normal,distance1:distance,..Default::default()}}
 pub fn get_distance(&self)->Scalar{self.distance1}
 pub fn get_life_time(&self)->i32{self.life_time}
 pub fn get_position_world_on_a(&self)->Vec3{self.position_world_on_a}
 pub fn get_position_world_on_b(&self)->Vec3{self.position_world_on_b}
 pub fn set_distance(&mut self,d:Scalar){self.distance1=d;}
 pub fn set_position_worlds(&mut self,a:Vec3,b:Vec3,normal:Vec3){self.position_world_on_a=a;self.position_world_on_b=b;self.normal_world_on_b=normal;}
 pub fn has_contact_cfm(&self)->bool{self.contact_point_flags&BtContactPointFlags::HasContactCfm as i32!=0}
 pub fn has_contact_erp(&self)->bool{self.contact_point_flags&BtContactPointFlags::HasContactErp as i32!=0}
 pub fn set_contact_cfm(&mut self,v:Scalar){self.contact_cfm=v;self.contact_point_flags|=BtContactPointFlags::HasContactCfm as i32;}
 pub fn set_contact_erp(&mut self,v:Scalar){self.contact_erp=v;self.contact_point_flags|=BtContactPointFlags::HasContactErp as i32;}
 /// Recompute world positions/distance from local points and transforms (refresh).
 pub fn refresh(&mut self,tr_a:&Transform,tr_b:&Transform){
   self.position_world_on_a=tr_a.apply(self.local_point_a);
   self.position_world_on_b=tr_b.apply(self.local_point_b);
   self.distance1=(self.position_world_on_a-self.position_world_on_b).dot(self.normal_world_on_b);}
}

pub const MANIFOLD_CACHE_SIZE:usize=4;
#[derive(Clone,Debug)]
pub struct BtPersistentManifold{
 pub point_cache:[BtManifoldPoint;MANIFOLD_CACHE_SIZE],pub cached_points:usize,
 pub body0:u64,pub body1:u64,pub contact_breaking_threshold:Scalar,pub contact_processing_threshold:Scalar,
 pub companion_id_a:i32,pub companion_id_b:i32,pub index1a:i32}
impl Default for BtPersistentManifold{fn default()->Self{Self{point_cache:[BtManifoldPoint::default();MANIFOLD_CACHE_SIZE],cached_points:0,body0:0,body1:0,contact_breaking_threshold:0.02,contact_processing_threshold:0.0,companion_id_a:-1,companion_id_b:-1,index1a:0}}}
impl BtPersistentManifold{
 pub fn new(body0:u64,body1:u64,breaking:Scalar,processing:Scalar)->Self{Self{body0,body1,contact_breaking_threshold:breaking,contact_processing_threshold:processing,..Default::default()}}
 pub fn set_bodies(&mut self,b0:u64,b1:u64){self.body0=b0;self.body1=b1;}
 pub fn get_body0(&self)->u64{self.body0} pub fn get_body1(&self)->u64{self.body1}
 pub fn get_num_contacts(&self)->usize{self.cached_points}
 pub fn set_num_contacts(&mut self,n:usize){self.cached_points=n.min(MANIFOLD_CACHE_SIZE);}
 pub fn get_contact_point(&self,i:usize)->&BtManifoldPoint{&self.point_cache[i]}
 pub fn get_contact_point_mut(&mut self,i:usize)->&mut BtManifoldPoint{&mut self.point_cache[i]}
 pub fn get_contact_breaking_threshold(&self)->Scalar{self.contact_breaking_threshold}
 pub fn get_contact_processing_threshold(&self)->Scalar{self.contact_processing_threshold}
 pub fn set_contact_breaking_threshold(&mut self,v:Scalar){self.contact_breaking_threshold=v;}
 pub fn set_contact_processing_threshold(&mut self,v:Scalar){self.contact_processing_threshold=v;}
 pub fn clear_manifold(&mut self){self.cached_points=0;for p in self.point_cache.iter_mut(){p.user_persistent_data=None;p.applied_impulse=0.0;p.life_time=0;}}
 pub fn clear_user_cache(&self,pt:&mut BtManifoldPoint){pt.user_persistent_data=None;pt.applied_impulse=0.0;pt.applied_impulse_lateral1=0.0;pt.applied_impulse_lateral2=0.0;}
 pub fn valid_contact_distance(&self,pt:&BtManifoldPoint)->bool{pt.distance1<=self.contact_breaking_threshold}
 /// Index of existing point close to newPoint (getCacheEntry), else None.
 pub fn get_cache_entry(&self,new_point:&BtManifoldPoint)->Option<usize>{
   let mut shortest=f32::MAX;let mut found=None;
   for i in 0..self.cached_points{
     let diff_a=self.point_cache[i].local_point_a-new_point.local_point_a;
     let diff_b=self.point_cache[i].local_point_b-new_point.local_point_b;
     let d=diff_a.dot(diff_a).max(diff_b.dot(diff_b));
     if d<shortest{shortest=d;found=Some(i);}}
   if shortest<=self.contact_breaking_threshold*self.contact_breaking_threshold{found}else{None}}
 /// Choose slot to replace: deepest point kept, maximise covered area
 /// (sortCachedPoints analogue: returns index whose removal loses least area).
 pub fn sort_cached_points(&self,pt:&BtManifoldPoint)->usize{
   // deepest existing point
   let mut max_penetration_index=0;let mut max_penetration=pt.distance1;
   for i in 0..self.cached_points{if self.point_cache[i].distance1<max_penetration{max_penetration=self.point_cache[i].distance1;max_penetration_index=i;}}
   // area of quad formed with each candidate removed; keep largest area
   let mut best_index=0;let mut best_area=-1.0f32;
   for i in 0..MANIFOLD_CACHE_SIZE{
     let mut pts:Vec<Vec3>=Vec::new();
     for j in 0..MANIFOLD_CACHE_SIZE{pts.push(if j==i{pt.position_world_on_a}else{self.point_cache[j].position_world_on_a});}
     // area via two triangles, trying both diagonals, take max (upstream heuristic)
     let area1=triangle_area(pts[0],pts[1],pts[2])+triangle_area(pts[0],pts[2],pts[3]);
     let area2=triangle_area(pts[0],pts[1],pts[3])+triangle_area(pts[1],pts[2],pts[3]);
     let area=area1.max(area2);
     if area>best_area&&i!=max_penetration_index{best_area=area;best_index=i;}}
   best_index}
 pub fn add_manifold_point(&mut self,new_point:BtManifoldPoint,is_predictive:bool)->usize{
   if !is_predictive&&!self.valid_contact_distance(&new_point){return self.cached_points;}
   if let Some(i)=self.get_cache_entry(&new_point){self.replace_contact_point(new_point,i);return i;}
   if self.cached_points<MANIFOLD_CACHE_SIZE{
     let i=self.cached_points;self.point_cache[i]=new_point;self.cached_points+=1;i
   }else{
     let i=self.sort_cached_points(&new_point);self.replace_contact_point(new_point,i);i}}
 pub fn remove_contact_point(&mut self,index:usize){
   if index>=self.cached_points{return;}
   self.clear_user_cache(&mut self.point_cache[index].clone());
   let last=self.cached_points-1;
   if index!=last{self.point_cache[index]=self.point_cache[last];}
   self.cached_points-=1;}
 pub fn replace_contact_point(&mut self,new_point:BtManifoldPoint,insert_index:usize){
   let old=self.point_cache[insert_index];
   let mut pt=new_point;
   pt.life_time=old.life_time;pt.applied_impulse=old.applied_impulse;pt.prev_rhs=old.prev_rhs;
   pt.applied_impulse_lateral1=old.applied_impulse_lateral1;pt.applied_impulse_lateral2=old.applied_impulse_lateral2;
   pt.user_persistent_data=old.user_persistent_data;
   self.point_cache[insert_index]=pt;}
 /// Recompute world points, drop separated / drifted points, age survivors.
 pub fn refresh_contact_points(&mut self,tr_a:&Transform,tr_b:&Transform){
   let mut i=0;
   while i<self.cached_points{
     let mut pt=self.point_cache[i];pt.refresh(tr_a,tr_b);self.point_cache[i]=pt;
     let drift=(pt.position_world_on_a-pt.position_world_on_b).perpendicular(pt.normal_world_on_b).length2();
     if pt.distance1>self.contact_breaking_threshold||drift>self.contact_breaking_threshold*self.contact_breaking_threshold{
       self.remove_contact_point(i);
     }else{self.point_cache[i].life_time+=1;i+=1;}}}
 pub fn deepest_point(&self)->Option<&BtManifoldPoint>{self.point_cache[..self.cached_points].iter().min_by(|a,b|a.distance1.partial_cmp(&b.distance1).unwrap_or(std::cmp::Ordering::Equal))}}
}
pub fn triangle_area(a:Vec3,b:Vec3,c:Vec3)->Scalar{0.5*(b-a).cross(c-a).length()}

#[derive(Clone,Copy,Debug,Default)] pub struct BtPersistentManifoldFloatData{
 pub local_point_a:[[Scalar;3];4],pub local_point_b:[[Scalar;3];4],pub position_world_on_a:[[Scalar;3];4],
 pub position_world_on_b:[[Scalar;3];4],pub normal_world_on_b:[[Scalar;3];4],
 pub part_id0:[i32;4],pub part_id1:[i32;4],pub index0:[i32;4],pub index1:[i32;4],
 pub life_time:[i32;4],pub num_cached_points:i32,pub companion_id_a:i32,pub companion_id_b:i32,pub index1a:i32}
impl BtPersistentManifold{
 pub fn to_float_data(&self)->BtPersistentManifoldFloatData{
  let mut d=BtPersistentManifoldFloatData{num_cached_points:self.cached_points as i32,companion_id_a:self.companion_id_a,companion_id_b:self.companion_id_b,index1a:self.index1a,..Default::default()};
  for i in 0..self.cached_points.min(4){let p=&self.point_cache[i];
    d.local_point_a[i]=[p.local_point_a.x,p.local_point_a.y,p.local_point_a.z];
    d.local_point_b[i]=[p.local_point_b.x,p.local_point_b.y,p.local_point_b.z];
    d.position_world_on_a[i]=[p.position_world_on_a.x,p.position_world_on_a.y,p.position_world_on_a.z];
    d.position_world_on_b[i]=[p.position_world_on_b.x,p.position_world_on_b.y,p.position_world_on_b.z];
    d.normal_world_on_b[i]=[p.normal_world_on_b.x,p.normal_world_on_b.y,p.normal_world_on_b.z];
    d.part_id0[i]=p.part_id0;d.part_id1[i]=p.part_id1;d.index0[i]=p.index0;d.index1[i]=p.index1;d.life_time[i]=p.life_time;}
  d}
 pub fn calculate_serialize_buffer_size(&self)->usize{std::mem::size_of::<BtPersistentManifoldFloatData>()}}
#[cfg(test)] mod tests{use super::*;#[test]fn manifold(){let mut m=BtPersistentManifold::new(1,2,0.02,0.0);
 m.add_manifold_point(BtManifoldPoint::new(Vec3::ZERO,Vec3::ZERO,Vec3::new(0.0,1.0,0.0),-0.01),false);
 assert_eq!(m.get_num_contacts(),1);}}
