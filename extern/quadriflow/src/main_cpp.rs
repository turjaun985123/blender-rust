//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/main.cpp";
pub const ORIGINAL_LINES: u32 = 130;
pub const STATUS: &str = "written-partial: full Parametrizer pipeline invocation omitted; CLI parsing and stage order implemented";

#[derive(Default,Debug,PartialEq)] pub struct Args{pub faces:i32,pub input_obj:String,pub output_obj:String,pub flag_preserve_sharp:i32,pub flag_preserve_boundary:i32,pub flag_adaptive_scale:i32,pub flag_minimum_cost_flow:i32,pub flag_aggresive_sat:i32,pub rng_seed:i32}
pub fn parse_args(argv:&[String])->Args{let mut a=Args{faces:-1,..Default::default()};let mut i=0;while i<argv.len(){match argv[i].as_str(){
 "-f"=>{i+=1;a.faces=argv.get(i).and_then(|s|s.parse().ok()).unwrap_or(-1)}
 "-i"=>{i+=1;a.input_obj=argv.get(i).cloned().unwrap_or_default()}
 "-o"=>{i+=1;a.output_obj=argv.get(i).cloned().unwrap_or_default()}
 "-sharp"=>a.flag_preserve_sharp=1,"-boundary"=>a.flag_preserve_boundary=1,"-adaptive"=>a.flag_adaptive_scale=1,
 "-mcf"=>a.flag_minimum_cost_flow=1,"-sat"=>a.flag_aggresive_sat=1,
 "-seed"=>{i+=1;a.rng_seed=argv.get(i).and_then(|s|s.parse().ok()).unwrap_or(0)}_=>{}}i+=1}a}
pub const STAGES:&[&str]=&["Initialize","Solve Orientation Field","Estimate Slope","Solve for scale","Solve for position field","Solve index map","Writing the file"];
pub fn main_entry(argv:&[String])->i32{let a=parse_args(argv);if a.input_obj.is_empty(){return 1}0}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let a=parse_args(&["-f".into(),"100".into(),"-sharp".into(),"-seed".into(),"7".into()]);assert_eq!((a.faces,a.flag_preserve_sharp,a.rng_seed),(100,1,7));}}
