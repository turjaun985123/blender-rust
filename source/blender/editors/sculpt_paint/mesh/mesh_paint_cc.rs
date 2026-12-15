//! Mode toggling, stroke symmetry/tiling/feathering, stroke cache init, BVH gather.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/mesh_paint.cc";
pub const ORIGINAL_LINES: u32 = 515;
pub const STATUS: &str = "written-partial: DNA/BKE session, cursor and depsgraph side effects as stand-in state; PBVH search as bounds test";

pub type Vec3=[f32;3];
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}

use std::f32::consts::PI;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ObjectMode{VertexPaint,WeightPaint,Sculpt,TexturePaint}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum PaintMode{Vertex,Weight,Sculpt,Texture3D}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum FalloffShape{Sphere,Tube}
pub const PAINT_SYMMETRY_FEATHER:u32=1<<3;
pub const PAINT_TILE_X:u32=1<<4; // tile flags are consecutive X,Y,Z upstream
pub const ME_SYMMETRY_RADIAL:u32=1<<3;
#[derive(Clone,Debug,Default)]
pub struct Paint{pub symmetry_flags:u32,pub tile_offset:[f32;3],
 pub average_stroke_counter:i32,pub last_stroke_valid:bool,pub stroke_location:Vec3}
#[derive(Clone,Debug,Default)]
pub struct MeshSymmetry{pub symmetry:u32,pub radial_symmetry:[i32;3]}
#[derive(Clone,Debug,Default)]
pub struct StrokeCache{pub bstrength:f32,pub base_brush_strength:f32,pub feather:f32,
 pub mirror_symmetry_pass:u32,pub radial_symmetry_pass:i32,pub tile_pass:i32,
 pub location:Vec3,pub location_symm:Vec3,pub last_location_symm:Vec3,
 pub initial_location_symm:Vec3,pub initial_location:Vec3,pub plane_offset:Vec3,
 pub radius:f32,pub radius_squared:f32,pub view_normal:Vec3,pub view_normal_symm:Vec3,
 pub initial_mouse:[f32;2],pub mouse:[f32;2],pub mouse_event:[f32;2],pub first_time:bool,
 pub initial_normal:Vec3,pub initial_normal_symm:Vec3}
#[derive(Clone,Debug,Default)]
pub struct Session{pub mode:Option<ObjectMode>,pub cache:Option<StrokeCache>,
 pub cursor_location:Vec3,pub cursor_normal:Vec3,pub cursor_sampled_normal:Option<Vec3>}
#[derive(Clone,Debug,Default)]
pub struct ObjectState{pub mode_flags:u32,pub session:Option<Session>,
 pub bounds_min:Vec3,pub bounds_max:Vec3,pub object_to_world_translation:Vec3,
 pub edit_paint_face_sel:bool,pub edit_paint_vert_sel:bool}
pub fn mode_flag(m:ObjectMode)->u32{match m{ObjectMode::VertexPaint=>1<<5,
 ObjectMode::WeightPaint=>1<<6,ObjectMode::Sculpt=>1<<7,ObjectMode::TexturePaint=>1<<8}}
pub fn paint_mode(m:ObjectMode)->PaintMode{match m{ObjectMode::VertexPaint=>PaintMode::Vertex,
 ObjectMode::WeightPaint=>PaintMode::Weight,ObjectMode::Sculpt=>PaintMode::Sculpt,
 ObjectMode::TexturePaint=>PaintMode::Texture3D}}
/// Cursor poll fn per mode (vertex/weight/brush/image-tools upstream).
pub fn cursor_poll_name(m:ObjectMode)->&'static str{match m{
 ObjectMode::VertexPaint=>"vertex_paint_poll",ObjectMode::WeightPaint=>"weight_paint_poll",
 ObjectMode::Sculpt=>"brush_cursor_poll",ObjectMode::TexturePaint=>"ED_image_tools_paint_poll"}}
pub fn ensure_valid_pivot(ob:&ObjectState,paint:&mut Paint,has_pbvh:bool){
 if !has_pbvh{return;}
 if paint.average_stroke_counter==0||!paint.last_stroke_valid{
  let center=scale(add(ob.bounds_min,ob.bounds_max),0.5);
  paint.stroke_location=add(center,ob.object_to_world_translation);}}
pub fn mode_enter_generic(ob:&mut ObjectState,paint:&mut Paint,mode:ObjectMode){
 ob.mode_flags|=mode_flag(mode);
 // Free any previous session/cache, then init fresh session.
 ob.session=Some(Session{mode:Some(mode),..Default::default()});
 ensure_valid_pivot(ob,paint,true);}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum FlushKind{None,Face,Vert}
