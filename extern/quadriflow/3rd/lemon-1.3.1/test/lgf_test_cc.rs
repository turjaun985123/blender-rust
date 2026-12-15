//! Reading small LGF documents as digraph and graph, with source/target attributes.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/lgf_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/lgf_test.cc";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: LEMON DigraphReader/GraphReader builder chains omitted; the three LGF documents and their node/arc counts ported";
use std::collections::BTreeMap;
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Lgf{pub nodes:Vec<String>,pub arcs:Vec<(String,String)>,
 pub node_maps:BTreeMap<String,Vec<String>>,pub arc_maps:BTreeMap<String,Vec<String>>,
 pub attributes:BTreeMap<String,String>}
/// Minimal LGF reader: @nodes/@arcs/@edges/@attributes sections, label column
/// plus named map columns. Comments (#) and blank lines are skipped.
pub fn parse_lgf(text:&str)->Result<Lgf,String>{
 let mut lgf=Lgf::default();let mut section="";let mut node_cols:Vec<String>=Vec::new();
 let mut arc_cols:Vec<String>=Vec::new();
 for raw in text.lines(){let line=raw.trim();
  if line.is_empty()||line.starts_with('#'){continue;}
  if let Some(s)=line.strip_prefix('@'){section=s.trim();continue;}
  let toks:Vec<&str>=line.split_whitespace().collect();
  match section{
   "nodes"=>{if lgf.nodes.is_empty()&&node_cols.is_empty()&&toks[0]=="label"{
      node_cols=toks[1..].iter().map(|s|s.to_string()).collect();
      for c in &node_cols{lgf.node_maps.insert(c.clone(),Vec::new());}continue;}
     lgf.nodes.push(toks[0].to_string());
     for (i,c) in node_cols.iter().enumerate(){
      lgf.node_maps.get_mut(c).unwrap().push(toks.get(i+1).unwrap_or(&"").to_string());}}
   "arcs"|"edges"=>{if lgf.arcs.is_empty()&&arc_cols.is_empty()
      &&toks.iter().all(|t|t.chars().all(|c|c.is_alphabetic()||c=='_')){
      arc_cols=toks.iter().skip_while(|t|**t=="label").map(|s|s.to_string()).collect();
      // header form is just column names after endpoints; keep as-is
      for c in &arc_cols{lgf.arc_maps.entry(c.clone()).or_default();}continue;}
     if toks.len()<2{return Err(format!("bad arc line: {line}"));}
     lgf.arcs.push((toks[0].to_string(),toks[1].to_string()));
     for (i,c) in arc_cols.iter().enumerate(){
      lgf.arc_maps.get_mut(c).unwrap().push(toks.get(i+2).unwrap_or(&"").to_string());}}
   "attributes"=>{if toks.len()>=2{lgf.attributes.insert(toks[0].into(),toks[1].into());}}
   _=>return Err(format!("unknown section @{section}"))}}
 Ok(lgf)}
pub fn write_lgf(lgf:&Lgf,edge_section:&str)->String{
 let mut s=String::from("@nodes\nlabel");
 for c in lgf.node_maps.keys(){s.push(' ');s.push_str(c);}
 s.push('\n');
 for (i,n) in lgf.nodes.iter().enumerate(){s.push_str(n);
  for c in lgf.node_maps.values(){s.push(' ');s.push_str(&c[i]);}s.push('\n');}
 s.push('@');s.push_str(edge_section);s.push('\n');
 if !lgf.arc_maps.is_empty(){s.push_str("     ");
  s.push_str(&lgf.arc_maps.keys().cloned().collect::<Vec<_>>().join(" "));s.push('\n');}
 for (i,(u,v)) in lgf.arcs.iter().enumerate(){s.push_str(u);s.push(' ');s.push_str(v);
  for c in lgf.arc_maps.values(){s.push(' ');s.push_str(&c[i]);}s.push('\n');}
 if !lgf.attributes.is_empty(){s.push_str("@attributes\n");
  for (k,v) in &lgf.attributes{s.push_str(&format!("{k} {v}\n"));}}
 s}
pub struct ReaderConverter;pub struct WriterConverter;
impl ReaderConverter{pub fn convert(s:&str)->i64{s.parse().unwrap_or(0)}}
impl WriterConverter{pub fn convert(v:i64)->String{v.to_string()}}

pub const DIGRAPH_LGF:&str="@nodes\nlabel\n0\n1\n@arcs\n     label\n0 1  0\n1 0  1\n@attributes\nsource 0\ntarget 1\n";
pub const GRAPH_LGF:&str="@nodes\nlabel\n0\n1\n@edges\n     label\n0 1  0\n1 0  1\n";
pub const ONE_ARC_LGF:&str="@nodes\nlabel\n0\n1\n@arcs\n     label\n0 1  0\n";
pub fn main()->i32{
 let d=parse_lgf(DIGRAPH_LGF).unwrap();
 let g=parse_lgf(GRAPH_LGF).unwrap();
 let d1=parse_lgf(ONE_ARC_LGF).unwrap();
 if d.nodes.len()==2&&d.arcs.len()==2&&d.attributes["source"]=="0"
  &&d.attributes["target"]=="1"&&g.nodes.len()==2&&g.arcs.len()==2
  &&d1.nodes.len()==2&&d1.arcs.len()==1{0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn lgf(){assert_eq!(main(),0);}}
