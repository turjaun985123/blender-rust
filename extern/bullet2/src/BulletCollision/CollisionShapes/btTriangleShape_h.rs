//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 175;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTriangleShape / btTriangleShapeEx: single triangle convex shape, closest point, barycentric.

pub type Vec3=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalized(a:Vec3)->Vec3{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}
pub fn mul_comp(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn aabb_of(points:&[Vec3])->(Vec3,Vec3){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for p in points{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}if points.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
pub fn support_of(points:&[Vec3],dir:Vec3)->Vec3{let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;for p in points{let d=dot(*p,dir);if d>bd{bd=d;best=*p;}}best}

#[derive(Clone,Debug)] pub struct BtTriangleShape{pub vertices:[Vec3;3],pub margin:f32,pub local_scaling:Vec3}
impl BtTriangleShape{
 pub fn new(p0:Vec3,p1:Vec3,p2:Vec3)->Self{Self{vertices:[p0,p1,p2],margin:0.04,local_scaling:[1.0;3]}}
 pub fn scaled(&self)->[Vec3;3]{self.vertices.map(|v|mul_comp(v,self.local_scaling))}
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{support_of(&self.scaled(),dir)}
 pub fn support(&self,dir:Vec3)->Vec3{add(self.support_without_margin(dir),scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn num_vertices(&self)->usize{3}
 pub fn vertex(&self,i:usize)->Option<Vec3>{self.scaled().get(i).copied()}
 pub fn num_edges(&self)->usize{3}
 pub fn edge(&self,i:usize)->Option<(Vec3,Vec3)>{let v=self.scaled();Some((v[i%3],v[(i+1)%3]))}
 pub fn num_planes(&self)->usize{1}
 pub fn plane(&self)->(Vec3,Vec3){let v=self.scaled();(normalized(cross(sub(v[1],v[0]),sub(v[2],v[0]))),v[0])}
 pub fn normal(&self)->Vec3{self.plane().0}
 pub fn area(&self)->f32{let v=self.scaled();0.5*length(cross(sub(v[1],v[0]),sub(v[2],v[0])))}
 pub fn centroid(&self)->Vec3{let v=self.scaled();scale(add(add(v[0],v[1]),v[2]),1.0/3.0)}
 pub fn local_aabb(&self)->(Vec3,Vec3){aabb_of(&self.scaled())}
 pub fn is_inside(&self,pt:Vec3,tol:f32)->bool{
  let (n,a)=self.plane();dot(n,sub(pt,a)).abs()<=tol&&self.barycentric(pt).iter().all(|b|*b>=-tol)}
 pub fn barycentric(&self,pt:Vec3)->[f32;3]{
  let v=self.scaled();let (v0,v1,v2)=(sub(v[1],v[0]),sub(v[2],v[0]),sub(pt,v[0]));
  let d00=dot(v0,v0);let d01=dot(v0,v1);let d11=dot(v1,v1);let d20=dot(v2,v0);let d21=dot(v2,v1);
  let denom=d00*d11-d01*d01;
  if denom.abs()<1e-12{return [1.0,0.0,0.0];}
  let b=(d11*d20-d01*d21)/denom;let c=(d00*d21-d01*d20)/denom;
  [1.0-b-c,b,c]}
 /// Closest point on triangle (Ericson region tests).
 pub fn closest_point(&self,pt:Vec3)->Vec3{
  let [a,b,c]=self.scaled();
  let ab=sub(b,a);let ac=sub(c,a);let ap=sub(pt,a);
  let d1=dot(ab,ap);let d2=dot(ac,ap);
  if d1<=0.0&&d2<=0.0{return a;}
  let bp=sub(pt,b);let d3=dot(ab,bp);let d4=dot(ac,bp);
  if d3>=0.0&&d4<=d3{return b;}
  let vc=d1*d4-d3*d2;
  if vc<=0.0&&d1>=0.0&&d3<=0.0{let v=d1/(d1-d3);return add(a,scale(ab,v));}
  let cp=sub(pt,c);let d5=dot(ab,cp);let d6=dot(ac,cp);
  if d6>=0.0&&d5<=d6{return c;}
  let vb=d5*d2-d1*d6;
  if vb<=0.0&&d2>=0.0&&d6<=0.0{let w=d2/(d2-d6);return add(a,scale(ac,w));}
  let va=d3*d6-d5*d4;
  if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{
   let w=(d4-d3)/((d4-d3)+(d5-d6));return add(b,scale(sub(c,b),w));}
  let denom=1.0/(va+vb+vc);let v=vb*denom;let w=vc*denom;
  add(a,add(scale(ab,v),scale(ac,w)))}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let (lo,hi)=self.local_aabb();let e=sub(hi,lo);let k=mass/12.0;
  [k*(e[1]*e[1]+e[2]*e[2]),k*(e[0]*e[0]+e[2]*e[2]),k*(e[0]*e[0]+e[1]*e[1])]}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn name(&self)->&'static str{"Triangle"}
}
pub type BtTriangleShapeEx=BtTriangleShape;
#[cfg(test)] mod tests{use super::*;#[test] fn closest(){let t=BtTriangleShape::new([0.0;3],[2.0,0.0,0.0],[0.0,2.0,0.0]);assert_eq!(t.closest_point([0.5,0.5,3.0]),[0.5,0.5,0.0]);assert_eq!(t.area(),2.0);}}
