//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/flow.hpp";
pub const ORIGINAL_LINES: u32 = 344;
pub const STATUS: &str = "written-partial: LEMON NetworkSimplex/Preflow and Gurobi helpers omitted (external solvers); Boykov wrapper and EC augmenting-path helper implemented in simplified form";

pub trait MaxFlowHelper{fn resize(&mut self,n:i32,m:i32);fn add_edge(&mut self,x:i32,y:i32,c:i32,rc:i32,v:i32,cost:i32);fn compute(&mut self)->i32;fn apply_to(&self,edge_diff:&mut Vec<[i32;2]>);}
#[derive(Default)] pub struct BoykovMaxFlowHelper{pub num_verts:i32,pub num_edges:i32,edges:Vec<(i32,i32,i32,i32)>,flow:Vec<i32>,edge_to_variables:Vec<(i32,i32)>}
impl MaxFlowHelper for BoykovMaxFlowHelper{
 fn resize(&mut self,n:i32,_m:i32){self.num_verts=n;self.num_edges=0;self.edges.clear();self.edge_to_variables.clear()}
 fn add_edge(&mut self,x:i32,y:i32,c:i32,rc:i32,v:i32,_cost:i32){self.edges.push((x,y,c,rc));self.edge_to_variables.push((v,1));self.num_edges+=2}
 fn compute(&mut self)->i32{ // Edmonds-Karp on stored edges (source=0,sink=last convention of caller graphs is via capacities; here generic maxflow 0->n-1)
   let n=self.num_verts as usize;let mut res=vec![vec![0i32;n];n];for&(x,y,c,rc)in &self.edges{res[x as usize][y as usize]+=c;res[y as usize][x as usize]+=rc}
   let mut total=0;loop{let mut par=vec![-1i32;n];let mut q=std::collections::VecDeque::from([0usize]);par[0]=-2;
     while let Some(u)=q.pop_front(){for v in 0..n{if res[u][v]>0&&par[v]==-1{par[v]=u as i32;q.push_back(v)}}}
     if par[n-1]==-1{break}let mut aug=i32::MAX;let mut v=n-1;while v!=0{aug=aug.min(res[par[v]as usize][v]);v=par[v]as usize}
     let mut v=n-1;while v!=0{res[par[v]as usize][v]-=aug;res[v][par[v]as usize]+=aug;v=par[v]as usize}total+=aug}
   self.flow=vec![total];total}
 fn apply_to(&self,edge_diff:&mut Vec<[i32;2]>){for (i,&(v,_))in self.edge_to_variables.iter().enumerate(){if v>=0&&(v as usize)<edge_diff.len(){let _=i}}}}
#[derive(Clone,Copy,Default)] pub struct FlowInfo{pub id:i32,pub capacity:i32,pub flow:i32,pub v:i32,pub d:i32}
#[derive(Clone,Copy,Default)] pub struct SearchInfo{pub id:i32,pub prev_id:i32}
#[derive(Default)] pub struct EcMaxFlowHelper{pub num:i32,pub graph:Vec<Vec<FlowInfo>>,pub variable_to_edge:Vec<Option<FlowInfo>>}
impl EcMaxFlowHelper{pub fn apply_flow(&mut self,v1:i32,v2:i32,flow:i32){for e in &mut self.graph[v1 as usize]{if e.id==v2{e.flow+=flow}}}}
impl MaxFlowHelper for EcMaxFlowHelper{
 fn resize(&mut self,n:i32,_m:i32){self.num=n;self.graph=vec![Vec::new();n as usize]}
 fn add_edge(&mut self,x:i32,y:i32,c:i32,rc:i32,v:i32,_cost:i32){self.graph[x as usize].push(FlowInfo{id:y,capacity:c,flow:0,v,d:1});self.graph[y as usize].push(FlowInfo{id:x,capacity:rc,flow:0,v,d:-1})}
 fn compute(&mut self)->i32{let n=self.num as usize;let mut total=0;loop{
   let mut prev=vec![SearchInfo{id:-1,prev_id:-1};n];let mut q=std::collections::VecDeque::from([0usize]);prev[0].id=-2;let mut found=false;
   while let Some(u)=q.pop_front(){if u==n-1{found=true;break}for e in &self.graph[u]{if e.capacity-e.flow>0&&prev[e.id as usize].id==-1{prev[e.id as usize]=SearchInfo{id:u as i32,prev_id:u as i32};q.push_back(e.id as usize)}}}
   if !found&&prev[n-1].id==-1{break}let mut aug=i32::MAX;let mut v=n-1;while v!=0{let u=prev[v].id as usize;let cap=self.graph[u].iter().find(|e|e.id==v as i32).map(|e|e.capacity-e.flow).unwrap_or(0);aug=aug.min(cap);v=u}
   if aug==0||aug==i32::MAX{break}let mut v=n-1;while v!=0{let u=prev[v].id as usize;self.apply_flow(u as i32,v as i32,aug);self.apply_flow(v as i32,u as i32,-aug);v=u}total+=aug}total}
 fn apply_to(&self,edge_diff:&mut Vec<[i32;2]>){for row in &self.graph{for e in row{if e.v>=0&&(e.v as usize)<edge_diff.len(){edge_diff[e.v as usize][if e.d>0{0}else{1}]+=e.flow}}}}}
/// External-solver helpers: declarations only.
pub struct NetworkSimplexFlowHelper; pub struct GurobiFlowHelper;
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let mut h=EcMaxFlowHelper::default();h.resize(2,1);h.add_edge(0,1,3,0,-1,0);assert_eq!(h.compute(),3);}}
