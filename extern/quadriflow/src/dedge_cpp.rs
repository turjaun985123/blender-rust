//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/dedge.cpp";
pub const ORIGINAL_LINES: u32 = 487;
pub const STATUS: &str = "written-partial: atomicCompareAndExchange/OpenMP parallel dedge construction and quad variant details simplified to serial hash-map construction";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

use std::collections::HashMap;
pub fn dedge_next_3(e:i32)->i32{(e/3)*3+(e+1)%3}
pub struct DirectGraph{pub v2e:Vec<i32>,pub e2e:Vec<i32>,pub boundary:Vec<i32>,pub non_manifold:Vec<i32>}
/// Build directed-edge tables for triangle faces; returns false if a directed edge repeats non-manifoldly beyond pairing.
pub fn compute_direct_graph(nv:usize,f:&[[i32;3]])->(bool,DirectGraph){
 let mut map:HashMap<(i32,i32),i32>=HashMap::new();let mut e2e=vec![-1;f.len()*3];let mut v2e=vec![-1;nv];let mut boundary=vec![0;nv];let mut nm=vec![0;nv];let mut ok=true;
 for (fi,face) in f.iter().enumerate(){for k in 0..3{let e=(fi*3+k)as i32;let a=face[k];let b=face[(k+1)%3];if v2e[a as usize]==-1{v2e[a as usize]=e}
   if map.insert((a,b),e).is_some(){nm[a as usize]=1;nm[b as usize]=1;ok=false}
   if let Some(&opp)=map.get(&(b,a)){e2e[e as usize]=opp;e2e[opp as usize]=e}}}
 for (fi,face) in f.iter().enumerate(){for k in 0..3{if e2e[fi*3+k]==-1{boundary[face[k]as usize]=1;boundary[face[(k+1)%3]as usize]=1}}}
 (ok,DirectGraph{v2e,e2e,boundary,non_manifold:nm})}
pub fn compute_direct_graph_quad(nv:usize,f:&[[i32;4]])->DirectGraph{
 let tris:Vec<[i32;3]>=f.iter().flat_map(|q|[[q[0],q[1],q[2]],[q[0],q[2],q[3]]]).collect();compute_direct_graph(nv,&tris).1}
/// Drop faces incident to non-manifold directed edges, compacting vertices.
pub fn remove_nonmanifold(f:&[[i32;3]],nv:usize)->(Vec<[i32;3]>,Vec<i32>){
 let (_,g)=compute_direct_graph(nv,f);let kept:Vec<[i32;3]>=f.iter().cloned().filter(|face|face.iter().all(|&v|g.non_manifold[v as usize]==0)).collect();
 let mut remap=vec![-1;nv];let mut next=0;for face in &kept{for &v in face{if remap[v as usize]==-1{remap[v as usize]=next;next+=1}}}
 (kept.iter().map(|face|[remap[face[0]as usize],remap[face[1]as usize],remap[face[2]as usize]]).collect(),remap)}
pub fn atomic_compare_and_exchange(cell:&std::sync::atomic::AtomicI32,expected:i32,new:i32)->bool{cell.compare_exchange(expected,new,std::sync::atomic::Ordering::SeqCst,std::sync::atomic::Ordering::SeqCst).is_ok()}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let(ok,g)=compute_direct_graph(3,&[[0,1,2]]);assert!(ok);assert_eq!(g.boundary,vec![1,1,1]);let c=std::sync::atomic::AtomicI32::new(1);assert!(atomic_compare_and_exchange(&c,1,2));}}
