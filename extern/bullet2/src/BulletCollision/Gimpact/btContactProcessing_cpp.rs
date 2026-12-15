//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btContactProcessing.cpp` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btContactProcessing.cpp";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written";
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

/// GIM_CONTACT: point, normal, penetration depth, feature ids.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GimContact{pub point:Vec3,pub normal:Vec3,pub depth:Scalar,
 pub distance:Scalar,pub feature1:i32,pub feature2:i32}
impl GimContact{pub fn new(point:Vec3,normal:Vec3,depth:Scalar)->Self{
  Self{point,normal:normal.normalized(),depth,distance:-depth,feature1:-1,feature2:-1}}
 pub fn with_features(mut self,f1:i32,f2:i32)->Self{self.feature1=f1;self.feature2=f2;self}
 pub fn flipped(self)->Self{Self{normal:-self.normal,feature1:self.feature2,
  feature2:self.feature1,..self}}
 pub fn is_penetrating(self)->bool{self.depth>0.0}}

/// Quantised contact key (CONTACT_KEY_TOKEN): cell + normal bucket.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub struct ContactKeyToken{pub cell:[i64;3],pub normal_bucket:[i64;3],
 pub feature1:i32,pub feature2:i32}
pub fn contact_key(c:&GimContact,cell:Scalar)->ContactKeyToken{
 let q=|v:Scalar|(v/cell.max(1e-9)).round() as i64;
 ContactKeyToken{cell:[q(c.point.x),q(c.point.y),q(c.point.z)],
  normal_bucket:[(c.normal.x*8.0).round() as i64,(c.normal.y*8.0).round() as i64,
   (c.normal.z*8.0).round() as i64],feature1:c.feature1,feature2:c.feature2}}
/// merge_contacts: average contacts sharing a key, keeping max depth.
pub fn merge_contacts(contacts:&[GimContact],cell:Scalar)->Vec<GimContact>{
 let mut map:std::collections::BTreeMap<ContactKeyToken,(Vec3,Vec3,Scalar,usize,i32,i32)>=
  std::collections::BTreeMap::new();
 for c in contacts{let e=map.entry(contact_key(c,cell))
   .or_insert((Vec3::ZERO,Vec3::ZERO,f64::NEG_INFINITY,0,c.feature1,c.feature2));
  e.0=e.0+c.point;e.1=e.1+c.normal;e.2=e.2.max(c.depth);e.3+=1;}
 map.into_values().map(|(p,n,d,count,f1,f2)|GimContact::new(
  p*(1.0/count as Scalar),n,d).with_features(f1,f2)).collect()}
/// merge_contacts_unique: drop near-duplicates, keep deepest per key.
pub fn merge_contacts_unique(contacts:&[GimContact],cell:Scalar)->Vec<GimContact>{
 let mut map:std::collections::BTreeMap<ContactKeyToken,GimContact>=
  std::collections::BTreeMap::new();
 for &c in contacts{let k=contact_key(&c,cell);
  match map.get(&k){Some(old) if old.depth>=c.depth=>{}
   _=>{map.insert(k,c);}}}
 let mut out:Vec<GimContact>=map.into_values().collect();
 out.sort_by(|a,b|b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal));
 out}

#[cfg(test)]mod tests{use super::*;
 #[test]fn merges(){let c=GimContact::new(Vec3::ZERO,Vec3::new(1.0,0.0,0.0),0.3);
  let d=GimContact::new(Vec3::new(0.01,0.0,0.0),Vec3::new(1.0,0.0,0.0),0.5);
  assert_eq!(merge_contacts(&[c,d],0.1).len(),1);
  assert_eq!(merge_contacts_unique(&[c,d],0.1)[0].depth,0.5);}}
