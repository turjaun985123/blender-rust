
//! Texture coordinate node: generated/UV/object/camera/window/normal/reflection outputs.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_texture_coordinate.osl";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written-partial: host attribute fetching and camera/object transforms supplied as inputs";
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
pub const DESC: ShaderDesc = ShaderDesc{name:"node_texture_coordinate",inputs:&["is_background","is_volume","from_dupli","use_transform","bump_offset","bump_filter_width","object_itfm"],outputs:&["Generated","UV","Object","Camera","Window","Normal","Reflection"]};
#[derive(Clone,Copy,Debug,Default)] pub struct Fetched{pub generated:Option<Vec3>,pub uv:Option<Vec3>,pub dupli_generated:Vec3,pub dupli_uv:Vec3,pub window:Vec3,pub is_light:bool,pub bump_normal:Option<Vec3>}
#[derive(Clone,Copy,Debug)] pub struct Inputs{pub is_background:bool,pub is_volume:bool,pub from_dupli:bool,pub use_transform:bool,pub bump_offset:&'static str,pub bump_filter_width:f32}
#[derive(Clone,Copy,Debug,Default)] pub struct Outputs{pub generated:Vec3,pub uv:Vec3,pub object:Vec3,pub camera:Vec3,pub window:Vec3,pub normal:Vec3,pub reflection:Vec3}
/// object_p/camera_p/object_normal are host-transformed stand-ins; u,v barycentric.
pub fn eval(i:&Inputs,f:&Fetched,p:Vec3,n:Vec3,incident:Vec3,object_p:Vec3,camera_p:Vec3,object_normal:Vec3,u:f32,v:f32)->Outputs{
 let mut o=Outputs::default();
 if i.is_background{o.generated=p;o.uv=[0.0;3];o.object=if i.use_transform{object_p}else{p};o.camera=camera_p;o.window=f.window;o.normal=n;o.reflection=incident;return o;}
 if i.from_dupli{o.generated=f.dupli_generated;o.uv=f.dupli_uv;}
 else if i.is_volume{o.generated=f.generated.unwrap_or(object_p);o.uv=f.uv.unwrap_or([0.0;3]);}
 else{o.generated=f.generated.unwrap_or(object_p);o.uv=match f.uv{Some(uv)=>uv,None if f.is_light=>[1.0-u-v,u,0.0],None=>[0.0;3]};}
 o.object=object_p;o.camera=camera_p;o.window=f.window;o.normal=vnorm(object_normal);
 let refl=vsub(incident,vscale(n,2.0*vdot(incident,n)));o.reflection=vscale(refl,-1.0);o}
/// Bump derivative offset: generated/UV skipped for dupli, normal from bump attr.
pub fn apply_bump(i:&Inputs,o:&mut Outputs,f:&Fetched,dgen:Vec3,duv:Vec3,dobj:Vec3,dcam:Vec3,dwin:Vec3){
 if i.bump_offset!="dx"&&i.bump_offset!="dy"{return;}let w=i.bump_filter_width;
 if !i.from_dupli{o.generated=vadd(o.generated,vscale(dgen,w));o.uv=vadd(o.uv,vscale(duv,w));}
 o.object=vadd(o.object,vscale(dobj,w));o.camera=vadd(o.camera,vscale(dcam,w));o.window=vadd(o.window,vscale(dwin,w));
 if let Some(bn)=f.bump_normal{o.normal=vnorm(bn);}}
#[cfg(test)] mod tests{use super::*;#[test]fn background_and_light_uv(){
 let i=Inputs{is_background:true,is_volume:false,from_dupli:false,use_transform:false,bump_offset:"center",bump_filter_width:0.1};
 let o=eval(&i,&Fetched::default(),[1.0,2.0,3.0],[0.0,0.0,1.0],[0.0,0.0,-1.0],[0.0;3],[0.0;3],[0.0;3],0.25,0.25);
 assert_eq!(o.generated,[1.0,2.0,3.0]);assert_eq!(o.uv,[0.0;3]);
 let i2=Inputs{is_background:false,..i};let f=Fetched{is_light:true,..Default::default()};
 let o2=eval(&i2,&f,[0.0;3],[0.0,0.0,1.0],[0.0,0.0,-1.0],[0.0;3],[0.0;3],[0.0,0.0,1.0],0.25,0.5);
 assert_eq!(o2.uv,[0.25,0.25,0.0]);}}
