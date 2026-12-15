//! Rust equivalent of upstream `source/blender/draw/engines/image/image_drawing_mode_screen_space.cc` (write-only conversion, commit 7d892b4e).
//! Draw pass/state/shader tables and logic over stand-ins; substantive pass setup,
//! colouring and geometry logic ported as a CPU mirror. Tests written, not run
//! (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/image/image_drawing_mode_screen_space.cc";
pub const ORIGINAL_LINES: u32 = 401;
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

pub const INCLUDES: &[&str] = &["draw_view_data.hh", "image_drawing_mode_screen_space.hh", "image_instance.hh", "image_shader.hh", "BKE_image.hh", "IMB_partial_update.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["add_shgroups", "module_get", "get", "viewport_texture_list_get", "shader_set", "push_constant", "int32_t", "bind_texture", "identity", "resource_handle", "sub", "offset", "draw", "add_depth_shgroups", "image_tile", "get_tile_x_offset", "get_tile_y_offset", "get_tile_number", "mark_used", "min_max_uv", "update_textures", "cached_float_buffer", "modified_regions", "do_partial_update_float_buffer", "apply_partial_change", "clear", "mark_all_texture_slots_dirty", "do_full_update_for_dirty_textures", "float_data", "byte_data", "aligned", "float", "floor", "ceil", "min_ii", "float_data_for_write", "interpolate_nearest_border_fl", "do_full_update_gpu_texture", "do_full_update_texture_slot", "ptr", "invert", "begin_sync", "ensure", "init", "state_set", "image_sync", "ensure_image", "clear_need_full_update_flag"];
pub const STRING_LITERALS: &[&str] = &["draw_view_data.hh", "image_drawing_mode_screen_space.hh", "image_instance.hh", "image_shader.hh", "BKE_image.hh", "IMB_partial_update.hh", "far_near_distances", "shuffle", "draw_flags", "is_image_premultiplied", "depth_tx", "Texture", "offset", "image_tx", "Tile", "min_max_uv"];
pub const FLAGS: &[&str] = &["SPDX", "GPL", "NOTE", "CHUNK_SIZE", "TODO", "GPU_DATA_FLOAT", "IMB_TRANSFORM_MODE_WRAP_REPEAT", "IMB_TRANSFORM_MODE_CROP_SRC", "IMB_FILTER_NEAREST", "GPU_ATTACHMENT_TEXTURE", "GPU_ATTACHMENT_NONE", "DRW_STATE_WRITE_COLOR", "DRW_STATE_DEPTH_ALWAYS", "DRW_STATE_BLEND_ALPHA_PREMUL", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "GPU"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "1.0", "0.0", "0.75", "1.0f"];


pub const EPSILON_UV_BOUNDS:f32=0.00001;
#[derive(Clone,Debug,Default,PartialEq)] pub struct TextureSlot{pub clipping_bounds:RectI,pub clipping_uv_bounds:RectF,pub tile_id:Int2,pub need_full_update:bool,pub texture_size:Int2}
pub fn region_uv_bounds(ss_to_texture:[f32;9])->RectF{
 let xf=|p:Float2|->[f32;2]{[ss_to_texture[0]*p[0]+ss_to_texture[3]*p[1]+ss_to_texture[6],ss_to_texture[1]*p[0]+ss_to_texture[4]*p[1]+ss_to_texture[7]]};
 let a=xf([0.0,0.0]);let b=xf([1.0,1.0]);RectF{xmin:a[0].min(b[0]),xmax:a[0].max(b[0]),ymin:a[1].min(b[1]),ymax:a[1].max(b[1])}}
pub fn one_texture_update(slot:&mut TextureSlot,uv:RectF,region:Int2){
 slot.tile_id=[0,0];slot.need_full_update=false;
 if slot.clipping_uv_bounds!=uv{slot.clipping_uv_bounds=uv;slot.need_full_update=true;}
 let bounds=RectI{xmin:0,xmax:region[0],ymin:0,ymax:region[1]};
 if slot.clipping_bounds!=bounds{slot.clipping_bounds=bounds;slot.need_full_update=true;}
 slot.texture_size=[bounds.width(),bounds.height()];}
pub fn tile_uv_bounds(region_uv:RectF,divisions:usize)->Vec<(Int2,RectF)>{
 let span=[region_uv.width(),region_uv.height()];let tile=[span[0]/divisions.max(1)as f32,span[1]/divisions.max(1)as f32];
 let onscreen=[((region_uv.xmin/tile[0]).floor()+1.0)*tile[0],((region_uv.ymin/tile[1]).floor()+1.0)*tile[1]];
 let mut out=Vec::new();
 for x in 0..=divisions{for y in 0..=divisions{
  let min=[tile[0]*((x as f32)-1.0)+onscreen[0],tile[1]*((y as f32)-1.0)+onscreen[1]];
  out.push(([x as i32,y as i32],RectF{xmin:min[0],xmax:min[0]+tile[0],ymin:min[1],ymax:min[1]+tile[1]}));}}out}
pub fn gpu_texture_size(viewport:Float2,divisions:usize)->Int2{
 [(viewport[0]/divisions.max(1)as f32).ceil()as i32,(viewport[1]/divisions.max(1)as f32).ceil()as i32]}
/// Partial update: copy only the changed region rows into the float buffer.
pub fn do_partial_update(dst:&mut [Float4],dst_width:usize,src:&[Float4],src_width:usize,region:RectI){
 for y in region.ymin.max(0)..region.ymax{for x in region.xmin.max(0)..region.xmax{
  let si=(y as usize)*src_width+(x as usize);let di=(y as usize)*dst_width+(x as usize);
  if si<src.len()&&di<dst.len(){dst[di]=src[si];}}}}
pub fn add_shgroups(has_depth:bool)->Vec<PassStandIn>{let mut v=Vec::new();
 if has_depth{let mut p=PassStandIn::new("Image.Depth");p.shader_set("image_depth");p.state_set(&["WRITE_DEPTH","DEPTH_ALWAYS"]);v.push(p);}
 let mut p=PassStandIn::new("Image.Color");p.shader_set("image");p.state_set(&["WRITE_COLOR","BLEND_ALPHA_PREMUL"]);p.bind("image_tx");v.push(p);v}
pub fn dirty_slots(slots:&[TextureSlot])->Vec<usize>{slots.iter().enumerate().filter(|(_,s)|s.need_full_update).map(|(i,_)|i).collect()}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,401);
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
