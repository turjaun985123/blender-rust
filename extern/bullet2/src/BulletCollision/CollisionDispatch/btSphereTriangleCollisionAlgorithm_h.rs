//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btSphereTriangleCollisionAlgorithm.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btSphereTriangleCollisionAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn splat(v:f32)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->f32{self.dot(self)}
 pub fn length(self)->f32{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->f32{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:f32)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec3{type Output=Self;fn div(self,s:f32)->Self{self*(1.0/s)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{
 pub fn new(min:Vec3,max:Vec3)->Self{Self{min:min.min(max),max:min.max(max)}}
 pub fn from_center_half(c:Vec3,h:Vec3)->Self{Self::new(c-h,c+h)}
 pub fn center(self)->Vec3{(self.min+self.max)*0.5}
 pub fn half_extents(self)->Vec3{(self.max-self.min)*0.5}
 pub fn overlaps(self,o:Self)->bool{self.min.x<=o.max.x&&self.max.x>=o.min.x&&self.min.y<=o.max.y&&self.max.y>=o.min.y&&self.min.z<=o.max.z&&self.max.z>=o.min.z}
 pub fn contains_point(self,p:Vec3)->bool{p.x>=self.min.x&&p.x<=self.max.x&&p.y>=self.min.y&&p.y<=self.max.y&&p.z>=self.min.z&&p.z<=self.max.z}
 pub fn expanded(self,m:f32)->Self{Self::new(self.min-Vec3::splat(m),self.max+Vec3::splat(m))}
 pub fn union(self,o:Self)->Self{Self::new(self.min.min(o.min),self.max.max(o.max))}
 /// Slab ray test; returns (t_enter,t_exit) in units of `dir`.
 pub fn ray_interval(self,origin:Vec3,dir:Vec3)->Option<(f32,f32)>{
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::INFINITY);
  for i in 0..3{let (o,d,a,b)=(origin.axis(i),dir.axis(i),self.min.axis(i),self.max.axis(i));
   if d.abs()<1e-12{if o<a||o>b{return None;}}
   else{let (mut t0,mut t1)=((a-o)/d,(b-o)/d);if t0>t1{std::mem::swap(&mut t0,&mut t1);}lo=lo.max(t0);hi=hi.min(t1);if lo>hi{return None;}}}
  Some((lo,hi))}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SphereTriangleContact{pub point_on_triangle:Vec3,pub point_on_sphere:Vec3,pub normal_on_triangle:Vec3,pub distance:f32}
/// Closest point on triangle (region tests), shared by the contact query.
pub fn closest_point_on_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->Vec3{
 let (ab,ac,ap)=(b-a,c-a,p-a);
 let (d1,d2)=(ab.dot(ap),ac.dot(ap));
 if d1<=0.0&&d2<=0.0{return a;}
 let bp=p-b;let (d3,d4)=(ab.dot(bp),ac.dot(bp));
 if d3>=0.0&&d4<=d3{return b;}
 let vc=d1*d4-d3*d2;
 if vc<=0.0&&d1>=0.0&&d3<=0.0{return a+ab*(d1/(d1-d3));}
 let cp=p-c;let (d5,d6)=(ab.dot(cp),ac.dot(cp));
 if d6>=0.0&&d5<=d6{return c;}
 let vb=d5*d2-d1*d6;
 if vb<=0.0&&d2>=0.0&&d6<=0.0{return a+ac*(d2/(d2-d6));}
 let va=d3*d6-d5*d4;
 if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{return b+(c-b)*((d4-d3)/((d4-d3)+(d5-d6)));}
 let denom=1.0/(va+vb+vc);a+ab*(vb*denom)+ac*(vc*denom)}
/// btSphereTriangleCollisionAlgorithm core (via SphereTriangleDetector).
pub fn sphere_triangle_contact(center:Vec3,radius:f32,triangle:[Vec3;3])->Option<SphereTriangleContact>{
 let cp=closest_point_on_triangle(center,triangle[0],triangle[1],triangle[2]);
 let delta=center-cp;let dist=delta.length();
 if dist>radius{return None;}
 let normal=if dist>1e-9{delta/dist}else{(triangle[1]-triangle[0]).cross(triangle[2]-triangle[0]).normalized()};
 Some(SphereTriangleContact{point_on_triangle:cp,point_on_sphere:center-normal*radius,normal_on_triangle:normal,distance:dist-radius})}

#[derive(Clone,Debug,Default)]
pub struct SphereTriangleCollisionAlgorithm{pub manifold_id:Option<usize>,pub own_manifold:bool,is_swapped:bool}
impl SphereTriangleCollisionAlgorithm{
 pub fn create()->Self{Self::default()}
 pub fn create_swapped()->Self{Self{is_swapped:true,..Self::default()}}
 pub fn is_swapped(&self)->bool{self.is_swapped}
 pub fn clear_manifold(&mut self){self.manifold_id=None;self.own_manifold=false;}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn face_contact(){let tri=[Vec3::new(-1.0,0.0,-1.0),Vec3::new(1.0,0.0,-1.0),Vec3::new(0.0,0.0,1.0)];
  let c=sphere_triangle_contact(Vec3::new(0.0,0.4,0.0),0.5,tri).unwrap();
  assert!((c.distance+0.1).abs()<1e-5);assert!(c.normal_on_triangle.y>0.99);}}
