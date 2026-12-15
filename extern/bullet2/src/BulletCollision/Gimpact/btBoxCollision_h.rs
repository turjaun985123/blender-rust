//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btBoxCollision.h` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btBoxCollision.h";
pub const ORIGINAL_LINES: u32 = 620;
pub const STATUS: &str = "written-partial: full btBoxBox SAT cache/incremental transform reuse and Bullet btTransform integration not ported";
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

/// eBT_PLANE_INTERSECTION_TYPE classification of a box against a plane.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PlaneIntersection{Back,Front,Intersect}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Mat3{pub rows:[Vec3;3]}
impl Mat3{pub const IDENTITY:Self=Self{rows:[Vec3{x:1.0,y:0.0,z:0.0},
 Vec3{x:0.0,y:1.0,z:0.0},Vec3{x:0.0,y:0.0,z:1.0}]};
 pub fn col(self,i:usize)->Vec3{Vec3::new(self.rows[0].axis(i),self.rows[1].axis(i),self.rows[2].axis(i))}
 pub fn mul_vec(self,v:Vec3)->Vec3{Vec3::new(self.rows[0].dot(v),self.rows[1].dot(v),self.rows[2].dot(v))}
 pub fn transpose(self)->Self{Self{rows:[self.col(0),self.col(1),self.col(2)]}}}
/// bt_mat3_dot_col: dot of a vector with one matrix column.
pub fn bt_mat3_dot_col(m:&Mat3,v:Vec3,col:usize)->Scalar{v.dot(m.col(col))}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Transform{pub basis:Mat3,pub origin:Vec3}
impl Transform{pub const IDENTITY:Self=Self{basis:Mat3::IDENTITY,origin:Vec3::ZERO};
 pub fn apply(self,p:Vec3)->Vec3{self.basis.mul_vec(p)+self.origin}}
/// btCompareTransformsEqual within tolerance.
pub fn bt_compare_transforms_equal(a:&Transform,b:&Transform,eps:Scalar)->bool{
 (a.origin-b.origin).length2()<=eps*eps&&(0..3).all(|i|(a.basis.rows[i]-b.basis.rows[i]).length2()<=eps*eps)}
/// Oriented box: centre, half extents, orientation rows.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Obb{pub center:Vec3,pub half:Vec3,pub basis:Mat3}
impl Obb{pub fn corners(self)->[Vec3;8]{let mut out=[Vec3::ZERO;8];
  for i in 0..8{let s=Vec3::new(if i&1==0{-1.0}else{1.0},if i&2==0{-1.0}else{1.0},
   if i&4==0{-1.0}else{1.0});let local=Vec3::new(s.x*self.half.x,s.y*self.half.y,s.z*self.half.z);
   out[i]=self.center+self.basis.mul_vec(local);}out}
 pub fn aabb(self)->Aabb{Aabb::from_points(&self.corners())}
 pub fn radius_on(self,axis:Vec3)->Scalar{(0..3).map(|i|self.half.axis(i)*
   axis.dot(self.basis.rows[i]).abs()).sum()}
 pub fn plane_classify(self,normal:Vec3,d:Scalar)->PlaneIntersection{
  let dist=self.center.dot(normal)+d;let r=self.radius_on(normal.normalized());
  if dist>r{PlaneIntersection::Front}else if dist<-r{PlaneIntersection::Back}
  else{PlaneIntersection::Intersect}}}
/// SAT over 3+3 face axes and 9 edge cross axes. Returns (axis, penetration)
/// of least penetration, or None when separated (btBoxBox core test).
pub fn box_box_sat(a:&Obb,b:&Obb)->Option<(Vec3,Scalar)>{
 let mut axes:Vec<Vec3>=Vec::new();
 for i in 0..3{axes.push(a.basis.rows[i]);axes.push(b.basis.rows[i]);}
 for i in 0..3{for j in 0..3{let c=a.basis.rows[i].cross(b.basis.rows[j]);
  if c.length2()>1e-10{axes.push(c.normalized());}}}
 let delta=b.center-a.center;let mut best:Option<(Vec3,Scalar)>=None;
 for axis in axes{let axis=axis.normalized();if axis.length2()<0.5{continue;}
  let dist=delta.dot(axis).abs();let pen=a.radius_on(axis)+b.radius_on(axis)-dist;
  if pen<0.0{return None;}
  if best.map_or(true,|(_,p)|pen<p){best=Some((if delta.dot(axis)<0.0{-axis}else{axis},pen));}}
 best}
pub fn box_box_collide(a:&Obb,b:&Obb)->bool{box_box_sat(a,b).is_some()}
/// Deepest corner of `b` inside `a` expanded by penetration, as contact point.
pub fn box_box_contact(a:&Obb,b:&Obb)->Option<(Vec3,Vec3,Scalar)>{
 let (axis,pen)=box_box_sat(a,b)?;let mut deepest=None::<(Vec3,Scalar)>;
 for c in b.corners(){let d=(c-a.center).dot(axis);
  if deepest.map_or(true,|(_,bd)|d<bd){deepest=Some((c,d));}}
 deepest.map(|(p,_)|(p,axis,pen))}
#[cfg(test)]mod tests{use super::*;
 #[test]fn sat_overlap_and_separation(){let a=Obb{center:Vec3::ZERO,half:Vec3::new(1.0,1.0,1.0),basis:Mat3::IDENTITY};
  let b=Obb{center:Vec3::new(1.5,0.0,0.0),..a};assert!(box_box_collide(&a,&b));
  let c=Obb{center:Vec3::new(3.0,0.0,0.0),..a};assert!(!box_box_collide(&a,&c));
  assert_eq!(a.plane_classify(Vec3::new(1.0,0.0,0.0),-5.0),PlaneIntersection::Back);}}
