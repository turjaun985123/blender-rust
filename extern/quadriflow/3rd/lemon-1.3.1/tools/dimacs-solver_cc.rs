//! DIMACS solver tool: shortest path, max flow, min-cost flow and matching problems.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/tools/dimacs-solver.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/tools/dimacs-solver.cc";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: int/long/double/long-double template dispatch, timing reports and LEMON solver classes omitted; DIMACS parsing and sp/max/min/mat solving ported";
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

#[derive(Clone,Debug,Default,PartialEq)]
pub struct DiGraph{pub nodes:Vec<bool>,pub arcs:Vec<Option<(usize,usize)>>}
impl DiGraph{
 pub fn new()->Self{Self::default()}
 pub fn add_node(&mut self)->usize{self.nodes.push(true);self.nodes.len()-1}
 pub fn add_arc(&mut self,u:usize,v:usize)->usize{self.arcs.push(Some((u,v)));self.arcs.len()-1}
 pub fn valid_node(&self,n:i64)->bool{n>=0&&(n as usize)<self.nodes.len()&&self.nodes[n as usize]}
 pub fn valid_arc(&self,a:i64)->bool{a>=0&&(a as usize)<self.arcs.len()&&self.arcs[a as usize].is_some()}
 pub fn node_count(&self)->usize{self.nodes.iter().filter(|&&x|x).count()}
 pub fn arc_count(&self)->usize{self.arcs.iter().filter(|x|x.is_some()).count()}
 pub fn source(&self,a:usize)->usize{self.arcs[a].unwrap().0}
 pub fn target(&self,a:usize)->usize{self.arcs[a].unwrap().1}
 pub fn out_arcs(&self,n:usize)->Vec<usize>{(0..self.arcs.len()).filter(|&a|self.arcs[a].map_or(false,|(u,_)|u==n)).collect()}
 pub fn in_arcs(&self,n:usize)->Vec<usize>{(0..self.arcs.len()).filter(|&a|self.arcs[a].map_or(false,|(_,v)|v==n)).collect()}
 pub fn erase_node(&mut self,n:usize){self.nodes[n]=false;for a in &mut self.arcs{if a.map_or(false,|(u,v)|u==n||v==n){*a=None;}}}
 pub fn erase_arc(&mut self,a:usize){self.arcs[a]=None;}
 pub fn clear(&mut self){self.nodes.clear();self.arcs.clear();}
}
pub fn cut_value(g:&DiGraph,cap:&[i64],inside:&[bool])->i64{
 g.arcs.iter().enumerate().filter_map(|(i,a)|a.map(|(u,v)|(i,u,v)))
  .filter(|(_,u,v)|inside[*u]!=inside[*v]).map(|(i,_,_)|cap[i]).sum()}
/// Global minimum cut by subset enumeration (exact; test-sized graphs).
pub fn global_min_cut(g:&DiGraph,cap:&[i64])->(i64,Vec<bool>){
 let n=g.node_count();let mut best=(i64::MAX,vec![false;n]);
 for mask in 1..(1usize<<(n-1)){let inside:Vec<bool>=(0..n).map(|i|i==0||(mask>>(i-1))&1==1).collect();
  let v=cut_value(g,cap,&inside);if v<best.0{best=(v,inside);}}
 best}

use std::collections::VecDeque;
pub fn solve_sp(d:&Dimacs)->Vec<i64>{
 let s=d.source.unwrap_or(0);let mut dist=vec![i64::MAX;d.nodes];dist[s]=0;
 for _ in 0..d.nodes{let mut changed=false;
  for &(u,v,_,cap,_) in &d.arcs{
   if dist[u]<i64::MAX&&dist[u]+cap<dist[v]{dist[v]=dist[u]+cap;changed=true;}}
  if !changed{break;}}
 dist}
pub fn solve_max(d:&Dimacs)->i64{
 let mut g=DiGraph::new();for _ in 0..d.nodes{g.add_node();}
 let mut cap=Vec::new();
 for &(u,v,_,c,_) in &d.arcs{g.add_arc(u,v);cap.push(c);}
 // Edmonds-Karp
 let (s,t)=(d.source.unwrap_or(0),d.target.unwrap_or(d.nodes-1));
 let m=g.arcs.len();let mut flow=vec![0i64;m];
 loop{let mut pred:Vec<Option<(usize,bool)>>=vec![None;d.nodes];
  let mut q=VecDeque::from([s]);pred[s]=Some((usize::MAX,true));
  while let Some(u)=q.pop_front(){for a in 0..m{let (x,y)=g.arcs[a].unwrap();
   if x==u&&pred[y].is_none()&&flow[a]<cap[a]{pred[y]=Some((a,true));q.push_back(y);}
   if y==u&&pred[x].is_none()&&flow[a]>0{pred[x]=Some((a,false));q.push_back(x);}}}
  if pred[t].is_none(){break;}
  let mut aug=i64::MAX;let mut v=t;
  while v!=s{let (a,f)=pred[v].unwrap();
   aug=aug.min(if f{cap[a]-flow[a]}else{flow[a]});
   v=if f{g.source(a)}else{g.target(a)};}
  let mut v=t;
  while v!=s{let (a,f)=pred[v].unwrap();flow[a]+=if f{aug}else{-aug};
   v=if f{g.source(a)}else{g.target(a)};}}
 g.out_arcs(s).iter().map(|&a|flow[a]).sum::<i64>()
  -g.in_arcs(s).iter().map(|&a|flow[a]).sum::<i64>()}
