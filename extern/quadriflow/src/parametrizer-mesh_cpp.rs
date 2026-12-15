//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/parametrizer-mesh.cpp";
pub const ORIGINAL_LINES: u32 = 615;
pub const STATUS: &str = "written-partial: Initialize hierarchy build, ComputeSharpO, FixValence, OutputMesh quad writing omitted; normalize/status/normals/area implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

pub fn normalize_mesh(v:&mut [Vec3d])->(f64,Vec3d){if v.is_empty(){return(1.0,[0.0;3])}
 let mut c=[0.0;3];for p in v.iter(){c=add(c,*p)}c=scale(c,1.0/v.len()as f64);
 let mut mx=0.0f64;for p in v.iter(){mx=mx.max(norm(sub(*p,c)))}let s=if mx>0.0{1.0/mx}else{1.0};
 for p in v.iter_mut(){*p=scale(sub(*p,c),s)}(s,c)}
pub fn face_normal(v:&[Vec3d],f:Vec3i)->Vec3d{normalized(cross(sub(v[f[1]as usize],v[f[0]as usize]),sub(v[f[2]as usize],v[f[0]as usize])))}
pub fn compute_smooth_normal(v:&[Vec3d],f:&[Vec3i])->Vec<Vec3d>{let mut n=vec![[0.0;3];v.len()];
 for&face in f{let fn_=cross(sub(v[face[1]as usize],v[face[0]as usize]),sub(v[face[2]as usize],v[face[0]as usize]));
  for&idx in &face{n[idx as usize]=add(n[idx as usize],fn_)}}n.iter().map(|&x|normalized(x)).collect()}
pub fn compute_vertex_area(v:&[Vec3d],f:&[Vec3i])->Vec<f64>{let mut a=vec![0.0;v.len()];
 for&face in f{let area=0.5*norm(cross(sub(v[face[1]as usize],v[face[0]as usize]),sub(v[face[2]as usize],v[face[0]as usize])));
  for&idx in &face{a[idx as usize]+=area/3.0}}a}
pub fn compute_mesh_status(v:&[Vec3d],f:&[Vec3i])->(f64,f64,f64){let mut area=0.0;let mut tot=0.0;let mut mx=0.0f64;let mut cnt=0;
 for&face in f{area+=0.5*norm(cross(sub(v[face[1]as usize],v[face[0]as usize]),sub(v[face[2]as usize],v[face[0]as usize])));
  for k in 0..3{let l=norm(sub(v[face[k]as usize],v[face[(k+1)%3]as usize]));tot+=l;mx=mx.max(l);cnt+=1}}
 (area,if cnt>0{tot/cnt as f64}else{0.0},mx)}
pub fn compute_sharp_edges(v:&[Vec3d],f:&[Vec3i],threshold:f64)->Vec<i32>{
 // Edge is sharp when adjacent face normals differ beyond threshold (radians approx via dot).
 use std::collections::HashMap;let mut m:HashMap<(i32,i32),Vec<Vec3d>>=HashMap::new();
 for&face in f{let n=face_normal(v,face);for k in 0..3{let(a,b)=(face[k],face[(k+1)%3]);m.entry((a.min(b),a.max(b))).or_default().push(n)}}
 m.values().map(|ns|if ns.len()>=2&&dot(ns[0],ns[1])<threshold.cos(){1}else{0}).collect()}
pub fn load(_filename:&str)->bool{false} pub fn initialize(_faces:i32){} pub fn compute_sharp_o(){} pub fn fix_valence(){} pub fn output_mesh(_name:&str){}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let v=[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];assert_eq!(compute_smooth_normal(&v,&[[0,1,2]])[0],[0.0,0.0,1.0]);assert!((compute_vertex_area(&v,&[[0,1,2]])[0]-1.0/6.0).abs()<1e-9);}}
