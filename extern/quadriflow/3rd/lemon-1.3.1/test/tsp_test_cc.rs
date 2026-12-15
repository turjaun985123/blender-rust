//! TSP heuristics: tour validity, tour cost, metric check, 2-opt improvement.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/tsp_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/tsp_test.cc";
pub const ORIGINAL_LINES: u32 = 287;
pub const STATUS: &str = "written-partial: LEMON FullGraph/map template variants and random large instances omitted; nearest-neighbour, greedy, nearest-insertion, 2-opt and metric-cost check ported";
pub fn tour_cost(cost:&[Vec<f64>],tour:&[usize])->f64{
 if tour.len()<2{return 0.0;}
 (0..tour.len()).map(|i|cost[tour[i]][tour[(i+1)%tour.len()]]).sum()}
pub fn check_tour(n:usize,tour:&[usize])->bool{
 tour.len()==n&&{let mut s=tour.to_vec();s.sort();s==(0..n).collect::<Vec<_>>()}}
pub fn check_metric_cost(cost:&[Vec<f64>])->bool{
 let n=cost.len();
 (0..n).all(|i|cost[i][i].abs()<1e-9&&(0..n).all(|j|
  cost[i][j]>=-1e-9&&(0..n).all(|k|
   cost[i][j]<=cost[i][k]+cost[k][j]+1e-9)))}
pub fn nearest_neighbor_tsp(cost:&[Vec<f64>])->Vec<usize>{
 let n=cost.len();let mut tour=vec![0usize];let mut used=vec![false;n];
 used[0]=true;
 while tour.len()<n{let last=*tour.last().unwrap();
  let next=(0..n).filter(|&i|!used[i])
   .min_by(|&a,&b|cost[last][a].partial_cmp(&cost[last][b]).unwrap()).unwrap();
  used[next]=true;tour.push(next);}
 tour}
pub fn greedy_tsp(cost:&[Vec<f64>])->Vec<usize>{
 // add cheapest edges that keep degree <=2 and create no subtour
 let n=cost.len();let mut edges:Vec<(usize,usize)>=Vec::new();
 for i in 0..n{for j in i+1..n{edges.push((i,j));}}
 edges.sort_by(|&(a,b),&(c,d)|cost[a][b].partial_cmp(&cost[c][d]).unwrap());
 let mut deg=vec![0usize;n];let mut parent:Vec<usize>=(0..n).collect();
 fn find(p:&mut Vec<usize>,mut x:usize)->usize{
  while p[x]!=x{let r=p[x];p[x]=p[r];x=r;}x}
 let mut chosen=Vec::new();
 for (u,v) in edges{
  if deg[u]>=2||deg[v]>=2{continue;}
  let (ru,rv)=(find(&mut parent,u),find(&mut parent,v));
  if ru==rv&&chosen.len()+1<n{continue;}
  parent[ru]=rv;deg[u]+=1;deg[v]+=1;chosen.push((u,v));
  if chosen.len()==n{break;}}
 // walk the cycle
 let mut tour=vec![0usize];let mut prev=usize::MAX;let mut cur=0usize;
 loop{let next=chosen.iter().find_map(|&(u,v)|{
   if u==cur&&v!=prev{Some(v)}else if v==cur&&u!=prev{Some(u)}else{None}});
  match next{Some(w)if w!=0=>{tour.push(w);prev=cur;cur=w;}
   _=>break;}}
 tour}
pub fn nearest_insertion_tsp(cost:&[Vec<f64>])->Vec<usize>{
 let n=cost.len();if n<=2{return (0..n).collect();}
 let mut tour=vec![0usize,1];let mut used=vec![false;n];
 used[0]=true;used[1]=true;
 while tour.len()<n{
  let node=(0..n).filter(|&i|!used[i])
   .min_by(|&a,&b|{let da=tour.iter().map(|&t|cost[a][t])
      .fold(f64::INFINITY,f64::min);
     let db=tour.iter().map(|&t|cost[b][t]).fold(f64::INFINITY,f64::min);
     da.partial_cmp(&db).unwrap()}).unwrap();
  let mut best=(f64::INFINITY,0usize);
  for i in 0..tour.len(){let (a,b)=(tour[i],tour[(i+1)%tour.len()]);
   let delta=cost[a][node]+cost[node][b]-cost[a][b];
   if delta<best.0{best=(delta,i+1);}}
  tour.insert(best.1,node);used[node]=true;}
 tour}
pub fn two_opt(cost:&[Vec<f64>],tour:&mut Vec<usize>){
 let n=tour.len();let mut improved=true;
 while improved{improved=false;
  for i in 0..n{for j in i+2..n{
   if i==0&&j==n-1{continue;}
   let (a,b)=(tour[i],tour[(i+1)%n]);
   let (c,d)=(tour[j],tour[(j+1)%n]);
   if cost[a][c]+cost[b][d]+1e-9<cost[a][b]+cost[c][d]{
    tour[i+1..=j].reverse();improved=true;}}}}}
pub fn euclidean_cost(points:&[(f64,f64)])->Vec<Vec<f64>>{
 points.iter().map(|&(x1,y1)|points.iter().map(|&(x2,y2)|
  ((x1-x2).powi(2)+(y1-y2).powi(2)).sqrt()).collect()).collect()}
pub fn tsp_test_small()->bool{
 let pts=[(0.0,0.0),(1.0,0.0),(1.0,1.0),(0.0,1.0),(0.5,0.5)];
 let cost=euclidean_cost(&pts);
 if !check_metric_cost(&cost){return false;}
 for mut tour in [nearest_neighbor_tsp(&cost),greedy_tsp(&cost),
                  nearest_insertion_tsp(&cost)]{
  if !check_tour(5,&tour){return false;}
  let before=tour_cost(&cost,&tour);two_opt(&cost,&mut tour);
  if !check_tour(5,&tour)||tour_cost(&cost,&tour)>before+1e-9{return false;}}
 // constant maps: 0 and 1 are metric, -1 is not (original checkMetricCost)
 let zero=vec![vec![0.0;3];3];let one=vec![vec![1.0;3];3];
 let neg=vec![vec![-1.0;3];3];
 check_metric_cost(&zero)&&!check_metric_cost(&neg)
  &&{let mut o=one.clone();for i in 0..3{o[i][i]=0.0;}check_metric_cost(&o)}}
pub fn main()->i32{if tsp_test_small(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn tsp(){assert_eq!(main(),0);}}
