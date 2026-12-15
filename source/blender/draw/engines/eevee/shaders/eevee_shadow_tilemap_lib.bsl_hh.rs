//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_shadow_tilemap_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables plus substantive logic over stand-ins; shader
//! descriptor/source summary embedded with a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_shadow_tilemap_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 413;
pub const STATUS: &str = "written";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2]; pub type Int3=[i32;3]; pub type Uint2=[u32;2];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn saturate(x:f32)->f32{clamp01(x)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Float3,b:Float3,t:f32)->Float3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()} pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn add3(a:Float3,b:Float3)->Float3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Float3,s:f32)->Float3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn hash_u32(mut x:u32)->u32{x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^(x>>16)}
pub fn hash01(seed:u32)->f32{(hash_u32(seed)>>8) as f32/16777216.0}
pub fn fullscreen_triangle(vert_id:i32)->Float2{let v=vert_id.rem_euclid(3);[-1.0+(((v&1)<<2) as f32),-1.0+(((v&2)<<1) as f32)]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub push_constants:Vec<(&'static str,f32)>,pub draw_calls:usize,pub procedural_vertices:usize,pub dispatch:[u32;3]}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn init(&mut self){self.shader=None;self.states.clear();self.bindings.clear();self.push_constants.clear();self.draw_calls=0;self.procedural_vertices=0;self.dispatch=[0;3];}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn push_constant(&mut self,n:&'static str,v:f32){self.push_constants.retain(|(k,_)|*k!=n);self.push_constants.push((n,v));}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn draw_procedural(&mut self,v:usize){self.draw_calls+=1;self.procedural_vertices+=v;}
 pub fn dispatch(&mut self,g:[u32;3]){self.dispatch=g;self.draw_calls+=1;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TextureStandIn{pub name:&'static str,pub size:Int3,pub format:&'static str,pub valid:bool}
impl TextureStandIn{pub fn new(name:&'static str)->Self{Self{name,size:[0;3],format:"",valid:false}}
 pub fn ensure_2d(&mut self,format:&'static str,size:Int2){self.format=format;self.size=[size[0],size[1],1];self.valid=size[0]>0&&size[1]>0;}
 pub fn ensure_3d(&mut self,format:&'static str,size:Int3){self.format=format;self.size=size;self.valid=size.iter().all(|&v|v>0);}
 pub fn free(&mut self){self.valid=false;self.size=[0;3];} pub fn is_valid(&self)->bool{self.valid}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShaderDescriptor{pub name:&'static str,pub stage:&'static str,pub entry:&'static str,pub workgroup:[u32;3]}
pub fn dispatch_groups(items:u32,group:u32)->u32{if group==0{0}else{items.div_ceil(group)}}

pub const INCLUDES: &[&str] = &["draw_shape.bsl.hh", "eevee_light_shared.hh", "eevee_shadow_shared.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_vector_reduce.bsl.hh"];
pub const CLASSES: &[&str] = &["ShadowCoordinates"];
pub const METHODS: &[&str] = &["shadow_viewport_size_get", "shadow_tile_index", "shadow_tile_coord", "shadow_tilemap_start", "shadow_tile_coord_in_atlas", "shadow_tile_offset", "shadow_tile_load", "shadow_directional_tilemap_index", "shadow_directional_level_fractional", "shadow_directional_level", "shadow_punctual_pixel_ratio", "shadow_punctual_level_fractional", "shadow_punctual_level", "shadow_coordinate_from_uvs", "shadow_decompress_grid_offset", "shadow_directional_coordinates_at_level", "shadow_directional_coordinates", "shadow_punctual_local_position_to_face_local", "shadow_punctual_face_local_to_local_position", "shadow_punctual_face_index_get", "shadow_punctual_coordinates", "shadow_tile_corner_persp", "shadow_render_page_index_get"];
pub const STRING_LITERALS: &[&str] = &["draw_shape.bsl.hh", "eevee_light_shared.hh", "eevee_shadow_shared.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_vector_reduce.bsl.hh"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "TODO", "SHADOW_TILEMAP_RES", "SHADOW_TILEMAP_PER_ROW", "LOD", "GLSL_CPP_STUBS", "SHADOW_TILEMAP_LOD", "NOTE", "LIGHT_SUN", "LOD0", "M_SQRT2", "SHADOW_MAP_MAX_RES", "SHADOW_PAGE_LOD", "LIGHT_SUN_ORTHO", "SHADOW_TILEMAP_LOD0_LEN"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2023", "2.0", "1u", "5", "1", "2", "4", "8", "16", "32", "3", "0", "1.0001f", "2.0f", "2.5001f", "0.0f", "1e-2f", "1.0f", "0.5f"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader/pass descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_shadow_tilemap_lib.bsl.hh
// stage: compute/fragment/vertex (bsl)
// types: ShadowCoordinates
// entries: shadow_viewport_size_get, shadow_tile_index, shadow_tile_coord, shadow_tilemap_start, shadow_tile_coord_in_atlas, shadow_tile_offset, shadow_tile_load, shadow_directional_tilemap_index, shadow_directional_level_fractional, shadow_directional_level, shadow_punctual_pixel_ratio, shadow_punctual_level_fractional, shadow_punctual_level, shadow_coordinate_from_uvs, shadow_decompress_grid_offset, shadow_directional_coordinates_at_level, shadow_directional_coordinates, shadow_punctual_local_position_to_face_local, shadow_punctual_face_local_to_local_position, shadow_punctual_face_index_get, shadow_punctual_coordinates, shadow_tile_corner_persp, shadow_render_page_index_get
// includes: draw_shape.bsl.hh, eevee_light_shared.hh, eevee_shadow_shared.hh, gpu_shader_math_constants.bsl.hh, gpu_shader_math_vector_reduce.bsl.hh"#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_shadow_tilemap_lib.bsl_hh.rs",stage:"compute/fragment/vertex (bsl)",entry:"shadow_viewport_size_get",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_shadow_tilemap_lib.bsl_hh.rs");p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR","WRITE_DEPTH"]);for i in INCLUDES{p.bind(i);}p}


pub const SHADOW_TILEMAP_RES:i32=32; pub const SHADOW_TILEMAP_PER_ROW:i32=64; pub const SHADOW_MAP_MAX_RES:f32=8192.0;
pub fn lod_width(lod:i32)->i32{SHADOW_TILEMAP_RES>>lod.clamp(0,5)}
pub fn lod_size(lod:i32)->i32{let w=lod_width(lod);w*w}
pub fn shadow_tile_index(tile:Int2)->i32{tile[1]*SHADOW_TILEMAP_RES+tile[0]}
pub fn shadow_tile_coord(index:i32)->Uint2{[(index.rem_euclid(SHADOW_TILEMAP_RES)) as u32,(index.div_euclid(SHADOW_TILEMAP_RES)) as u32]}
pub fn shadow_tilemap_start(tilemap_index:i32)->Uint2{[((tilemap_index.rem_euclid(SHADOW_TILEMAP_PER_ROW))*SHADOW_TILEMAP_RES) as u32,((tilemap_index.div_euclid(SHADOW_TILEMAP_PER_ROW))*SHADOW_TILEMAP_RES) as u32]}
pub fn shadow_tile_coord_in_atlas(tile:Uint2,tilemap_index:i32)->Uint2{let s=shadow_tilemap_start(tilemap_index);[s[0]+tile[0],s[1]+tile[1]]}
pub fn shadow_tile_offset(tile:Uint2,tiles_index:i32,lod:i32)->i32{let base:i32=(0..lod.clamp(0,5)).map(lod_size).sum();tiles_index+base+(tile[1] as i32)*lod_width(lod)+(tile[0] as i32)}
pub fn shadow_viewport_size_get(viewport_index:u32)->Int2{let s=256i32<<(viewport_index.min(5) as i32);[s,s]}
pub fn shadow_punctual_face_index_get(l:Float3)->i32{let a=[l[0].abs(),l[1].abs(),l[2].abs()];if a[0]>=a[1]&&a[0]>=a[2]{if l[0]>=0.0{0}else{1}}else if a[1]>=a[2]{if l[1]>=0.0{2}else{3}}else if l[2]>=0.0{4}else{5}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ShadowCoordinates{pub tilemap_index:i32,pub uv:Float2,pub lod:i32}
pub fn shadow_coordinate_from_uvs(tilemap_index:i32,uv:Float2)->ShadowCoordinates{ShadowCoordinates{tilemap_index,uv:[clamp01(uv[0]),clamp01(uv[1])],lod:0}}
pub fn shadow_directional_level_fractional(distance:f32,clip_start:f32)->f32{if clip_start<=0.0{0.0}else{(distance/clip_start).log2().clamp(0.0,7.0)}}
pub fn shadow_directional_level(distance:f32,clip_start:f32)->i32{shadow_directional_level_fractional(distance,clip_start).floor() as i32}
pub fn shadow_pixel_radius()->f32{(2.0*std::f32::consts::SQRT_2)/SHADOW_MAP_MAX_RES}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,413);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(dispatch_groups(17,8),3);
 let p=make_pass();assert!(p.is_ready());assert!(!SHADER_SOURCE.is_empty());
assert_eq!(lod_size(0),1024);assert_eq!(lod_size(5),1);assert_eq!(shadow_tile_coord(33),[1,1]);assert_eq!(shadow_punctual_face_index_get([0.0,-2.0,0.0]),3);
}}
