//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/localsat.cpp";
pub const ORIGINAL_LINES: u32 = 295;
pub const STATUS: &str = "written-partial: WalkSAT-style RunCNF local search and ExportLocalSat graph export omitted; brute-force small-instance solver implemented";
pub type Vec2i=[i32;2]; pub type Vec3i=[i32;3]; pub type Vec4i=[i32;4]; pub type Vec3d=[f64;3]; pub type Vec2d=[f64;2];
pub fn dot(a:Vec3d,b:Vec3d)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3d,b:Vec3d)->Vec3d{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn norm(a:Vec3d)->f64{dot(a,a).sqrt()}
pub fn normalized(a:Vec3d)->Vec3d{let n=norm(a); if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
pub fn sub(a:Vec3d,b:Vec3d)->Vec3d{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3d,b:Vec3d)->Vec3d{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale(a:Vec3d,s:f64)->Vec3d{[a[0]*s,a[1]*s,a[2]*s]}

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum SolverStatus{Sat,Unsat,Timeout}
/// Equations are (a,b,c): value[a]+value[b]==c style triples as stored by caller; here checked as linear eq/ge over bounded ints via backtracking.
pub fn solve_sat_problem(n_variable:i32,value:&mut Vec<i32>,flexible:&[bool],variable_eq:&[Vec3i],constant_eq:&[Vec3i],variable_ge:&[[i32;4]],constant_ge:&[Vec2i],_timeout:i32)->SolverStatus{
 fn ok(value:&[i32],veq:&[Vec3i],ceq:&[Vec3i],vge:&[[i32;4]],cge:&[Vec2i])->bool{
  veq.iter().all(|e|value[e[0]as usize]+value[e[1]as usize]==e[2])&&ceq.iter().all(|e|e[0]+e[1]==e[2])
  &&vge.iter().all(|e|value[e[0]as usize]+value[e[1]as usize]>=e[2])&&cge.iter().all(|e|e[0]>=e[1])}
 fn bt(i:usize,value:&mut Vec<i32>,flex:&[bool],veq:&[Vec3i],ceq:&[Vec3i],vge:&[[i32;4]],cge:&[Vec2i])->bool{
  if i>=value.len(){return ok(value,veq,ceq,vge,cge)}
  if !flex.get(i).cloned().unwrap_or(true){return bt(i+1,value,flex,veq,ceq,vge,cge)}
  for cand in -2..=2{value[i]=cand;if bt(i+1,value,flex,veq,ceq,vge,cge){return true}}false}
 if value.len()<(n_variable as usize){value.resize(n_variable as usize,0)}
 if bt(0,value,flexible,variable_eq,constant_eq,variable_ge,constant_ge){SolverStatus::Sat}else{SolverStatus::Unsat}}
pub fn run_cnf(_clauses:&[Vec<i32>],_timeout:i32)->SolverStatus{SolverStatus::Timeout}
pub fn export_local_sat(_edge_diff:&mut Vec<Vec2i>,_ids:&[Vec3i],_orients:&[Vec3i],_f:&[Vec3i],_v2e:&[i32],_e2e:&[i32]){}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let mut v=vec![0,0];assert_eq!(solve_sat_problem(2,&mut v,&[true,true],&[[0,1,1]],&[],&[],&[],8),SolverStatus::Sat);}}
