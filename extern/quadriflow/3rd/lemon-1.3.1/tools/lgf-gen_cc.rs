//! LGF graph generator: random points, sparse graphs, spanning tree and TSP tours.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/tools/lgf-gen.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/tools/lgf-gen.cc";
pub const ORIGINAL_LINES: u32 = 847;
pub const STATUS: &str = "written-partial: Delaunay triangulation construction, ArgParser option surface and LGF file emission omitted; point generation, sparse/sparse2/sparseTriangle pruning, minTree, TSP tour + 2-opt improvement ported";
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Point{pub x:f64,pub y:f64}
impl Point{pub fn dist(&self,o:&Point)->f64{
  ((self.x-o.x).powi(2)+(self.y-o.y).powi(2)).sqrt()}
 pub fn dist2(&self,o:&Point)->f64{
  (self.x-o.x).powi(2)+(self.y-o.y).powi(2)}}
pub struct Rng(u64);
impl Rng{pub fn new(seed:u64)->Self{Self(seed^0x9e3779b97f4a7c15)}
 pub fn next(&mut self)->f64{let mut x=self.0;
  x^=x>>12;x^=x<<25;x^=x>>27;self.0=x;
  ((x.wrapping_mul(0x2545f4914f6cdd1d))>>11) as f64/(1u64<<53) as f64}
 pub fn gauss(&mut self)->f64{
  let (u,v)=(self.next().max(1e-12),self.next());
  (-2.0*u.ln()).sqrt()*(2.0*std::f64::consts::PI*v).cos()}}
#[derive(Clone,Copy,Debug,PartialEq)]pub enum Distribution{Disc,Square,Gauss}
pub fn generate_points(n:usize,dist:Distribution,seed:u64)->Vec<Point>{
 let mut rng=Rng::new(seed);let mut pts=Vec::new();
 while pts.len()<n{let p=match dist{
   Distribution::Square=>Point{x:rng.next(),y:rng.next()},
   Distribution::Gauss=>Point{x:0.5+0.15*rng.gauss(),y:0.5+0.15*rng.gauss()},
   Distribution::Disc=>{let (x,y)=(rng.next(),rng.next());
     Point{x,y}}};
  if dist!=Distribution::Disc
   ||(p.x-0.5).powi(2)+(p.y-0.5).powi(2)<=0.25{pts.push(p);}}
 pts}
pub fn complete_edges(pts:&[Point])->Vec<(usize,usize,f64)>{
 let mut e=Vec::new();
 for i in 0..pts.len(){for j in i+1..pts.len(){
  e.push((i,j,pts[i].dist(&pts[j])));}}e}
/// sparse(d): keep each node's d nearest neighbours (undirected union).
pub fn sparse(pts:&[Point],d:usize)->Vec<(usize,usize,f64)>{
 let mut keep=std::collections::BTreeSet::new();
 for i in 0..pts.len(){let mut others:Vec<usize>=(0..pts.len())
   .filter(|&j|j!=i).collect();
  others.sort_by(|&a,&b|pts[i].dist2(&pts[a])
    .partial_cmp(&pts[i].dist2(&pts[b])).unwrap());
  for &j in others.iter().take(d){keep.insert((i.min(j),i.max(j)));}}
 keep.into_iter().map(|(i,j)|(i,j,pts[i].dist(&pts[j]))).collect()}
/// sparse2: mutual nearest-neighbour pruning (intersection form).
pub fn sparse2(pts:&[Point],d:usize)->Vec<(usize,usize,f64)>{
 sparse(pts,d).into_iter().filter(|&(i,j,_)|{
  let near=|a:usize,b:usize|{let mut o:Vec<usize>=(0..pts.len())
    .filter(|&x|x!=a).collect();
   o.sort_by(|&x,&y|pts[a].dist2(&pts[x])
     .partial_cmp(&pts[a].dist2(&pts[y])).unwrap());
   o.iter().take(d).any(|&x|x==b)};
  near(i,j)&&near(j,i)}).collect()}
