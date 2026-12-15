//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/demo/lgf_demo.cc` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/demo/lgf_demo.cc";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";

use std::collections::HashMap;
#[derive(Clone,Debug,Default)]
pub struct SmartDigraph{pub nodes:Vec<i64>,pub arcs:Vec<(usize,usize)>}
impl SmartDigraph{
 pub fn add_node(&mut self)->usize{let id=self.nodes.len();self.nodes.push(id as i64);id}
 pub fn add_arc(&mut self,u:usize,v:usize)->usize{self.arcs.push((u,v));self.arcs.len()-1}
 pub fn count_nodes(&self)->usize{self.nodes.len()}
 pub fn count_arcs(&self)->usize{self.arcs.len()}
}
#[derive(Debug)] pub struct LgfError(pub String);
impl std::fmt::Display for LgfError{
 fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{}",self.0)}}
impl std::error::Error for LgfError{}
#[derive(Clone,Debug,Default)]
pub struct DigraphData{pub graph:SmartDigraph,pub arc_maps:HashMap<String,Vec<i64>>,
 pub node_maps:HashMap<String,Vec<i64>>,pub named_nodes:HashMap<String,usize>,
 pub attributes:HashMap<String,String>}
/// Parse LGF: @nodes / @arcs / @attributes sections, label column first.
pub fn digraph_reader(input:&str)->Result<DigraphData,LgfError>{
 let mut data=DigraphData::default();
 let mut labels:HashMap<String,usize>=HashMap::new();
 let mut section="";
 let mut node_cols:Vec<String>=Vec::new();let mut arc_cols:Vec<String>=Vec::new();
 for raw in input.lines(){
  let line=raw.trim();
  if line.is_empty()||line.starts_with('#'){continue;}
  if let Some(sec)=line.strip_prefix('@'){
   section=match sec.split_whitespace().next().unwrap_or(""){
    "nodes"=>"nodes","arcs"=>"arcs","attributes"=>"attributes",_=>"other"};
   continue;}
  let fields:Vec<&str>=line.split_whitespace().collect();
  match section{
   "nodes"=>{
    if node_cols.is_empty()&&fields[0]=="label"{node_cols=fields[1..].iter().map(|s|s.to_string()).collect();
     for c in &node_cols{data.node_maps.insert(c.clone(),Vec::new());}continue;}
    let id=data.graph.add_node();labels.insert(fields[0].to_string(),id);
    for (i,col) in node_cols.iter().enumerate(){
     let v=fields.get(i+1).and_then(|s|s.parse().ok()).unwrap_or(0);
     data.node_maps.get_mut(col).unwrap().push(v);}}
   "arcs"=>{
    if arc_cols.is_empty()&&fields[0]=="label"{arc_cols=fields[1..].iter().map(|s|s.to_string()).collect();
     for c in &arc_cols{data.arc_maps.insert(c.clone(),Vec::new());}continue;}
    if fields.len()<3{return Err(LgfError(format!("bad arc line: {line}")));}
    // arc line: source target [values...] (label-less form used by demo file)
    let (src,dst,vals)=if labels.contains_key(fields[0])&&labels.contains_key(fields[1]){
      (fields[0],fields[1],&fields[2..])}
     else if fields.len()>=3&&labels.contains_key(fields[1])&&labels.contains_key(fields[2]){
      (fields[1],fields[2],&fields[3..])}
     else{return Err(LgfError(format!("unknown arc endpoints: {line}")));};
    data.graph.add_arc(labels[src],labels[dst]);
    for (i,col) in arc_cols.iter().enumerate(){
     let v=vals.get(i).and_then(|s|s.parse().ok()).unwrap_or(0);
     data.arc_maps.get_mut(col).unwrap().push(v);}}
   "attributes"=>{
    if fields.len()>=2{
     if let Some(&node)=labels.get(fields[1]){
      data.named_nodes.insert(fields[0].to_string(),node);}
     else{data.attributes.insert(fields[0].to_string(),fields[1..].join(" "));}}}
   _=>{}}}
 Ok(data)}
pub fn digraph_writer(data:&DigraphData,arc_map:Option<&str>,
                      named:&[&str])->String{
 let mut out=String::from("@nodes\nlabel\n");
 for n in 0..data.graph.count_nodes(){out+=&format!("{n}\n");}
 out+="@arcs\n";
 if let Some(name)=arc_map{out+=&format!("label {name}\n");}
 else{out+="label\n";}
 for (i,(u,v)) in data.graph.arcs.iter().enumerate(){
  out+=&format!("{u} {v}");
  if let Some(name)=arc_map{
   if let Some(vals)=data.arc_maps.get(name){
    out+=&format!(" {}",vals.get(i).copied().unwrap_or(0));}}
  out+="\n";}
 if !named.is_empty(){out+="@attributes\n";
  for name in named{
   if let Some(node)=data.named_nodes.get(*name){
    out+=&format!("{name} {node}\n");}}}
 out}
pub fn demo(input:&str)->Result<String,LgfError>{
 let data=digraph_reader(input)?;
 let mut out=String::from("A digraph is read from 'digraph.lgf'.\n");
 out+=&format!("Number of nodes: {}\n",data.graph.count_nodes());
 out+=&format!("Number of arcs: {}\n",data.graph.count_arcs());
 out+="We can write it to the standard output:\n";
 out+=&digraph_writer(&data,Some("capacity"),&["source","target"]);
 Ok(out)}
#[cfg(test)] mod tests{use super::*;
 const LGF:&str="@nodes\nlabel\n0\n1\n2\n@arcs\nlabel capacity\n0 1 10\n1 2 5\n@attributes\nsource 0\ntarget 2\n";
 #[test] fn read_write_roundtrip(){let out=demo(LGF).unwrap();
  assert!(out.contains("Number of nodes: 3"));assert!(out.contains("0 1 10"));
  assert!(out.contains("source 0"));
  let again=digraph_reader(&digraph_writer(&digraph_reader(LGF).unwrap(),
   Some("capacity"),&["source","target"])).unwrap();
  assert_eq!(again.graph.count_arcs(),2);
  assert_eq!(again.arc_maps["capacity"],vec![10,5]);}
 #[test] fn bad_arc_errors(){assert!(digraph_reader("@nodes\nlabel\n0\n@arcs\nlabel\n0 9\n").is_err());}
}
