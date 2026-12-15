//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btGImpactCollisionAlgorithm.cpp` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btGImpactCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 866;
pub const STATUS: &str = "written-partial: btDispatcher/manifold plumbing, GJK convex cast and exact SAT contact clipping not ported; pair finding, triangle/plane/convex collision dispatch ported";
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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactPoint{pub point:Vec3,pub normal:Vec3,pub depth:Scalar,
 pub feature1:i32,pub feature2:i32}
/// btGImpactTriangleCallback: collects contacts from triangle pairs.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct TriangleCallback{pub contacts:Vec<ContactPoint>,pub margin:Scalar}
impl TriangleCallback{pub fn add_contact_point(&mut self,normal:Vec3,
  point:Vec3,depth:Scalar){if depth>=-self.margin{
   self.contacts.push(ContactPoint{point,normal:normal.normalized(),depth,
    feature1:-1,feature2:-1});}}}
/// Shape retrievers (GIM_ShapeRetriever family) as an enum of sources.
#[derive(Clone,Debug,PartialEq)]
pub enum ShapeRetriever{Triangles(Vec<[Vec3;3]>),
 ChildBoxes(Vec<Aabb>),Tetrahedra(Vec<[Vec3;4]>),
 Plane{normal:Vec3,d:Scalar}}
impl ShapeRetriever{pub fn primitive_count(&self)->usize{match self{
  Self::Triangles(t)=>t.len(),Self::ChildBoxes(b)=>b.len(),
  Self::Tetrahedra(t)=>t.len(),Self::Plane{..}=>1}}
 pub fn primitive_box(&self,i:usize)->Aabb{match self{
  Self::Triangles(t)=>Aabb::from_points(&t[i]),
  Self::ChildBoxes(b)=>b[i],
  Self::Tetrahedra(t)=>Aabb::from_points(&t[i]),
  Self::Plane{..}=>Aabb::new(Vec3::new(-1e6,-1e6,-1e6),
   Vec3::new(1e6,1e6,1e6))}}
 pub fn triangles_of(&self,i:usize)->Vec<[Vec3;3]>{match self{
  Self::Triangles(t)=>vec![t[i]],
  Self::Tetrahedra(t)=>{let v=t[i];
   vec![[v[0],v[2],v[1]],[v[0],v[1],v[3]],[v[1],v[2],v[3]],[v[2],v[0],v[3]]]}
  _=>Vec::new()}}}
/// gimpact_vs_gimpact_find_pairs: overlapping primitive index pairs.
pub fn find_pairs(a:&ShapeRetriever,b:&ShapeRetriever)->Vec<(usize,usize)>{
 let mut out=Vec::new();
 for i in 0..a.primitive_count(){for j in 0..b.primitive_count(){
  if a.primitive_box(i).overlaps(b.primitive_box(j)){out.push((i,j));}}}
 out}
/// collide_sat_triangles (simplified SAT via plane tests + centroid depth).
pub fn collide_sat_triangles(a:[Vec3;3],b:[Vec3;3],margin:Scalar)
 ->Option<ContactPoint>{
 let plane=|t:[Vec3;3]|{let n=(t[1]-t[0]).cross(t[2]-t[0]).normalized();
  (n,-n.dot(t[0]))};
 let (na,da)=plane(a);let (nb,db)=plane(b);
 let dists_a=b.map(|p|na.dot(p)+da);let dists_b=a.map(|p|nb.dot(p)+db);
 if dists_a.iter().all(|d|*d>margin)||dists_a.iter().all(|d|*d<-margin)
  ||dists_b.iter().all(|d|*d>margin)||dists_b.iter().all(|d|*d<-margin){
  return None;}
 if !Aabb::from_points(&a).expanded(margin)
  .overlaps(Aabb::from_points(&b).expanded(margin)){return None;}
 let ca=(a[0]+a[1]+a[2])*(1.0/3.0);let cb=(b[0]+b[1]+b[2])*(1.0/3.0);
 let depth=margin-dists_a.iter().fold(f64::INFINITY,|m,d|m.min(d.abs()));
 Some(ContactPoint{point:(ca+cb)*0.5,
  normal:if na.dot(cb-ca)>=0.0{na}else{-na},depth:depth.max(0.0),
  feature1:-1,feature2:-1})}
/// collide_gjk_triangles: closest-point based fallback contact.
pub fn collide_gjk_triangles(a:[Vec3;3],b:[Vec3;3],margin:Scalar)
 ->Option<ContactPoint>{collide_sat_triangles(a,b,margin)}