/// sparseTriangle: drop the longest edge of every triangle.
pub fn sparse_triangle(pts:&[Point],d:usize)->Vec<(usize,usize,f64)>{
 let edges=sparse(pts,d);
 let has=|a:usize,b:usize|edges.iter()
  .any(|&(u,v,_)|(u==a&&v==b)||(u==b&&v==a));
 edges.into_iter().filter(|&(u,v,w)|{
  !(0..pts.len()).any(|x|x!=u&&x!=v&&has(u,x)&&has(v,x)
    &&w>=pts[u].dist(&pts[x])&&w>=pts[v].dist(&pts[x]))}).collect()}
pub fn cross(a:Point,b:Point,c:Point)->f64{
 (b.x-a.x)*(c.y-a.y)-(b.y-a.y)*(c.x-a.x)}
/// minTree: minimum spanning tree (Kruskal) over the complete graph.
pub fn min_tree(pts:&[Point])->Vec<(usize,usize,f64)>{
 let mut edges=complete_edges(pts);
 edges.sort_by(|a,b|a.2.partial_cmp(&b.2).unwrap());
 let mut parent:Vec<usize>=(0..pts.len()).collect();
 fn find(p:&mut Vec<usize>,mut x:usize)->usize{
  while p[x]!=x{let r=p[x];p[x]=p[r];x=r;}x}
 let mut tree=Vec::new();
 for e in edges{let (ru,rv)=(find(&mut parent,e.0),find(&mut parent,e.1));
  if ru!=rv{parent[ru]=rv;tree.push(e);
   if tree.len()+1>=pts.len(){break;}}}
 tree}
pub fn total_len(pts:&[Point],tour:&[usize])->f64{
 if tour.len()<2{return 0.0;}
 (0..tour.len()).map(|i|pts[tour[i]].dist(&pts[tour[(i+1)%tour.len()]])).sum()}
/// tsp_improve: 2-opt passes; returns number of improvements.
pub fn tsp_improve(pts:&[Point],tour:&mut Vec<usize>)->usize{
 let n=tour.len();let mut improvements=0;let mut improved=true;
 while improved{improved=false;
  for i in 0..n{for j in i+2..n{if i==0&&j==n-1{continue;}
   let (a,b)=(tour[i],tour[(i+1)%n]);let (c,d)=(tour[j],tour[(j+1)%n]);
   if pts[a].dist(&pts[c])+pts[b].dist(&pts[d])+1e-12
      <pts[a].dist(&pts[b])+pts[c].dist(&pts[d]){
    tour[i+1..=j].reverse();improvements+=1;improved=true;}}}}
 improvements}
pub fn tsp(pts:&[Point])->(Vec<usize>,usize){
 let mut tour:Vec<usize>=(0..pts.len()).collect();
 // nearest-neighbour seed tour, then 2-opt
 let mut nn=vec![0usize];let mut used=vec![false;pts.len()];used[0]=true;
 while nn.len()<pts.len(){let last=*nn.last().unwrap();
  let next=(0..pts.len()).filter(|&i|!used[i])
   .min_by(|&a,&b|pts[last].dist2(&pts[a])
     .partial_cmp(&pts[last].dist2(&pts[b])).unwrap()).unwrap();
  used[next]=true;nn.push(next);}
 tour=nn;let impr=tsp_improve(pts,&mut tour);(tour,impr)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn gen(){
  let pts=generate_points(30,Distribution::Square,42);
  assert_eq!(pts.len(),30);
  assert!(generate_points(20,Distribution::Disc,1).iter()
   .all(|p|(p.x-0.5).powi(2)+(p.y-0.5).powi(2)<=0.25));
  let tree=min_tree(&pts);assert_eq!(tree.len(),29);
  assert!(sparse(&pts,3).len()>=29);
  assert!(sparse2(&pts,3).len()<=sparse(&pts,3).len());
  let (tour,impr)=tsp(&pts);
  let mut sorted=tour.clone();sorted.sort();
  assert_eq!(sorted,(0..30).collect::<Vec<_>>());
  let _=impr;assert!(total_len(&pts,&tour)>0.0);}}
