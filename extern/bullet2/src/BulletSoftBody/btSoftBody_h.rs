//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBody.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBody.h";
pub const ORIGINAL_LINES: u32 = 1379;
pub const STATUS: &str = "written-partial: btCollisionObject/btDbvt leaf pointers, cluster/joint solver internals and serialization structs omitted; public soft-body data model, enums, flags and config implemented";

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
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AeroModel{VPoint,VTwoSided,VTwoSidedLiftDrag,VOneSided,FTwoSided,FTwoSidedLiftDrag,FOneSided}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum VSolver{Linear}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PSolver{Linear,Anchors,RContacts,SContacts}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SolverPreset{Positions,Velocities}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum FeatureKind{None,Node,Link,Face,Tetra}
pub mod f_collision{
 pub const RVS_MASK:u32=0x000f; pub const SDF_RS:u32=0x0001; pub const CL_RS:u32=0x0002;
 pub const SDF_RD:u32=0x0004; pub const SVS_MASK:u32=0x00f0; pub const VF_SS:u32=0x0010;
 pub const CL_SS:u32=0x0020; pub const CL_SELF:u32=0x0040; pub const VF_DD:u32=0x0080;
 pub const RVDF_MASK:u32=0x0f00; pub const SDF_RDF:u32=0x0100; pub const SDF_MDF:u32=0x0200;
 pub const SDF_RDN:u32=0x0400; pub const DEFAULT:u32=SDF_RS;
}
pub mod f_material{pub const DEBUG_DRAW:u32=0x0001;pub const DEFAULT:u32=DEBUG_DRAW;}
#[derive(Clone,Debug,PartialEq)]
pub struct SoftBodyWorldInfo{pub air_density:Scalar,pub water_density:Scalar,pub water_offset:Scalar,
 pub max_displacement:Scalar,pub water_normal:Vec3,pub gravity:Vec3,
 pub broadphase_id:Option<u64>,pub dispatcher_id:Option<u64>}
impl Default for SoftBodyWorldInfo{fn default()->Self{Self{air_density:1.2,water_density:0.0,
 water_offset:0.0,max_displacement:1000.0,water_normal:Vec3::ZERO,gravity:Vec3::new(0.0,-10.0,0.0),
 broadphase_id:None,dispatcher_id:None}}}
