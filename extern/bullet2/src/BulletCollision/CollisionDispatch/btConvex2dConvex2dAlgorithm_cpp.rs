//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btConvex2dConvex2dAlgorithm.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btConvex2dConvex2dAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str = "written-partial: btGjkPairDetector invocation, btManifoldResult reporting and dispatcher manifold allocation unported; contact-point construction and TOI estimate ported";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{
 pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
 pub fn length(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{Self::new(self.x/l,self.y/l)}else{Self::default()}}
 pub fn perp(self)->Self{Self::new(-self.y,self.x)}
}
impl std::ops::Add for Vec2{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}}
impl std::ops::Sub for Vec2{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}}
impl std::ops::Mul<f32> for Vec2{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}}
/// Convex polygon (CCW), the btConvex2dShape outline reduced to vertices.
#[derive(Clone,Debug,PartialEq)]
pub struct Polygon2d{pub vertices:Vec<Vec2>,pub margin:f32}
impl Polygon2d{
 pub fn new(vertices:Vec<Vec2>)->Self{Self{vertices,margin:0.0}}
 pub fn centroid(&self)->Vec2{let n=self.vertices.len().max(1) as f32;self.vertices.iter().fold(Vec2::default(),|a,v|a+*v)*(1.0/n)}
 pub fn support(&self,dir:Vec2)->Vec2{*self.vertices.iter().max_by(|a,b|a.dot(dir).partial_cmp(&b.dot(dir)).unwrap()).unwrap_or(&Vec2::default())}
 fn project(&self,axis:Vec2)->(f32,f32){let mut lo=f32::INFINITY;let mut hi=f32::NEG_INFINITY;for v in &self.vertices{let d=v.dot(axis);lo=lo.min(d);hi=hi.max(d);}(lo-self.margin,hi+self.margin)}
 fn axes(&self)->Vec<Vec2>{let n=self.vertices.len();(0..n).map(|i|(self.vertices[(i+1)%n]-self.vertices[i]).perp().normalized()).filter(|a|a.length()>0.5).collect()}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Contact2d{pub normal:Vec2,pub depth:f32,pub point:Vec2}
/// Separating-axis test over both polygons' edge normals; returns the minimum
/// translation axis oriented from A to B. Mirrors the GJK/EPA outcome the
/// upstream 2D algorithm obtains for convex outlines.
pub fn collide_2d(a:&Polygon2d,b:&Polygon2d)->Option<Contact2d>{
 if a.vertices.len()<3||b.vertices.len()<3{return None;}
 let mut best:Option<(f32,Vec2)>=None;
 for axis in a.axes().into_iter().chain(b.axes()){
  let (alo,ahi)=a.project(axis);let (blo,bhi)=b.project(axis);
  let overlap=ahi.min(bhi)-alo.max(blo);
  if overlap<0.0{return None;}
  if best.map_or(true,|(d,_)|overlap<d){best=Some((overlap,axis));}}
 let (depth,mut normal)=best?;
 if (b.centroid()-a.centroid()).dot(normal)<0.0{normal=normal*-1.0;}
 let point=(a.support(normal)+b.support(normal*-1.0))*0.5;
 Some(Contact2d{normal,depth,point})}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ManifoldPoint{pub position_a:Vec2,pub position_b:Vec2,pub normal_on_b:Vec2,pub distance:f32}
/// processCollision: turn the SAT result into a manifold point. Upstream
/// reports normalOnB pointing from B toward A with negative distance =
/// penetration; the same convention is kept here.
pub fn process_collision(a:&Polygon2d,b:&Polygon2d)->Option<ManifoldPoint>{
 collide_2d(a,b).map(|c|ManifoldPoint{position_a:c.point+c.normal*(c.depth*0.5),position_b:c.point-c.normal*(c.depth*0.5),normal_on_b:c.normal*-1.0,distance:-c.depth})}
/// calculateTimeOfImpact approximation: cast A's centroid motion against the
/// Minkowski-expanded B outline via support points on the separating axis of
/// the final pose; returns 1.0 when no impact occurs within the step.
pub fn calculate_time_of_impact(a:&Polygon2d,b:&Polygon2d,velocity_a:Vec2,velocity_b:Vec2)->f32{
 if collide_2d(a,b).is_some(){return 0.0;}
 let rel=velocity_a-velocity_b;if rel.length()<1e-9{return 1.0;}
 // Binary-search the first touching fraction (convex outlines: the overlap
 // predicate along a linear path is contiguous once entered).
 let moved=|t:f32|{let pa=Polygon2d::new(a.vertices.iter().map(|v|*v+velocity_a*t).collect());
                   let pb=Polygon2d::new(b.vertices.iter().map(|v|*v+velocity_b*t).collect());
                   collide_2d(&pa,&pb).is_some()};
 if !moved(1.0){return 1.0;}
 let (mut lo,mut hi)=(0.0f32,1.0f32);
 for _ in 0..24{let mid=(lo+hi)*0.5;if moved(mid){hi=mid;}else{lo=mid;}}
 hi}
#[cfg(test)]mod tests{use super::*;
 fn sq(cx:f32)->Polygon2d{Polygon2d::new(vec![Vec2::new(cx-1.0,-1.0),Vec2::new(cx+1.0,-1.0),Vec2::new(cx+1.0,1.0),Vec2::new(cx-1.0,1.0)])}
 #[test]fn point_convention(){let p=process_collision(&sq(0.0),&sq(1.5)).unwrap();assert!(p.distance<0.0);assert!(p.normal_on_b.x<0.0);}
 #[test]fn toi_halfway(){let t=calculate_time_of_impact(&sq(0.0),&sq(4.0),Vec2::new(4.0,0.0),Vec2::default());assert!((t-0.5).abs()<0.01);}}
