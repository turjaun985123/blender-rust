//! Topology Slide brush: drag/pinch/expand along topology.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/topology_slide.cc";
pub const ORIGINAL_LINES: u32 = 414;
pub const STATUS: &str = "written-partial: PBVH mesh/grids/BMesh node traversal, orig-data factor calculation, threading, bounds/undo tagging";

pub type Vec3=[f32;3];
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}

#[derive(Clone,Copy,Debug,PartialEq)]pub enum PbvhKind{Mesh,Grids,BMesh}
/// BRUSH_SLIDE_DEFORM_* values are brush.slide_deform_type upstream.
#[derive(Clone,Copy,Debug,PartialEq)]pub enum SlideDeformType{Drag,Pinch,Expand}
#[derive(Clone,Debug,Default)]
pub struct LocalData{pub positions:Vec<Vec3>,pub local_positions:Vec<Vec3>,pub factors:Vec<f32>,
 pub distances:Vec<f32>,pub neighbor_offsets:Vec<i32>,pub neighbor_data:Vec<i32>,pub translations:Vec<Vec3>}
pub fn calc_translation_directions(kind:SlideDeformType,location:Vec3,last_location:Vec3,
 positions:&[Vec3])->Vec<Vec3>{match kind{
  SlideDeformType::Drag=>vec![normalize(sub(location,last_location));positions.len()],
  SlideDeformType::Pinch=>positions.iter().map(|p|normalize(sub(location,*p))).collect(),
  SlideDeformType::Expand=>positions.iter().map(|p|normalize(sub(*p,location))).collect()}}
/// Only neighbors in the slide direction contribute, weighted by the
/// projected neighbor displacement along dir.
pub fn add_neighbor_influence(position:Vec3,dir:Vec3,neighbor:Vec3,translation:&mut Vec3){
 let disp=sub(neighbor,position);let ndir=normalize(disp);
 if dot(dir,ndir)>0.0{*translation=add(*translation,scale(ndir,dot(dir,disp)));}}
pub fn calc_neighbor_influence(all_positions:&[Vec3],positions:&[Vec3],
 neighbors:&[Vec<usize>],translations:&mut[Vec3]){
 for i in 0..positions.len(){let dir=translations[i];let mut fin=[0.0;3];
  for&n in &neighbors[i]{add_neighbor_influence(positions[i],dir,all_positions[n],&mut fin);}
  translations[i]=fin;}}
/// Returns false on first brush step of a symmetry pass (upstream early-out).
pub fn do_topology_slide_brush(kind:PbvhKind,deform:SlideDeformType,first_step:bool,
 location:Vec3,last_location:Vec3,bstrength:f32,positions:&mut[Vec3],
 neighbors:&[Vec<usize>],factors_in:&[f32],clip:impl Fn(usize,Vec3)->Vec3)->bool{
 let _=kind;if first_step{return false;}
 let snapshot=positions.to_vec();
 let mut factors=factors_in.to_vec();for f in &mut factors{*f*=bstrength;}
 let mut tr=calc_translation_directions(deform,location,last_location,&snapshot);
 calc_neighbor_influence(&snapshot,&snapshot,neighbors,&mut tr);
 for i in 0..positions.len(){let t=clip(i,scale(tr[i],factors[i]));positions[i]=add(positions[i],t);}
 true}
#[cfg(test)]mod tests{use super::*;
 #[test]fn drag_direction(){let d=calc_translation_directions(SlideDeformType::Drag,[2.0,0.0,0.0],[0.0;3],&[[0.0;3],[1.0,1.0,0.0]]);
  assert_eq!(d,vec![[1.0,0.0,0.0];2]);}
 #[test]fn pinch_expand_opposite(){let p=calc_translation_directions(SlideDeformType::Pinch,[0.0;3],[0.0;3],&[[1.0,0.0,0.0]]);
  let e=calc_translation_directions(SlideDeformType::Expand,[0.0;3],[0.0;3],&[[1.0,0.0,0.0]]);
  assert_eq!(p[0],[-1.0,0.0,0.0]);assert_eq!(e[0],[1.0,0.0,0.0]);}
 #[test]fn first_step_skips(){let mut p=vec![[0.0;3]];
  assert!(!do_topology_slide_brush(PbvhKind::Mesh,SlideDeformType::Drag,true,[1.0,0.0,0.0],[0.0;3],1.0,&mut p,&[vec![]],&[1.0],|_,t|t));}
 #[test]fn neighbor_behind_ignored(){let mut t=[0.0;3];
  add_neighbor_influence([0.0;3],[1.0,0.0,0.0],[-1.0,0.0,0.0],&mut t);assert_eq!(t,[0.0;3]);
  add_neighbor_influence([0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0],&mut t);assert_eq!(t,[2.0,0.0,0.0]);}}
/// Per-kind wrappers; grids/BMesh neighbor sources differ upstream only.
pub fn calc_faces(deform:SlideDeformType,loc:Vec3,last:Vec3,s:f32,p:&mut[Vec3],n:&[Vec<usize>],f:&[f32])->bool{
 do_topology_slide_brush(PbvhKind::Mesh,deform,false,loc,last,s,p,n,f,|_,t|t)}
pub fn calc_grids(deform:SlideDeformType,loc:Vec3,last:Vec3,s:f32,p:&mut[Vec3],n:&[Vec<usize>],f:&[f32])->bool{
 do_topology_slide_brush(PbvhKind::Grids,deform,false,loc,last,s,p,n,f,|_,t|t)}
pub fn calc_bmesh(deform:SlideDeformType,loc:Vec3,last:Vec3,s:f32,p:&mut[Vec3],n:&[Vec<usize>],f:&[f32])->bool{
 do_topology_slide_brush(PbvhKind::BMesh,deform,false,loc,last,s,p,n,f,|_,t|t)}
