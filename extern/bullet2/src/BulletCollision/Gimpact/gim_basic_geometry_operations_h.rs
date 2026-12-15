//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/gim_basic_geometry_operations.h` (Blender upstream 7d892b4e).
//! License: GIMPACT tri-license LGPL/zlib/BSD (Francisco Leon Najera, 2006). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_basic_geometry_operations.h";
pub const ORIGINAL_LINES: u32 = 536;
pub const STATUS: &str = "written-partial: macro instantiations for 2D/other scalar types not ported; 3D f64 operations ported";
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

/// bt_edge_plane / plane through edge (a,b) with given normal direction:
/// returns (normal, d) with normal perpendicular to the edge.
pub fn bt_edge_plane(a:Vec3,b:Vec3,up:Vec3)->(Vec3,Scalar){
 let n=(b-a).cross(up).normalized();(n,-n.dot(a))}
/// bt_closest_point_on_segment: returns (point, parameter t in [0,1]).
pub fn bt_closest_point_on_segment(p:Vec3,a:Vec3,b:Vec3)->(Vec3,Scalar){
 let ab=b-a;let denom=ab.length2();
 let t=if denom<1e-12{0.0}else{((p-a).dot(ab)/denom).clamp(0.0,1.0)};
 (a+ab*t,t)}
/// bt_line_plane_collision: parameter along segment a->b hitting plane,
/// None when parallel or outside [0,1].
pub fn bt_line_plane_collision(a:Vec3,b:Vec3,normal:Vec3,d:Scalar)->Option<Scalar>{
 let da=normal.dot(a)+d;let db=normal.dot(b)+d;let denom=da-db;
 if denom.abs()<1e-12{return None;}
 let t=da/denom;if (0.0..=1.0).contains(&t){Some(t)}else{None}}
/// bt_segment_collision: closest points between two segments.
/// Returns (point_on_1, point_on_2, squared distance).
pub fn bt_segment_collision(p1:Vec3,q1:Vec3,p2:Vec3,q2:Vec3)->(Vec3,Vec3,Scalar){
 let d1=q1-p1;let d2=q2-p2;let r=p1-p2;
 let a=d1.length2();let e=d2.length2();let f=d2.dot(r);
 let (mut s,mut t);
 if a<1e-12&&e<1e-12{s=0.0;t=0.0;}
 else if a<1e-12{s=0.0;t=(f/e).clamp(0.0,1.0);}
 else{let c=d1.dot(r);
  if e<1e-12{t=0.0;s=(-c/a).clamp(0.0,1.0);}
  else{let b=d1.dot(d2);let denom=a*e-b*b;
   s=if denom>1e-12{((b*f-c*e)/denom).clamp(0.0,1.0)}else{0.0};
   t=(b*s+f)/e;
   if t<0.0{t=0.0;s=(-c/a).clamp(0.0,1.0);}
   else if t>1.0{t=1.0;s=((b-c)/a).clamp(0.0,1.0);}}}
 let c1=p1+d1*s;let c2=p2+d2*t;(c1,c2,(c1-c2).length2())}
