//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/gim_clip_polygon.h` (Blender upstream 7d892b4e).
//! License: GIMPACT tri-license LGPL/zlib/BSD (Francisco Leon Najera, 2006). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_clip_polygon.h";
pub const ORIGINAL_LINES: u32 = 199;
pub const STATUS: &str = "written-partial: macro-generic DISTANCE_PLANE_3D_FUNC instantiations for non-f64 scalar types not ported";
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

/// Plane as normal + constant: signed distance = n.p + d (unit n assumed).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Plane{pub normal:Vec3,pub d:Scalar}
impl Plane{pub fn from_points(a:Vec3,b:Vec3,c:Vec3)->Self{
  let n=(b-a).cross(c-a).normalized();Self{normal:n,d:-n.dot(a)}}
 pub fn distance(self,p:Vec3)->Scalar{self.normal.dot(p)+self.d}}
pub fn bt_distance_point_plane(plane:&Plane,p:Vec3)->Scalar{plane.distance(p)}
/// bt_vec_blend: point at fraction t between a and b.
pub fn bt_vec_blend(a:Vec3,b:Vec3,t:Scalar)->Vec3{a+(b-a)*t}
/// Sutherland-Hodgman clip keeping the front (distance>=0) side;
/// bt_plane_clip_polygon_collect variant also returns clipped-away points.
pub fn bt_plane_clip_polygon_collect(poly:&[Vec3],plane:&Plane)
 ->(Vec<Vec3>,Vec<Vec3>){let mut kept=Vec::new();let mut removed=Vec::new();
 if poly.is_empty(){return (kept,removed);}
 let mut prev=poly[poly.len()-1];let mut prev_d=plane.distance(prev);
 for &cur in poly{let cur_d=plane.distance(cur);
  if cur_d>=0.0{if prev_d<0.0{let t=prev_d/(prev_d-cur_d);
    kept.push(bt_vec_blend(prev,cur,t));}kept.push(cur);}
  else{if prev_d>=0.0{let t=prev_d/(prev_d-cur_d);
    let hit=bt_vec_blend(prev,cur,t);kept.push(hit);removed.push(hit);}
   removed.push(cur);}
  prev=cur;prev_d=cur_d;}
 (kept,removed)}
pub fn bt_plane_clip_polygon(poly:&[Vec3],plane:&Plane)->Vec<Vec3>{
 bt_plane_clip_polygon_collect(poly,plane).0}
pub fn bt_plane_clip_triangle(tri:[Vec3;3],plane:&Plane)->Vec<Vec3>{
 bt_plane_clip_polygon(&tri,plane)}
/// Clip against a convex hull of planes (all front sides kept).
pub fn clip_polygon_hull(poly:&[Vec3],planes:&[Plane])->Vec<Vec3>{
 let mut cur=poly.to_vec();for pl in planes{cur=bt_plane_clip_polygon(&cur,pl);
  if cur.is_empty(){break;}}cur}
pub fn polygon_area_centroid(poly:&[Vec3])->(Scalar,Vec3){
 if poly.len()<3{return (0.0,poly.first().copied().unwrap_or(Vec3::ZERO));}
 let mut n=Vec3::ZERO;let mut c=Vec3::ZERO;
 for i in 1..poly.len()-1{n=n+(poly[i]-poly[0]).cross(poly[i+1]-poly[0]);}
 for &p in poly{c=c+p;} (0.5*n.length(),c*(1.0/poly.len() as Scalar))}

/// DISTANCE_PLANE_3D_FUNC equivalent for f64 planes stored as [nx,ny,nz,d].
pub fn distance_plane_3d(plane:[Scalar;4],p:Vec3)->Scalar{
 plane[0]*p.x+plane[1]*p.y+plane[2]*p.z+plane[3]}
pub fn plane_clip_polygon3d(poly:&[Vec3],plane:[Scalar;4])->Vec<Vec3>{
 bt_plane_clip_polygon(poly,&Plane{normal:Vec3::new(plane[0],plane[1],plane[2]),d:plane[3]})}
pub fn plane_clip_triangle3d(tri:[Vec3;3],plane:[Scalar;4])->Vec<Vec3>{
 plane_clip_polygon3d(&tri,plane)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn array_plane(){assert_eq!(distance_plane_3d([0.0,1.0,0.0,-2.0],
  Vec3::new(0.0,5.0,0.0)),3.0);}}
