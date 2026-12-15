//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btGImpactBvh.h` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btGImpactBvh.h";
pub const ORIGINAL_LINES: u32 = 309;
pub const STATUS: &str = "written-partial: btPrimitiveManagerBase subclassing (trimesh/compound managers) not ported; btBvhTree/btGImpactBvh surface ported";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{pub fn new(min:Vec3,max:Vec3)->Self{Self{min:min.min(max),max:min.max(max)}}
 pub fn from_points(p:&[Vec3])->Self{let mut a=Self{min:Vec3::new(f64::INFINITY,f64::INFINITY,f64::INFINITY),
  max:Vec3::new(f64::NEG_INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY)};
  for &q in p{a=a.merged_point(q);} if p.is_empty(){Self{min:Vec3::ZERO,max:Vec3::ZERO}}else{a}}
 pub fn merged_point(self,p:Vec3)->Self{Self{min:self.min.min(p),max:self.max.max(p)}}
 pub fn merged(self,o:Self)->Self{Self{min:self.min.min(o.min),max:self.max.max(o.max)}}
 pub fn overlaps(self,o:Self)->bool{self.min.x<=o.max.x&&o.min.x<=self.max.x&&
  self.min.y<=o.max.y&&o.min.y<=self.max.y&&self.min.z<=o.max.z&&o.min.z<=self.max.z}
 pub fn contains(self,p:Vec3)->bool{p.x>=self.min.x&&p.x<=self.max.x&&p.y>=self.min.y&&
  p.y<=self.max.y&&p.z>=self.min.z&&p.z<=self.max.z}
 pub fn center(self)->Vec3{(self.min+self.max)*0.5}
 pub fn extents(self)->Vec3{self.max-self.min}
 pub fn surface_area(self)->Scalar{let e=self.extents();2.0*(e.x*e.y+e.y*e.z+e.z*e.x).max(0.0)}
 pub fn expanded(self,m:Scalar)->Self{let d=Vec3::new(m,m,m);Self{min:self.min-d,max:self.max+d}}
 pub fn ray_hit(self,from:Vec3,to:Vec3)->Option<Scalar>{let d=to-from;let mut t0=0.0f64;let mut t1=1.0f64;
  for i in 0..3{let (o,dd,lo,hi)=(from.axis(i),d.axis(i),self.min.axis(i),self.max.axis(i));
   if dd.abs()<1e-12{if o<lo||o>hi{return None;}}
   else{let mut a=(lo-o)/dd;let mut b=(hi-o)/dd;if a>b{std::mem::swap(&mut a,&mut b);}
    t0=t0.max(a);t1=t1.min(b);if t0>t1{return None;}}}Some(t0)}}

/// GIM_BVH_DATA: primitive bound + data index.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GimBvhData{pub bound:Aabb,pub data:i32}
/// GIM_BVH_TREE_NODE: bound plus escape/data index encoding.
/// Leaf: escape_or_data >= 0 is the data index. Internal: negative value
/// encodes -(escape index) so traversal can skip the subtree.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GimBvhTreeNode{pub bound:Aabb,pub escape_index_or_data_index:i32}
impl GimBvhTreeNode{pub fn leaf(bound:Aabb,data:i32)->Self{
  Self{bound,escape_index_or_data_index:data}}
 pub fn internal(bound:Aabb,escape:i32)->Self{
  Self{bound,escape_index_or_data_index:-escape}}
 pub fn is_leaf(self)->bool{self.escape_index_or_data_index>=0}
 pub fn data_index(self)->Option<i32>{self.is_leaf().then_some(self.escape_index_or_data_index)}
 pub fn escape_index(self)->Option<i32>{(!self.is_leaf()).then_some(-self.escape_index_or_data_index)}}

/// _calc_splitting_axis: largest extent axis of the combined bound.
pub fn calc_splitting_axis(items:&[GimBvhData])->usize{
 if items.is_empty(){return 0;}
 let bound=items.iter().map(|i|i.bound).reduce(|a,b|a.merged(b)).unwrap();
 let e=bound.extents();if e.x>=e.y&&e.x>=e.z{0}else if e.y>=e.z{1}else{2}}
