
//! SVM geometry/object/particle/hair/point info nodes.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/geometry.h";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written-partial: primitive tangent and attribute-backed info host-supplied in structs";
pub type Vec3 = [f32; 3];
pub type Color = [f32; 3];
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { if lo <= hi { x.clamp(lo, hi) } else { x.clamp(hi, lo) } }
pub fn sat(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn safe_div(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vmul(a: Vec3, b: Vec3) -> Vec3 { [a[0]*b[0], a[1]*b[1], a[2]*b[2]] }
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l > 0.0 { vscale(a, 1.0/l) } else { [0.0;3] } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn vmax0(a: Vec3) -> Vec3 { [a[0].max(0.0), a[1].max(0.0), a[2].max(0.0)] }
pub fn hash_u32(mut x: u32) -> u32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; x }
pub fn hash_f32(x: u32) -> f32 { (hash_u32(x) >> 8) as f32 * (1.0/16_777_216.0) }
/// Closure stand-in: kind tag plus linear weight (colour already folded in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closure { pub kind: &'static str, pub weight: Color }
impl Closure { pub fn new(kind: &'static str, weight: Color) -> Self { Self { kind, weight } } }
/// OSL node descriptor (own words): socket names only.
#[derive(Clone, Copy, Debug)]
pub struct ShaderDesc { pub name: &'static str, pub inputs: &'static [&'static str], pub outputs: &'static [&'static str] }
pub type Stack=Vec<f32>;
pub fn load(s:&Stack,o:usize)->f32{s.get(o).copied().unwrap_or(0.0)}
pub fn load3(s:&Stack,o:usize)->Vec3{[load(s,o),load(s,o+1),load(s,o+2)]}
pub fn store(s:&mut Stack,o:Option<usize>,v:f32){if let Some(o)=o{if o>=s.len(){s.resize(o+1,0.0);}s[o]=v;}}
pub fn store3(s:&mut Stack,o:Option<usize>,v:Vec3){if let Some(o)=o{store(s,Some(o),v[0]);store(s,Some(o+1),v[1]);store(s,Some(o+2),v[2]);}}

#[derive(Clone,Copy,Debug,Default)] pub struct ShaderData{
 pub p:Vec3,pub n:Vec3,pub tangent:Vec3,pub incoming:Vec3,pub ng:Vec3,pub u:f32,pub v:f32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Geometry{P,N,T,I,Ng,Uv}
pub fn geometry_eval(t:Geometry,sd:&ShaderData)->Vec3{match t{
 Geometry::P=>sd.p,Geometry::N=>sd.n,Geometry::T=>sd.tangent,Geometry::I=>sd.incoming,
 Geometry::Ng=>sd.ng,Geometry::Uv=>[1.0-sd.u-sd.v,sd.u,0.0]}}
#[derive(Clone,Copy,Debug,Default)] pub struct ObjectInfo{
 pub location:Vec3,pub color:Color,pub alpha:f32,pub index:f32,pub material_index:f32,pub random:f32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ObjectInfoType{Location,Color,Alpha,Index,MaterialIndex,Random}
pub fn object_info(t:ObjectInfoType,info:&ObjectInfo)->(f32,Vec3){match t{
 ObjectInfoType::Location=>(0.0,info.location),ObjectInfoType::Color=>(0.0,info.color),
 ObjectInfoType::Alpha=>(info.alpha,[0.0;3]),ObjectInfoType::Index=>(info.index,[0.0;3]),
 ObjectInfoType::MaterialIndex=>(info.material_index,[0.0;3]),ObjectInfoType::Random=>(info.random,[0.0;3])}}
#[derive(Clone,Copy,Debug,Default)] pub struct ParticleInfo{
 pub index:f32,pub random:f32,pub age:f32,pub lifetime:f32,pub location:Vec3,
 pub rotation:Vec3,pub size:f32,pub velocity:Vec3,pub angular_velocity:Vec3}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ParticleInfoType{Index,Random,Age,Lifetime,Location,Rotation,Size,Velocity,AngularVelocity}
pub fn particle_info(t:ParticleInfoType,info:&ParticleInfo)->(f32,Vec3){match t{
 ParticleInfoType::Index=>(info.index,[0.0;3]),ParticleInfoType::Random=>(info.random,[0.0;3]),
 ParticleInfoType::Age=>(info.age,[0.0;3]),ParticleInfoType::Lifetime=>(info.lifetime,[0.0;3]),
 ParticleInfoType::Location=>(0.0,info.location),ParticleInfoType::Rotation=>(0.0,info.rotation),
 ParticleInfoType::Size=>(info.size,[0.0;3]),ParticleInfoType::Velocity=>(0.0,info.velocity),
 ParticleInfoType::AngularVelocity=>(0.0,info.angular_velocity)}}
#[derive(Clone,Copy,Debug,Default)] pub struct HairInfo{
 pub is_strand:f32,pub intercept:f32,pub length:f32,pub random:f32,pub thickness:f32,pub tangent_normal:Vec3}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum HairInfoType{IsStrand,Intercept,Length,Random,Thickness,TangentNormal}
pub fn hair_info(t:HairInfoType,info:&HairInfo)->(f32,Vec3){match t{
 HairInfoType::IsStrand=>(info.is_strand,[0.0;3]),HairInfoType::Intercept=>(info.intercept,[0.0;3]),
 HairInfoType::Length=>(info.length,[0.0;3]),HairInfoType::Random=>(info.random,[0.0;3]),
 HairInfoType::Thickness=>(info.thickness,[0.0;3]),HairInfoType::TangentNormal=>(0.0,info.tangent_normal)}}
#[derive(Clone,Copy,Debug,Default)] pub struct PointInfo{pub position:Vec3,pub radius:f32,pub random:f32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PointInfoType{Position,Radius,Random}
pub fn point_info(t:PointInfoType,info:&PointInfo)->(f32,Vec3){match t{
 PointInfoType::Position=>(0.0,info.position),PointInfoType::Radius=>(info.radius,[0.0;3]),
 PointInfoType::Random=>(info.random,[0.0;3])}}
pub fn node_geometry(stack:&mut Stack,t:Geometry,sd:&ShaderData,out:Option<usize>){
 store3(stack,out,geometry_eval(t,sd));}
#[cfg(test)] mod tests{use super::*;#[test]fn uv_and_info(){
 let sd=ShaderData{u:0.25,v:0.5,..Default::default()};
 assert_eq!(geometry_eval(Geometry::Uv,&sd),[0.25,0.25,0.0]);
 assert_eq!(object_info(ObjectInfoType::Alpha,&ObjectInfo{alpha:0.5,..Default::default()}).0,0.5);}}
