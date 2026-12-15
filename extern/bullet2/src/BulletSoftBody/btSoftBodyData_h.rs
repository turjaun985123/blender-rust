//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodyData.h` (Blender upstream 7d892b4e).
//! Serialization data structures for soft bodies (float-data layout mirrors).
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodyData.h";
pub const ORIGINAL_LINES: u32 = 212;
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
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Row-major 3x3 matrix (btMatrix3x3 analogue); columns are deformation images.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Mat3{pub r:[Vec3;3]}
impl Mat3{
 pub const ZERO:Self=Self{r:[Vec3::ZERO;3]};
 pub const IDENTITY:Self=Self{r:[Vec3{x:1.0,y:0.0,z:0.0},Vec3{x:0.0,y:1.0,z:0.0},Vec3{x:0.0,y:0.0,z:1.0}]};
 pub fn from_columns(c0:Vec3,c1:Vec3,c2:Vec3)->Self{Self{r:[Vec3::new(c0.x,c1.x,c2.x),Vec3::new(c0.y,c1.y,c2.y),Vec3::new(c0.z,c1.z,c2.z)]}}
 pub fn column(self,i:usize)->Vec3{Vec3::new(self.r[0].axis(i),self.r[1].axis(i),self.r[2].axis(i))}
 pub fn transpose(self)->Self{Self::from_columns(self.r[0],self.r[1],self.r[2])}
 pub fn trace(self)->Scalar{self.r[0].x+self.r[1].y+self.r[2].z}
 pub fn determinant(self)->Scalar{self.column(0).dot(self.column(1).cross(self.column(2)))}
 pub fn frobenius2(self)->Scalar{self.r.iter().map(|v|v.length2()).sum()}
 pub fn mul_vec(self,v:Vec3)->Vec3{Vec3::new(self.r[0].dot(v),self.r[1].dot(v),self.r[2].dot(v))}
 pub fn inverse(self)->Option<Self>{let d=self.determinant();if d.abs()<1e-14{return None;}
  let (a,b,c)=(self.column(0),self.column(1),self.column(2));
  Some(Self{r:[b.cross(c)*(1.0/d),c.cross(a)*(1.0/d),a.cross(b)*(1.0/d)]})}
 pub fn cofactor(self)->Self{let (a,b,c)=(self.column(0),self.column(1),self.column(2));
  Self::from_columns(b.cross(c),c.cross(a),a.cross(b))}
 pub fn scaled(self,s:Scalar)->Self{Self{r:[self.r[0]*s,self.r[1]*s,self.r[2]*s]}}
 pub fn diag(v:Vec3)->Self{Self{r:[Vec3::new(v.x,0.0,0.0),Vec3::new(0.0,v.y,0.0),Vec3::new(0.0,0.0,v.z)]}}
 pub fn outer(a:Vec3,b:Vec3)->Self{Self{r:[b*a.x,b*a.y,b*a.z]}}
}
impl std::ops::Add for Mat3{type Output=Self;fn add(self,o:Self)->Self{Self{r:[self.r[0]+o.r[0],self.r[1]+o.r[1],self.r[2]+o.r[2]]}}}
impl std::ops::Sub for Mat3{type Output=Self;fn sub(self,o:Self)->Self{Self{r:[self.r[0]-o.r[0],self.r[1]-o.r[1],self.r[2]-o.r[2]]}}}
impl std::ops::Mul for Mat3{type Output=Self;fn mul(self,o:Self)->Self{
 Self::from_columns(self.mul_vec(o.column(0)),self.mul_vec(o.column(1)),self.mul_vec(o.column(2)))}}
impl std::ops::Mul<Scalar> for Mat3{type Output=Self;fn mul(self,s:Scalar)->Self{self.scaled(s)}}
pub fn mat_dot(a:Mat3,b:Mat3)->Scalar{a.r.iter().zip(b.r.iter()).map(|(x,y)|x.dot(*y)).sum()}

/// btVector3FloatData / btMatrix3x3FloatData analogues (f32 storage).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vector3FloatData{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Vector3FloatData{
 pub fn from_vec3(v:Vec3)->Self{Self{x:v.x as f32,y:v.y as f32,z:v.z as f32,w:0.0}}
 pub fn to_vec3(self)->Vec3{Vec3::new(self.x as f64,self.y as f64,self.z as f64)}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Matrix3x3FloatData{pub rows:[Vector3FloatData;3]}
