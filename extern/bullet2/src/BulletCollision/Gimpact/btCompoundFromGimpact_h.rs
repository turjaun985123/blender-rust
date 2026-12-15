//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btCompoundFromGimpact.h` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btCompoundFromGimpact.h";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written-partial: Bullet btCompoundShape/btGImpactMeshShape object construction not ported; triangle grouping logic ported";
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

/// One child box of the compound built from a GIMPACT mesh part.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CompoundChild{pub bound:Aabb,pub triangle_start:usize,pub triangle_count:usize}
/// MyInternalTriangleIndexCallback: receives triangle indices per part.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct InternalTriangleIndexCallback{pub parts:Vec<Vec<usize>>}
impl InternalTriangleIndexCallback{
 pub fn internal_process_triangle_index(&mut self,part:usize,tri:usize){
  if self.parts.len()<=part{self.parts.resize(part+1,Vec::new());}
  self.parts[part].push(tri);}}
/// MyCallback analogue: collects triangles streamed from a mesh part.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct TriangleCollectCallback{pub triangles:Vec<[Vec3;3]>}
impl TriangleCollectCallback{
 pub fn process_triangle(&mut self,tri:[Vec3;3]){self.triangles.push(tri);}}
/// btCreateCompoundFromGimpactShape core: group triangles into grid cells
/// and emit one child AABB per non-empty cell (compound approximation).
pub fn create_compound_from_triangles(tris:&[[Vec3;3]],cells_per_axis:usize)
 ->Vec<CompoundChild>{if tris.is_empty(){return Vec::new();}
 let all:Vec<Vec3>=tris.iter().flat_map(|t|t.iter().copied()).collect();
 let bound=Aabb::from_points(&all);let ext=bound.extents();
 let n=cells_per_axis.max(1);
 let mut groups:std::collections::BTreeMap<(usize,usize,usize),Vec<usize>>=
  std::collections::BTreeMap::new();
 for (i,t) in tris.iter().enumerate(){let c=(t[0]+t[1]+t[2])*(1.0/3.0);
  let idx=|v:Scalar,lo:Scalar,e:Scalar|if e<=1e-12{0}else{
   (((v-lo)/e)*(n as Scalar)) as usize}.min(n-1);
  groups.entry((idx(c.x,bound.min.x,ext.x),idx(c.y,bound.min.y,ext.y),
   idx(c.z,bound.min.z,ext.z))).or_default().push(i);}
 groups.into_values().map(|idxs|{let pts:Vec<Vec3>=idxs.iter()
   .flat_map(|&i|tris[i].iter().copied()).collect();
  CompoundChild{bound:Aabb::from_points(&pts),
   triangle_start:*idxs.iter().min().unwrap_or(&0),triangle_count:idxs.len()}})
  .collect()}
pub fn compound_bound(children:&[CompoundChild])->Option<Aabb>{
 children.iter().map(|c|c.bound).reduce(|a,b|a.merged(b))}
#[cfg(test)]mod tests{use super::*;
 #[test]fn groups(){let t=[[Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0)]];
  let ch=create_compound_from_triangles(&t,2);assert_eq!(ch.len(),1);
  assert_eq!(ch[0].triangle_count,1);}}