/// _sort_and_calc_splitting_index: sort by centre on axis, median split.
pub fn sort_and_calc_splitting_index(items:&mut [GimBvhData])->usize{
 if items.len()<=1{return items.len();}
 let axis=calc_splitting_axis(items);
 items.sort_by(|a,b|a.bound.center().axis(axis)
  .partial_cmp(&b.bound.center().axis(axis)).unwrap_or(std::cmp::Ordering::Equal));
 items.len()/2}
/// build_tree / _build_sub_tree: recursive median-split BVH in flat
/// pre-order with escape indices (btBvhTree layout).
pub fn build_tree(items:&[GimBvhData])->Vec<GimBvhTreeNode>{
 let mut work=items.to_vec();let mut nodes=Vec::new();
 fn build(work:&mut [GimBvhData],nodes:&mut Vec<GimBvhTreeNode>){
  if work.is_empty(){return;}
  if work.len()==1{nodes.push(GimBvhTreeNode::leaf(work[0].bound,work[0].data));return;}
  let bound=work.iter().map(|i|i.bound).reduce(|a,b|a.merged(b)).unwrap();
  let slot=nodes.len();nodes.push(GimBvhTreeNode::internal(bound,0));
  let split=sort_and_calc_splitting_index(work);
  let (left,right)=work.split_at_mut(split);
  build(left,nodes);build(right,nodes);
  let escape=nodes.len() as i32;
  nodes[slot]=GimBvhTreeNode::internal(bound,escape);}
 build(&mut work,&mut nodes);nodes}
/// refit: recompute bounds bottom-up from current primitive bounds.
pub fn refit(nodes:&mut [GimBvhTreeNode],prim_bounds:&dyn Fn(i32)->Aabb){
 for i in (0..nodes.len()).rev(){
  if nodes[i].is_leaf(){nodes[i].bound=prim_bounds(nodes[i].escape_index_or_data_index);}
  else{let esc=(-nodes[i].escape_index_or_data_index) as usize;
   // children are the following node and the node after left subtree;
   // approximate by merging all descendant leaf bounds in (i, esc)
   let mut bound:Option<Aabb>=None;
   for n in &nodes[i+1..esc.min(nodes.len())]{if n.is_leaf(){
    bound=Some(match bound{None=>n.bound,Some(b)=>b.merged(n.bound)});}}
   if let Some(b)=bound{nodes[i].bound=b;}}}}
/// boxQuery: data indices whose leaf bounds overlap the query box.
pub fn box_query(nodes:&[GimBvhTreeNode],query:Aabb)->Vec<i32>{
 let mut out=Vec::new();let mut i=0usize;
 while i<nodes.len(){let n=nodes[i];
  if !n.bound.overlaps(query){i=if n.is_leaf(){i+1}
   else{((-n.escape_index_or_data_index) as usize).max(i+1)};continue;}
  if n.is_leaf(){out.push(n.escape_index_or_data_index);}i+=1;}
 out}
/// rayQuery: (data, fraction) hits sorted by fraction.
pub fn ray_query(nodes:&[GimBvhTreeNode],from:Vec3,to:Vec3)->Vec<(i32,Scalar)>{
 let mut out=Vec::new();let mut i=0usize;
 while i<nodes.len(){let n=nodes[i];
  match n.bound.ray_hit(from,to){None=>{i=if n.is_leaf(){i+1}
    else{((-n.escape_index_or_data_index) as usize).max(i+1)};}
   Some(t)=>{if n.is_leaf(){out.push((n.escape_index_or_data_index,t));}i+=1;}}}
 out.sort_by(|a,b|a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));out}