/// Closest point on triangle (barycentric region tests).
pub fn closest_point_on_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->Vec3{
 let ab=b-a;let ac=c-a;let ap=p-a;
 let d1=ab.dot(ap);let d2=ac.dot(ap);
 if d1<=0.0&&d2<=0.0{return a;}
 let bp=p-b;let d3=ab.dot(bp);let d4=ac.dot(bp);
 if d3>=0.0&&d4<=d3{return b;}
 let vc=d1*d4-d3*d2;
 if vc<=0.0&&d1>=0.0&&d3<=0.0{return a+ab*(d1/(d1-d3));}
 let cp=p-c;let d5=ab.dot(cp);let d6=ac.dot(cp);
 if d6>=0.0&&d5<=d6{return c;}
 let vb=d5*d2-d1*d6;
 if vb<=0.0&&d2>=0.0&&d6<=0.0{return a+ac*(d2/(d2-d6));}
 let va=d3*d6-d5*d4;
 if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{
  return b+(c-b)*((d4-d3)/((d4-d3)+(d5-d6)));}
 let denom=1.0/(va+vb+vc);a+ab*(vb*denom)+ac*(vc*denom)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PlaneIntersectionType{Back,Front,Intersect}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LinePlaneIntersectionType{Parallel,Intersect,Coplanar}
pub fn plane_intersection(normal:Vec3,d:Scalar,center:Vec3,radius:Scalar)
 ->PlaneIntersectionType{let dist=normal.dot(center)+d;
 if dist>radius{PlaneIntersectionType::Front}
 else if dist<-radius{PlaneIntersectionType::Back}
 else{PlaneIntersectionType::Intersect}}
/// POINT_IN_HULL: point on front side of every plane.
pub fn point_in_hull(p:Vec3,planes:&[(Vec3,Scalar)])->bool{
 planes.iter().all(|(n,d)|n.dot(p)+d>=-1e-9)}
/// PLANE_CLIP_SEGMENT: clip segment to front side, None if fully back.
pub fn plane_clip_segment(a:Vec3,b:Vec3,normal:Vec3,d:Scalar)
 ->Option<(Vec3,Vec3)>{let da=normal.dot(a)+d;let db=normal.dot(b)+d;
 if da<0.0&&db<0.0{return None;}
 if da>=0.0&&db>=0.0{return Some((a,b));}
 let t=da/(da-db);let hit=a+(b-a)*t;
 if da<0.0{Some((hit,b))}else{Some((a,hit))}}
/// RAY_PLANE_COLLISION / LINE_PLANE_COLLISION with classification.
pub fn ray_plane_collision(origin:Vec3,dir:Vec3,normal:Vec3,d:Scalar)
 ->(LinePlaneIntersectionType,Option<Scalar>){
 let denom=normal.dot(dir);let dist=normal.dot(origin)+d;
 if denom.abs()<1e-12{if dist.abs()<1e-9{
   (LinePlaneIntersectionType::Coplanar,None)}
  else{(LinePlaneIntersectionType::Parallel,None)}}
 else{(LinePlaneIntersectionType::Intersect,Some(-dist/denom))}}
/// INTERSECT_PLANES: line common to two planes (point, direction).
pub fn intersect_planes(n1:Vec3,d1:Scalar,n2:Vec3,d2:Scalar)
 ->Option<(Vec3,Vec3)>{let dir=n1.cross(n2);let len2=dir.length2();
 if len2<1e-12{return None;}
 let point=(n2.cross(dir)*(-d1)+dir.cross(n1)*(-d2))*(1.0/len2);
 Some((point,dir.normalized()))}
/// LINE_INTERSECTION_PARAMS: parameters of closest approach of two lines.
pub fn line_intersection_params(p1:Vec3,d1:Vec3,p2:Vec3,d2:Vec3)
 ->Option<(Scalar,Scalar)>{let r=p1-p2;let a=d1.length2();let e=d2.length2();
 let b=d1.dot(d2);let denom=a*e-b*b;if denom.abs()<1e-12{return None;}
 let c=d1.dot(r);let f=d2.dot(r);
 Some(((b*f-c*e)/denom,(a*f-b*c)/denom))}
/// BOX_AXIS_INTERSECT: projection interval overlap on an axis.
pub fn box_axis_intersect(center_a:Vec3,half_a:Vec3,center_b:Vec3,half_b:Vec3,
 axis:Vec3)->bool{let ra=half_a.x*axis.x.abs()+half_a.y*axis.y.abs()
  +half_a.z*axis.z.abs();
 let rb=half_b.x*axis.x.abs()+half_b.y*axis.y.abs()+half_b.z*axis.z.abs();
 (center_b-center_a).dot(axis).abs()<=ra+rb}
/// SORT_3_INDICES by associated values ascending.
pub fn sort_3_indices(values:[Scalar;3])->[usize;3]{
 let mut idx=[0usize,1,2];
 idx.sort_by(|&a,&b|values[a].partial_cmp(&values[b])
  .unwrap_or(std::cmp::Ordering::Equal));idx}
#[cfg(test)]mod tests{use super::*;
 #[test]fn planes(){assert!(point_in_hull(Vec3::ZERO,
   &[(Vec3::new(1.0,0.0,0.0),1.0)]));
  assert_eq!(sort_3_indices([3.0,1.0,2.0]),[1,2,0]);
  let (p,_)=intersect_planes(Vec3::new(1.0,0.0,0.0),0.0,
   Vec3::new(0.0,1.0,0.0),0.0).unwrap();assert!(p.length()<1e-9);}}
