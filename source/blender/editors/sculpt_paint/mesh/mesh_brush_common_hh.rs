//! Common brush operations API: factors, translations, gather/scatter, neighbors.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/mesh_brush_common.hh";
pub const ORIGINAL_LINES: u32 = 644;
pub const STATUS: &str = "written-partial: declarations whose definitions live in mesh_brush_common.cc (factor/texture/automask pipelines) represented as stand-in signatures";

pub type Vec3=[f32;3];
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}

use std::collections::HashSet;
#[derive(Clone,Copy,Debug,PartialEq)]pub enum FalloffShape{Sphere,Tube}
#[derive(Clone,Debug,Default)]
pub struct MeshAttributeData{pub mask:Vec<f32>,pub hide_vert:Vec<bool>,pub hide_poly:Vec<bool>,pub face_sets:Vec<i32>}
pub fn filter_translations(tr:&mut[Vec3],factors:&[f32]){for i in 0..tr.len(){if factors[i]==0.0{tr[i]=[0.0;3];}}}
pub fn scale_translations(tr:&mut[Vec3],factors:&[f32]){for i in 0..tr.len(){tr[i]=scale(tr[i],factors[i]);}}
pub fn scale_translations_uniform(tr:&mut[Vec3],f:f32){for t in tr{*t=scale(*t,f);}}
pub fn scale_factors(factors:&mut[f32],s:f32){for f in factors{*f*=s;}}
pub fn scale_factors_span(factors:&mut[f32],s:&[f32]){for i in 0..factors.len(){factors[i]*=s[i];}}
pub fn translations_from_offset_and_factors(offset:Vec3,factors:&[f32])->Vec<Vec3>{
 factors.iter().map(|f|scale(offset,*f)).collect()}
pub fn translations_from_new_positions(new:&[Vec3],old:&[Vec3])->Vec<Vec3>{
 new.iter().zip(old).map(|(n,o)|sub(*n,*o)).collect()}
pub fn translations_from_new_positions_indexed(new:&[Vec3],verts:&[i32],old:&[Vec3])->Vec<Vec3>{
 new.iter().zip(verts).map(|(n,v)|sub(*n,old[*v as usize])).collect()}
pub fn gather_data_mesh<T:Copy>(src:&[T],indices:&[i32])->Vec<T>{
 indices.iter().map(|i|src[*i as usize]).collect()}
pub fn scatter_data_mesh<T:Copy>(src:&[T],indices:&[i32],dst:&mut[T]){
 for(i,v)in indices.iter().zip(src){dst[*i as usize]=*v;}}
/// Grids: each grid is grid_area contiguous entries.
pub fn gather_data_grids<T:Copy>(src:&[T],grids:&[i32],grid_area:usize)->Vec<T>{
 let mut out=Vec::with_capacity(grids.len()*grid_area);
 for g in grids{let s=*g as usize*grid_area;out.extend_from_slice(&src[s..s+grid_area]);}out}
pub fn scatter_data_grids<T:Copy>(node:&[T],grids:&[i32],grid_area:usize,dst:&mut[T]){
 for(i,g)in grids.iter().enumerate(){let s=*g as usize*grid_area;
  dst[s..s+grid_area].copy_from_slice(&node[i*grid_area..(i+1)*grid_area]);}}
pub fn gather_bmesh_positions(verts:&[usize],all:&[Vec3])->Vec<Vec3>{
 verts.iter().map(|v|all[*v]).collect()}
pub fn fill_factor_from_hide(hide:&[bool],verts:&[i32])->Vec<f32>{
 verts.iter().map(|v|if hide[*v as usize]{0.0}else{1.0}).collect()}
pub fn fill_factor_from_hide_and_mask(hide:&[bool],mask:&[f32],verts:&[i32])->Vec<f32>{
 verts.iter().map(|v|{let i=*v as usize;if hide[i]{0.0}else{1.0-mask[i]}}).collect()}
/// Disable influence where normals point away from view.
pub fn calc_front_face(view_normal:Vec3,normals:&[Vec3],factors:&mut[f32]){
 for i in 0..factors.len(){if dot(view_normal,normals[i])<=0.0{factors[i]=0.0;}}}
pub fn filter_distances_with_radius(radius:f32,distances:&[f32],factors:&mut[f32]){
 for i in 0..factors.len(){if distances[i]>radius{factors[i]=0.0;}}}
/// Hardness: distances remapped so full strength extends to hardness*radius.
pub fn apply_hardness_to_distances(radius:f32,hardness:f32,distances:&mut[f32]){
 if radius<=0.0{return;}let h=hardness.clamp(0.0,1.0);
 for d in distances{*d=((*d/radius-h)/(1.0-h).max(f32::EPSILON)).clamp(0.0,1.0)*radius;}}
pub fn calc_brush_distances(location:Vec3,positions:&[Vec3],shape:FalloffShape,view_normal:Vec3)->Vec<f32>{
 positions.iter().map(|p|{let d=sub(*p,location);match shape{
  FalloffShape::Sphere=>length(d),
  FalloffShape::Tube=>length(sub(d,scale(view_normal,dot(d,view_normal))))}}).collect()}
pub fn apply_translations(tr:&[Vec3],verts:&[i32],positions:&mut[Vec3]){
 for(t,v)in tr.iter().zip(verts){let i=*v as usize;positions[i]=add(positions[i],*t);}}
pub fn project_translations(tr:&mut[Vec3],plane_normal:Vec3){
 let n=normalize(plane_normal);for t in tr{*t=scale(n,dot(*t,n));}}