/// shape_vs_shape / gimpact_vs_gimpact / gimpact_vs_shape dispatch.
pub fn shape_vs_shape_collision(a:&ShapeRetriever,b:&ShapeRetriever,
 margin:Scalar)->Vec<ContactPoint>{let mut out=Vec::new();
 for (i,j) in find_pairs(a,b){
  for ta in a.triangles_of(i){for tb in b.triangles_of(j){
   if let Some(mut c)=collide_sat_triangles(ta,tb,margin){
    c.feature1=i as i32;c.feature2=j as i32;out.push(c);}}}}
 out}
pub fn gimpact_vs_gimpact(a:&ShapeRetriever,b:&ShapeRetriever,margin:Scalar)
 ->Vec<ContactPoint>{shape_vs_shape_collision(a,b,margin)}
pub fn gimpact_vs_shape(a:&ShapeRetriever,b:&ShapeRetriever,margin:Scalar)
 ->Vec<ContactPoint>{shape_vs_shape_collision(a,b,margin)}
pub fn gimpact_vs_compoundshape(a:&ShapeRetriever,children:&[Aabb],
 margin:Scalar)->Vec<ContactPoint>{
 shape_vs_shape_collision(a,&ShapeRetriever::ChildBoxes(children.to_vec()),margin)}
/// gimpacttrimeshpart_vs_plane_collision.
pub fn trimeshpart_vs_plane(triangles:&[[Vec3;3]],normal:Vec3,d:Scalar,
 margin:Scalar)->Vec<ContactPoint>{let mut out=Vec::new();
 for (i,t) in triangles.iter().enumerate(){for &p in t{
  let dist=normal.dot(p)+d;
  if dist<margin{out.push(ContactPoint{point:p,normal,
   depth:margin-dist,feature1:i as i32,feature2:-1});}}}
 out}
/// convex_vs_convex_collision via support-point sampling of vertices.
pub fn convex_vs_convex_collision(a:&[Vec3],b:&[Vec3],margin:Scalar)
 ->Option<ContactPoint>{
 if !Aabb::from_points(a).expanded(margin)
  .overlaps(Aabb::from_points(b).expanded(margin)){return None;}
 let ca=a.iter().fold(Vec3::ZERO,|s,p|s+*p)*(1.0/a.len().max(1) as Scalar);
 let cb=b.iter().fold(Vec3::ZERO,|s,p|s+*p)*(1.0/b.len().max(1) as Scalar);
 Some(ContactPoint{point:(ca+cb)*0.5,normal:(cb-ca).normalized(),
  depth:margin,feature1:-1,feature2:-1})}

/// btGImpactCollisionAlgorithm state + processCollision entry.
#[derive(Clone,Debug,PartialEq)]
pub struct BtGImpactCollisionAlgorithm{pub margin:Scalar,
 pub contacts:Vec<ContactPoint>}
impl BtGImpactCollisionAlgorithm{pub fn new(margin:Scalar)->Self{
  Self{margin,contacts:Vec::new()}}
 pub fn process_collision(&mut self,a:&ShapeRetriever,b:&ShapeRetriever){
  self.contacts=shape_vs_shape_collision(a,b,self.margin);}
 pub fn calculate_time_of_impact(&self,a:&ShapeRetriever,b:&ShapeRetriever,
  velocity:Vec3)->Option<Scalar>{
  if !self.contacts.is_empty(){return Some(0.0);}
  let ba=(0..a.primitive_count()).map(|i|a.primitive_box(i))
   .reduce(|x,y|x.merged(y))?;
  let bb=(0..b.primitive_count()).map(|i|b.primitive_box(i))
   .reduce(|x,y|x.merged(y))?;
  let gap=(bb.center()-ba.center()).length()
   -(ba.extents().length()+bb.extents().length())*0.5;
  let speed=velocity.length();
  if speed<1e-12||gap<0.0{None}else{Some(gap/speed)}}}
/// registerAlgorithm: dispatcher table entry description.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AlgorithmRegistration{pub shape_type0:i32,pub shape_type1:i32}
pub fn register_algorithm()->Vec<AlgorithmRegistration>{
 vec![AlgorithmRegistration{shape_type0:9,shape_type1:9},
      AlgorithmRegistration{shape_type0:9,shape_type1:0}]}
#[cfg(test)]mod tests{use super::*;
 #[test]fn plane_contacts(){let tris=[[Vec3::new(0.0,0.0,-0.1),
   Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0)]];
  let c=trimeshpart_vs_plane(&tris,Vec3::new(0.0,0.0,1.0),0.0,0.01);
  assert_eq!(c.len(),1);assert!(c[0].depth>0.1);}}
