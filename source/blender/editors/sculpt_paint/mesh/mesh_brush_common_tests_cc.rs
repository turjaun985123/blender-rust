//! Tests for calc_vert_neighbors_interior: cube and 1D strip.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/mesh_brush_common_tests.cc";
pub const ORIGINAL_LINES: u32 = 114;
pub const STATUS: &str = "written";

use std::collections::{HashMap,HashSet};
/// Stand-in interior-neighbor logic under test (mirrors mesh_brush_common.hh):
/// boundary verts keep only boundary-edge neighbors; corners (boundary
/// neighbor count != 2) get none; interior verts keep all face neighbors.
pub fn calc_vert_neighbors_interior(faces:&[Vec<i32>],hide_poly:&[bool],
 boundary_verts:&[bool],boundary_edges:&HashSet<(i32,i32)>,verts:&[i32])->Vec<Vec<i32>>{
 verts.iter().map(|v|{let mut set=HashSet::new();
  for(f,face)in faces.iter().enumerate(){if hide_poly[f]{continue;}
   if face.contains(v){for c in face{if c!=v{set.insert(*c);}}}}
  let mut ns:Vec<i32>=set.into_iter().collect();ns.sort_unstable();
  if !boundary_verts[*v as usize]{return ns;}
  let b:Vec<i32>=ns.into_iter().filter(|n|boundary_verts[*n as usize]
   &&(boundary_edges.contains(&(*v,*n))||boundary_edges.contains(&(*n,*v)))).collect();
  if b.len()==2{b}else{Vec::new()}}).collect()}
fn counts(result:&[Vec<i32>])->HashMap<usize,usize>{
 let mut m=HashMap::new();for r in result{*m.entry(r.len()).or_insert(0)+=1;}m}
/// Cuboid 2x2x2 segments -> 8 corner verts, 6 quad faces (upstream
/// create_cuboid_mesh(float3(1,1,1),2,2,2) topology reduced to corners).
pub fn cube_fixture()->(Vec<Vec<i32>>,Vec<bool>,HashSet<(i32,i32)>){
 let faces=vec![vec![0,1,3,2],vec![4,6,7,5],vec![0,4,5,1],vec![2,3,7,6],vec![0,2,6,4],vec![1,5,7,3]];
 (faces,vec![false;8],HashSet::new())}
/// Grid 3x2 verts (create_grid_mesh(3,2,1,1)): 2 quads, boundary = all
/// verts, boundary edges = perimeter.
pub fn strip_fixture()->(Vec<Vec<i32>>,Vec<bool>,HashSet<(i32,i32)>){
 // verts row-major: 0 1 2 / 3 4 5
 let faces=vec![vec![0,1,4,3],vec![1,2,5,4]];
 let edges=[(0,1),(1,2),(2,5),(5,4),(4,3),(3,0)].into_iter().collect();
 (faces,vec![true;6],edges)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn calc_vert_neighbors_interior_cube(){
  let(faces,boundary,edges)=cube_fixture();
  let verts:Vec<i32>=(0..8).collect();
  let result=calc_vert_neighbors_interior(&faces,&[false;6],&boundary,&edges,&verts);
  assert_eq!(result.len(),8);
  // Each of the cube's 8 vertices has 3 neighbors.
  assert_eq!(counts(&result),HashMap::from([(3,8)]));}
 #[test]fn calc_vert_neighbors_interior_1d_strip(){
  let(faces,boundary,edges)=strip_fixture();
  let verts:Vec<i32>=(0..6).collect();
  let result=calc_vert_neighbors_interior(&faces,&[false;2],&boundary,&edges,&verts);
  assert_eq!(result.len(),6);
  // 4 corners: none. Remaining 2: two neighbors each.
  assert_eq!(counts(&result),HashMap::from([(0,4),(2,2)]));}}
