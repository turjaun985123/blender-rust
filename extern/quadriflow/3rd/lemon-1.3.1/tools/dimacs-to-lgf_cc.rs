//! DIMACS to LGF converter for min/max/sp/mat problems.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/tools/dimacs-to-lgf.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/tools/dimacs-to-lgf.cc";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written-partial: ArgParser file/stdin/stdout plumbing omitted; DIMACS parsing and LGF emission with supply/lower/capacity/cost/problem attributes ported";
#[derive(Clone,Copy,Debug,PartialEq)]pub enum Problem{Sp,Max,Min,Mat}
impl Problem{pub fn name(&self)->&'static str{
 match self{Problem::Sp=>"sp",Problem::Max=>"max",
  Problem::Min=>"min",Problem::Mat=>"mat"}}}
#[derive(Clone,Debug,Default)]
pub struct Dimacs{pub problem:Option<Problem>,pub nodes:usize,
 pub arcs:Vec<(usize,usize,i64,i64,i64)>, // u,v,lower,capacity,cost (1-based in file)
 pub supply:Vec<i64>,pub source:Option<usize>,pub target:Option<usize>,
 pub description:String}
/// DIMACS network format: `p <type> <nodes> <arcs>`, `n <id> <supply>`
/// (or `n <id> s|t`), `a <u> <v> <lower> <cap> <cost>` (min) or
/// `a <u> <v> <cap>` (max/sp/mat), `c` comments.
pub fn parse_dimacs(text:&str)->Result<Dimacs,String>{
 let mut d=Dimacs::default();
 for raw in text.lines(){let line=raw.trim();
  if line.is_empty(){continue;}
  let toks:Vec<&str>=line.split_whitespace().collect();
  match toks[0]{
   "c"=>{if !d.description.is_empty(){d.description.push('\n');}
     d.description.push_str(line[1..].trim());}
   "p"=>{if toks.len()<4{return Err("bad problem line".into());}
     d.problem=Some(match toks[1]{"sp"=>Problem::Sp,"max"=>Problem::Max,
       "min"=>Problem::Min,"mat"=>Problem::Mat,
       other=>return Err(format!("unknown problem {other}"))});
     d.nodes=toks[2].parse().map_err(|_|"bad node count")?;
     d.supply=vec![0;d.nodes];}
   "n"=>{let id:usize=toks[1].parse().map_err(|_|"bad node id")?;
     if id==0||id>d.nodes{return Err("node id out of range".into());}
     match toks[2]{"s"=>d.source=Some(id-1),"t"=>d.target=Some(id-1),
       v=>d.supply[id-1]=v.parse().map_err(|_|"bad supply")?}}
   "a"=>{let u:usize=toks[1].parse().map_err(|_|"bad arc tail")?;
     let v:usize=toks[2].parse().map_err(|_|"bad arc head")?;
     let nums:Vec<i64>=toks[3..].iter()
       .map(|t|t.parse().map_err(|_|"bad arc value")).collect::<Result<_,_>>()?;
     let (lo,cap,cost)=match nums.len(){
       1=>(0,nums[0],0),3=>(nums[0],nums[1],nums[2]),
       _=>return Err("bad arc line".into())};
     d.arcs.push((u-1,v-1,lo,cap,cost));}
   other=>return Err(format!("unknown DIMACS line type {other}"))}}
 Ok(d)}

pub fn dimacs_to_lgf(text:&str)->Result<String,String>{
 let d=parse_dimacs(text)?;
 let problem=d.problem.ok_or("missing problem line")?;
 let mut s=String::from("@nodes\nlabel");
 if problem==Problem::Min{s.push_str(" supply");}
 s.push('\n');
 for i in 0..d.nodes{s.push_str(&i.to_string());
  if problem==Problem::Min{s.push_str(&format!(" {}",d.supply[i]));}
  s.push('\n');}
 s.push_str("@arcs\n     ");
 s.push_str(match problem{Problem::Min=>"lower capacity cost",
   _=>"capacity"});
 s.push('\n');
 for &(u,v,lo,cap,cost) in &d.arcs{
  s.push_str(&format!("{u} {v}"));
  if problem==Problem::Min{s.push_str(&format!(" {lo} {cap} {cost}"));}
  else{s.push_str(&format!(" {cap}"));}
  s.push('\n');}
 s.push_str("@attributes\n");
 if let Some(src)=d.source{s.push_str(&format!("source {src}\n"));}
 if let Some(tgt)=d.target{s.push_str(&format!("target {tgt}\n"));}
 s.push_str(&format!("problem {}\n",problem.name()));
 Ok(s)}
pub fn usage(command:&str)->String{
 format!("Usage: {command} [INFILE [OUTFILE]]\n\
  If either the INFILE or OUTFILE file is missing the standard\n\
  input/output will be used instead.")}
#[cfg(test)]mod tests{use super::*;
 #[test]fn convert(){
  let out=dimacs_to_lgf("p min 2 1\nn 1 5\nn 2 -5\na 1 2 0 10 3\n").unwrap();
  assert!(out.contains("label supply"));assert!(out.contains("0 1 0 10 3"));
  assert!(out.contains("problem min"));
  let out=dimacs_to_lgf("p max 2 1\nn 1 s\nn 2 t\na 1 2 7\n").unwrap();
  assert!(out.contains("source 0"));assert!(out.contains("target 1"));
  assert!(out.contains("problem max"));
  assert!(usage("dimacs-to-lgf").contains("[INFILE [OUTFILE]]"));}}