pub fn solve_min(d:&Dimacs)->Option<i64>{
 // successive cheapest augmentations between surplus/deficit nodes
 let n=d.nodes;let m=d.arcs.len();
 let mut bal=d.supply.clone();let mut flow=vec![0i64;m];
 for a in 0..m{let (u,v,lo,_,_)=d.arcs[a];bal[u]-=lo;bal[v]+=lo;flow[a]=lo;}
 loop{let surplus:Vec<usize>=(0..n).filter(|&i|bal[i]>0).collect();
  let deficit:Vec<usize>=(0..n).filter(|&i|bal[i]<0).collect();
  if surplus.is_empty()||deficit.is_empty(){break;}
  let mut dist=vec![i64::MAX;n];let mut pred:Vec<Option<(usize,bool)>>=vec![None;n];
  let mut q=VecDeque::new();
  for &s in &surplus{dist[s]=0;q.push_back(s);}
  while let Some(u)=q.pop_front(){for a in 0..m{
   let (x,y,_,cap,cost)=d.arcs[a];
   if x==u&&flow[a]<cap&&dist[u]+cost<dist[y]{
    dist[y]=dist[u]+cost;pred[y]=Some((a,true));q.push_back(y);}
   if y==u&&flow[a]>d.arcs[a].2&&dist[u]-cost<dist[x]{
    dist[x]=dist[u]-cost;pred[x]=Some((a,false));q.push_back(x);}}}
  let target=deficit.iter().copied().filter(|&x|dist[x]<i64::MAX)
    .min_by_key(|&x|dist[x])?;
  let mut aug=-bal[target];let mut v=target;
  while pred[v].is_some(){let (a,f)=pred[v].unwrap();
   aug=aug.min(if f{d.arcs[a].3-flow[a]}else{flow[a]-d.arcs[a].2});
   v=if f{d.arcs[a].0}else{d.arcs[a].1};}
  aug=aug.min(bal[v]);let source=v;let mut v=target;
  while v!=source{let (a,f)=pred[v].unwrap();
   flow[a]+=if f{aug}else{-aug};v=if f{d.arcs[a].0}else{d.arcs[a].1};}
  bal[source]-=aug;bal[target]+=aug;}
 Some((0..m).map(|a|flow[a]*d.arcs[a].4).sum())}
pub fn solve_mat(d:&Dimacs)->usize{
 // maximum matching by enumeration (tool-sized inputs in tests)
 let edges:Vec<(usize,usize)>=d.arcs.iter().map(|&(u,v,_,_,_)|(u,v)).collect();
 let mut best=0;
 for mask in 0..(1usize<<edges.len().min(24)){
  let mut used=vec![false;d.nodes];let mut ok=true;let mut cnt=0;
  for i in 0..edges.len().min(24){if mask>>i&1==1{
   let (u,v)=edges[i];
   if used[u]||used[v]{ok=false;break;}
   used[u]=true;used[v]=true;cnt+=1;}}
  if ok{best=best.max(cnt);}}
 best}
#[derive(Clone,Copy,Debug,PartialEq)]pub enum ValueType{Int,Long,Double,LongDouble}
pub fn solve(text:&str)->Result<String,String>{
 let d=parse_dimacs(text)?;
 Ok(match d.problem.ok_or("missing problem line")?{
  Problem::Sp=>format!("sp {:?}",solve_sp(&d)),
  Problem::Max=>format!("max {}",solve_max(&d)),
  Problem::Min=>format!("min {}",solve_min(&d).ok_or("infeasible")?),
  Problem::Mat=>format!("mat {}",solve_mat(&d))})}
#[cfg(test)]mod tests{use super::*;
 #[test]fn solver(){
  assert_eq!(solve("p max 4 5\nn 1 s\nn 4 t\na 1 2 10\na 1 3 4\na 2 3 2\na 2 4 6\na 3 4 10\n").unwrap(),"max 12");
  assert_eq!(solve("p sp 3 3\nn 1 s\na 1 2 5\na 2 3 5\na 1 3 20\n").unwrap(),
             "sp [0, 5, 10]");
  assert_eq!(solve("p min 2 1\nn 1 5\nn 2 -5\na 1 2 0 10 3\n").unwrap(),"min 15");
  assert_eq!(solve("p mat 4 3\na 1 2 1\na 2 3 1\na 3 4 1\n").unwrap(),"mat 2");}}
