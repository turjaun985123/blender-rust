//! GJK pair detector implementation
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btGjkPairDetector.cpp";
pub const ORIGINAL_LINES: u32 = 1183;
pub const STATUS: &str = "written-partial: btVoronoiSimplexSolver / btSubSimplexConvexCast internals and debug-draw paths re-expressed via subset-enumeration simplex; exact simplex bookkeeping simplified";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum BtContactPointFlags{None=0,LateralFrictionInitialized=1,HasContactCfm=2,HasContactErp=4,ContactStiffnessDamping=8,FrictionAnchor=16,HasCombinedRollingFriction=32,HasCombinedSpinningFriction=64,HasCombinedFriction=128}
#[derive(Clone,Copy,Debug)]
pub struct BtManifoldPoint{
 pub local_point_a:Vec3,pub local_point_b:Vec3,pub position_world_on_a:Vec3,pub position_world_on_b:Vec3,
 pub normal_world_on_b:Vec3,pub distance1:Scalar,pub combined_friction:Scalar,pub combined_restitution:Scalar,
 pub part_id0:i32,pub part_id1:i32,pub index0:i32,pub index1:i32,
 pub applied_impulse:Scalar,pub applied_impulse_lateral1:Scalar,pub applied_impulse_lateral2:Scalar,
 pub lateral_friction_dir1:Vec3,pub lateral_friction_dir2:Vec3,pub life_time:i32,
 pub contact_point_flags:i32,pub prev_rhs:Scalar,pub contact_cfm:Scalar,pub contact_erp:Scalar,
 pub combined_rolling_friction:Scalar,pub combined_spinning_friction:Scalar,pub user_persistent_data:Option<u64>}
impl Default for BtManifoldPoint{fn default()->Self{Self{local_point_a:Vec3::ZERO,local_point_b:Vec3::ZERO,position_world_on_a:Vec3::ZERO,position_world_on_b:Vec3::ZERO,normal_world_on_b:Vec3::ZERO,distance1:0.0,combined_friction:0.0,combined_restitution:0.0,part_id0:0,part_id1:0,index0:0,index1:0,applied_impulse:0.0,applied_impulse_lateral1:0.0,applied_impulse_lateral2:0.0,lateral_friction_dir1:Vec3::ZERO,lateral_friction_dir2:Vec3::ZERO,life_time:0,contact_point_flags:0,prev_rhs:0.0,contact_cfm:0.0,contact_erp:0.0,combined_rolling_friction:0.0,combined_spinning_friction:0.0,user_persistent_data:None}}}
impl BtManifoldPoint{
 pub fn new(point_a:Vec3,point_b:Vec3,normal:Vec3,distance:Scalar)->Self{Self{local_point_a:point_a,local_point_b:point_b,position_world_on_a:point_a,position_world_on_b:point_b,normal_world_on_b:normal,distance1:distance,..Default::default()}}
 pub fn get_distance(&self)->Scalar{self.distance1}
 pub fn get_life_time(&self)->i32{self.life_time}
 pub fn get_position_world_on_a(&self)->Vec3{self.position_world_on_a}
 pub fn get_position_world_on_b(&self)->Vec3{self.position_world_on_b}
 pub fn set_distance(&mut self,d:Scalar){self.distance1=d;}
 pub fn set_position_worlds(&mut self,a:Vec3,b:Vec3,normal:Vec3){self.position_world_on_a=a;self.position_world_on_b=b;self.normal_world_on_b=normal;}
 pub fn has_contact_cfm(&self)->bool{self.contact_point_flags&BtContactPointFlags::HasContactCfm as i32!=0}
 pub fn has_contact_erp(&self)->bool{self.contact_point_flags&BtContactPointFlags::HasContactErp as i32!=0}
 pub fn set_contact_cfm(&mut self,v:Scalar){self.contact_cfm=v;self.contact_point_flags|=BtContactPointFlags::HasContactCfm as i32;}
 pub fn set_contact_erp(&mut self,v:Scalar){self.contact_erp=v;self.contact_point_flags|=BtContactPointFlags::HasContactErp as i32;}
 /// Recompute world positions/distance from local points and transforms (refresh).
 pub fn refresh(&mut self,tr_a:&Transform,tr_b:&Transform){
   self.position_world_on_a=tr_a.apply(self.local_point_a);
   self.position_world_on_b=tr_b.apply(self.local_point_b);
   self.distance1=(self.position_world_on_a-self.position_world_on_b).dot(self.normal_world_on_b);}
}

