//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btGImpactShape.cpp` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btGImpactShape.cpp";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: Bullet btCollisionWorld ray callbacks and serialiser not ported; lock/inertia/ray/processAllTriangles logic ported";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GimImpactShapeType{Compound,Trimesh,TrimeshPart,Tetrahedron}
/// btTetrahedronShapeEx vertices.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BtTetrahedronShapeEx{pub vertices:[Vec3;4],pub margin:Scalar}
impl BtTetrahedronShapeEx{pub fn bound(&self)->Aabb{
  Aabb::from_points(&self.vertices).expanded(self.margin)}
 pub fn volume(&self)->Scalar{let [a,b,c,d]=self.vertices;
  ((b-a).cross(c-a).dot(d-a)/6.0).abs()}
 pub fn faces(&self)->[[Vec3;3];4]{let v=self.vertices;
  [[v[0],v[2],v[1]],[v[0],v[1],v[3]],[v[1],v[2],v[3]],[v[2],v[0],v[3]]]}}
/// Primitive manager kinds (CompoundPrimitiveManager/TrimeshPrimitiveManager).
#[derive(Clone,Debug,PartialEq)]
pub enum PrimitiveManager{Compound{children:Vec<Aabb>},
 Trimesh{triangles:Vec<[Vec3;3]>}}
impl PrimitiveManager{pub fn is_trimesh(&self)->bool{
  matches!(self,Self::Trimesh{..})}
 pub fn primitive_count(&self)->usize{match self{
  Self::Compound{children}=>children.len(),
  Self::Trimesh{triangles}=>triangles.len()}}
 pub fn primitive_box(&self,i:usize,margin:Scalar)->Aabb{match self{
  Self::Compound{children}=>children[i],
  Self::Trimesh{triangles}=>Aabb::from_points(&triangles[i]).expanded(margin)}}
 pub fn bound(&self,margin:Scalar)->Option<Aabb>{
  (0..self.primitive_count()).map(|i|self.primitive_box(i,margin))
   .reduce(|a,b|a.merged(b))}}
/// btGImpactShapeInterface common state.
#[derive(Clone,Debug,PartialEq)]
pub struct BtGImpactShapeInterface{pub shape_type:GimImpactShapeType,
 pub margin:Scalar,pub local_scaling:Vec3,pub needs_update:bool,
 pub manager:PrimitiveManager}
impl BtGImpactShapeInterface{
 pub fn new(shape_type:GimImpactShapeType,manager:PrimitiveManager)->Self{
  Self{shape_type,margin:0.01,local_scaling:Vec3::new(1.0,1.0,1.0),
   needs_update:true,manager}}
 pub fn set_margin(&mut self,m:Scalar){self.margin=m;self.needs_update=true;}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;
  self.needs_update=true;}
 pub fn update_bound(&mut self)->Option<Aabb>{self.needs_update=false;
  self.manager.bound(self.margin).map(|b|Aabb::new(
   Vec3::new(b.min.x*self.local_scaling.x,b.min.y*self.local_scaling.y,
    b.min.z*self.local_scaling.z),
   Vec3::new(b.max.x*self.local_scaling.x,b.max.y*self.local_scaling.y,
    b.max.z*self.local_scaling.z)))}
 pub fn calculate_local_inertia(&self,mass:Scalar)->Vec3{
  match self.manager.bound(self.margin){None=>Vec3::ZERO,Some(b)=>{
   let h=b.extents()*0.5;let m=mass/3.0;
   Vec3::new(m*(h.y*h.y+h.z*h.z),m*(h.x*h.x+h.z*h.z),
    m*(h.x*h.x+h.y*h.y))}}}}
/// btGImpactCompoundShape / btGImpactMeshShape / btGImpactMeshShapePart.
#[derive(Clone,Debug,PartialEq)]
pub struct BtGImpactCompoundShape{pub interface:BtGImpactShapeInterface}
#[derive(Clone,Debug,PartialEq)]
pub struct BtGImpactMeshShapePart{pub interface:BtGImpactShapeInterface,
 pub part_index:i32,pub locked:bool}
