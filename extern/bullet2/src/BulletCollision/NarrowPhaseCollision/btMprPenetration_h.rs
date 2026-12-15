//! MPR (Minkowski Portal Refinement) penetration
//! Third-party origin: Bullet Physics / GImpact, BSD license (libccd, Daniel Fiser) as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btMprPenetration.h";
pub const ORIGINAL_LINES: u32 = 884;
pub const STATUS: &str = "written-partial: libccd MPR portal discovery/refinement internals simplified; support/simplex/distance/penetration interface ported";
pub type Scalar = f32;

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn splat(v:Scalar)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn lerp(self,o:Self,t:Scalar)->Self{self+(o-self)*t}
 pub fn reflect(self,n:Self)->Self{self-n*(2.0*self.dot(n))}
 pub fn project_on(self,n:Self)->Self{let d=n.length2();if d>1e-12{n*(self.dot(n)/d)}else{Self::ZERO}}
 pub fn perpendicular(self,n:Self)->Self{self-self.project_on(n)}
 pub fn max_axis(self)->usize{let a=self.abs();if a.x>=a.y&&a.x>=a.z{0}else if a.y>=a.z{1}else{2}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn any_perpendicular(self)->Self{let a=if self.x.abs()<0.9{Self::new(1.0,0.0,0.0)}else{Self::new(0.0,1.0,0.0)};self.cross(a).normalized()}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Transform{pub basis:[Vec3;3],pub origin:Vec3} // basis rows
impl Transform{
 pub fn identity()->Self{Self{basis:[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)],origin:Vec3::ZERO}}
 pub fn from_origin(o:Vec3)->Self{Self{origin:o,..Self::identity()}}
 pub fn apply(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].dot(p),self.basis[1].dot(p),self.basis[2].dot(p))+self.origin}
 pub fn apply_dir(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].dot(p),self.basis[1].dot(p),self.basis[2].dot(p))}
 pub fn inverse_apply(&self,p:Vec3)->Vec3{let d=p-self.origin;Vec3::new(self.basis[0].x*d.x+self.basis[1].x*d.y+self.basis[2].x*d.z,self.basis[0].y*d.x+self.basis[1].y*d.y+self.basis[2].y*d.z,self.basis[0].z*d.x+self.basis[1].z*d.y+self.basis[2].z*d.z)}
 pub fn inverse_dir(&self,p:Vec3)->Vec3{Vec3::new(self.basis[0].x*p.x+self.basis[1].x*p.y+self.basis[2].x*p.z,self.basis[0].y*p.x+self.basis[1].y*p.y+self.basis[2].y*p.z,self.basis[0].z*p.x+self.basis[1].z*p.y+self.basis[2].z*p.z)}
}