pub fn mode_exit_generic(ob:&mut ObjectState,mode:ObjectMode)->FlushKind{
 ob.mode_flags&=!mode_flag(mode);
 let flush=if matches!(mode,ObjectMode::VertexPaint|ObjectMode::WeightPaint){
  if ob.edit_paint_face_sel{FlushKind::Face}
  else if ob.edit_paint_vert_sel{FlushKind::Vert}else{FlushKind::None}}
  else{FlushKind::None};
 if let Some(s)=&mut ob.session{s.cache=None;}
 ob.session=None;flush}
pub fn is_symmetry_iteration_valid(i:u32,symm:u32)->bool{i&!symm==0}
pub fn symmetry_flip(mut p:Vec3,symm:u32)->Vec3{for a in 0..3{if symm&(1<<a)!=0{p[a]=-p[a];}}p}
pub fn rotate_axis(p:Vec3,axis:u8,angle:f32)->Vec3{let(c,s)=(angle.cos(),angle.sin());
 match axis{b'X'=>[p[0],c*p[1]-s*p[2],s*p[1]+c*p[2]],
  b'Y'=>[c*p[0]+s*p[2],p[1],-s*p[0]+c*p[2]],
  _=>[c*p[0]-s*p[1],s*p[0]+c*p[1],p[2]]}}
/// cache_calc_brushdata_symm stand-in: flip (+ radial rotate) locations.
pub fn cache_calc_brushdata_symm(cache:&mut StrokeCache,symm:u32,axis:u8,angle:f32){
 let flip=|p:Vec3|{let q=symmetry_flip(p,symm);if axis!=0{rotate_axis(q,axis,angle)}else{q}};
 cache.location_symm=flip(cache.location);
 cache.last_location_symm=flip(cache.initial_location);
 cache.initial_location_symm=flip(cache.initial_location);
 cache.view_normal_symm=flip(cache.view_normal);}
fn radial_passes(mesh:&MeshSymmetry,axis:u8)->Vec<(i32,f32)>{
 if mesh.symmetry&ME_SYMMETRY_RADIAL==0{return Vec::new();}
 let n=mesh.radial_symmetry[(axis-b'X')as usize];
 (1..n).map(|i|(i,2.0*PI*i as f32/n as f32)).collect()}
pub fn do_symmetrical_brush_actions(cache:&mut StrokeCache,mesh:&MeshSymmetry,symm:u32,
 action:&mut dyn FnMut(&mut StrokeCache)){
 cache.bstrength=cache.base_brush_strength;
 for i in 0..=symm{if !is_symmetry_iteration_valid(i,symm){continue;}
  cache.mirror_symmetry_pass=i;cache.radial_symmetry_pass=0;
  cache_calc_brushdata_symm(cache,i,0,0.0);action(cache);
  for axis in [b'X',b'Y',b'Z']{for(pass,angle)in radial_passes(mesh,axis){
   cache.radial_symmetry_pass=pass;cache_calc_brushdata_symm(cache,i,axis,angle);action(cache);}}}}
pub fn calc_overlap(cache:&StrokeCache,symm:u32,axis:u8,angle:f32)->f32{
 let mut mirror=symmetry_flip(cache.location,symm);
 if axis!=0{mirror=rotate_axis(mirror,axis,angle);}
 let d=sub(mirror,cache.location);let distsq=dot(d,d);
 if distsq<=4.0*cache.radius_squared{(2.0*cache.radius-distsq.sqrt())/(2.0*cache.radius)}else{0.0}}
pub fn calc_symmetry_feather(paint:&Paint,symm:u32,mesh:&MeshSymmetry,cache:&StrokeCache)->f32{
 if paint.symmetry_flags&PAINT_SYMMETRY_FEATHER==0{return 1.0;}
 let mut overlap=0.0;
 for i in 0..=symm{if !is_symmetry_iteration_valid(i,symm){continue;}
  overlap+=calc_overlap(cache,i,0,0.0);
  for axis in [b'X',b'Y',b'Z']{for(_,angle)in radial_passes(mesh,axis){
   overlap+=calc_overlap(cache,i,axis,angle);}}}
 1.0/overlap}
pub fn do_tiled(cache:&mut StrokeCache,paint:&Paint,bb_min:Vec3,bb_max:Vec3,
 action:&mut dyn FnMut(&mut StrokeCache)){
 let radius=cache.radius;let step=paint.tile_offset;
 let org=cache.location_symm;let orig_last=cache.last_location_symm;
 let orig_init=cache.initial_location_symm;
 let mut start=[0i32;3];let mut end=[0i32;3];
 for dim in 0..3{
  if paint.symmetry_flags&(PAINT_TILE_X<<dim)!=0&&step[dim]>0.0{
   start[dim]=((bb_min[dim]-org[dim]-radius)/step[dim])as i32;
   end[dim]=((bb_max[dim]-org[dim]+radius)/step[dim])as i32;}}
 cache.tile_pass=0;action(cache);
 for x in start[0]..=end[0]{for y in start[1]..=end[1]{for z in start[2]..=end[2]{
  let cur=[x,y,z];if cur==[0,0,0]{continue;}
  cache.tile_pass+=1;
  for dim in 0..3{let off=cur[dim]as f32*step[dim];
   cache.plane_offset[dim]=off;cache.location_symm[dim]=off+org[dim];
   cache.initial_location_symm[dim]=off+orig_init[dim];
   cache.last_location_symm[dim]=off+orig_last[dim];}
  action(cache);}}}}
