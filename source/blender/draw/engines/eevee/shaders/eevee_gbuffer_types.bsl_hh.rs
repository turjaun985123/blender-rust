//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_gbuffer_types.bsl.hh";
pub const ORIGINAL_LINES: u32 = 684;
pub const STATUS: &str = "written-partial: per-closure packing structs for all modes represented by generic closure record; exact bit layouts of additional data simplified";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "gbuffer type system: layer/mode enums, normal/IOR/thickness/colour/SSS/object-id packing, geometric-normal packing, header bitfield (bins, tangent ids, flags), closure packing records";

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

pub const GBUFFER_LAYER_MAX:usize=3;
pub const CLOSURE_10BIT_UNIT:f32=1.0/1023.0;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum UsedLayerFlag{None=0,Layer0=1,Layer1=2,Layer2=4}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum GBufferMode{Empty=0,Diffuse=1,Reflection=2,Refraction=3,ThinRefraction=4,
 ReflectionColorless=5,RefractionColorless=6,ThinRefractionColorless=7,
 OrenNayar=8,Sheen=9,Subsurface=10,Translucent=11}
impl GBufferMode{
 pub fn from_bits(v:u32)->Self{match v&0xF{
  1=>Self::Diffuse,2=>Self::Reflection,3=>Self::Refraction,4=>Self::ThinRefraction,
  5=>Self::ReflectionColorless,6=>Self::RefractionColorless,7=>Self::ThinRefractionColorless,
  8=>Self::OrenNayar,9=>Self::Sheen,10=>Self::Subsurface,11=>Self::Translucent,_=>Self::Empty}}
 pub fn has_transmission(self)->bool{matches!(self,Self::Refraction|Self::ThinRefraction|
  Self::RefractionColorless|Self::ThinRefractionColorless|Self::Translucent)}
 pub fn is_colorless(self)->bool{matches!(self,Self::ReflectionColorless|
  Self::RefractionColorless|Self::ThinRefractionColorless)}
}
pub fn color_is_grayscale(color:Vec3)->bool{
 (color[0]-color[1]).abs()<1e-4&&(color[1]-color[2]).abs()<1e-4}
/// Octahedral normal packing to [0,1]^2 and back.
pub fn normal_pack(n:Vec3)->Vec2{
 let n=norm3(n);let denom=(n[0].abs()+n[1].abs()+n[2].abs()).max(1e-8);
 let mut p=[n[0]/denom,n[1]/denom];
 if n[2]<0.0{let x=p[0];let y=p[1];
  p=[(1.0-y.abs())*x.signum(),(1.0-x.abs())*y.signum()];}
 [p[0]*0.5+0.5,p[1]*0.5+0.5]}
pub fn normal_unpack(packed:Vec2)->Vec3{
 let p=[packed[0]*2.0-1.0,packed[1]*2.0-1.0];
 let z=1.0-p[0].abs()-p[1].abs();
 let (mut x,mut y)=(p[0],p[1]);
 if z<0.0{let ox=x;let oy=y;
  x=(1.0-oy.abs())*ox.signum();y=(1.0-ox.abs())*oy.signum();}
 norm3([x,y,z])}
/// IOR packing around 1.0 with finer steps below 1 (10-bit lanes).
pub fn ior_pack(ior:f32)->f32{
 if ior<1.0{(ior*511.0).clamp(0.0,511.0)*CLOSURE_10BIT_UNIT}
 else{(512.0+((ior-1.0)*510.0).clamp(0.0,511.0))*CLOSURE_10BIT_UNIT}}
pub fn ior_unpack(packed:f32)->f32{
 let v=packed/CLOSURE_10BIT_UNIT;
 if v<512.0{v/511.0}else{1.0+(v-512.0)/510.0}}
#[derive(Clone,Copy,Debug,Default)]
pub struct Thickness{pub value:f32,pub is_thin:bool}
pub fn thickness_pack(t:Thickness)->f32{if t.is_thin{0.0}else{t.value.max(0.0)}}
pub fn closure_color_pack(color:Vec3)->Vec4{
 [color[0].clamp(0.0,1.0),color[1].clamp(0.0,1.0),color[2].clamp(0.0,1.0),1.0]}
pub fn closure_color_unpack(packed:Vec4)->Vec3{[packed[0],packed[1],packed[2]]}
pub fn sss_radii_pack(radii:Vec3)->Vec4{
 let m=radii[0].max(radii[1]).max(radii[2]).max(1e-8);
 [radii[0]/m,radii[1]/m,radii[2]/m,m]}
pub fn sss_radii_unpack(packed:Vec4)->Vec3{
 [packed[0]*packed[3],packed[1]*packed[3],packed[2]*packed[3]]}
/// Object id through a half-float lane (exact for ids < 2048 in mirror).
pub fn object_id_f16_pack(id:u32)->f32{id as f32}
pub fn object_id_f16_unpack(packed:f32)->u32{packed.max(0.0) as u32}
/// Geometric normal relative to shading normal, quantised (factor 1.36).
pub fn geometry_normal_pack(ng:Vec3,n:Vec3)->u32{
 let d=saturate(dot3(norm3(ng),norm3(n)));
 ((d*1.360).clamp(0.0,1.0)*255.0) as u32}