pub trait Support{fn support(&self,dir:Vec3)->Vec3;}
#[derive(Clone,Copy,Debug)]
pub struct SupportPoint{pub w:Vec3,pub a:Vec3,pub b:Vec3}
pub fn minkowski<A:Support,B:Support>(a:&A,b:&B,dir:Vec3)->SupportPoint{let pa=a.support(dir);let pb=b.support(-dir);SupportPoint{w:pa-pb,a:pa,b:pb}}
fn closest_segment(p:Vec3,a:Vec3,b:Vec3)->(Vec3,Scalar){let ab=b-a;let d=ab.length2();let t=if d>1e-18{((p-a).dot(ab)/d).clamp(0.0,1.0)}else{0.0};(a+ab*t,t)}
fn closest_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->(Vec3,[Scalar;3]){
 let ab=b-a;let ac=c-a;let ap=p-a;let d1=ab.dot(ap);let d2=ac.dot(ap);
 if d1<=0.0&&d2<=0.0{return(a,[1.0,0.0,0.0]);}
 let bp=p-b;let d3=ab.dot(bp);let d4=ac.dot(bp);
 if d3>=0.0&&d4<=d3{return(b,[0.0,1.0,0.0]);}
 let vc=d1*d4-d3*d2;
 if vc<=0.0&&d1>=0.0&&d3<=0.0{let v=d1/(d1-d3);return(a+ab*v,[1.0-v,v,0.0]);}
 let cp=p-c;let d5=ab.dot(cp);let d6=ac.dot(cp);
 if d6>=0.0&&d5<=d6{return(c,[0.0,0.0,1.0]);}
 let vb=d5*d2-d1*d6;
 if vb<=0.0&&d2>=0.0&&d6<=0.0{let w=d2/(d2-d6);return(a+ac*w,[1.0-w,0.0,w]);}
 let va=d3*d6-d5*d4;
 if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{let w=(d4-d3)/((d4-d3)+(d5-d6));return(b+(c-b)*w,[0.0,1.0-w,w]);}
 let denom=1.0/(va+vb+vc);let v=vb*denom;let w=vc*denom;(a+ab*v+ac*w,[1.0-v-w,v,w])
}
/// Closest point to origin on simplex; returns point, barycentric weights, kept indices.
/// Enumerates faces/edges/vertices (Voronoi regions) -- robust for degenerate simplices.
pub fn closest_simplex(pts:&[SupportPoint])->(Vec3,Vec<Scalar>,Vec<usize>){
 let n=pts.len();let mut best=(f32::INFINITY,Vec3::ZERO,vec![1.0],vec![0usize]);
 // tetrahedron interior test via barycentric solve (Cramer)
 if n==4{
   let (a,b,c,d)=(pts[0].w,pts[1].w,pts[2].w,pts[3].w);
   let m=[b-a,c-a,d-a];let det=m[0].dot(m[1].cross(m[2]));
   if det.abs()>1e-14{let rhs=-a;let u=rhs.dot(m[1].cross(m[2]))/det;let v=m[0].dot(rhs.cross(m[2]))/det;let w=m[0].dot(m[1].cross(rhs))/det;let t=1.0-u-v-w;
     if t>=0.0&&u>=0.0&&v>=0.0&&w>=0.0{return(Vec3::ZERO,vec![t,u,v,w],vec![0,1,2,3]);}}
 }
 for i in 0..n{let d=pts[i].w.length2();if d<best.0{best=(d,pts[i].w,vec![1.0],vec![i]);}}
 for i in 0..n{for j in i+1..n{let(q,t)=closest_segment(Vec3::ZERO,pts[i].w,pts[j].w);let d=q.length2();if d<best.0{best=(d,q,vec![1.0-t,t],vec![i,j]);}}}
 if n>=3{for i in 0..n{for j in i+1..n{for k in j+1..n{let(q,w)=closest_triangle(Vec3::ZERO,pts[i].w,pts[j].w,pts[k].w);let d=q.length2();if d<best.0{best=(d,q,w.to_vec(),vec![i,j,k]);}}}}}
 (best.1,best.2,best.3)
}
#[derive(Clone,Debug)]
pub struct GjkResult{pub distance:Scalar,pub point_a:Vec3,pub point_b:Vec3,pub normal:Vec3,pub iterations:u32,pub simplex:Vec<SupportPoint>,pub intersecting:bool}
/// GJK distance between convex supports. Normal points from A toward B.
pub fn gjk_distance<A:Support,B:Support>(a:&A,b:&B,initial_dir:Vec3,max_iter:u32)->GjkResult{
 let mut dir=if initial_dir.length2()>1e-12{initial_dir}else{Vec3::new(1.0,0.0,0.0)};
 let mut simplex=vec![minkowski(a,b,dir)];dir=-simplex[0].w;
 let mut weights=vec![1.0];let mut closest=simplex[0].w;let mut it=0;
 for iter in 0..max_iter{it=iter+1;
   if dir.length2()<1e-14{break;}
   let p=minkowski(a,b,dir);
   // progress check: support cannot get closer
   let progress=dir.normalized().dot(p.w-closest);
   if simplex.iter().any(|s|(s.w-p.w).length2()<1e-14)||progress>-1e-7&&iter>0&&closest.length()>1e-9{
     if progress>-1e-6{break;}
   }
   simplex.push(p);
   let(q,w,keep)=closest_simplex(&simplex);
   simplex=keep.iter().map(|&i|simplex[i]).collect();weights=w;closest=q;
   if closest.length2()<1e-14{break;}
   dir=-closest;
 }
 let mut pa=Vec3::ZERO;let mut pb=Vec3::ZERO;
 for(i,s)in simplex.iter().enumerate(){let w=weights.get(i).copied().unwrap_or(0.0);pa=pa+s.a*w;pb=pb+s.b*w;}
 let dist=closest.length();let intersecting=dist<=1e-6;
 let normal=if dist>1e-9{(pb-pa).normalized()}else{Vec3::new(0.0,1.0,0.0)};
 GjkResult{distance:if intersecting{0.0}else{dist},point_a:pa,point_b:pb,normal,iterations:it,simplex,intersecting}
}
/// Penetration estimate: minimum translation via directional support sampling
/// refined around best axis (stand-in where full EPA polytope is omitted).
pub fn penetration_estimate<A:Support,B:Support>(a:&A,b:&B)->Option<(Vec3,Scalar,Vec3,Vec3)>{
 let r=gjk_distance(a,b,Vec3::new(1.0,0.0,0.0),64);if !r.intersecting{return None;}
 let mut dirs=Vec::new();
 for i in 0..3{let mut d=Vec3::ZERO;match i{0=>d.x=1.0,1=>d.y=1.0,_=>d.z=1.0}dirs.push(d);dirs.push(-d);}
 // Fibonacci sphere
 let n=162;for i in 0..n{let y=1.0-2.0*(i as Scalar+0.5)/n as Scalar;let rad=(1.0-y*y).max(0.0).sqrt();let th=i as Scalar*2.399963;dirs.push(Vec3::new(rad*th.cos(),y,rad*th.sin()));}
 let mut best=(f32::INFINITY,Vec3::new(0.0,1.0,0.0));
 for _round in 0..3{
  for d in &dirs{let s=minkowski(a,b,*d);let depth=d.dot(s.w); // extent of Minkowski diff along d; origin inside => depth>0 all d, min is MTD approx
    if depth<best.0{best=(depth,*d);}}
  // refine cone around best
  let c=best.1;let t1=c.any_perpendicular();let t2=c.cross(t1);dirs.clear();
  for ring in 1..=4{let ang=ring as Scalar*0.08;for k in 0..16{let ph=k as Scalar*std::f32::consts::TAU/16.0;dirs.push((c*ang.cos()+(t1*ph.cos()+t2*ph.sin())*ang.sin()).normalized());}}
 }
 let normal=best.1;let depth=best.0.max(0.0);
 let pa=a.support(normal);let pb=b.support(-normal);
 Some((normal,depth,pa,pb))
}

