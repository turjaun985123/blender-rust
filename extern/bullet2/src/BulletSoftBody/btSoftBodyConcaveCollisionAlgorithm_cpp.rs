//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodyConcaveCollisionAlgorithm.cpp` (Blender upstream 7d892b4e).
//! Processing mesh triangles against soft-body nodes to generate contacts.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodyConcaveCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 316;
pub const STATUS: &str = "written-partial: dispatcher convex-vs-triangle narrow phase, persistent manifolds and BVH traversal omitted; closest-point-on-triangle, node/triangle contact generation with shape cache, AABB processCollision sweep and sphere-cast time of impact implemented";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn component_mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TriangleContact{pub node:usize,pub part_id:i32,
 pub triangle_index:i32,pub normal:Vec3,pub penetration:Scalar,
 pub barycentric:Vec3,pub point:Vec3}
pub fn triangle_normal(t:[Vec3;3])->Vec3{
 (t[1]-t[0]).cross(t[2]-t[0]).normalized()}
/// Closest point on triangle to p, with barycentric weights
/// (Ericson region tests, reimplemented).
pub fn closest_point_on_triangle(p:Vec3,t:[Vec3;3])->(Vec3,Vec3){
 let (a,b,c)=(t[0],t[1],t[2]);
 let ab=b-a;let ac=c-a;let ap=p-a;
 let d1=ab.dot(ap);let d2=ac.dot(ap);
 if d1<=0.0&&d2<=0.0{return (a,Vec3::new(1.0,0.0,0.0));}
 let bp=p-b;let d3=ab.dot(bp);let d4=ac.dot(bp);
 if d3>=0.0&&d4<=d3{return (b,Vec3::new(0.0,1.0,0.0));}
 let vc=d1*d4-d3*d2;
 if vc<=0.0&&d1>=0.0&&d3<=0.0{
  let v=d1/(d1-d3);return (a+ab*v,Vec3::new(1.0-v,v,0.0));}
 let cp=p-c;let d5=ab.dot(cp);let d6=ac.dot(cp);
 if d6>=0.0&&d5<=d6{return (c,Vec3::new(0.0,0.0,1.0));}
 let vb=d5*d2-d1*d6;
 if vb<=0.0&&d2>=0.0&&d6<=0.0{
  let w=d2/(d2-d6);return (a+ac*w,Vec3::new(1.0-w,0.0,w));}
 let va=d3*d6-d5*d4;
 if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{
  let w=(d4-d3)/((d4-d3)+(d5-d6));
  return (b+(c-b)*w,Vec3::new(0.0,1.0-w,w));}
 let denom=1.0/(va+vb+vc);
 let v=vb*denom;let w=vc*denom;
 (a+ab*v+ac*w,Vec3::new(1.0-v-w,v,w))}
#[derive(Clone,Debug,Default)]
pub struct TriangleProcessor{
 pub margin:Scalar,pub triangle_count:usize,
 pub cache:Vec<(i32,i32)>,pub contacts:Vec<TriangleContact>}