#[derive(Clone,Debug,Default)] pub struct PairDetectorResult{pub contacts:Vec<BtManifoldPoint>,pub distance:Scalar,pub normal:Vec3}
/// GJK pair detector: closest points, penetration via EPA estimate,
/// margin handling and cached separating axis warm start.
#[derive(Clone,Copy,Debug)] pub struct BtGjkPairDetector{pub cached_separating_axis:Vec3,pub margin_a:Scalar,pub margin_b:Scalar,pub ignore_margin:bool}
impl Default for BtGjkPairDetector{fn default()->Self{Self{cached_separating_axis:Vec3::new(1.0,0.0,0.0),margin_a:0.0,margin_b:0.0,ignore_margin:false}}}
impl BtGjkPairDetector{
 pub fn new(margin_a:Scalar,margin_b:Scalar)->Self{Self{margin_a,margin_b,..Default::default()}}
 pub fn set_cached_separating_axis(&mut self,axis:Vec3){self.cached_separating_axis=axis;}
 pub fn get_cached_separating_axis(&self)->Vec3{self.cached_separating_axis}
 pub fn get_closest_points<A:Support,B:Support>(&mut self,a:&A,b:&B)->PairDetectorResult{
   let total_margin=if self.ignore_margin{0.0}else{self.margin_a+self.margin_b};
   if let Some((normal,depth,pa,pb))=penetration_estimate(a,b){
     self.cached_separating_axis=normal;
     let pt=BtManifoldPoint::new(pa,pb,normal,-depth-total_margin);
     return PairDetectorResult{contacts:vec![pt],distance:-depth,normal};}
   let r=gjk_distance(a,b,self.cached_separating_axis,64);
   self.cached_separating_axis=r.normal;
   let dist=r.distance-total_margin;
   let mut contacts=Vec::new();
   if dist<0.0||r.distance<total_margin+0.02{
     contacts.push(BtManifoldPoint::new(r.point_a,r.point_b,r.normal,dist));}
   PairDetectorResult{contacts,distance:dist,normal:r.normal}}
}

/// Support-vector simplex used by the detector (btSimplex analogue).
#[derive(Clone,Debug,Default)] pub struct BtSimplex{pub points:Vec<SupportPoint>}
impl BtSimplex{
 pub fn add(&mut self,p:SupportPoint){self.points.push(p);}
 pub fn closest(&self)->(Vec3,Vec<Scalar>,Vec<usize>){closest_simplex(&self.points)}
 pub fn reduce(&mut self){let(_q,_w,keep)=self.closest();self.points=keep.iter().map(|&i|self.points[i]).collect();}
 pub fn contains_origin(&self)->bool{self.closest().0.length2()<1e-14}}
/// Multi-contact generation: sample perturbed separating axes around the
/// primary normal to build a small contact patch (manifold seeding).
pub fn generate_contact_patch<A:Support,B:Support>(a:&A,b:&B,normal:Vec3,depth:Scalar)->Vec<BtManifoldPoint>{
 let mut pts=Vec::new();let t1=normal.any_perpendicular();let t2=normal.cross(t1);
 for dir in [normal,(normal+t1*0.3).normalized(),(normal-t1*0.3).normalized(),(normal+t2*0.3).normalized(),(normal-t2*0.3).normalized()]{
   let pa=a.support(dir);let pb=b.support(-dir);
   let d=(pa-pb).dot(normal);
   if !pts.iter().any(|p:&BtManifoldPoint|(p.position_world_on_a-pa).length2()<1e-8){
     pts.push(BtManifoldPoint::new(pa,pb,normal,-depth.min(d.abs())));}}
 pts.truncate(4);pts}
#[cfg(test)] mod tests{use super::*;#[test]fn patch(){let a=BoxShape::axis_aligned(Vec3::ZERO,Vec3::splat(1.0));let b=BoxShape::axis_aligned(Vec3::new(0.0,1.8,0.0),Vec3::splat(1.0));
 let pts=generate_contact_patch(&a,&b,Vec3::new(0.0,1.0,0.0),0.2);assert!(!pts.is_empty());}}