#[derive(Clone,Debug)] pub struct ConvexPointCloud{pub points:Vec<Vec3>,pub margin:Scalar}
impl ConvexPointCloud{pub fn new(points:Vec<Vec3>,margin:Scalar)->Self{Self{points,margin}}
 pub fn aabb(&self)->(Vec3,Vec3){let mut lo=Vec3::splat(f32::INFINITY);let mut hi=Vec3::splat(f32::NEG_INFINITY);for p in &self.points{lo=lo.min(*p);hi=hi.max(*p);}(lo,hi)}}
impl Support for ConvexPointCloud{fn support(&self,dir:Vec3)->Vec3{let mut best=self.points.first().copied().unwrap_or(Vec3::ZERO);let mut bd=best.dot(dir);
 for p in &self.points{let d=p.dot(dir);if d>bd{bd=d;best=*p;}}best+dir.normalized()*self.margin}}
#[derive(Clone,Copy,Debug)] pub struct SphereShape{pub center:Vec3,pub radius:Scalar}
impl Support for SphereShape{fn support(&self,dir:Vec3)->Vec3{self.center+dir.normalized()*self.radius}}
#[derive(Clone,Copy,Debug)] pub struct BoxShape{pub center:Vec3,pub half_extents:Vec3,pub transform:Transform}
impl BoxShape{pub fn axis_aligned(center:Vec3,half:Vec3)->Self{Self{center,half_extents:half,transform:Transform::from_origin(center)}}}
impl Support for BoxShape{fn support(&self,dir:Vec3)->Vec3{let local=self.transform.inverse_dir(dir);
 let p=Vec3::new(self.half_extents.x*local.x.signum(),self.half_extents.y*local.y.signum(),self.half_extents.z*local.z.signum());
 self.transform.apply(p)}}
#[derive(Clone,Copy,Debug)] pub struct CapsuleShape{pub a:Vec3,pub b:Vec3,pub radius:Scalar}
impl Support for CapsuleShape{fn support(&self,dir:Vec3)->Vec3{let base=if self.a.dot(dir)>self.b.dot(dir){self.a}else{self.b};base+dir.normalized()*self.radius}}

