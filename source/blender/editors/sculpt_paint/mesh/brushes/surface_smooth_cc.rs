//! Surface Smooth brush: two-step Laplacian smoothing per iteration.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/brushes/surface_smooth.cc";
pub const ORIGINAL_LINES: u32 = 469;
pub const STATUS: &str = "written-partial: PBVH mesh/grids/BMesh node traversal, factor/texture/automask calculation, threading, bounds/undo tagging";

pub type Vec3=[f32;3];
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PbvhKind{Mesh,Grids,BMesh}
#[derive(Clone,Debug,Default)]
pub struct LocalData{pub positions:Vec<Vec3>,pub local_positions:Vec<Vec3>,pub factors:Vec<f32>,
 pub distances:Vec<f32>,pub neighbor_offsets:Vec<i32>,pub neighbor_data:Vec<i32>,
 pub laplacian_disp:Vec<Vec3>,pub average_positions:Vec<Vec3>,pub translations:Vec<Vec3>}
#[derive(Clone,Copy,Debug)]
pub struct SurfaceSmoothBrush{pub shape_preservation:f32,pub current_vertex:f32,pub iterations:i32,pub strength:f32,pub cube_tip:bool}
/// Stroke-level Laplacian displacement, allocated zeroed on first step
/// (vertex_count entries); reused across steps of the stroke.
#[derive(Clone,Debug,Default)]
pub struct StrokeState{pub laplacian_disp:Vec<Vec3>}
impl StrokeState{pub fn ensure(&mut self,vertex_count:usize){if self.laplacian_disp.is_empty(){self.laplacian_disp=vec![[0.0;3];vertex_count];}}}
pub fn clamp_factors(factors:&mut[f32]){for f in factors{*f=f.clamp(0.0,1.0);}}
pub fn scale_factors(factors:&mut[f32],s:f32){for f in factors{*f*=s;}}
/// Neighbor average; isolated verts average to themselves.
pub fn neighbor_average(positions:&[Vec3],neighbors:&[Vec<usize>])->Vec<Vec3>{
 positions.iter().enumerate().map(|(i,p)|{let ns=&neighbors[i];
  if ns.is_empty(){*p}else{let mut s=[0.0;3];for&n in ns{s=add(s,positions[n]);}scale(s,1.0/ns.len() as f32)}}).collect()}
/// Laplacian step (smooth::surface_smooth_laplacian_step semantics):
/// disp = avg - pos; translation blends toward shape preservation of the
/// original offset: alpha*(orig+disp-pos) + (1-alpha)*disp... expressed as
/// translation = disp + alpha*(orig-pos) is NOT used; see step fn below.
pub fn laplacian_step(positions:&[Vec3],orig:&[Vec3],avg:&[Vec3],alpha:f32)
 ->(Vec<Vec3>,Vec<Vec3>){
 let mut disp=Vec::with_capacity(positions.len());let mut tr=Vec::with_capacity(positions.len());
 for i in 0..positions.len(){let d=sub(avg[i],positions[i]);disp.push(d);
  // Preserve original detail: target = orig + (avg-orig_avg approx via d),
  // weighted by alpha between pure smoothing and shape-preserved position.
  let preserved=sub(add(orig[i],d),positions[i]);
  tr.push(add(scale(d,1.0-alpha),scale(preserved,alpha)));}
 (disp,tr)}
/// Displace step: move by beta-weighted difference between own Laplacian
/// displacement and the neighbor-averaged displacement.
pub fn displace_step(disp:&[Vec3],avg_disp:&[Vec3],beta:f32)->Vec<Vec3>{
 disp.iter().zip(avg_disp).map(|(d,a)|scale(sub(*a,*d),beta)).collect()}
fn apply(positions:&mut[Vec3],translations:&[Vec3],factors:&[f32],clip:impl Fn(usize,Vec3)->Vec3){
 for i in 0..positions.len(){let t=clip(i,scale(translations[i],factors[i]));positions[i]=add(positions[i],t);}}
/// Full brush over one node set. Factors are precomputed by caller
/// (common factor pipeline), scaled by strength and clamped here exactly
/// as upstream: scale_factors(bstrength) then clamp 0..1, once, before
/// the iteration loop. Each iteration: laplacian step (scatter disp to
/// stroke array), then displace step gathering that array.
pub fn do_surface_smooth_brush(kind:PbvhKind,brush:&SurfaceSmoothBrush,positions:&mut[Vec3],
 orig:&[Vec3],neighbors:&[Vec<usize>],factors_in:&[f32],state:&mut StrokeState,
 clip:impl Fn(usize,Vec3)->Vec3){
 let _=kind; // mesh/grids/BMesh differ only in gather/scatter upstream
 state.ensure(positions.len());
 let mut factors=factors_in.to_vec();scale_factors(&mut factors,brush.strength);clamp_factors(&mut factors);
 for _ in 0..brush.iterations.max(0){
  let avg=neighbor_average(positions,neighbors);
  let (disp,tr)=laplacian_step(positions,orig,&avg,brush.shape_preservation);
  state.laplacian_disp.copy_from_slice(&disp);
  apply(positions,&tr,&factors,&clip);
  let avg_disp=neighbor_average(&state.laplacian_disp,neighbors);
  let tr2=displace_step(&state.laplacian_disp.clone(),&avg_disp,brush.current_vertex);
  apply(positions,&tr2,&factors,&clip);
 }}
#[cfg(test)]mod tests{use super::*;
 #[test]fn clamp_and_scale(){let mut f=vec![2.0,-1.0,0.5];scale_factors(&mut f,0.5);clamp_factors(&mut f);assert_eq!(f,vec![0.5,0.0,0.25]);}
 #[test]fn smooths_spike(){let mut p=vec![[0.0,0.0,1.0],[1.0,0.0,0.0],[-1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,-1.0,0.0]];
  let orig=p.clone();let n=vec![vec![1,2,3,4],vec![0],vec![0],vec![0],vec![0]];
  let b=SurfaceSmoothBrush{shape_preservation:0.0,current_vertex:0.5,iterations:1,strength:1.0,cube_tip:false};
  let mut s=StrokeState::default();
  do_surface_smooth_brush(PbvhKind::Mesh,&b,&mut p,&orig,&n,&[1.0;5],&mut s,|_,t|t);
  assert!(p[0][2]<1.0);assert_eq!(s.laplacian_disp.len(),5);}
 #[test]fn zero_iterations_noop(){let mut p=vec![[0.0;3]];let b=SurfaceSmoothBrush{shape_preservation:0.5,current_vertex:0.5,iterations:0,strength:1.0,cube_tip:false};
  let mut s=StrokeState::default();do_surface_smooth_brush(PbvhKind::BMesh,&b,&mut p,&[[0.0;3]],&[vec![]],&[1.0],&mut s,|_,t|t);assert_eq!(p[0],[0.0;3]);}}
