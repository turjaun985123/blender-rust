//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/gim_box_set.h` (Blender upstream 7d892b4e).
//! License: GIMPACT tri-license LGPL/zlib/BSD (Francisco Leon Najera, 2006). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_box_set.h";
pub const ORIGINAL_LINES: u32 = 640;
pub const STATUS: &str = "written-partial: GIM_BOX_TREE_TEMPLATE_SET template instantiations for other managers not ported; box tree/set/collider ported";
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

/// GIM_AABB_DATA.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GimAabbData{pub bound:Aabb,pub data:u32}
/// GIM_BOX_TREE_NODE with explicit left/right/escape indices.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GimBoxTreeNode{pub bound:Aabb,pub left:u32,pub right:u32,
 pub escape_index:u32,pub data:Option<u32>}
impl GimBoxTreeNode{pub fn is_leaf(&self)->bool{self.data.is_some()}}
/// gim_pair_set.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct GimPairSet{pub pairs:Vec<(u32,u32)>}
impl GimPairSet{pub fn push_pair(&mut self,a:u32,b:u32){
  let p=if a<=b{(a,b)}else{(b,a)};
  if !self.pairs.contains(&p){self.pairs.push(p);}}
 pub fn len(&self)->usize{self.pairs.len()}}
/// GIM_PRIMITIVE_MANAGER_PROTOTYPE as a trait.
pub trait PrimitiveManagerPrototype{
 fn is_trimesh(&self)->bool;
 fn primitive_count(&self)->usize;
 fn primitive_box(&self,index:usize)->Aabb;
 fn primitive_triangle(&self,index:usize)->[Vec3;3];}
pub fn calc_splitting_axis(items:&[GimAabbData])->usize{
 if items.is_empty(){return 0;}
 let e=items.iter().map(|i|i.bound).reduce(|a,b|a.merged(b)).unwrap().extents();
 if e.x>=e.y&&e.x>=e.z{0}else if e.y>=e.z{1}else{2}}
pub fn sort_and_calc_splitting_index(items:&mut [GimAabbData])->usize{
 if items.len()<=1{return items.len();}
 let axis=calc_splitting_axis(items);
 items.sort_by(|a,b|a.bound.center().axis(axis)
  .partial_cmp(&b.bound.center().axis(axis)).unwrap_or(std::cmp::Ordering::Equal));
 items.len()/2}
/// GIM_BOX_TREE build (_build_sub_tree/build_tree): flat pre-order nodes.
pub fn build_tree(items:&[GimAabbData])->Vec<GimBoxTreeNode>{
 let mut work=items.to_vec();let mut nodes=Vec::new();
 fn build(work:&mut [GimAabbData],nodes:&mut Vec<GimBoxTreeNode>)->u32{
  let slot=nodes.len() as u32;
  if work.len()==1{nodes.push(GimBoxTreeNode{bound:work[0].bound,
   left:0,right:0,escape_index:slot+1,data:Some(work[0].data)});return slot;}
  let bound=work.iter().map(|i|i.bound).reduce(|a,b|a.merged(b)).unwrap();
  nodes.push(GimBoxTreeNode{bound,left:0,right:0,escape_index:0,data:None});
  let split=sort_and_calc_splitting_index(work);
  let (l,r)=work.split_at_mut(split);
  let left=build(l,nodes);let right=build(r,nodes);
  let escape=nodes.len() as u32;
  nodes[slot as usize].left=left;nodes[slot as usize].right=right;
  nodes[slot as usize].escape_index=escape;slot}
 if !work.is_empty(){build(&mut work,&mut nodes);}nodes}
/// GIM_BOX_TREE_SET: tree plus queries.
#[derive(Clone,Debug,PartialEq)]
pub struct GimBoxTreeSet{pub nodes:Vec<GimBoxTreeNode>}
impl GimBoxTreeSet{pub fn build(items:&[GimAabbData])->Self{
  Self{nodes:build_tree(items)}}
 pub fn box_query(&self,query:Aabb)->Vec<u32>{let mut out=Vec::new();
  let mut stack=vec![0usize];
  while let Some(i)=stack.pop(){if i>=self.nodes.len(){continue;}
   let n=self.nodes[i];if !n.bound.overlaps(query){continue;}
   match n.data{Some(d)=>out.push(d),
    None=>{stack.push(n.left as usize);stack.push(n.right as usize);}}}
  out.sort();out}
 pub fn ray_query(&self,from:Vec3,to:Vec3)->Vec<(u32,Scalar)>{
  let mut out=Vec::new();let mut stack=vec![0usize];
  while let Some(i)=stack.pop(){if i>=self.nodes.len(){continue;}
   let n=self.nodes[i];
   if let Some(t)=n.bound.ray_hit(from,to){
    match n.data{Some(d)=>out.push((d,t)),
     None=>{stack.push(n.left as usize);stack.push(n.right as usize);}}}}
  out.sort_by(|a,b|a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
  out}}
/// GIM_TREE_TREE_COLLIDER: overlapping leaf pairs between two sets.
pub fn tree_tree_collide(a:&GimBoxTreeSet,b:&GimBoxTreeSet)->Vec<(u32,u32)>{
 let mut out=Vec::new();let mut stack=vec![(0usize,0usize)];
 while let Some((ai,bi))=stack.pop(){
  if ai>=a.nodes.len()||bi>=b.nodes.len(){continue;}
  let (na,nb)=(a.nodes[ai],b.nodes[bi]);
  if !na.bound.overlaps(nb.bound){continue;}
  match (na.data,nb.data){(Some(da),Some(db))=>out.push((da,db)),
   (Some(_),None)=>{stack.push((ai,nb.left as usize));
    stack.push((ai,nb.right as usize));}
   (None,Some(_))=>{stack.push((na.left as usize,bi));
    stack.push((na.right as usize,bi));}
   (None,None)=>{stack.push((na.left as usize,bi));
    stack.push((na.right as usize,bi));}}}
 out.sort();out.dedup();out}

#[cfg(test)]mod tests{use super::*;
 #[test]fn tree_pairs(){let items:Vec<GimAabbData>=(0..4).map(|i|GimAabbData{
   bound:Aabb::new(Vec3::new(i as Scalar,0.0,0.0),
    Vec3::new(i as Scalar+0.5,1.0,1.0)),data:i}).collect();
  let set=GimBoxTreeSet::build(&items);
  assert_eq!(tree_tree_collide(&set,&set).len(),4);
  assert_eq!(set.box_query(Aabb::new(Vec3::ZERO,Vec3::new(0.6,1.0,1.0))),vec![0]);}}