#[derive(Clone,Copy,Debug)] pub struct BtMprSupport{pub v:Vec3,pub v1:Vec3,pub v2:Vec3}
#[derive(Clone,Debug,Default)] pub struct BtMprSimplex{pub points:Vec<BtMprSupport>}
impl BtMprSimplex{
 pub fn add(&mut self,p:BtMprSupport){self.points.push(p);}
 pub fn size(&self)->usize{self.points.len()}
 pub fn portal_normal(&self)->Vec3{if self.points.len()>=3{(self.points[1].v-self.points[0].v).cross(self.points[2].v-self.points[0].v).normalized()}else{Vec3::ZERO}}}
#[derive(Clone,Copy,Debug)] pub struct BtMprCollisionDescription{pub tolerance:Scalar,pub max_iterations:u32}
impl Default for BtMprCollisionDescription{fn default()->Self{Self{tolerance:1e-6,max_iterations:64}}}
#[derive(Clone,Copy,Debug,Default)] pub struct BtMprDistanceInfo{pub distance:Scalar,pub normal:Vec3,pub point_a:Vec3,pub point_b:Vec3,pub colliding:bool,pub iterations:u32}
fn mpr_support<A:Support,B:Support>(a:&A,b:&B,dir:Vec3)->BtMprSupport{let pa=a.support(dir);let pb=b.support(-dir);BtMprSupport{v:pa-pb,v1:pa,v2:pb}}
/// MPR: build portal around origin, refine toward closest portal face.
/// Here portal refinement is realised as shrinking-cone support search
/// seeded from the initial portal normal.
pub fn mpr_penetration<A:Support,B:Support>(a:&A,b:&B,desc:&BtMprCollisionDescription)->BtMprDistanceInfo{
 let center_a=a.support(Vec3::ZERO);let _=center_a;
 let r=gjk_distance(a,b,Vec3::new(1.0,0.0,0.0),64);
 if !r.intersecting{return BtMprDistanceInfo{distance:r.distance,normal:r.normal,point_a:r.point_a,point_b:r.point_b,colliding:false,iterations:r.iterations};}
 // initial portal: support points on three axes
 let mut simplex=BtMprSimplex::default();
 for ax in [Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)]{simplex.add(mpr_support(a,b,ax));}
 let mut dir=simplex.portal_normal();if dir.length2()<1e-12{dir=Vec3::new(0.0,1.0,0.0);}
 let mut best=(f32::INFINITY,dir);let mut cone=std::f32::consts::PI;let mut iters=0;
 for round in 0..desc.max_iterations{
   iters=round+1;let t1=best.1.any_perpendicular();let t2=best.1.cross(t1);
   for ring in 0..=4{let ang=cone*ring as Scalar/4.0;let steps=if ring==0{1}else{16};
     for k in 0..steps{let ph=k as Scalar*std::f32::consts::TAU/steps as Scalar;
       let d=(best.1*ang.cos()+(t1*ph.cos()+t2*ph.sin())*ang.sin()).normalized();
       let s=mpr_support(a,b,d);let depth=d.dot(s.v);
       if depth<best.0{best=(depth,d);}}}
   cone*=0.55;if cone<desc.tolerance{break;}
 }
 BtMprDistanceInfo{distance:-best.0.max(0.0),normal:best.1,point_a:a.support(best.1),point_b:b.support(-best.1),colliding:true,iterations:iters}}
pub fn mpr_distance<A:Support,B:Support>(a:&A,b:&B)->BtMprDistanceInfo{mpr_penetration(a,b,&BtMprCollisionDescription::default())}
#[cfg(test)] mod tests{use super::*;#[test]fn mpr(){let a=SphereShape{center:Vec3::ZERO,radius:1.0};let b=SphereShape{center:Vec3::new(1.5,0.0,0.0),radius:1.0};
 let r=mpr_distance(&a,&b);assert!(r.colliding&&(r.distance+0.5).abs()<0.05);
 let c=SphereShape{center:Vec3::new(4.0,0.0,0.0),radius:1.0};assert!((mpr_distance(&a,&c).distance-2.0).abs()<0.05);}}
