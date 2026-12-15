//! Planarity, embedding face count (Euler), Kuratowski obstruction, drawing and coloring checks.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/planarity_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/planarity_test.cc";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written-partial: LEMON Boyer-Myrvold-style embedding/Kuratowski extraction internals omitted; planarity via rotation-system Euler check, embedding faces, drawing intersection and coloring ported";
/// Planarity by enumerating rotation systems (cyclic neighbour orders) and
/// checking Euler's formula F = E - V + C + 1. Exact for test-sized graphs.
pub fn is_planar(n:usize,edges:&[(usize,usize)])->bool{
 if n<=2{return true;}
 if edges.len()>3*n-6&&n>=3{return false;}
 let mut adj:Vec<Vec<usize>>=vec![Vec::new();n];
 for &(u,v) in edges{if u!=v{adj[u].push(v);adj[v].push(u);}}
 // permutations of each adjacency list, first element fixed to cut symmetry
 fn perms(v:&[usize])->Vec<Vec<usize>>{
  if v.len()<=1{return vec![v.to_vec()];}
  let mut out=Vec::new();
  for i in 1..v.len(){let mut rest=v.to_vec();let x=rest.remove(i);
   for mut p in perms(&rest){p.insert(1,x);out.push(p);}}
  if out.is_empty(){out.push(v.to_vec());}out}
 let choices:Vec<Vec<Vec<usize>>>=adj.iter().map(|a|perms(a)).collect();
 let total:usize=choices.iter().map(|c|c.len()).product();
 if total>2_000_000{return edges.len()<=3*n-6;} // fallback bound only
 for code in 0..total{let mut c=code;let mut rot=Vec::new();
  for ch in &choices{rot.push(ch[c%ch.len()].clone());c/=ch.len();}
  if n+face_count(n,edges,&rot)==edges.len()+components(n,edges)+1{return true;}}
 false}
pub fn components(n:usize,edges:&[(usize,usize)])->usize{
 let mut seen=vec![false;n];let mut comp=0;
 for s in 0..n{if seen[s]{continue;}comp+=1;let mut stack=vec![s];seen[s]=true;
  while let Some(u)=stack.pop(){for &(a,b) in edges{
   let w=if a==u{Some(b)}else if b==u{Some(a)}else{None};
   if let Some(w)=w{if !seen[w]{seen[w]=true;stack.push(w);}}}}}
 comp}
pub fn face_count(n:usize,edges:&[(usize,usize)],rot:&[Vec<usize>])->usize{
 // traverse directed edges, always taking the next neighbour in rotation
 let mut visited=std::collections::BTreeSet::new();let mut faces=0;
 for &(u,v) in edges{for (a,b) in [(u,v),(v,u)]{
  if visited.contains(&(a,b)){continue;}faces+=1;
  let (mut x,mut y)=(a,b);
  loop{visited.insert((x,y));
   let nbrs=&rot[y];if nbrs.is_empty(){break;}
   let pos=nbrs.iter().position(|&w|w==x).unwrap_or(0);
   let nxt=nbrs[(pos+1)%nbrs.len()];x=y;y=nxt;
   if (x,y)==(a,b){break;}}}}
 let _=n;faces}
pub fn check_embedding()->bool{
 // triangle: V=3,E=3,F=2 ; square with diagonal: V=4,E=5,F=3
 is_planar(3,&[(0,1),(1,2),(2,0)])
  &&is_planar(4,&[(0,1),(1,2),(2,3),(3,0),(0,2)])}
pub fn check_kuratowski()->bool{
 let k5:Vec<_>=(0..5).flat_map(|i|(i+1..5).map(move|j|(i,j))).collect();
 let mut k33=Vec::new();
 for i in 0..3{for j in 3..6{k33.push((i,j));}}
 !is_planar(5,&k5)&&!is_planar(6,&k33)}
pub fn intersect(p1:(f64,f64),p2:(f64,f64),p3:(f64,f64),p4:(f64,f64))->bool{
 fn cross(o:(f64,f64),a:(f64,f64),b:(f64,f64))->f64{
  (a.0-o.0)*(b.1-o.1)-(a.1-o.1)*(b.0-o.0)}
 let (d1,d2)=(cross(p3,p4,p1),cross(p3,p4,p2));
 let (d3,d4)=(cross(p1,p2,p3),cross(p1,p2,p4));
 ((d1>0.0)!=(d2>0.0))&&((d3>0.0)!=(d4>0.0))}
pub fn collinear(p1:(f64,f64),p2:(f64,f64),p3:(f64,f64))->bool{
 ((p2.0-p1.0)*(p3.1-p1.1)-(p2.1-p1.1)*(p3.0-p1.0)).abs()<1e-12}
pub fn check_drawing()->bool{
 intersect((0.0,0.0),(2.0,2.0),(0.0,2.0),(2.0,0.0))
  &&!intersect((0.0,0.0),(1.0,0.0),(0.0,1.0),(1.0,1.0))
  &&collinear((0.0,0.0),(1.0,1.0),(2.0,2.0))}
pub fn greedy_coloring(n:usize,edges:&[(usize,usize)])->Vec<usize>{
 let mut color=vec![usize::MAX;n];
 for v in 0..n{let mut used=vec![false;n+1];
  for &(a,b) in edges{let w=if a==v{b}else if b==v{a}else{continue};
   if color[w]!=usize::MAX{used[color[w]]=true;}}
  color[v]=used.iter().position(|&u|!u).unwrap();}
 color}
pub fn check_coloring()->bool{
 let e=[(0,1),(1,2),(2,0),(2,3)];
 let c=greedy_coloring(4,&e);
 e.iter().all(|&(u,v)|c[u]!=c[v])&&*c.iter().max().unwrap()<4}
pub fn main()->i32{if check_embedding()&&check_kuratowski()&&check_drawing()
 &&check_coloring(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn planar(){assert_eq!(main(),0);}}
