
//! SVM attribute node: typed attribute fetch to float/vector/alpha outputs.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/attribute.h";
pub const ORIGINAL_LINES: u32 = 296;
pub const STATUS: &str = "written-partial: primitive attribute interpolation, gsplat SH and volume lookup host-supplied";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AttrType{Float,Float2,Float3,Float4,Rgba,Quaternion,SphericalHarmonicsRest,None}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum OutputType{Float,Float3,FloatAlpha}
#[derive(Clone,Copy,Debug)] pub struct Attribute{pub ty:AttrType,pub value:[f32;4],pub found:bool}
impl Attribute{pub fn missing()->Self{Self{ty:AttrType::None,value:[0.0;4],found:false}}}
/// Store attribute into stack per output type; missing -> 0 (alpha -> 1).
pub fn store_attribute(stack:&mut Stack,attr:&Attribute,out:OutputType,offset:Option<usize>){
 let v=attr.value;
 match out{
  OutputType::Float=>store(stack,offset,if attr.found{v[0]}else{0.0}),
  OutputType::FloatAlpha=>store(stack,offset,match attr.ty{
   AttrType::Float4|AttrType::Rgba|AttrType::Quaternion=>if attr.found{v[3]}else{1.0},_=>1.0}),
  OutputType::Float3=>{let rgb=match attr.ty{
    AttrType::Float=>[v[0];3],AttrType::Float2=>[v[0],v[1],0.0],
    AttrType::None=>[0.0;3],_=>[v[0],v[1],v[2]]};
   store3(stack,offset,if attr.found{rgb}else{[0.0;3]});}}}
/// Lamp UV fallback: barycentric (1-u-v, u, 0).
pub fn lamp_uv(u:f32,v:f32)->Vec3{[1.0-u-v,u,0.0]}
/// Generated fallback when attribute missing: object-space position.
pub fn generated_or(object_p:Vec3,attr:&Attribute)->Vec3{
 if attr.found{[attr.value[0],attr.value[1],attr.value[2]]}else{object_p}}
/// Derivative outputs: attribute dx/dy stored alongside value.
pub fn store_derivative(stack:&mut Stack,value:&Attribute,dx:[f32;4],dy:[f32;4],offset:Option<usize>){
 store_attribute(stack,value,OutputType::Float3,offset);
 if let Some(o)=offset{store3(stack,Some(o+3),[dx[0],dx[1],dx[2]]);store3(stack,Some(o+6),[dy[0],dy[1],dy[2]]);}}
/// Volume attribute: same typed store, position-based fetch by caller.
pub fn volume_attribute(attr:&Attribute)->(f32,Vec3){
 (if attr.found{attr.value[0]}else{0.0},
  if attr.found{[attr.value[0],attr.value[1],attr.value[2]]}else{[0.0;3]})}
pub fn node(stack:&mut Stack,attr:&Attribute,out:OutputType,offset:Option<usize>){
 store_attribute(stack,attr,out,offset);}
#[cfg(test)] mod tests{use super::*;#[test]fn typed_store(){
 let mut s=vec![0.0;8];
 let a=Attribute{ty:AttrType::Rgba,value:[0.1,0.2,0.3,0.4],found:true};
 store_attribute(&mut s,&a,OutputType::FloatAlpha,Some(0));assert_eq!(s[0],0.4);
 store_attribute(&mut s,&Attribute::missing(),OutputType::FloatAlpha,Some(1));assert_eq!(s[1],1.0);
 store_attribute(&mut s,&a,OutputType::Float3,Some(2));assert_eq!(&s[2..5],&[0.1,0.2,0.3]);
 assert_eq!(lamp_uv(0.25,0.5),[0.25,0.25,0.0]);}}
