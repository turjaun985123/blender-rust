//! Thumb brush: flatten grab delta onto tangent plane.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/thumb.cc";
pub const ORIGINAL_LINES: u32 = 263;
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
#[derive(Clone,Debug,Default)]
pub struct LocalData{pub local_positions:Vec<Vec3>,pub factors:Vec<f32>,pub distances:Vec<f32>,pub translations:Vec<Vec3>}
/// offset = cross(cross(normal, grab_delta), normal) * bstrength
/// i.e. grab delta projected onto the plane perpendicular to normal.
pub fn thumb_offset(normal:Vec3,grab_delta:Vec3,bstrength:f32)->Vec3{
 scale(cross(cross(normal,grab_delta),normal),bstrength)}
pub fn translations_from_offset_and_factors(offset:Vec3,factors:&[f32])->Vec<Vec3>{
 factors.iter().map(|f|scale(offset,*f)).collect()}
/// One node (faces/grids/BMesh share this core; orig positions/normals
/// feed factor calculation upstream, factors arrive precomputed).
pub fn calc_node(positions:&mut[Vec3],offset:Vec3,factors:&[f32],clip:impl Fn(usize,Vec3)->Vec3){
 let tr=translations_from_offset_and_factors(offset,factors);
 for i in 0..positions.len(){positions[i]=add(positions[i],clip(i,tr[i]));}}
pub fn do_thumb_brush(kind:PbvhKind,normal:Vec3,grab_delta:Vec3,bstrength:f32,
 nodes:&mut[Vec<Vec3>],node_factors:&[Vec<f32>],clip:impl Fn(usize,Vec3)->Vec3)->Vec3{
 let _=kind;let offset=thumb_offset(normal,grab_delta,bstrength);
 for (node,factors) in nodes.iter_mut().zip(node_factors){calc_node(node,offset,factors,&clip);}
 offset}
#[cfg(test)]mod tests{use super::*;
 #[test]fn offset_is_tangential(){let o=thumb_offset([0.0,0.0,1.0],[1.0,0.0,5.0],2.0);
  assert!((o[0]-2.0).abs()<1e-6&&o[2].abs()<1e-6);}
 #[test]fn parallel_grab_no_move(){assert_eq!(thumb_offset([0.0,0.0,1.0],[0.0,0.0,3.0],1.0),[0.0;3]);}
 #[test]fn factors_scale(){let mut n=vec![vec![[0.0;3],[0.0;3]]];
  do_thumb_brush(PbvhKind::Grids,[0.0,0.0,1.0],[1.0,0.0,0.0],1.0,&mut n,&[vec![1.0,0.5]],|_,t|t);
  assert_eq!(n[0][1],[0.5,0.0,0.0]);}}
/// Per-kind node entry points (calc_faces/calc_grids/calc_bmesh upstream);
/// all share calc_node, differing only in orig-data gather upstream.
pub fn calc_faces(positions:&mut[Vec3],offset:Vec3,factors:&[f32]){calc_node(positions,offset,factors,|_,t|t);}
pub fn calc_grids(positions:&mut[Vec3],offset:Vec3,factors:&[f32]){calc_node(positions,offset,factors,|_,t|t);}
pub fn calc_bmesh(positions:&mut[Vec3],offset:Vec3,factors:&[f32]){calc_node(positions,offset,factors,|_,t|t);}
