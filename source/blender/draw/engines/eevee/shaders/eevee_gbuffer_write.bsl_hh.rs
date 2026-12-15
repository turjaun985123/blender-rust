//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_gbuffer_write.bsl.hh";
pub const ORIGINAL_LINES: u32 = 406;
pub const STATUS: &str = "written-partial: full closure-to-layer assignment for every mode combination simplified to priority ordering and tangent-space reuse mirrors";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "gbuffer writer: pack parameters from compilation constants, closure ordering into layers, tangent-space reuse, 10-bit dithering (round/flush) of closure data, packed output records";

pub type Vec2=[f32;2]; pub type Vec3=[f32;3]; pub type Vec4=[f32;4];
pub type IVec2=[i32;2]; pub type UVec2=[u32;2]; pub type UVec3=[u32;3];
pub fn saturate(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn dot3(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn len3(a:Vec3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Vec3)->Vec3{let l=len3(a);if l>1e-8{scale3(a,1.0/l)}else{[0.0,0.0,1.0]}}
pub fn clamp3(a:Vec3,lo:f32,hi:f32)->Vec3{[a[0].clamp(lo,hi),a[1].clamp(lo,hi),a[2].clamp(lo,hi)]}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Binding{pub slot:u32,pub kind:&'static str,pub name:&'static str,pub format:&'static str}
pub const fn binding(slot:u32,kind:&'static str,name:&'static str,format:&'static str)->Binding{Binding{slot,kind,name,format}}

pub const QUANTIZATION_STEP:f32=1.0/1023.0;
#[derive(Clone,Copy,Debug)]
pub struct PackParameters{pub has_reflection:bool,pub has_refraction:bool,
 pub has_subsurface:bool,pub has_translucent:bool,pub reflection_colorless:bool,
 pub refraction_colorless:bool,pub layer_max:i32,pub simple_layout:bool}
impl Default for PackParameters{fn default()->Self{Self{has_reflection:true,
 has_refraction:true,has_subsurface:true,has_translucent:true,
 reflection_colorless:false,refraction_colorless:false,layer_max:3,simple_layout:false}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WriteClosureKind{Diffuse,Reflection,Refraction,Subsurface,Translucent,Sheen,Emission}
impl WriteClosureKind{
 /// Layer priority: transmission and reflection claim layers first.
 pub fn priority(self)->i32{match self{
  Self::Refraction=>0,Self::Reflection=>1,Self::Subsurface=>2,
  Self::Translucent=>3,Self::Diffuse=>4,Self::Sheen=>5,Self::Emission=>6}}
}
#[derive(Clone,Copy,Debug)]
pub struct InputClosure{pub kind:WriteClosureKind,pub color:Vec3,pub weight:f32,
 pub normal:Vec3,pub data:Vec4}
#[derive(Clone,Copy,Debug,Default)]
pub struct Packed{pub closure:[[f32;4];6],pub normal:[Vec2;3],pub layer_count:usize}
/// Dithered rounding to the 10-bit grid (noise in [-0.5,0.5] steps).
pub fn dither_round_to_nearest(data:Vec3,noise:Vec3)->Vec3{
 let mut o=[0.0;3];
 for i in 0..3{o[i]=((data[i]/QUANTIZATION_STEP)+noise[i]).round()*QUANTIZATION_STEP;}
 o}
pub fn dither_round4(data:Vec4,noise:Vec3)->Vec4{
 let r=dither_round_to_nearest([data[0],data[1],data[2]],noise);
 [r[0],r[1],r[2],data[3]]}
/// Flush-to-zero variant: tiny values snap to zero unless noise saves them.
pub fn dither_flush_to_zero(data:Vec3,noise:Vec3)->Vec3{
 let mut o=[0.0;3];
 for i in 0..3{let v=data[i]/QUANTIZATION_STEP+noise[i];
  o[i]=if v<1.0{0.0}else{v.round()*QUANTIZATION_STEP};}
 o}
pub fn dither_flush4(data:Vec4,noise:Vec3)->Vec4{
 let r=dither_flush_to_zero([data[0],data[1],data[2]],noise);
 [r[0],r[1],r[2],data[3]]}
/// Hash noise per texel/layer for dithering.
pub fn closure_dither_noise(texel:Vec2,layer_id:u32,offset:Vec3)->Vec3{
 let mut out=[0.0;3];
 for i in 0..3{let mut h=((texel[0] as i32*73856093)^(texel[1] as i32*19349663)
   ^(layer_id as i32*83492791)^(i as i32*2971215073u32 as i32)) as u32;
  h^=h>>13;h=h.wrapping_mul(0x5bd1e995);h^=h>>15;
  out[i]=(h&0xFFFF) as f32/65535.0-0.5+offset[i]*0.0;}
 out}
#[derive(Clone,Debug,Default)]
pub struct Packer{pub ordered:Vec<InputClosure>,pub tangent_ids:Vec<u32>}
impl Packer{
 /// Order closures into layers by priority, capped at layer_max.
 pub fn closures_to_layer_order(&mut self,params:&PackParameters,closures:&[InputClosure]){
  let mut sorted:Vec<InputClosure>=closures.iter().copied()
   .filter(|c|c.weight>1e-6).collect();
  sorted.sort_by_key(|c|c.kind.priority());
  sorted.truncate(params.layer_max.clamp(0,3) as usize);
  self.ordered=sorted;}
 /// Reuse a tangent space when normals nearly agree.
 pub fn reuse_tangent_spaces(&mut self){
  self.tangent_ids=Vec::new();
  for i in 0..self.ordered.len(){
   let mut id=i as u32;
   for j in 0..i{
    if dot3(norm3(self.ordered[i].normal),norm3(self.ordered[j].normal))>0.999{
     id=self.tangent_ids[j];break;}}
   self.tangent_ids.push(id);}}
 pub fn pack(&self,texel:Vec2)->Packed{
  let mut packed=Packed::default();
  packed.layer_count=self.ordered.len();
  for (i,c) in self.ordered.iter().enumerate(){
   let noise=closure_dither_noise(texel,i as u32,[0.0;3]);
   packed.closure[i*2]=dither_round4(
    [c.color[0]*c.weight,c.color[1]*c.weight,c.color[2]*c.weight,1.0],noise);
   packed.closure[i*2+1]=dither_flush4(c.data,noise);
   packed.normal[i]=pack_normal(c.normal);}
  packed}
}
pub fn pack_normal(n:Vec3)->Vec2{
 let n=norm3(n);let d=(n[0].abs()+n[1].abs()+n[2].abs()).max(1e-8);
 let mut p=[n[0]/d,n[1]/d];
 if n[2]<0.0{let (x,y)=(p[0],p[1]);
  p=[(1.0-y.abs())*x.signum(),(1.0-x.abs())*y.signum()];}
 [p[0]*0.5+0.5,p[1]*0.5+0.5]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn priority_order(){let params=PackParameters::default();
  let closures=[InputClosure{kind:WriteClosureKind::Diffuse,color:[1.0;3],weight:1.0,
    normal:[0.0,0.0,1.0],data:[0.0;4]},
   InputClosure{kind:WriteClosureKind::Refraction,color:[1.0;3],weight:1.0,
    normal:[0.0,0.0,1.0],data:[0.0;4]}];
  let mut p=Packer::default();p.closures_to_layer_order(&params,&closures);
  assert_eq!(p.ordered[0].kind,WriteClosureKind::Refraction);}
 #[test] fn flush_zero(){assert_eq!(dither_flush_to_zero([0.0;3],[0.0;3]),[0.0;3]);}
 #[test] fn tangent_reuse(){let params=PackParameters::default();
  let c=InputClosure{kind:WriteClosureKind::Diffuse,color:[1.0;3],weight:1.0,
   normal:[0.0,0.0,1.0],data:[0.0;4]};
  let mut p=Packer::default();p.closures_to_layer_order(&params,&[c,c]);
  p.reuse_tangent_spaces();assert_eq!(p.tangent_ids,[0,0]);}}