impl Matrix3x3FloatData{
 pub fn from_mat3(m:Mat3)->Self{Self{rows:[
  Vector3FloatData::from_vec3(m.r[0]),Vector3FloatData::from_vec3(m.r[1]),
  Vector3FloatData::from_vec3(m.r[2])]}}
 pub fn to_mat3(self)->Mat3{Mat3{r:[self.rows[0].to_vec3(),
  self.rows[1].to_vec3(),self.rows[2].to_vec3()]}}
 pub fn identity()->Self{Self::from_mat3(Mat3::IDENTITY)}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct TransformFloatData{pub basis:Matrix3x3FloatData,
 pub origin:Vector3FloatData}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SoftBodyMaterialData{pub linear_stiffness:f32,
 pub angular_stiffness:f32,pub volume_stiffness:f32,pub flags:i32}
impl Default for SoftBodyMaterialData{
 fn default()->Self{Self{linear_stiffness:1.0,angular_stiffness:1.0,
  volume_stiffness:1.0,flags:1}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SoftBodyNodeData{pub material:Option<usize>,
 pub position:Vector3FloatData,pub previous_position:Vector3FloatData,
 pub velocity:Vector3FloatData,pub accumulated_force:Vector3FloatData,
 pub normal:Vector3FloatData,pub inverse_mass:f32,pub area:f32,
 pub attach:i32,pub pad:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SoftBodyLinkData{pub material:Option<usize>,
 pub node_indices:[i32;2],pub rest_length:f32,pub bending:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SoftBodyFaceData{pub normal:Vector3FloatData,
 pub material:Option<usize>,pub node_indices:[i32;3],pub rest_area:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SoftBodyTetraData{pub gradients:[Vector3FloatData;4],
 pub material:Option<usize>,pub node_indices:[i32;4],
 pub rest_volume:f32,pub c1:f32,pub c2:f32,pub pad:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SoftRigidAnchorData{pub impulse_matrix:Matrix3x3FloatData,
 pub relative_anchor:Vector3FloatData,pub local_frame:Vector3FloatData,
 pub rigid_body:Option<usize>,pub node_index:i32,pub c2:f32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SoftBodyConfigData{
 pub aero_model:i32,pub baumgarte:f32,pub damping:f32,pub drag:f32,
 pub lift:f32,pub pressure:f32,pub volume:f32,pub dynamic_friction:f32,
 pub pose_match:f32,pub rigid_contact_hardness:f32,
 pub kinetic_contact_hardness:f32,pub soft_contact_hardness:f32,
 pub anchor_hardness:f32,pub soft_rigid_cluster_hardness:f32,
 pub soft_kinetic_cluster_hardness:f32,pub soft_soft_cluster_hardness:f32,
 pub soft_rigid_cluster_impulse_split:f32,
 pub soft_kinetic_cluster_impulse_split:f32,
 pub soft_soft_cluster_impulse_split:f32,pub max_volume:f32,
 pub time_scale:f32,pub velocity_iterations:i32,
 pub position_iterations:i32,pub drift_iterations:i32,
 pub cluster_iterations:i32,pub collision_flags:i32}
impl Default for SoftBodyConfigData{
 fn default()->Self{Self{aero_model:0,baumgarte:0.0,damping:0.0,drag:0.0,
  lift:0.0,pressure:0.0,volume:0.0,dynamic_friction:0.2,pose_match:0.0,
  rigid_contact_hardness:1.0,kinetic_contact_hardness:0.1,
  soft_contact_hardness:1.0,anchor_hardness:1.0,
  soft_rigid_cluster_hardness:0.1,soft_kinetic_cluster_hardness:0.1,
  soft_soft_cluster_hardness:0.1,soft_rigid_cluster_impulse_split:0.5,
  soft_kinetic_cluster_impulse_split:0.5,
  soft_soft_cluster_impulse_split:0.5,max_volume:1.0,time_scale:1.0,
  velocity_iterations:0,position_iterations:1,drift_iterations:0,
  cluster_iterations:0,collision_flags:0x0001}}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct SoftBodyPoseData{pub rotation:Matrix3x3FloatData,
 pub scale:Matrix3x3FloatData,pub aqq:Matrix3x3FloatData,
 pub com:Vector3FloatData,pub positions:Vec<Vector3FloatData>,
 pub weights:Vec<f32>,pub volume_valid:i32,pub frame_valid:i32,
 pub rest_volume:f32}
impl SoftBodyPoseData{
 pub fn num_positions(&self)->usize{self.positions.len()}
 pub fn num_weights(&self)->usize{self.weights.len()}
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct SoftBodyClusterData{
 pub frame_transform:TransformFloatData,pub locii:Matrix3x3FloatData,
 pub inv_wi:Matrix3x3FloatData,pub com:Vector3FloatData,
 pub vimpulses:[Vector3FloatData;2],pub dimpulses:[Vector3FloatData;2],
 pub linear_velocity:Vector3FloatData,pub angular_velocity:Vector3FloatData,
 pub frame_refs:Vec<Vector3FloatData>,pub node_indices:Vec<i32>,
 pub masses:Vec<f32>,pub idmass:f32,pub imass:f32,
 pub num_vimpulses:i32,pub num_dimpulses:i32,pub ndamping:f32,
 pub ldamping:f32,pub adamping:f32,pub matching:f32,
 pub max_self_collision_impulse:f32,pub self_collision_impulse_factor:f32,
 pub contains_anchor:i32,pub collide:i32,pub cluster_index:i32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)]
pub enum SoftJointBodyType{SoftBodyCluster=1,RigidBody=2,CollisionObject=3}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SoftBodyJointData{pub body_a:Option<u64>,pub body_b:Option<u64>,
 pub refs:[Vector3FloatData;2],pub cfm:f32,pub erp:f32,pub split:f32,
 pub delete:i32,pub rel_position:[Vector3FloatData;2],
 pub body_a_type:i32,pub body_b_type:i32,pub joint_type:i32,pub pad:i32}
/// btSoftBodyFloatData: counts derive from the vectors (pointer arrays
/// in the original); collision-object data kept as an opaque id.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct SoftBodyFloatData{
 pub collision_object_id:Option<u64>,
 pub pose:Option<SoftBodyPoseData>,
 pub materials:Vec<SoftBodyMaterialData>,
 pub nodes:Vec<SoftBodyNodeData>,pub links:Vec<SoftBodyLinkData>,
 pub faces:Vec<SoftBodyFaceData>,pub tetrahedra:Vec<SoftBodyTetraData>,
 pub anchors:Vec<SoftRigidAnchorData>,
 pub clusters:Vec<SoftBodyClusterData>,
 pub joints:Vec<SoftBodyJointData>,
 pub config:SoftBodyConfigData}
impl SoftBodyFloatData{
 pub fn counts(&self)->[usize;8]{[self.materials.len(),self.nodes.len(),
  self.links.len(),self.faces.len(),self.tetrahedra.len(),
  self.anchors.len(),self.clusters.len(),self.joints.len()]}
 /// Validate index references the way a loader must before trusting data.
 pub fn validate(&self)->Result<(),String>{
  let n=self.nodes.len() as i32;
  let check=|idx:i32,what:&str|->Result<(),String>{
   if idx<0||idx>=n{Err(format!("{what} node index {idx} out of range"))}
   else{Ok(())}};
  for l in &self.links{check(l.node_indices[0],"link")?;
   check(l.node_indices[1],"link")?;}
  for f in &self.faces{for i in f.node_indices{check(i,"face")?;}}
  for t in &self.tetrahedra{for i in t.node_indices{check(i,"tetra")?;}}
  for a in &self.anchors{check(a.node_index,"anchor")?;}
  Ok(())}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn float_data_round_trip(){
  let v=Vector3FloatData::from_vec3(Vec3::new(1.5,-2.0,3.25));
  assert_eq!(v.to_vec3(),Vec3::new(1.5,-2.0,3.25));
  assert_eq!(Matrix3x3FloatData::identity().to_mat3(),Mat3::IDENTITY);}
 #[test] fn validation_catches_bad_index(){
  let mut d=SoftBodyFloatData::default();
  d.nodes.push(SoftBodyNodeData::default());
  d.links.push(SoftBodyLinkData{node_indices:[0,5],
   ..SoftBodyLinkData::default()});
  assert!(d.validate().is_err());
  d.links[0].node_indices=[0,0];
  assert!(d.validate().is_ok());
  assert_eq!(d.counts()[1],1);}
 #[test] fn config_defaults(){
  let c=SoftBodyConfigData::default();
  assert_eq!(c.position_iterations,1);
  assert_eq!(SoftJointBodyType::RigidBody as i32,2);}
}