impl BtGImpactMeshShapePart{
 pub fn lock_child_shapes(&mut self){self.locked=true;}
 pub fn unlock_child_shapes(&mut self){self.locked=false;}
 pub fn triangles(&self)->&[[Vec3;3]]{match &self.interface.manager{
  PrimitiveManager::Trimesh{triangles}=>triangles,_=>&[]}}}
#[derive(Clone,Debug,PartialEq)]
pub struct BtGImpactMeshShape{pub parts:Vec<BtGImpactMeshShapePart>,
 pub margin:Scalar}
impl BtGImpactMeshShape{pub fn part_count(&self)->usize{self.parts.len()}
 pub fn bound(&self)->Option<Aabb>{self.parts.iter()
  .filter_map(|p|p.interface.manager.bound(self.margin))
  .reduce(|a,b|a.merged(b))}}
/// btGImpactMeshShapeData serialisation size estimate.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct BtGImpactMeshShapeData{pub triangle_count:usize,pub part_count:usize}
impl BtGImpactMeshShapeData{pub fn calculate_serialize_buffer_size(&self)->usize{
  64+self.part_count*32+self.triangle_count*3*3*4}}

/// processAllTriangles: stream triangles overlapping a bound.
pub fn process_all_triangles(part:&BtGImpactMeshShapePart,query:Aabb,
 callback:&mut dyn FnMut([Vec3;3],i32,i32)){
 for (i,t) in part.triangles().iter().enumerate(){
  if Aabb::from_points(t).overlaps(query){
   callback(*t,part.part_index,i as i32);}}}
/// Ray-triangle intersection (Moeller-Trumbore), fraction in [0,1].
pub fn ray_triangle(from:Vec3,to:Vec3,tri:[Vec3;3])->Option<(Scalar,Vec3)>{
 let dir=to-from;let e1=tri[1]-tri[0];let e2=tri[2]-tri[0];
 let p=dir.cross(e2);let det=e1.dot(p);if det.abs()<1e-12{return None;}
 let inv=1.0/det;let tv=from-tri[0];let u=tv.dot(p)*inv;
 if !(0.0..=1.0).contains(&u){return None;}
 let q=tv.cross(e1);let v=dir.dot(q)*inv;
 if v<0.0||u+v>1.0{return None;}
 let t=e2.dot(q)*inv;
 if (0.0..=1.0).contains(&t){Some((t,e1.cross(e2).normalized()))}else{None}}
/// rayTest / processAllTrianglesRay: closest hit over a part.
pub fn ray_test(part:&BtGImpactMeshShapePart,from:Vec3,to:Vec3)
 ->Option<(Scalar,Vec3,i32)>{let mut best:Option<(Scalar,Vec3,i32)>=None;
 for (i,t) in part.triangles().iter().enumerate(){
  if let Some((frac,normal))=ray_triangle(from,to,*t){
   if best.map_or(true,|(bf,_,_)|frac<bf){best=Some((frac,normal,i as i32));}}}
 best}
/// serialize: flat f32 vertex dump (count-prefixed) as byte buffer.
pub fn serialize_part(part:&BtGImpactMeshShapePart)->Vec<u8>{
 let mut out=Vec::new();
 out.extend_from_slice(&(part.triangles().len() as u32).to_le_bytes());
 for t in part.triangles(){for v in t{for c in [v.x,v.y,v.z]{
  out.extend_from_slice(&(c as f32).to_le_bytes());}}}
 out}
#[cfg(test)]mod tests{use super::*;
 #[test]fn ray_hits(){let part=BtGImpactMeshShapePart{part_index:0,locked:false,
   interface:BtGImpactShapeInterface::new(GimImpactShapeType::TrimeshPart,
    PrimitiveManager::Trimesh{triangles:vec![[Vec3::new(-1.0,-1.0,0.0),
     Vec3::new(1.0,-1.0,0.0),Vec3::new(0.0,1.0,0.0)]]})};
  let hit=ray_test(&part,Vec3::new(0.0,0.0,1.0),Vec3::new(0.0,0.0,-1.0));
  assert!(hit.is_some());assert_eq!(serialize_part(&part).len(),4+36);}}
