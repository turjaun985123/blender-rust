//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 337;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "shared DOF helpers: HDR colour weight, CoC selection/bilateral weights, CoC from depth, foreground/background layer weights, sample weights, CoC tile packing, fast-gather decision, square-ring offsets";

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

pub const DOF_LAYER_THRESHOLD:f32=4.0;
pub const DOF_LAYER_OFFSET_FG:f32=1.5;
pub const DOF_LAYER_OFFSET:f32=1.0;
pub const DOF_TILE_LARGE_COC:f32=1024.0;
pub const QUAD_OFFSETS_U:[UVec2;4]=[[0,1],[1,1],[1,0],[0,0]];
pub const QUAD_OFFSETS:[Vec2;4]=[[0.0,1.0],[1.0,1.0],[1.0,0.0],[0.0,0.0]];
/// Weight favouring bright HDR samples so they spread into the bokeh.
pub fn dof_hdr_color_weight(color:Vec4)->f32{
 let luma=color[0]*0.2126+color[1]*0.7152+color[2]*0.0722;
 1.0/(1.0+luma.max(0.0))}
/// Pick the CoC with largest magnitude (sign preserved).
pub fn dof_coc_select(cocs:Vec4)->f32{
 cocs.into_iter().fold(0.0f32,|a,c|if c.abs()>a.abs(){c}else{a})}
/// Bilateral weights from CoC similarity (scale 4 as in the shader).
pub fn dof_bilateral_coc_weights(cocs:Vec4)->Vec4{
 let center=dof_coc_select(cocs);let mut w=[0.0;4];
 for i in 0..4{let d=(cocs[i]-center)*4.0;w[i]=(-d*d).exp();}
 w}
pub fn dof_bilateral_color_weights(colors:[Vec4;4])->Vec4{
 let mut w=[0.0;4];
 for i in 0..4{w[i]=dof_hdr_color_weight(colors[i]);}
 w}
/// Circle of confusion (pixels, signed: negative foreground) from view depth.
pub fn dof_coc_from_depth(view_depth:f32,focus_distance:f32,coc_scale:f32,max_coc:f32)->f32{
 if view_depth<=1e-6{return -max_coc;}
 ((view_depth-focus_distance)/view_depth*coc_scale).clamp(-max_coc,max_coc)}
/// Layer membership weight: foreground below -threshold, background above.
pub fn dof_layer_weight(coc:f32,is_foreground:bool,is_resolve:bool)->f32{
 let offset=if is_foreground{DOF_LAYER_OFFSET_FG}else{DOF_LAYER_OFFSET};
 let _=is_resolve;
 if is_foreground{saturate((-coc-DOF_LAYER_THRESHOLD+offset)/offset.max(1e-6))}
 else{saturate((coc-DOF_LAYER_THRESHOLD+offset)/offset.max(1e-6))}}
pub fn dof_layer_weight4(coc:Vec4,is_foreground:bool)->Vec4{
 let mut w=[0.0;4];for i in 0..4{w[i]=dof_layer_weight(coc[i],is_foreground,false);}w}
/// Sample weight grows with CoC area, floored at a 1px CoC.
pub fn dof_sample_weight(coc:f32)->f32{let c=coc.abs().max(1.0);1.0/(c*c)}
pub fn dof_sample_weight4(coc:Vec4)->Vec4{
 let mut w=[0.0;4];for i in 0..4{w[i]=dof_sample_weight(coc[i]);}w}
#[derive(Clone,Copy,Debug,Default)]
pub struct CocTile{pub fg_min:f32,pub fg_max:f32,pub bg_min:f32,pub bg_max:f32}
impl CocTile{
 pub fn from_cocs(cocs:&[f32])->Self{
  let mut t=CocTile{fg_min:0.0,fg_max:0.0,bg_min:0.0,bg_max:0.0};
  for &c in cocs{if c<0.0{t.fg_min=t.fg_min.min(c);t.fg_max=t.fg_max.max(c.abs());}
   else{t.bg_min=if t.bg_min==0.0{c}else{t.bg_min.min(c)};t.bg_max=t.bg_max.max(c);}}
  t}
 pub fn pack(&self)->(Vec3,Vec3){([self.fg_min,self.fg_max,0.0],[self.bg_min,self.bg_max,0.0])}
 pub fn is_large(&self)->bool{self.fg_max>=DOF_TILE_LARGE_COC||self.bg_max>=DOF_TILE_LARGE_COC}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct CocTilePrediction{pub do_foreground:bool,pub do_background:bool,pub do_fast_gather:bool}
pub fn dof_do_fast_gather(max_abs_coc:f32,fast_threshold:f32,is_foreground:bool,is_resolve:bool)->bool{
 let _=(is_foreground,is_resolve);max_abs_coc<=fast_threshold}
pub fn predict_tile(tile:&CocTile,fast_threshold:f32)->CocTilePrediction{
 CocTilePrediction{do_foreground:tile.fg_max>0.5,do_background:tile.bg_max>0.5,
  do_fast_gather:dof_do_fast_gather(tile.fg_max.max(tile.bg_max),fast_threshold,false,false)}}
/// Offset of sample `sample_id` on a square ring of the given radius:
/// walks the perimeter starting at the top edge.
pub fn dof_square_ring_sample_offset(ring_distance:i32,sample_id:i32)->IVec2{
 if ring_distance<=0{return [0,0];}
 let side=ring_distance*2;let perim=side*4;let id=sample_id.rem_euclid(perim);
 let (edge,t)=(id/side,id%side);
 match edge{0=>[-ring_distance+t,ring_distance],1=>[ring_distance,ring_distance-t],
  2=>[ring_distance-t,-ring_distance],_=>[-ring_distance,-ring_distance+t]}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn coc_sign(){assert!(dof_coc_from_depth(2.0,5.0,100.0,50.0)<0.0);
  assert!(dof_coc_from_depth(10.0,5.0,100.0,50.0)>0.0);}
 #[test] fn ring_on_perimeter(){for id in 0..16{let o=dof_square_ring_sample_offset(2,id);
  assert_eq!(o[0].abs().max(o[1].abs()),2);}}
 #[test] fn select_largest(){assert_eq!(dof_coc_select([1.0,-7.0,3.0,0.0]),-7.0);}}
