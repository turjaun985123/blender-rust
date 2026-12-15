//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/parametrizer.hpp";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str = "written-partial: Hierarchy/AdjacentMatrix/DisajointTree member types represented by plain fields; method declarations as trait";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

#[derive(Clone,Copy,Default)] pub struct ExpandInfo{pub current_v:i32,pub singularity:i32,pub step:i32,pub edge_id:i32,pub prev:i32}
#[derive(Clone,Copy)] pub struct QuadInfo{pub patch_id:i32,pub coordinate:[i32;2],pub singular:i32,pub edge:i32}
impl Default for QuadInfo{fn default()->Self{Self{patch_id:-1,coordinate:[0x10000000,0x10000000],singular:0,edge:0}}}
pub type Edge=(u32,u32); pub type SingDictionary=std::collections::BTreeMap<i32,(i32,i32)>;
#[derive(Default)] pub struct Parametrizer{
 pub singularities:std::collections::BTreeMap<i32,i32>,pub pos_sing:std::collections::BTreeMap<i32,[i32;2]>,
 pub pos_rank:Vec<Vec3i>,pub pos_index:Vec<Vec<i32>>,pub v:Vec<Vec3d>,pub n:Vec<Vec3d>,pub nf:Vec<Vec3d>,
 pub fs:Vec<Vec3d>,pub fq:Vec<Vec3d>,pub f:Vec<Vec3i>,pub normalize_scale:f64,pub normalize_offset:Vec3d,
 pub rho:Vec<f64>,pub v2e:Vec<i32>,pub e2e:Vec<i32>,pub boundary:Vec<i32>,pub non_manifold:Vec<i32>,
 pub surface_area:f64,pub scale:f64,pub average_edge_length:f64,pub max_edge_length:f64,pub a:Vec<f64>,
 pub compact_num_v:i32,pub vset:Vec<Vec<i32>>,pub o_compact:Vec<Vec3d>,pub q_compact:Vec<Vec3d>,pub n_compact:Vec<Vec3d>,
 pub f_compact:Vec<Vec4i>,pub quad_edges:std::collections::BTreeSet<(i32,i32)>,pub v2e_compact:Vec<i32>,pub e2e_compact:Vec<i32>,
 pub boundary_compact:Vec<i32>,pub non_manifold_compact:Vec<i32>,pub bad_vertices:Vec<i32>,pub counter:Vec<f64>,
 pub sharp_edges:Vec<i32>,pub allow_changes:Vec<i32>,pub edge_diff:Vec<Vec2i>,pub edge_values:Vec<(i32,i32)>,
 pub face_edge_ids:Vec<Vec3i>,pub face_edge_orients:Vec<Vec3i>,pub variables:Vec<(Vec2i,i32)>,pub quad_info:Vec<QuadInfo>,
 pub triangle_space:Vec<Vec<Vec3d>>,pub flag_preserve_sharp:i32,pub flag_preserve_boundary:i32,
 pub flag_adaptive_scale:i32,pub flag_aggresive_sat:i32,pub flag_minimum_cost_flow:i32}

pub trait ParametrizerOps{fn load(&mut self,filename:&str);fn normalize_mesh(&mut self);fn compute_mesh_status(&mut self);
 fn compute_smooth_normal(&mut self);fn compute_sharp_edges(&mut self);fn compute_sharp_o(&mut self);fn compute_vertex_area(&mut self);
 fn initialize(&mut self,faces:i32);fn analyze_valence(&mut self);fn compute_orientation_singularities(&mut self);
 fn compute_position_singularities(&mut self);fn compute_index_map(&mut self,with_scale:i32)->bool;fn build_edge_info(&mut self);
 fn compute_max_flow(&mut self);fn mark_integer(&mut self);fn build_integer_constraints(&mut self);fn fix_flip_hierarchy(&mut self);
 fn fix_flip_sat(&mut self);fn fix_holes(&mut self);fn fix_valence(&mut self);fn advanced_extract_quad(&mut self);
 fn output_mesh(&self,obj_name:&str);fn compute_inverse_affine(&mut self);fn estimate_slope(&mut self);}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let q=QuadInfo::default();assert_eq!(q.coordinate,[0x10000000,0x10000000]);}}