impl SoftBodyWorldInfo{
 /// Signed distance to the water plane; positive above the surface.
 pub fn water_depth(&self,p:Vec3)->Scalar{
   if self.water_normal.length2()<=0.0{return Scalar::INFINITY;}
   self.water_offset-p.dot(self.water_normal.normalized())}
 pub fn medium_at(&self,p:Vec3)->Medium{
   if self.water_density>0.0&&self.water_depth(p)>0.0{
     Medium{velocity:Vec3::ZERO,pressure:0.0,density:self.water_density}}
   else{Medium{velocity:Vec3::ZERO,pressure:0.0,density:self.air_density}}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Medium{pub velocity:Vec3,pub pressure:Scalar,pub density:Scalar}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RayCast{pub body:u64,pub feature:FeatureKind,pub index:usize,pub fraction:Scalar}
pub trait ImplicitFn{fn eval(&self,x:Vec3)->Scalar;}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Cti{pub collision_object:Option<u64>,pub normal:Vec3,pub offset:Scalar,pub bary:Vec3}
impl Cti{pub fn penetration(&self,p:Vec3)->Scalar{self.offset-p.dot(self.normal)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Material{pub k_lst:Scalar,pub k_ast:Scalar,pub k_vst:Scalar,pub flags:u32,pub tag:u64}
impl Default for Material{fn default()->Self{Self{k_lst:1.0,k_ast:1.0,k_vst:1.0,
 flags:f_material::DEFAULT,tag:0}}}
impl Material{pub fn clamped(mut self)->Self{
  self.k_lst=self.k_lst.clamp(0.0,1.0);self.k_ast=self.k_ast.clamp(0.0,1.0);
  self.k_vst=self.k_vst.clamp(0.0,1.0);self}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Node{pub x:Vec3,pub q:Vec3,pub v:Vec3,pub vn:Vec3,pub f:Vec3,pub n:Vec3,
 pub inv_mass:Scalar,pub area:Scalar,pub constrained:i32,pub attached:bool,
 pub index:usize,pub material:usize,pub split_v:Vec3}
impl Node{
 pub fn new(x:Vec3,inv_mass:Scalar,index:usize)->Self{Self{x,q:x,v:Vec3::ZERO,vn:Vec3::ZERO,
  f:Vec3::ZERO,n:Vec3::ZERO,inv_mass,area:0.0,constrained:0,attached:false,index,
  material:0,split_v:Vec3::ZERO}}
 pub fn mass(&self)->Scalar{if self.inv_mass>0.0{1.0/self.inv_mass}else{0.0}}
 pub fn is_dynamic(&self)->bool{self.inv_mass>0.0&&!self.attached}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Link{pub nodes:[usize;2],pub rest_length:Scalar,pub bending:bool,pub material:usize,
 pub c0:Scalar,pub c1:Scalar,pub c2:Scalar}
impl Link{pub fn new(a:usize,b:usize,rest_length:Scalar,material:usize)->Self{
 Self{nodes:[a,b],rest_length,bending:false,material,c0:0.0,c1:rest_length*rest_length,c2:0.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Face{pub nodes:[usize;3],pub normal:Vec3,pub rest_area:Scalar,pub material:usize,pub index:usize}
impl Face{
 pub fn area_of(a:Vec3,b:Vec3,c:Vec3)->Scalar{(b-a).cross(c-a).length()*0.5}
 pub fn normal_of(a:Vec3,b:Vec3,c:Vec3)->Vec3{(b-a).cross(c-a).normalized()}
 pub fn centroid(a:Vec3,b:Vec3,c:Vec3)->Vec3{(a+b+c)/3.0}
 /// Barycentric coordinates of the projection of `p` onto triangle abc.
 pub fn barycentric(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->Vec3{
  let v0=b-a;let v1=c-a;let v2=p-a;
  let d00=v0.dot(v0);let d01=v0.dot(v1);let d11=v1.dot(v1);
  let d20=v2.dot(v0);let d21=v2.dot(v1);let den=d00*d11-d01*d01;
  if den.abs()<1e-14{return Vec3::new(1.0,0.0,0.0);}
  let v=(d11*d20-d01*d21)/den;let w=(d00*d21-d01*d20)/den;
  Vec3::new(1.0-v-w,v,w)}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Tetra{pub nodes:[usize;4],pub rest_volume:Scalar,pub material:usize}
impl Tetra{pub fn signed_volume(a:Vec3,b:Vec3,c:Vec3,d:Vec3)->Scalar{
 (b-a).dot((c-a).cross(d-a))/6.0}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct TetraScratch{pub deformation:[Vec3;3],pub trace:Scalar,pub jacobian:Scalar}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RContact{pub cti:Cti,pub node:usize,pub rel_anchor:Vec3,pub c2:Scalar,
 pub friction:Scalar,pub hardness:Scalar}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SContact{pub node:usize,pub face:usize,pub weights:Vec3,pub normal:Vec3,
 pub margin:Scalar,pub friction:Scalar,pub cfm:[Scalar;2]}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Anchor{pub node:usize,pub local:Vec3,pub body:u64,pub influence:Scalar}
#[derive(Clone,Debug,PartialEq)]
pub struct Note{pub text:String,pub node:Option<usize>}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Pose{pub positions:Vec<Vec3>,pub weights:Vec<Scalar>,pub volume:Scalar,
 pub center:Vec3,pub rest_center:Vec3}
impl Pose{pub fn is_valid(&self)->bool{self.positions.len()==self.weights.len()}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Config{pub aero_model:AeroModel,pub velocity_iterations:u32,
 pub position_iterations:u32,pub drift_iterations:u32,pub cluster_iterations:u32,
 pub k_vcf:Scalar,pub k_dp:Scalar,pub k_dg:Scalar,pub k_lf:Scalar,pub k_pr:Scalar,
 pub k_vc:Scalar,pub k_df:Scalar,pub k_mt:Scalar,pub k_chr:Scalar,pub k_khr:Scalar,
 pub k_shr:Scalar,pub k_ahr:Scalar,pub k_srhr_cl:Scalar,pub k_skhr_cl:Scalar,
 pub k_sshr_cl:Scalar,pub k_sr_splt_cl:Scalar,pub k_sk_splt_cl:Scalar,
 pub k_ss_splt_cl:Scalar,pub max_volume:Scalar,pub time_scale:Scalar,
 pub collision_flags:u32,pub max_speed:Scalar}
impl Default for Config{fn default()->Self{Self{aero_model:AeroModel::VPoint,
 velocity_iterations:0,position_iterations:1,drift_iterations:0,cluster_iterations:0,
 k_vcf:1.0,k_dp:0.0,k_dg:0.0,k_lf:0.05,k_pr:0.0,k_vc:0.0,k_df:0.2,k_mt:0.0,
 k_chr:1.0,k_khr:0.1,k_shr:1.0,k_ahr:0.7,k_srhr_cl:0.1,k_skhr_cl:0.1,
 k_sshr_cl:0.5,k_sr_splt_cl:0.5,k_sk_splt_cl:0.5,k_ss_splt_cl:0.5,
 max_volume:1.0,time_scale:1.0,collision_flags:f_collision::DEFAULT,max_speed:0.0}}}
impl Config{
 pub fn apply_preset(&mut self,p:SolverPreset){match p{
  SolverPreset::Positions=>{self.velocity_iterations=0;self.position_iterations=1;}
  SolverPreset::Velocities=>{self.velocity_iterations=1;self.position_iterations=0;}}}
 pub fn p_solvers(&self)->Vec<PSolver>{let mut v=vec![PSolver::Linear];
  if self.collision_flags&f_collision::RVS_MASK!=0{v.push(PSolver::RContacts);}
  if self.collision_flags&f_collision::SVS_MASK!=0{v.push(PSolver::SContacts);}v}
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct SolverState{pub scaled_dt:Scalar,pub velocity_dt:Scalar,pub position_dt:Scalar,
 pub velocity_iterations:u32,pub position_iterations:u32}
impl SolverState{pub fn new(dt:Scalar,cfg:&Config)->Self{let s=dt*cfg.time_scale;
 Self{scaled_dt:s,velocity_dt:s,position_dt:s,
 velocity_iterations:cfg.velocity_iterations,position_iterations:cfg.position_iterations}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let w=SoftBodyWorldInfo::default();
  assert_eq!(w.air_density,1.2);assert_eq!(w.gravity.y,-10.0);
  assert_eq!(Config::default().collision_flags,f_collision::SDF_RS);}
 #[test] fn barycentric_centroid(){let b=Face::barycentric(
  Vec3::new(1.0/3.0,1.0/3.0,0.0),Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0));
  assert!((b.x-1.0/3.0).abs()<1e-9&&(b.y-1.0/3.0).abs()<1e-9);}
 #[test] fn tetra_volume(){assert!((Tetra::signed_volume(Vec3::ZERO,
  Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0))-1.0/6.0).abs()<1e-12);}
}
