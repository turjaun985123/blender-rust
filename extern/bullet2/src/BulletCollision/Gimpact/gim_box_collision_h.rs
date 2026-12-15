//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/gim_box_collision.h` (Blender upstream 7d892b4e).
//! License: GIMPACT tri-license LGPL/zlib/BSD (Francisco Leon Najera, 2006). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_box_collision.h";
pub const ORIGINAL_LINES: u32 = 578;
pub const STATUS: &str = "written-partial: contact-point generation from SAT axes (box_box_clip) not ported; GIM_AABB + transform-cache SAT ported";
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

/// GIM_AABB with the operations used by gim_box_collision.
pub type GimAabb=Aabb;
impl Aabb{pub fn from_triangle(a:Vec3,b:Vec3,c:Vec3)->Self{
  Self::from_points(&[a,b,c])}
 pub fn collides(self,o:Self)->bool{self.overlaps(o)}
 pub fn find_intersection(self,o:Self)->Option<Self>{
  if !self.overlaps(o){return None;}
  Some(Self{min:self.min.max(o.min),max:self.max.min(o.max)})}
 pub fn proximity(self,o:Self)->Scalar{
  let d=Vec3::new((o.min.x-self.max.x).max(self.min.x-o.max.x).max(0.0),
   (o.min.y-self.max.y).max(self.min.y-o.max.y).max(0.0),
   (o.min.z-self.max.z).max(self.min.z-o.max.z).max(0.0));
  d.length()}}
/// GIM_BOX_BOX_TRANSFORM_CACHE: relative rotation/translation between
/// two oriented boxes, cached for repeated SAT tests.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BoxBoxTransformCache{pub rotation:[[Scalar;3];3],
 pub abs_rotation:[[Scalar;3];3],pub translation:Vec3,
 pub center_a:Vec3,pub center_b:Vec3}
impl BoxBoxTransformCache{
 pub fn calc(center_a:Vec3,basis_a:[Vec3;3],center_b:Vec3,basis_b:[Vec3;3])
  ->Self{let mut rotation=[[0.0;3];3];let mut abs_rotation=[[0.0;3];3];
  for i in 0..3{for j in 0..3{
   rotation[i][j]=basis_a[i].dot(basis_b[j]);
   abs_rotation[i][j]=rotation[i][j].abs()+1e-9;}}
  let delta=center_b-center_a;
  let translation=Vec3::new(delta.dot(basis_a[0]),delta.dot(basis_a[1]),
   delta.dot(basis_a[2]));
  Self{rotation,abs_rotation,translation,center_a,center_b}}
 /// SAT test using the cached relative transform (15 axes).
 pub fn box_box_test(&self,half_a:Vec3,half_b:Vec3)->bool{
  let t=self.translation;let r=&self.rotation;let ar=&self.abs_rotation;
  let ha=[half_a.x,half_a.y,half_a.z];let hb=[half_b.x,half_b.y,half_b.z];
  let tv=[t.x,t.y,t.z];
  for i in 0..3{let rb:Scalar=(0..3).map(|j|hb[j]*ar[i][j]).sum();
   if tv[i].abs()>ha[i]+rb{return false;}}
  for j in 0..3{let ra:Scalar=(0..3).map(|i|ha[i]*ar[i][j]).sum();
   let dist:Scalar=(0..3).map(|i|tv[i]*r[i][j]).sum();
   if dist.abs()>ra+hb[j]{return false;}}
  // edge-edge axes (9): standard cross-axis inequalities
  for i in 0..3{for j in 0..3{
   let i1=(i+1)%3;let i2=(i+2)%3;let j1=(j+1)%3;let j2=(j+2)%3;
   let ra=ha[i1]*ar[i2][j]+ha[i2]*ar[i1][j];
   let rb=hb[j1]*ar[i][j2]+hb[j2]*ar[i][j1];
   let dist=(tv[i2]*r[i1][j]-tv[i1]*r[i2][j]).abs();
   if dist>ra+rb{return false;}}}
  true}}
pub fn bt_compare_transforms_equal(a_origin:Vec3,a_basis:[Vec3;3],
 b_origin:Vec3,b_basis:[Vec3;3],eps:Scalar)->bool{
 (a_origin-b_origin).length2()<=eps*eps
 &&(0..3).all(|i|(a_basis[i]-b_basis[i]).length2()<=eps*eps)}

#[cfg(test)]mod tests{use super::*;
 #[test]fn cache_sat(){let id=[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),
   Vec3::new(0.0,0.0,1.0)];
  let near=BoxBoxTransformCache::calc(Vec3::ZERO,id,Vec3::new(1.5,0.0,0.0),id);
  assert!(near.box_box_test(Vec3::new(1.0,1.0,1.0),Vec3::new(1.0,1.0,1.0)));
  let far=BoxBoxTransformCache::calc(Vec3::ZERO,id,Vec3::new(3.0,0.0,0.0),id);
  assert!(!far.box_box_test(Vec3::new(1.0,1.0,1.0),Vec3::new(1.0,1.0,1.0)));}}