impl TriangleProcessor{
 pub fn new(margin:Scalar)->Self{Self{margin,..Self::default()}}
 pub fn clear_cache(&mut self){self.cache.clear();}
 /// processTriangle: test every node against this triangle; a contact
 /// forms when the node is within margin on the back side / near plane.
 pub fn process_triangle(&mut self,triangle:[Vec3;3],part_id:i32,
   triangle_index:i32,nodes:&[Vec3],node_radius:Scalar){
  self.triangle_count+=1;
  let key=(part_id,triangle_index);
  if !self.cache.contains(&key){self.cache.push(key);}
  let normal=triangle_normal(triangle);
  if normal.length2()==0.0{return;}
  for (i,&p) in nodes.iter().enumerate(){
   let (closest,bary)=closest_point_on_triangle(p,triangle);
   let delta=p-closest;
   let dist=delta.length();
   let signed=delta.dot(normal);
   let reach=node_radius+self.margin;
   if dist<reach{
    let penetration=reach-dist;
    let contact_normal=if signed>=0.0{normal}else{-normal};
    self.contacts.push(TriangleContact{node:i,part_id,triangle_index,
     normal:contact_normal,penetration,barycentric:bary,point:closest});}}}
 /// processCollision: sweep all triangles overlapping the soft AABB.
 pub fn process_collision(&mut self,triangles:&[(i32,i32,[Vec3;3])],
   nodes:&[Vec3],node_radius:Scalar,aabb_min:Vec3,aabb_max:Vec3){
  for &(part,index,tri) in triangles{
   let tmin=tri[0].component_min(tri[1]).component_min(tri[2]);
   let tmax=tri[0].component_max(tri[1]).component_max(tri[2]);
   if tmax.x<aabb_min.x||tmin.x>aabb_max.x
     ||tmax.y<aabb_min.y||tmin.y>aabb_max.y
     ||tmax.z<aabb_min.z||tmin.z>aabb_max.z{continue;}
   self.process_triangle(tri,part,index,nodes,node_radius);}}
}
/// LocalTriangleSphereCastCallback analogue: earliest sphere-vs-triangle
/// hit fraction along a cast, for calculateTimeOfImpact.
pub fn sphere_cast_triangle(center:Vec3,radius:Scalar,velocity:Vec3,
  triangle:[Vec3;3])->Option<Scalar>{
 let normal=triangle_normal(triangle);
 if normal.length2()==0.0{return None;}
 let dist=(center-triangle[0]).dot(normal);
 let vn=velocity.dot(normal);
 if vn.abs()<1e-12{return None;}
 // Time when signed distance reaches +/- radius.
 let target=if dist>=0.0{radius}else{-radius};
 let t=(target-dist)/vn;
 if !(0.0..=1.0).contains(&t){return None;}
 let hit_center=center+velocity*t;
 let (closest,_)=closest_point_on_triangle(hit_center,triangle);
 if (hit_center-closest).length()<=radius+1e-9{Some(t)}else{None}}
pub fn calculate_time_of_impact(center:Vec3,radius:Scalar,velocity:Vec3,
  triangles:&[[Vec3;3]])->Option<Scalar>{
 triangles.iter().filter_map(|t|
  sphere_cast_triangle(center,radius,velocity,*t))
  .fold(None,|best:Option<Scalar>,t|
   Some(best.map(|b|b.min(t)).unwrap_or(t)))}
#[cfg(test)]
mod tests{
 use super::*;
 fn ground()->[Vec3;3]{[Vec3::new(-1.0,0.0,-1.0),
  Vec3::new(1.0,0.0,-1.0),Vec3::new(0.0,0.0,1.0)]}
 #[test] fn closest_point_regions(){
  let (p,bary)=closest_point_on_triangle(Vec3::new(0.0,2.0,0.0),ground());
  assert!((p.y).abs()<1e-12);
  assert!((bary.x+bary.y+bary.z-1.0).abs()<1e-12);
  let (p,_)=closest_point_on_triangle(Vec3::new(5.0,0.0,-5.0),ground());
  assert_eq!(p,Vec3::new(1.0,0.0,-1.0));}
 #[test] fn node_contact_within_margin(){
  let mut proc=TriangleProcessor::new(0.01);
  let nodes=vec![Vec3::new(0.0,0.05,0.0),Vec3::new(0.0,1.0,0.0)];
  proc.process_triangle(ground(),0,7,&nodes,0.1);
  assert_eq!(proc.contacts.len(),1);
  assert_eq!(proc.contacts[0].node,0);
  assert_eq!(proc.contacts[0].triangle_index,7);
  assert!(proc.contacts[0].penetration>0.0);
  proc.clear_cache();assert!(proc.cache.is_empty());}
 #[test] fn aabb_sweep_skips_far_triangles(){
  let mut proc=TriangleProcessor::new(0.0);
  let far=[Vec3::new(10.0,10.0,10.0),Vec3::new(11.0,10.0,10.0),
   Vec3::new(10.0,10.0,11.0)];
  proc.process_collision(&[(0,0,ground()),(0,1,far)],
   &[Vec3::new(0.0,0.05,0.0)],0.1,Vec3::new(-2.0,-1.0,-2.0),
   Vec3::new(2.0,1.0,2.0));
  assert_eq!(proc.triangle_count,1);}
 #[test] fn sphere_cast_toi(){
  let t=calculate_time_of_impact(Vec3::new(0.0,1.0,0.0),0.25,
   Vec3::new(0.0,-1.0,0.0),&[ground()]).unwrap();
  assert!((t-0.75).abs()<1e-9);
  assert!(calculate_time_of_impact(Vec3::new(0.0,1.0,0.0),0.25,
   Vec3::new(0.0,1.0,0.0),&[ground()]).is_none());}
}