/// find_collision: overlapping leaf pairs between two trees
/// (_node_collision / _find_collision_pairs_recursive equivalent).
pub fn find_collision(a:&[GimBvhTreeNode],b:&[GimBvhTreeNode])->Vec<(i32,i32)>{
 let mut out=Vec::new();
 fn walk(a:&[GimBvhTreeNode],ai:usize,b:&[GimBvhTreeNode],bi:usize,
  out:&mut Vec<(i32,i32)>){
  if ai>=a.len()||bi>=b.len(){return;}
  if !a[ai].bound.overlaps(b[bi].bound){return;}
  match (a[ai].is_leaf(),b[bi].is_leaf()){
   (true,true)=>out.push((a[ai].escape_index_or_data_index,
     b[bi].escape_index_or_data_index)),
   (true,false)=>{walk(a,ai,b,bi+1,out);
     // right child starts after left subtree: scan via escape of left child
     let left=bi+1;let right=if left<b.len()&&!b[left].is_leaf(){
       (-b[left].escape_index_or_data_index) as usize}else{left+1};
     walk(a,ai,b,right,out);}
   (false,true)=>{walk(a,ai+1,b,bi,out);
     let left=ai+1;let right=if left<a.len()&&!a[left].is_leaf(){
       (-a[left].escape_index_or_data_index) as usize}else{left+1};
     walk(a,right,b,bi,out);}
   (false,false)=>{walk(a,ai+1,b,bi,out);
     let left=ai+1;let right=if left<a.len()&&!a[left].is_leaf(){
       (-a[left].escape_index_or_data_index) as usize}else{left+1};
     walk(a,right,b,bi,out);}}}
 walk(a,0,b,0,&mut out);out.sort();out.dedup();out}
/// Timing accumulator (bt_begin/end_gim02_tree_time counters).
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct TreeTimer{pub total_ns:u64,pub calls:u64}
impl TreeTimer{pub fn record(&mut self,ns:u64){self.total_ns+=ns;self.calls+=1;}
 pub fn average_ns(self)->f64{if self.calls==0{0.0}
  else{self.total_ns as f64/self.calls as f64}}}

/// btPairSet: deduplicated primitive index pairs.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct BtPairSet{pub pairs:Vec<(i32,i32)>}
impl BtPairSet{pub fn push_pair(&mut self,a:i32,b:i32){
  let p=if a<=b{(a,b)}else{(b,a)};
  if !self.pairs.contains(&p){self.pairs.push(p);}}
 pub fn len(&self)->usize{self.pairs.len()}}
/// btPrimitiveManagerBase as a trait (prototype pattern in original).
pub trait PrimitiveManagerBase{
 fn is_trimesh(&self)->bool;
 fn primitive_count(&self)->usize;
 fn primitive_box(&self,index:usize)->Aabb;
 fn primitive_triangle(&self,index:usize)->[Vec3;3];}
/// Triangle-list primitive manager.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct TrianglePrimitiveManager{pub triangles:Vec<[Vec3;3]>,pub margin:Scalar}
impl PrimitiveManagerBase for TrianglePrimitiveManager{
 fn is_trimesh(&self)->bool{true}
 fn primitive_count(&self)->usize{self.triangles.len()}
 fn primitive_box(&self,index:usize)->Aabb{
  Aabb::from_points(&self.triangles[index]).expanded(self.margin)}
 fn primitive_triangle(&self,index:usize)->[Vec3;3]{self.triangles[index]}}
/// btBvhTree / btGImpactBvh: manager + built tree.
#[derive(Clone,Debug,PartialEq)]
pub struct BtGImpactBvh{pub nodes:Vec<GimBvhTreeNode>,pub margin:Scalar}
impl BtGImpactBvh{pub fn build<M:PrimitiveManagerBase>(mgr:&M)->Self{
  let items:Vec<GimBvhData>=(0..mgr.primitive_count()).map(|i|GimBvhData{
   bound:mgr.primitive_box(i),data:i as i32}).collect();
  Self{nodes:build_tree(&items),margin:0.0}}
 pub fn box_query(&self,q:Aabb)->Vec<i32>{box_query(&self.nodes,q)}
 pub fn ray_query(&self,from:Vec3,to:Vec3)->Vec<(i32,Scalar)>{
  ray_query(&self.nodes,from,to)}
 pub fn find_collision(&self,other:&Self)->Vec<(i32,i32)>{
  find_collision(&self.nodes,&other.nodes)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn manager_bvh(){let mgr=TrianglePrimitiveManager{margin:0.0,
  triangles:vec![[Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0)]]};
  let bvh=BtGImpactBvh::build(&mgr);
  assert_eq!(bvh.box_query(Aabb::new(Vec3::ZERO,Vec3::new(2.0,2.0,2.0))),vec![0]);}}
