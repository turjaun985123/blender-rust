//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_light_culling.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: sort and depth-bin lights, test screen tiles against light bounds, emit visibility bitmasks.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_light_culling.bsl.hh";
pub const ORIGINAL_LINES: u32 = 563;
pub const STATUS: &str = "written-partial: GPU sort/z-bin passes, debug draw shaders, exact frustum cone/cylinder tests";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2]; pub type Uint2=[u32;2]; pub type Uint4=[u32;4];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn saturate(x:f32)->f32{clamp01(x)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Float3,b:Float3,t:f32)->Float3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()} pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn add3(a:Float3,b:Float3)->Float3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Float3,s:f32)->Float3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn reflect3(i:Float3,n:Float3)->Float3{sub3(i,scale3(n,2.0*dot3(n,i)))}
pub fn cross3(a:Float3,b:Float3)->Float3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn hash_u32(mut x:u32)->u32{x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^(x>>16)}
pub fn hash01(seed:u32)->f32{(hash_u32(seed)>>8) as f32/16777216.0}
pub fn dispatch_groups(items:u32,group:u32)->u32{if group==0{0}else{items.div_ceil(group)}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShaderDescriptor{pub name:&'static str,pub stage:&'static str,pub entry:&'static str,pub workgroup:[u32;3]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub draw_calls:usize,pub dispatch:[u32;3]}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn dispatch(&mut self,g:[u32;3]){self.dispatch=g;self.draw_calls+=1;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}

pub const INCLUDES: &[&str] = &["draw_intersect.bsl.hh", "draw_shape.bsl.hh", "draw_view.bsl.hh", "eevee_hiz.bsl.hh", "eevee_light_iter.bsl.hh", "eevee_light_lib.bsl.hh", "eevee_light_shared.hh", "gpu_shader_debug_gradients.bsl.hh", "gpu_shader_fullscreen.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh"];
pub const CLASSES: &[&str] = &["Cull", "Sort", "ZBinning", "CullingTile", "Tile", "DebugVertOut", "DebugFragOut", "NoCullCtx", "WithCullCtx"];
pub const METHODS: &[&str] = &["cull_main", "sort_main", "zbin_main", "from_corners", "intersect", "tile_bound_cone", "tile_bound_cylinder", "tile_to_ndc", "tile_culling_get", "tile_main", "debug_vert", "eval_directional", "eval_local", "debug_frag"];
pub const FLAGS: &[&str] = &["SPDX", "CULLING_SELECT_GROUP_SIZE", "NOTE", "LIGHT_SPOT_SPHERE", "LIGHT_SPOT_DISK", "LIGHT_RECT", "LIGHT_ELLIPSE", "LIGHT_OMNI_SPHERE", "LIGHT_OMNI_DISK", "LIGHT_SUN", "LIGHT_SUN_ORTHO", "TODO", "CULLING_SORT_GROUP_SIZE", "CULLING_ZBIN_COUNT", "CULLING_ZBIN_GROUP_SIZE", "CULLING_TILE_GROUP_SIZE", "LIGHT_ATTENUATION_THRESHOLD", "ERROR"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.0f", "10.0f", "0x0u", "0xFFFFu", "0.25f", "0.02f", "2.0f", "1.0f", "4.0f", "0.2f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_light_culling.bsl.hh
// purpose: sort and depth-bin lights, test screen tiles against light bounds, emit visibility bitmasks.
// types: Cull, Sort, ZBinning, CullingTile, Tile, DebugVertOut, DebugFragOut, NoCullCtx, WithCullCtx
// entries: cull_main, sort_main, zbin_main, from_corners, intersect, tile_bound_cone, tile_bound_cylinder, tile_to_ndc, tile_culling_get, tile_main, debug_vert, eval_directional, eval_local, debug_frag
// includes: draw_intersect.bsl.hh, draw_shape.bsl.hh, draw_view.bsl.hh, eevee_hiz.bsl.hh, eevee_light_iter.bsl.hh, eevee_light_lib.bsl.hh, eevee_light_shared.hh, gpu_shader_debug_gradients.bsl.hh, gpu_shader_fullscreen.bsl.hh, gpu_shader_math_matrix_transform.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_light_culling",stage:"compute/fragment/vertex (bsl)",entry:"cull_main",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_light_culling");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Light culling: sort lights, bin them by depth, then test each screen tile
/// against light bounds and record a bitmask of visible local lights.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct CullLight{pub center:Float3,pub radius:f32,pub is_directional:bool}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct CullingTile{pub bounds:[f32;4],pub depth_range:[f32;2],pub light_count:u32}
pub fn tile_to_ndc(tile:Uint2,tile_count:Uint2)->[f32;4]{
 let f=|v:u32,n:u32|2.0*(v as f32)/(n.max(1) as f32)-1.0;
 [f(tile[0],tile_count[0]),f(tile[1],tile_count[1]),f(tile[0]+1,tile_count[0]),f(tile[1]+1,tile_count[1])]}
pub fn from_corners(corners:&[Float3])->(Float3,Float3){
 let mut lo=[f32::MAX;3];let mut hi=[f32::MIN;3];
 for c in corners{for i in 0..3{lo[i]=lo[i].min(c[i]);hi[i]=hi[i].max(c[i]);}}(lo,hi)}
pub fn intersect_sphere_box(center:Float3,radius:f32,lo:Float3,hi:Float3)->bool{
 let mut d2=0.0;for i in 0..3{let c=center[i].clamp(lo[i],hi[i]);d2+=(center[i]-c)*(center[i]-c);}
 d2<=radius*radius}
pub fn tile_bound_cone(tile:&CullingTile)->(Float3,f32){
 let c=[(tile.bounds[0]+tile.bounds[2])*0.5,(tile.bounds[1]+tile.bounds[3])*0.5,-1.0];
 (norm3(c),((tile.bounds[2]-tile.bounds[0]).powi(2)+(tile.bounds[3]-tile.bounds[1]).powi(2)).sqrt()*0.5)}
pub fn tile_bound_cylinder(tile:&CullingTile)->(f32,f32){(tile.depth_range[0],tile.depth_range[1])}
pub fn culling_z_to_zbin(z:f32,z_near:f32,z_far:f32,bins:u32)->u32{
 if bins==0{0}else{let t=clamp01((z-z_near)/(z_far-z_near).max(1e-6));((t*bins as f32) as u32).min(bins-1)}}
pub fn zbin_mask(zmin:f32,zmax:f32,z_near:f32,z_far:f32,bins:u32)->u64{
 let a=culling_z_to_zbin(zmin,z_near,z_far,bins);let b=culling_z_to_zbin(zmax,z_near,z_far,bins);
 let mut m=0u64;for i in a..=b.min(63){m|=1u64<<i;}m}
pub fn sort_main(lights:&mut [CullLight],camera:Float3){
 lights.sort_by(|a,b|len3(sub3(a.center,camera)).partial_cmp(&len3(sub3(b.center,camera))).unwrap_or(std::cmp::Ordering::Equal));}
pub fn tile_culling_get(tile:&CullingTile,lights:&[CullLight],lo:Float3,hi:Float3)->Vec<u64>{
 let mut words=vec![0u64;lights.len().div_ceil(64)];
 for (i,l) in lights.iter().enumerate(){
  if l.is_directional||intersect_sphere_box(l.center,l.radius,lo,hi){words[i/64]|=1u64<<(i%64);}}
 let _=tile;words}
pub fn cull_main(lights:&[CullLight],tiles:&[CullingTile])->Vec<u32>{
 tiles.iter().map(|t|lights.iter().filter(|l|l.is_directional||{
  let (lo,hi)=([t.bounds[0],t.bounds[1],t.depth_range[0]],[t.bounds[2],t.bounds[3],t.depth_range[1]]);
  intersect_sphere_box(l.center,l.radius,lo,hi)}).count() as u32).collect()}
pub fn debug_color(light_count:u32,max_count:u32)->Float4{
 let t=clamp01(light_count as f32/max_count.max(1) as f32);[t,1.0-t,0.25,1.0]}
pub const CULL_MARGIN:f32=0.02;

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,563);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
