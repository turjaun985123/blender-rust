//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_debug.bsl.hh";
pub const ORIGINAL_LINES: u32 = 675;
pub const STATUS: &str = "written-partial: exact shadow tile atlas addressing, light iteration and irradiance/surfel debug drawing simplified to colour/state mirrors";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "fragment debug views: shadow tile state/LOD colours, random per-tile colours, atomic cost estimate, irradiance grid, surfels, gbuffer and HiZ visualisation; dual-source blending output";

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

pub const DEBUG_TILE_SIZE_PX:i32=4;
pub const DEFAULT_DEPTH:f32=-1.0;
pub const BINDINGS:&[Binding]=&[binding(0,"sampler3d","debug_data_tx","float")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DebugMode{None,ShadowTile,ShadowLod,AtomicCost,IrradianceGrid,Surfels,GBuffer,HiZ}
#[derive(Clone,Copy,Debug,Default)]
pub struct DebugVertOut{pub position:Vec4,pub uv:Vec2}
#[derive(Clone,Copy,Debug,Default)]
pub struct DualBlendFragOut{pub color:Vec4,pub blend:Vec4}
/// Deterministic hash colour for a tile/index (CPU stand-in for the
/// shader's integer hash -> hue mapping).
pub fn debug_random_color_i(v:i32)->Vec3{
 let mut h=(v as u32).wrapping_mul(0x9E3779B1);h^=h>>16;h=h.wrapping_mul(0x85EBCA6B);h^=h>>13;
 [((h>>16)&255) as f32/255.0,((h>>8)&255) as f32/255.0,(h&255) as f32/255.0]}
pub fn debug_random_color_2(v:IVec2)->Vec3{debug_random_color_i(v[0]*73856093^v[1]*19349663)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShadowTileState{Unused,Allocated,Rendered,NeedsUpdate}
pub fn debug_tile_state_color(state:ShadowTileState)->Vec3{match state{
 ShadowTileState::Unused=>[0.1,0.1,0.1],ShadowTileState::Allocated=>[0.2,0.4,1.0],
 ShadowTileState::Rendered=>[0.2,1.0,0.3],ShadowTileState::NeedsUpdate=>[1.0,0.3,0.2]}}
/// LOD tint: green near, through yellow, to red far; directional lights
/// use clip level, local lights cube-face level (same ramp).
pub fn debug_tile_lod(lod:i32,max_lod:i32)->Vec3{
 let t=if max_lod>0{saturate(lod as f32/max_lod as f32)}else{0.0};
 if t<0.5{mix3([0.2,1.0,0.2],[1.0,1.0,0.2],t*2.0)}else{mix3([1.0,1.0,0.2],[1.0,0.2,0.2],(t-0.5)*2.0)}}
#[derive(Clone,Copy,Debug,Default)]
pub struct ShadowTileData{pub state:ShadowTileState,pub lod:i32,pub clip_index:i32}
impl Default for ShadowTileState{fn default()->Self{ShadowTileState::Unused}}
/// Which debug tile a fragment belongs to and whether it is on the grid line.
pub fn debug_tile_coord(texel:IVec2)->(IVec2,bool){
 ([texel[0].div_euclid(DEBUG_TILE_SIZE_PX),texel[1].div_euclid(DEBUG_TILE_SIZE_PX)],
  texel[0].rem_euclid(DEBUG_TILE_SIZE_PX)==0||texel[1].rem_euclid(DEBUG_TILE_SIZE_PX)==0)}
/// Rough atomic contention cost: lights overlapping the texel weighted by
/// shadow-casting flag; used only for the heat-map debug view.
pub fn atomic_cost(light_count:u32,shadow_casters:u32)->f32{
 (light_count as f32+2.0*shadow_casters as f32)/64.0}
pub fn cost_heat_color(cost:f32)->Vec3{debug_tile_lod((saturate(cost)*8.0) as i32,8)}
/// Irradiance-grid debug: sphere glyph shaded by stored irradiance.
pub fn irradiance_grid_color(irradiance:Vec3,normal:Vec3,view_dir:Vec3)->Vec3{
 let rim=(1.0-dot3(norm3(normal),norm3(view_dir)).abs()).powi(3);
 add3(scale3(irradiance,0.85),scale3([0.3,0.5,1.0],rim*0.4))}
/// Surfel debug disc: albedo tinted by validity, darkened at the rim.
pub fn surfel_color(albedo:Vec3,valid:bool,radial:f32)->Vec3{
 let base=if valid{albedo}else{[1.0,0.0,1.0]};
 scale3(base,saturate(1.0-radial*radial))}
/// GBuffer debug: pick a channel set by mode (normal / closure count / id).
pub fn gbuffer_debug_color(mode:DebugMode,normal:Vec3,closure_count:u32,object_id:u32)->Vec3{
 match mode{DebugMode::GBuffer=>scale3(add3(normal,[1.0;3]),0.5),
  _=>if closure_count==0{[0.0;3]}else{debug_random_color_i(object_id as i32)}}}
/// HiZ debug: depth mapped through a log ramp so far values stay visible.
pub fn hiz_debug_color(depth:f32)->Vec3{
 let t=saturate((depth.max(1e-6)).log2()/16.0+0.5);[t,t*(1.0-t)*4.0,1.0-t]}
pub fn dual_blend(color:Vec3,alpha:f32)->DualBlendFragOut{
 DualBlendFragOut{color:[color[0],color[1],color[2],alpha],blend:[alpha,alpha,alpha,alpha]}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn random_color_stable(){assert_eq!(debug_random_color_i(7),debug_random_color_i(7));
  assert_ne!(debug_random_color_i(7),debug_random_color_i(8));}
 #[test] fn tile_grid(){assert_eq!(debug_tile_coord([9,4]),([2,1],true));}
 #[test] fn lod_ramp_ends(){assert!(debug_tile_lod(0,8)[1]>0.9);assert!(debug_tile_lod(8,8)[0]>0.9);}}
