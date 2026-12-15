//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btConvex2dConvex2dAlgorithm.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btConvex2dConvex2dAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: btVoronoiSimplexSolver/btGjkEpaPenetrationDepthSolver wiring and manifold creation unported; 2D convex SAT contact logic ported";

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

/// btConvex2dConvex2dAlgorithm: owns the manifold slot and the penetration
/// solver choice; contact generation itself is `collide_2d`.
#[derive(Clone,Debug,Default)]
pub struct Convex2dConvex2dAlgorithm{pub manifold_id:Option<usize>,pub own_manifold:bool,pub low_level_of_detail:bool}
impl Convex2dConvex2dAlgorithm{
 pub fn new()->Self{Self::default()}
 pub fn process_collision(&mut self,a:&Polygon2d,b:&Polygon2d)->Option<Contact2d>{
   let c=collide_2d(a,b);if c.is_some()&&self.manifold_id.is_none(){self.manifold_id=Some(0);self.own_manifold=true;}c}
 pub fn clear_manifold(&mut self){self.manifold_id=None;self.own_manifold=false;}
}
#[cfg(test)]mod tests{use super::*;
 fn sq(cx:f32)->Polygon2d{Polygon2d::new(vec![Vec2::new(cx-1.0,-1.0),Vec2::new(cx+1.0,-1.0),Vec2::new(cx+1.0,1.0),Vec2::new(cx-1.0,1.0)])}
 #[test]fn overlap_depth(){let c=collide_2d(&sq(0.0),&sq(1.5)).unwrap();assert!((c.depth-0.5).abs()<1e-5);assert!(c.normal.x>0.9);}
 #[test]fn separated(){assert!(collide_2d(&sq(0.0),&sq(3.0)).is_none());}}