pub fn reset_translations_to_original(tr:&mut[Vec3],positions:&[Vec3],orig:&[Vec3]){
 for i in 0..tr.len(){tr[i]=sub(tr[i],sub(positions[i],orig[i]));}}
/// Axis lock + mirror clip: locked axes zeroed; verts on the clipped side
/// of a symmetry plane lose the toward-plane component.
pub fn clip_and_lock_translations(positions:&[Vec3],tr:&mut[Vec3],lock:[bool;3],clip_axes:[bool;3]){
 for i in 0..tr.len(){for a in 0..3{
  if lock[a]{tr[i][a]=0.0;}
  if clip_axes[a]&&positions[i][a]*tr[i][a]<0.0&&positions[i][a].abs()<tr[i][a].abs(){tr[i][a]=-positions[i][a];}}}}
pub fn create_node_vert_offsets(node_vert_counts:&[usize])->Vec<i32>{
 let mut out=vec![0i32];let mut acc=0i32;
 for c in node_vert_counts{acc+=*c as i32;out.push(acc);}out}
/// Vert neighbors across faces, skipping hidden faces; deduped, no self.
pub fn calc_vert_neighbors(faces:&[Vec<i32>],hide_poly:&[bool],verts:&[i32])->Vec<Vec<i32>>{
 verts.iter().map(|v|{let mut set=HashSet::new();
  for(f,face)in faces.iter().enumerate(){if hide_poly.get(f).copied().unwrap_or(false){continue;}
   if face.contains(v){for c in face{if c!=v{set.insert(*c);}}}}
  let mut v2:Vec<i32>=set.into_iter().collect();v2.sort_unstable();v2}).collect()}
/// Interior variant: boundary verts only neighbor boundary verts;
/// corner verts (boundary with !=2 boundary neighbors) get none.
pub fn calc_vert_neighbors_interior(faces:&[Vec<i32>],hide_poly:&[bool],
 boundary_verts:&[bool],boundary_edges:&HashSet<(i32,i32)>,verts:&[i32])->Vec<Vec<i32>>{
 let all=calc_vert_neighbors(faces,hide_poly,verts);
 verts.iter().zip(all).map(|(v,ns)|{
  if !boundary_verts[*v as usize]{return ns;}
  let b:Vec<i32>=ns.into_iter().filter(|n|boundary_verts[*n as usize]
   &&(boundary_edges.contains(&(*v,*n))||boundary_edges.contains(&(*n,*v)))).collect();
  if b.len()==2{b}else{Vec::new()}}).collect()}
pub fn calc_translations_to_plane(positions:&[Vec3],plane:[f32;4])->Vec<Vec3>{
 let n=[plane[0],plane[1],plane[2]];
 positions.iter().map(|p|scale(n,-(dot(n,*p)+plane[3]))).collect()}
pub fn filter_below_plane_factors(positions:&[Vec3],plane:[f32;4],factors:&mut[f32]){
 let n=[plane[0],plane[1],plane[2]];
 for i in 0..factors.len(){if dot(n,positions[i])+plane[3]<0.0{factors[i]=0.0;}}}
pub fn filter_above_plane_factors(positions:&[Vec3],plane:[f32;4],factors:&mut[f32]){
 let n=[plane[0],plane[1],plane[2]];
 for i in 0..factors.len(){if dot(n,positions[i])+plane[3]>0.0{factors[i]=0.0;}}}
pub fn filter_verts_outside_symmetry_area(positions:&[Vec3],pivot:Vec3,symm:u32,factors:&mut[f32]){
 for i in 0..factors.len(){for a in 0..3{
  if symm&(1<<a)!=0&&(positions[i][a]-pivot[a])<0.0{factors[i]=0.0;}}}}
/// Brush-local positions: mat is row-major 4x4; tube shape projects onto
/// the view plane through plane_center first.
pub fn calc_local_positions(positions:&[Vec3],mat:&[f32;16],plane_center:Vec3,
 view_normal:Vec3,shape:FalloffShape)->Vec<Vec3>{
 positions.iter().map(|p|{let mut q=*p;
  if shape==FalloffShape::Tube{let d=sub(q,plane_center);
   q=sub(q,scale(view_normal,dot(d,view_normal)));}
  [mat[0]*q[0]+mat[1]*q[1]+mat[2]*q[2]+mat[3],
   mat[4]*q[0]+mat[5]*q[1]+mat[6]*q[2]+mat[7],
   mat[8]*q[0]+mat[9]*q[1]+mat[10]*q[2]+mat[11]]}).collect()}
#[cfg(test)]mod tests{use super::*;
 #[test]fn gather_scatter(){assert_eq!(gather_data_mesh(&[10,20,30],&[2,0]),vec![30,10]);
  let mut d=vec![0;3];scatter_data_mesh(&[7],&[1],&mut d);assert_eq!(d,vec![0,7,0]);}
 #[test]fn front_face(){let mut f=vec![1.0,1.0];calc_front_face([0.0,0.0,1.0],&[[0.0,0.0,1.0],[0.0,0.0,-1.0]],&mut f);
  assert_eq!(f,vec![1.0,0.0]);}
 #[test]fn neighbors_skip_hidden(){let faces=vec![vec![0,1,2],vec![0,2,3]];
  assert_eq!(calc_vert_neighbors(&faces,&[false,true],&[0]),vec![vec![1,2]]);}
 #[test]fn offsets(){assert_eq!(create_node_vert_offsets(&[3,0,2]),vec![0,3,3,5]);}
 #[test]fn plane(){let t=calc_translations_to_plane(&[[0.0,0.0,2.0]],[0.0,0.0,1.0,0.0]);
  assert_eq!(t[0],[0.0,0.0,-2.0]);}}