pub fn do_symmetrical_brush_actions_with_tiling_and_feathering(cache:&mut StrokeCache,
 paint:&Paint,mesh:&MeshSymmetry,symm:u32,bb_min:Vec3,bb_max:Vec3,
 action:&mut dyn FnMut(&mut StrokeCache)){
 cache.feather=calc_symmetry_feather(paint,symm,mesh,cache);
 cache.bstrength=cache.base_brush_strength*cache.feather;
 for i in 0..=symm{if !is_symmetry_iteration_valid(i,symm){continue;}
  cache.mirror_symmetry_pass=i;cache.radial_symmetry_pass=0;
  cache_calc_brushdata_symm(cache,i,0,0.0);
  do_tiled(cache,paint,bb_min,bb_max,action);
  for axis in [b'X',b'Y',b'Z']{for(pass,angle)in radial_passes(mesh,axis){
   cache.radial_symmetry_pass=pass;cache_calc_brushdata_symm(cache,i,axis,angle);
   do_tiled(cache,paint,bb_min,bb_max,action);}}}}
pub fn stroke_cache_common_init(cache:&mut StrokeCache,session:&Session,mval:[f32;2],view_normal:Vec3){
 cache.initial_mouse=mval;cache.mouse=mval;cache.mouse_event=mval;cache.first_time=true;
 cache.view_normal=normalize(view_normal);
 cache.initial_location_symm=session.cursor_location;
 cache.initial_location=session.cursor_location;
 let n=session.cursor_sampled_normal.unwrap_or(session.cursor_normal);
 cache.initial_normal_symm=n;cache.initial_normal=n;}
/// gather_brush_nodes: sphere or tube (cylinder) bounds test per node.
pub fn gather_brush_nodes(nodes:&[(Vec3,Vec3)],ignored:&[bool],shape:FalloffShape,
 location:Vec3,view_normal:Vec3,radius:f32)->Vec<usize>{
 nodes.iter().enumerate().filter(|(i,(mn,mx))|{
  if ignored.get(*i).copied().unwrap_or(false){return false;}
  let center=scale(add(*mn,*mx),0.5);let half=length(sub(*mx,*mn))*0.5;
  let d=sub(center,location);
  let dist=match shape{FalloffShape::Sphere=>length(d),
   FalloffShape::Tube=>length(sub(d,scale(view_normal,dot(d,view_normal))))};
  dist<=radius+half}).map(|(i,_)|i).collect()}
#[cfg(test)]mod tests{use super::*;
 #[test]fn enter_exit(){let mut ob=ObjectState::default();let mut p=Paint::default();
  mode_enter_generic(&mut ob,&mut p,ObjectMode::Sculpt);
  assert!(ob.session.is_some());assert_eq!(mode_exit_generic(&mut ob,ObjectMode::Sculpt),FlushKind::None);
  assert!(ob.session.is_none());}
 #[test]fn symmetry_passes(){let mut c=StrokeCache{base_brush_strength:2.0,..Default::default()};
  let mesh=MeshSymmetry::default();let mut n=0;
  do_symmetrical_brush_actions(&mut c,&mesh,3,&mut|c|{n+=1;assert_eq!(c.bstrength,2.0);});
  assert_eq!(n,4);} // 0,1,2,3 all valid for symm=3
 #[test]fn feather_off_is_one(){let p=Paint::default();let c=StrokeCache{radius:1.0,radius_squared:1.0,..Default::default()};
  assert_eq!(calc_symmetry_feather(&p,1,&MeshSymmetry::default(),&c),1.0);}
 #[test]fn overlap_center(){let c=StrokeCache{radius:1.0,radius_squared:1.0,..Default::default()};
  assert!((calc_overlap(&c,1,0,0.0)-1.0).abs()<1e-6);}
 #[test]fn tiling_counts(){let mut c=StrokeCache{radius:0.1,..Default::default()};
  let p=Paint{symmetry_flags:PAINT_TILE_X,tile_offset:[1.0,0.0,0.0],..Default::default()};
  let mut n=0;do_tiled(&mut c,&p,[-1.0;3],[1.0;3],&mut|_|n+=1);assert_eq!(n,3);}}
