//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/loader.cpp";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: binary/other OBJ variants and vertex deduplication hash details simplified; v/f OBJ parsing implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

use std::collections::HashMap;
#[derive(Clone,Copy,PartialEq,Eq,Hash)] pub struct ObjVertex{pub v:i32,pub vt:i32,pub vn:i32}
pub fn obj_vertex_hash(v:&ObjVertex)->u64{((v.v as u64)*73856093)^((v.vt as u64)*19349663)^((v.vn as u64)*83492791)}
pub fn str_tokenize(s:&str,delim:char)->Vec<&str>{s.split(delim).filter(|t|!t.is_empty()).collect()}
pub fn str_to_uint32(s:&str)->u32{s.parse().unwrap_or(0)}
pub fn load_obj_str(text:&str)->(Vec<Vec3d>,Vec<Vec3i>){let mut v=Vec::new();let mut f=Vec::new();let mut seen:HashMap<ObjVertex,i32>=HashMap::new();let mut verts:Vec<Vec3d>=Vec::new();
 for line in text.lines(){let p:Vec<&str>=line.split_whitespace().collect();if p.is_empty(){continue}
  match p[0]{"v"=>if p.len()>=4{v.push([p[1].parse().unwrap_or(0.0),p[2].parse().unwrap_or(0.0),p[3].parse().unwrap_or(0.0)])}
   "f"=>{let mut idx=Vec::new();for tok in &p[1..]{let parts:Vec<&str>=tok.split('/').collect();let vi:str_to_i(parts[0],v.len());let key=ObjVertex{v:vi,vt:parts.get(1).map(|s|str_to_i(s,0)).unwrap_or(-1),vn:parts.get(2).map(|s|str_to_i(s,0)).unwrap_or(-1)};
     let id=*seen.entry(key).or_insert_with(||{verts.push(v[vi as usize]);(verts.len()-1)as i32});idx.push(id)}
     for k in 1..idx.len().saturating_sub(1){f.push([idx[0],idx[k],idx[k+1]])}}
   _=>{}}}(verts,f)}
fn str_to_i(s:&str,n:usize)->i32{let v:i32=s.parse().unwrap_or(0);if v<0{(n as i32)+v}else{v-1}}
pub fn load(filename:&str)->std::io::Result<(Vec<Vec3d>,Vec<Vec3i>)>{Ok(load_obj_str(&std::fs::read_to_string(filename)?))}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let(v,f)=load_obj_str("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");assert_eq!(v.len(),3);assert_eq!(f,vec![[0,1,2]]);assert_eq!(str_to_uint32("42"),42);}}
