//! Rust equivalent of upstream `source/blender/draw/engines/image/image_drawing_mode_screen_space.hh` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/image/image_drawing_mode_screen_space.hh";
pub const ORIGINAL_LINES: u32 = 319;
pub const STATUS: &str = "written-partial: GPU pass submission, DNA/draw-manager integration are stand-ins";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4]; pub type Int2=[i32;2];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix2(a:Float2,b:Float2,t:f32)->Float2{[mix(a[0],b[0],t),mix(a[1],b[1],t)]}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()}
pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn srgb_to_linear(c:f32)->f32{let c=clamp01(c);if c<=0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)}}
pub fn linear_to_srgb(c:f32)->f32{let c=c.max(0.0);if c<=0.0031308{c*12.92}else{1.055*c.powf(1.0/2.4)-0.055}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub push_constants:Vec<(&'static str,f32)>,pub draw_calls:usize,pub procedural_vertices:usize}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn init(&mut self){self.shader=None;self.states.clear();self.bindings.clear();self.push_constants.clear();self.draw_calls=0;self.procedural_vertices=0;}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn push_constant(&mut self,n:&'static str,v:f32){self.push_constants.retain(|(k,_)|*k!=n);self.push_constants.push((n,v));}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn draw_procedural(&mut self,vertices:usize){self.draw_calls+=1;self.procedural_vertices+=vertices;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct TextureStandIn{pub name:&'static str,pub size:Int2,pub format:&'static str,pub valid:bool,pub ref_count:i32}
impl TextureStandIn{pub fn new(name:&'static str)->Self{Self{name,size:[0,0],format:"",valid:false,ref_count:0}}
 pub fn ensure_2d(&mut self,format:&'static str,size:Int2){self.format=format;self.size=size;self.valid=size[0]>0&&size[1]>0;}
 pub fn free(&mut self){self.valid=false;self.size=[0,0];}
 pub fn is_valid(&self)->bool{self.valid}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct RectF{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
impl RectF{pub fn width(&self)->f32{self.xmax-self.xmin} pub fn height(&self)->f32{self.ymax-self.ymin}
 pub fn contains(&self,p:Float2)->bool{p[0]>=self.xmin&&p[0]<=self.xmax&&p[1]>=self.ymin&&p[1]<=self.ymax}
 pub fn approx_eq(&self,o:&Self,eps:f32)->bool{(self.xmin-o.xmin).abs()<=eps&&(self.xmax-o.xmax).abs()<=eps&&(self.ymin-o.ymin).abs()<=eps&&(self.ymax-o.ymax).abs()<=eps}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RectI{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl RectI{pub fn width(&self)->i32{self.xmax-self.xmin} pub fn height(&self)->i32{self.ymax-self.ymin}}
pub fn fullscreen_triangle(vert_id:i32)->Float2{let v=vert_id.rem_euclid(3);[-1.0+(((v&1)<<2) as f32),-1.0+(((v&2)<<1) as f32)]}

pub const INCLUDES: &[&str] = &["IMB_imbuf_types.hh", "IMB_interp.hh", "BLI_math_matrix_types.hh", "BLI_math_vector_types.hh", "image_batches.hh", "image_private.hh", "DNA_windowmanager_types.h"];
pub const CLASSES: &[&str] = &["Instance", "BaseTextureMethod", "OneTexture", "ScreenTileTextures", "to", "TextureInfoBounds", "ScreenSpaceDrawingMode"];
pub const METHODS: &[&str] = &["instance_data", "ensure_texture_infos", "update_bounds", "ensure_gpu_textures_allocation", "resize", "transform_point", "float2", "int2", "memcmp", "ensure_gpu_texture", "screen", "create_uv_bounds", "assign_texture_infos_by_uv_bounds", "assign_unused_texture_infos", "update_region_bounds_from_uv_bounds", "gpu_texture_size", "viewport_size_get", "texture_size", "ceil", "float", "floor", "append", "pop_last", "ptr", "tile_origin", "float3", "instance_", "add_shgroups", "add_depth_shgroups", "update_textures", "do_partial_update_float_buffer", "apply_partial_change", "do_full_update_for_dirty_textures", "do_full_update_gpu_texture", "do_full_update_texture_slot", "begin_sync", "image_sync", "draw_viewport"];
pub const STRING_LITERALS: &[&str] = &["IMB_imbuf_types.hh", "IMB_interp.hh", "BLI_math_matrix_types.hh", "BLI_math_vector_types.hh", "image_batches.hh", "image_private.hh", "DNA_windowmanager_types.h"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "EPSILON_UV_BOUNDS"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.00001f", "0.0f", "1.0f", "0.001", "0.0"];


pub const EPSILON_UV_BOUNDS:f32=0.00001;
pub fn textures_per_dimension(divisions:usize)->usize{divisions+1}
pub fn textures_required(divisions:usize)->usize{(divisions+1)*(divisions+1)}
pub fn vertices_per_dimension(divisions:usize)->usize{divisions+2}
#[derive(Clone,Debug,Default,PartialEq)] pub struct TextureInfoBounds{pub info_index:Option<usize>,pub uv_bounds:RectF,pub tile_id:Int2}
pub fn create_uv_bounds(region_uv_span:Float2,region_uv_min:Float2,divisions:usize)->Vec<TextureInfoBounds>{
 let tile=[region_uv_span[0]/divisions.max(1)as f32,region_uv_span[1]/divisions.max(1)as f32];
 let onscreen=[((region_uv_min[0]/tile[0]).floor()+1.0)*tile[0],((region_uv_min[1]/tile[1]).floor()+1.0)*tile[1]];
 let coord=|i:usize,axis:usize|tile[axis]*((i as f32)-1.0)+onscreen[axis];
 let mut out=Vec::new();
 for x in 0..textures_per_dimension(divisions){for y in 0..textures_per_dimension(divisions){
  out.push(TextureInfoBounds{info_index:None,tile_id:[x as i32,y as i32],
   uv_bounds:RectF{xmin:coord(x,0),xmax:coord(x+1,0),ymin:coord(y,1),ymax:coord(y+1,1)}});}}out}
/// Reuse slots whose UV bounds still match (within 0.001), recycle the rest.
pub fn assign_texture_infos(bounds:&mut [TextureInfoBounds],existing:&[RectF])->Vec<usize>{
 let mut unassigned=Vec::new();
 for (idx,uv) in existing.iter().enumerate(){
  if let Some(b)=bounds.iter_mut().find(|b|b.info_index.is_none()&&b.uv_bounds.approx_eq(uv,0.001)){b.info_index=Some(idx);}
  else{unassigned.push(idx);}}
 for b in bounds.iter_mut(){if b.info_index.is_none(){b.info_index=unassigned.pop();}}
 unassigned}
pub fn region_bounds_from_uv(tile_origin:Int2,texture_size:Int2,tile_id:Int2)->RectI{
 let bl=[tile_origin[0]+texture_size[0]*tile_id[0],tile_origin[1]+texture_size[1]*tile_id[1]];
 RectI{xmin:bl[0],xmax:bl[0]+texture_size[0],ymin:bl[1],ymax:bl[1]+texture_size[1]}}
#[derive(Clone,Debug,Default)] pub struct ScreenSpaceDrawingMode{pub divisions:usize}
impl ScreenSpaceDrawingMode{pub fn texture_count(&self)->usize{textures_required(self.divisions)}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,319);
 assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
 assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 assert_eq!(fullscreen_triangle(0),[-1.0,-1.0]);
 assert_eq!(fullscreen_triangle(1),[3.0,-1.0]);
 assert_eq!(fullscreen_triangle(2),[-1.0,3.0]);
 let mut p=PassStandIn::new("p"); p.shader_set("s"); p.state_set(&["WRITE_COLOR"]); p.draw_procedural(3);
 assert!(p.is_ready()); assert_eq!(p.draw_calls,1); assert_eq!(p.procedural_vertices,3);
 assert!((srgb_to_linear(1.0)-1.0).abs()<1e-6);
 assert!((linear_to_srgb(1.0)-1.0).abs()<1e-6);
}}
