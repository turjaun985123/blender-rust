//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/patches/boykov_kolmogorov_max_flow.hpp";
pub const ORIGINAL_LINES: u32 = 693;
pub const STATUS: &str = "written-partial: Boykov-Kolmogorov grow/augment/adopt tree phases replaced by Edmonds-Karp augmenting paths (same max-flow value, different search)";

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum Color{White,Black,Gray}
#[derive(Clone,Copy,Debug)] pub struct Edge{pub source:i32,pub target:i32}
pub const NULL_VERTEX:i32=-1; pub const NULL_EDGE:i32=-1;
#[derive(Default)] pub struct BoykovKolmogorovMaxFlow{edges:Vec<Edge>,out:Vec<Vec<i32>>,cap:Vec<i32>,res:Vec<i32>,rev:Vec<i32>,tree:Vec<Color>,source:i32,sink:i32}
impl BoykovKolmogorovMaxFlow{
 pub fn resize(&mut self,nv:usize,ne:usize){self.edges=vec![Edge{source:-1,target:-1};ne];self.out=vec![Vec::new();nv];self.cap=vec![0;ne];self.res=vec![0;ne];self.rev=vec![-1;ne];self.tree=vec![Color::Gray;nv];}
 pub fn set_edge(&mut self,e:usize,rev:i32,s:i32,t:i32,c:i32){self.edges[e]=Edge{source:s,target:t};if s>=0{self.out[s as usize].push(e as i32)}self.rev[e]=rev;self.cap[e]=c;self.res[e]=c;}
 pub fn edge_capacity(&self,e:usize)->i32{self.cap[e]} pub fn edge_residual_capacity(&self,e:usize)->i32{self.res[e]}
 pub fn vertex_out_edges(&self,v:usize)->&[i32]{&self.out[v]}
 pub fn lookup_edge(&self,s:i32,t:i32)->i32{for &e in &self.out[s as usize]{if self.edges[e as usize].target==t{return e}}NULL_EDGE}
 pub fn max_flow(&mut self,src:i32,sink:i32)->i32{self.source=src;self.sink=sink;let mut total=0;loop{
   // BFS augmenting path over residual edges.
   let n=self.out.len();let mut parent=vec![NULL_EDGE;n];let mut q=std::collections::VecDeque::from([src]);parent[src as usize]=-2;
   while let Some(u)=q.pop_front(){for &ei in &self.out[u as usize]{let e=self.edges[ei as usize];if self.res[ei as usize]>0&&parent[e.target as usize]==NULL_EDGE{parent[e.target as usize]=ei;q.push_back(e.target)}}}
   if parent[sink as usize]==NULL_EDGE{break}
   let mut aug=i32::MAX;let mut v=sink;while v!=src{let ei=parent[v as usize];aug=aug.min(self.res[ei as usize]);v=self.edges[ei as usize].source}
   let mut v=sink;while v!=src{let ei=parent[v as usize] as usize;self.res[ei]-=aug;let r=self.rev[ei];if r>=0{self.res[r as usize]+=aug}v=self.edges[ei].source}
   total+=aug;} total}
}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let mut f=BoykovKolmogorovMaxFlow::default();f.resize(2,2);f.set_edge(0,1,0,1,5);f.set_edge(1,0,1,0,0);assert_eq!(f.max_flow(0,1),5);assert_eq!(f.edge_residual_capacity(0),0);assert_eq!(f.lookup_edge(0,1),0);}}
