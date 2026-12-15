//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btConvexConvexAlgorithm.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btConvexConvexAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 873;
pub const STATUS: &str = "written-partial: btVoronoiSimplexSolver/btGjkEpaPenetrationDepthSolver exact simplex/EPA polytope bodies and btManifoldResult reporting unported; support-function GJK distance, penetration-depth search, contact construction and TOI bisection ported";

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
pub struct Quat{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Quat{
 pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn from_axis_angle(axis:Vec3,angle:f32)->Self{let a=axis.normalized();let s=(angle*0.5).sin();Self{x:a.x*s,y:a.y*s,z:a.z*s,w:(angle*0.5).cos()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();if l>1e-12{Self{x:self.x/l,y:self.y/l,z:self.z/l,w:self.w/l}}else{Self::IDENTITY}}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);v+q.cross(q.cross(v)+v*self.w)*2.0}
 pub fn mul(self,o:Self)->Self{Self{x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}.normalized()}
 /// Row-major rotation matrix columns are images of basis axes.
 pub fn basis(self)->[Vec3;3]{[self.rotate(Vec3::new(1.0,0.0,0.0)),self.rotate(Vec3::new(0.0,1.0,0.0)),self.rotate(Vec3::new(0.0,0.0,1.0))]}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{
 pub const IDENTITY:Self=Self{origin:Vec3::ZERO,rotation:Quat::IDENTITY};
 pub fn new(origin:Vec3,rotation:Quat)->Self{Self{origin,rotation:rotation.normalized()}}
 pub fn apply(self,p:Vec3)->Vec3{self.origin+self.rotation.rotate(p)}
 pub fn apply_dir(self,d:Vec3)->Vec3{self.rotation.rotate(d)}
 pub fn inverse(self)->Self{let r=self.rotation.conjugate();Self{origin:r.rotate(-self.origin),rotation:r}}
 pub fn compose(self,o:Self)->Self{Self{origin:self.apply(o.origin),rotation:self.rotation.mul(o.rotation)}}
 pub fn aabb_of(self,local:Aabb)->Aabb{let c=self.apply(local.center());let h=local.half_extents();let b=self.rotation.basis();
  let e=Vec3::new(b[0].x.abs()*h.x+b[1].x.abs()*h.y+b[2].x.abs()*h.z,b[0].y.abs()*h.x+b[1].y.abs()*h.y+b[2].y.abs()*h.z,b[0].z.abs()*h.x+b[1].z.abs()*h.y+b[2].z.abs()*h.z);
  Aabb::from_center_half(c,e)}
}

/// Convex shape reduced to its support function, as btConvexShape exposes via
/// localGetSupportingVertex. Margin is folded into the support point.
#[derive(Clone,Debug,PartialEq)]
pub enum ConvexShape{
 Sphere{center:Vec3,radius:f32},
 Box{center:Vec3,half_extents:Vec3,rotation:Quat},
 Capsule{center:Vec3,radius:f32,half_height:f32,axis:usize},
 Hull{points:Vec<Vec3>,margin:f32},
}
impl ConvexShape{
 pub fn support(&self,dir:Vec3)->Vec3{
  let d=dir.normalized();
  match self{
   ConvexShape::Sphere{center,radius}=>*center+d**radius,
   ConvexShape::Box{center,half_extents,rotation}=>{
     let local=rotation.conjugate().rotate(d);
     let p=Vec3::new(local.x.signum()*half_extents.x,local.y.signum()*half_extents.y,local.z.signum()*half_extents.z);
     *center+rotation.rotate(p)}
   ConvexShape::Capsule{center,radius,half_height,axis}=>{
     let mut seg=Vec3::ZERO;seg=seg.with_axis(*axis,if d.axis(*axis)>=0.0{*half_height}else{-*half_height});
     *center+seg+d**radius}
   ConvexShape::Hull{points,margin}=>{
     let best=points.iter().copied().max_by(|a,b|a.dot(d).partial_cmp(&b.dot(d)).unwrap()).unwrap_or(Vec3::ZERO);
     best+d**margin}}}
 pub fn center(&self)->Vec3{match self{ConvexShape::Sphere{center,..}|ConvexShape::Box{center,..}|ConvexShape::Capsule{center,..}=>*center,
   ConvexShape::Hull{points,..}=>{let n=points.len().max(1) as f32;points.iter().fold(Vec3::ZERO,|a,p|a+*p)/n}}}
 pub fn translated(&self,delta:Vec3)->Self{match self.clone(){
   ConvexShape::Sphere{center,radius}=>ConvexShape::Sphere{center:center+delta,radius},
   ConvexShape::Box{center,half_extents,rotation}=>ConvexShape::Box{center:center+delta,half_extents,rotation},
   ConvexShape::Capsule{center,radius,half_height,axis}=>ConvexShape::Capsule{center:center+delta,radius,half_height,axis},
   ConvexShape::Hull{points,margin}=>ConvexShape::Hull{points:points.iter().map(|p|*p+delta).collect(),margin}}}
}
#[derive(Clone,Copy,Debug)]
struct SimplexPoint{w:Vec3,a:Vec3,b:Vec3}
/// Closest point to the origin in the convex hull of `pts`, by enumerating
/// subsets and solving each affine-hull projection (KKT system). Returns the
/// point, barycentric weights and the achieving subset indices.
fn closest_in_hull(pts:&[SimplexPoint])->(Vec3,Vec<f32>,Vec<usize>){
 let n=pts.len();let mut best:(f32,Vec3,Vec<f32>,Vec<usize>)=(f32::INFINITY,Vec3::ZERO,Vec::new(),Vec::new());
 for mask in 1..(1usize<<n){
  let idx:Vec<usize>=(0..n).filter(|i|mask>>i&1==1).collect();let k=idx.len();
  // Solve [G 1; 1^T 0][lambda;mu]=[0;1], G_ij = p_i.p_j
  let m=k+1;let mut aug=vec![vec![0.0f32;m+1];m];
  for i in 0..k{for j in 0..k{aug[i][j]=pts[idx[i]].w.dot(pts[idx[j]].w);}aug[i][k]=1.0;aug[k][i]=1.0;}
  aug[k][m]=1.0;
  // Gaussian elimination with partial pivoting
  let mut ok=true;
  for col in 0..m{
   let piv=(col..m).max_by(|&r1,&r2|aug[r1][col].abs().partial_cmp(&aug[r2][col].abs()).unwrap()).unwrap();
   if aug[piv][col].abs()<1e-12{ok=false;break;}
   aug.swap(col,piv);
   for row in 0..m{if row!=col{let f=aug[row][col]/aug[col][col];
     for c in col..=m{let v=aug[col][c]*f;aug[row][c]-=v;}}}}
  if !ok{continue;}
  let lambda:Vec<f32>=(0..k).map(|i|aug[i][m]/aug[i][i]).collect();
  if lambda.iter().any(|l|*l<-1e-6){continue;}
  let point=idx.iter().zip(&lambda).fold(Vec3::ZERO,|acc,(&i,&l)|acc+pts[i].w*l);
  if point.length2()<best.0{best=(point.length2(),point,lambda,idx);}}
 (best.1,best.2,best.3)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GjkResult{pub distance:f32,pub point_a:Vec3,pub point_b:Vec3,pub normal:Vec3,pub intersecting:bool}
/// GJK distance between two convex shapes (btGjkPairDetector core).
pub fn gjk_distance(a:&ConvexShape,b:&ConvexShape)->GjkResult{
 let mut dir=b.center()-a.center();if dir.length2()<1e-12{dir=Vec3::new(1.0,0.0,0.0);}
 let mk=|d:Vec3|{let pa=a.support(d);let pb=b.support(-d);SimplexPoint{w:pa-pb,a:pa,b:pb}};
 let mut simplex=vec![mk(dir)];
 let mut result=GjkResult{distance:f32::INFINITY,point_a:Vec3::ZERO,point_b:Vec3::ZERO,normal:dir.normalized(),intersecting:false};
 for _ in 0..64{
  let (closest,weights,subset)=closest_in_hull(&simplex);
  let dist=closest.length();
  let pa=subset.iter().zip(&weights).fold(Vec3::ZERO,|acc,(&i,&l)|acc+simplex[i].a*l);
  let pb=subset.iter().zip(&weights).fold(Vec3::ZERO,|acc,(&i,&l)|acc+simplex[i].b*l);
  result=GjkResult{distance:dist,point_a:pa,point_b:pb,
    normal:if dist>1e-9{-closest/dist}else{(b.center()-a.center()).normalized()},intersecting:dist<=1e-7};
  if result.intersecting{break;}
  dir=-closest/dist;
  let w=mk(dir);
  // No progress past the supporting plane: converged.
  if w.w.dot(dir)<=closest.dot(dir)+1e-7{break;}
  simplex=subset.iter().map(|&i|simplex[i]).collect();
  if simplex.iter().any(|p|(p.w-w.w).length2()<1e-14){break;}
  simplex.push(w);
  if simplex.len()>4{simplex.remove(0);}}
 result}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Penetration{pub depth:f32,pub normal:Vec3,pub point_a:Vec3,pub point_b:Vec3}
/// Penetration depth: depth = min over unit u of h_{A-B}(u); the minimiser u
/// points from A toward B. Found by Fibonacci-sphere sampling plus tangent
/// hill-climbing (the EPA outcome, without EPA's polytope bookkeeping).
pub fn penetration_depth(a:&ConvexShape,b:&ConvexShape)->Option<Penetration>{
 if !gjk_distance(a,b).intersecting{return None;}
 let h=|u:Vec3|a.support(u).dot(u)-b.support(-u).dot(u);
 let mut best_u=(b.center()-a.center()).normalized();if best_u.length2()<0.5{best_u=Vec3::new(1.0,0.0,0.0);}
 let mut best=h(best_u);
 let n=256;let golden=2.399963f32;
 for i in 0..n{let y=1.0-2.0*(i as f32+0.5)/n as f32;let r=(1.0-y*y).max(0.0).sqrt();let t=golden*i as f32;
  let u=Vec3::new(r*t.cos(),y,r*t.sin());let v=h(u);if v<best{best=v;best_u=u;}}
 let mut step=0.25f32;
 while step>1e-5{
  let helper=if best_u.y.abs()<0.9{Vec3::new(0.0,1.0,0.0)}else{Vec3::new(1.0,0.0,0.0)};
  let t1=best_u.cross(helper).normalized();let t2=best_u.cross(t1);
  let mut improved=false;
  for cand in [best_u+t1*step,best_u-t1*step,best_u+t2*step,best_u-t2*step]{
   let u=cand.normalized();let v=h(u);if v<best-1e-9{best=v;best_u=u;improved=true;}}
  if !improved{step*=0.5;}}
 Some(Penetration{depth:best.max(0.0),normal:best_u,point_a:a.support(best_u),point_b:b.support(-best_u)})}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ContactPoint{pub position_a:Vec3,pub position_b:Vec3,pub normal_on_b:Vec3,pub distance:f32}
/// processCollision: report a contact when separated by less than the
/// threshold or penetrating. normalOnB points from B toward A (upstream).
pub fn process_collision(a:&ConvexShape,b:&ConvexShape,threshold:f32)->Option<ContactPoint>{
 let g=gjk_distance(a,b);
 if g.intersecting{
  let p=penetration_depth(a,b)?;
  Some(ContactPoint{position_a:p.point_a,position_b:p.point_b,normal_on_b:-p.normal,distance:-p.depth})}
 else if g.distance<=threshold{
  Some(ContactPoint{position_a:g.point_a,position_b:g.point_b,normal_on_b:-g.normal,distance:g.distance})}
 else{None}}
/// calculateTimeOfImpact by bisection on the GJK distance predicate along
/// linear centre motion (upstream uses conservative advancement; the root is
/// the same for pure translation).
pub fn calculate_time_of_impact(a:&ConvexShape,b:&ConvexShape,vel_a:Vec3,vel_b:Vec3)->f32{
 let hit=|t:f32|gjk_distance(&a.translated(vel_a*t),&b.translated(vel_b*t)).intersecting;
 if hit(0.0){return 0.0;}if !hit(1.0){return 1.0;}
 let (mut lo,mut hi)=(0.0f32,1.0f32);
 for _ in 0..28{let mid=(lo+hi)*0.5;if hit(mid){hi=mid;}else{lo=mid;}}hi}
#[cfg(test)]mod tests{use super::*;
 fn sph(x:f32,r:f32)->ConvexShape{ConvexShape::Sphere{center:Vec3::new(x,0.0,0.0),radius:r}}
 #[test]fn gjk_spheres(){let g=gjk_distance(&sph(0.0,1.0),&sph(3.0,1.0));
  assert!((g.distance-1.0).abs()<1e-4);assert!(g.normal.x>0.99);}
 #[test]fn gjk_box_sphere(){let bx=ConvexShape::Box{center:Vec3::ZERO,half_extents:Vec3::splat(1.0),rotation:Quat::IDENTITY};
  let g=gjk_distance(&bx,&sph(2.5,1.0));assert!((g.distance-0.5).abs()<1e-4);}
 #[test]fn penetration_spheres(){let p=penetration_depth(&sph(0.0,1.0),&sph(1.5,1.0)).unwrap();
  assert!((p.depth-0.5).abs()<1e-3);assert!(p.normal.x>0.99);}
 #[test]fn toi_spheres(){let t=calculate_time_of_impact(&sph(0.0,1.0),&sph(4.0,1.0),Vec3::new(4.0,0.0,0.0),Vec3::ZERO);
  assert!((t-0.5).abs()<0.01);}}
