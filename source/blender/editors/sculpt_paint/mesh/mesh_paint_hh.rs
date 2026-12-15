//! Common mesh paint/sculpt utilities API.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/mesh_paint.hh";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3];
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ObjectMode{VertexPaint,WeightPaint,Sculpt,TexturePaint}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PaintMode{Vertex,Weight,Sculpt,Texture3D}
impl ObjectMode{pub fn paint_mode(self)->PaintMode{match self{
 ObjectMode::VertexPaint=>PaintMode::Vertex,ObjectMode::WeightPaint=>PaintMode::Weight,
 ObjectMode::Sculpt=>PaintMode::Sculpt,ObjectMode::TexturePaint=>PaintMode::Texture3D}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FalloffShape{Sphere,Tube}
/// Brush action callback stand-in: receives symmetry pass state.
pub type BrushActionFn<'a>=&'a mut dyn FnMut(&SymmetryPass);
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SymmetryPass{pub mirror:u32,pub radial:i32,pub tile:i32,pub angle:f32,pub axis:u8}
/// Signatures implemented in mesh_paint_cc.rs (same signatures, stand-in types):
/// mode_enter_generic / mode_exit_generic,
/// do_symmetrical_brush_actions,
/// do_symmetrical_brush_actions_with_tiling_and_feathering,
/// stroke_cache_common_init, gather_brush_nodes.
pub fn is_symmetry_iteration_valid(i:u32,symm:u32)->bool{i&!symm==0}
pub fn symmetry_flip(mut p:Vec3,symm:u32)->Vec3{
 for a in 0..3{if symm&(1<<a)!=0{p[a]=-p[a];}}p}
#[cfg(test)]mod tests{use super::*;
 #[test]fn modes(){assert_eq!(ObjectMode::Sculpt.paint_mode(),PaintMode::Sculpt);}
 #[test]fn symm_valid(){assert!(is_symmetry_iteration_valid(5,7));
  assert!(!is_symmetry_iteration_valid(2,5));assert!(is_symmetry_iteration_valid(0,0));}
 #[test]fn flip(){assert_eq!(symmetry_flip([1.0,2.0,3.0],5),[-1.0,2.0,-3.0]);}}