pub fn geometry_normal_unpack(data:u32,n:Vec3)->Vec3{
 // Mirror keeps only the facing amount; direction approximated by n.
 let _=data;norm3(n)}
#[derive(Clone,Copy,Debug,Default)]
pub struct Header{pub data:u32}
impl Header{
 pub const NORMAL_BITS_SHIFT:u32=12;
 pub const GEOMETRIC_NORMAL_BITS_SHIFT:u32=20;
 pub const BITS_PER_BIN:u32=4;
 pub fn from_data(data:u32)->Self{Self{data}}
 pub fn raw(&self)->u32{self.data}
 pub fn is_empty(&self)->bool{self.closure_len()==0}
 pub fn closure_len(&self)->u32{
  (0..GBUFFER_LAYER_MAX).filter(|&i|self.bin_types()[i]!=GBufferMode::Empty).count() as u32}
 pub fn closure_set(&mut self,bin:usize,mode:GBufferMode){
  let shift=bin as u32*Self::BITS_PER_BIN;
  self.data=(self.data&!(0xFu32<<shift))|((mode as u32&0xF)<<shift);}
 pub fn bin_types(&self)->[GBufferMode;GBUFFER_LAYER_MAX]{
  let mut out=[GBufferMode::Empty;GBUFFER_LAYER_MAX];
  for i in 0..GBUFFER_LAYER_MAX{
   out[i]=GBufferMode::from_bits(self.data>>(i as u32*Self::BITS_PER_BIN));}
  out}
 pub fn bin_types_per_layer(&self)->[GBufferMode;GBUFFER_LAYER_MAX]{self.bin_types()}
 pub fn bin_index_per_layer(&self)->[u32;GBUFFER_LAYER_MAX]{
  let mut out=[0;GBUFFER_LAYER_MAX];let mut idx=0;
  for i in 0..GBUFFER_LAYER_MAX{
   if self.bin_types()[i]!=GBufferMode::Empty{out[i]=idx;idx+=1;}}
  out}
 pub fn empty_bins(&self)->[bool;GBUFFER_LAYER_MAX]{
  let t=self.bin_types();[t[0]==GBufferMode::Empty,t[1]==GBufferMode::Empty,
   t[2]==GBufferMode::Empty]}
 pub fn use_object_id(&self)->bool{(self.data>>28)&1!=0}
 pub fn use_object_id_set(&mut self,value:bool){
  if value{self.data|=1<<28;}else{self.data&=!(1<<28);}}
 pub fn tangent_space_id_set(&mut self,layer_id:usize,normal_id:u32){
  let shift=Self::NORMAL_BITS_SHIFT+layer_id as u32*2;
  self.data=(self.data&!(0x3u32<<shift))|((normal_id&0x3)<<shift);}
 pub fn tangent_space_id(&self,layer_id:usize)->u32{
  (self.data>>(Self::NORMAL_BITS_SHIFT+layer_id as u32*2))&0x3}
 pub fn geometry_normal_set(&mut self,ng:Vec3,n:Vec3){
  let packed=geometry_normal_pack(ng,n)&0xFF;
  self.data=(self.data&!(0xFFu32<<Self::GEOMETRIC_NORMAL_BITS_SHIFT))
   |(packed<<Self::GEOMETRIC_NORMAL_BITS_SHIFT);}
 pub fn geometry_normal(&self,surface_n:Vec3)->Vec3{
  geometry_normal_unpack((self.data>>Self::GEOMETRIC_NORMAL_BITS_SHIFT)&0xFF,surface_n)}
 pub fn has_transmission(&self)->bool{
  self.bin_types().iter().any(|m|m.has_transmission())}
 pub fn has_additional_data(&self)->bool{self.use_object_id()||self.has_transmission()}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct AdditionalInfo{pub object_id:u32,pub thickness:f32}
#[derive(Clone,Copy,Debug)]
pub struct ClosurePacking{pub mode:GBufferMode,pub data0:Vec4,pub data1:Vec4,pub normal:Vec2}
impl ClosurePacking{
 pub fn empty()->Self{Self{mode:GBufferMode::Empty,data0:[0.0;4],data1:[0.0;4],normal:[0.5,0.5]}}
 pub fn is_empty(&self)->bool{self.mode==GBufferMode::Empty}
 pub fn use_data1(&self)->bool{matches!(self.mode,GBufferMode::Subsurface|
  GBufferMode::Refraction|GBufferMode::Reflection)}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn normal_roundtrip(){let n=norm3([0.3,-0.4,0.8]);
  let r=normal_unpack(normal_pack(n));
  assert!(dot3(n,r)>0.999);}
 #[test] fn ior_roundtrip(){assert!((ior_unpack(ior_pack(1.5))-1.5).abs()<0.01);
  assert!((ior_unpack(ior_pack(0.8))-0.8).abs()<0.01);}
 #[test] fn header_bins(){let mut h=Header::default();
  h.closure_set(0,GBufferMode::Diffuse);h.closure_set(1,GBufferMode::Refraction);
  assert_eq!(h.closure_len(),2);assert!(h.has_transmission());
  assert_eq!(h.bin_index_per_layer(),[0,1,0]);}}
