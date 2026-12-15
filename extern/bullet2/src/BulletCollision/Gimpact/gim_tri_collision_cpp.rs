//! GImpact triangle-triangle collision implementation
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_tri_collision.cpp";
pub const ORIGINAL_LINES: u32 = 619;
pub const STATUS: &str = "written-partial: exact hard-test edge-edge clipping cache (GIM_TRIANGLE_CALCULATION_CACHE internals) simplified to SAT + intersection points";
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

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec4{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Vec4{pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn plane_distance(self,p:Vec3)->Scalar{self.x*p.x+self.y*p.y+self.z*p.z+self.w}}

#[derive(Clone,Copy,Debug,Default)]
pub struct GimTriangleContactData{pub penetration_depth:Scalar,pub separating_normal:Vec3,pub points:Vec<Vec3>,pub margin:Scalar}
impl GimTriangleContactData{
 pub fn new(margin:Scalar)->Self{Self{penetration_depth:0.0,separating_normal:Vec3::ZERO,points:Vec::new(),margin}}
 pub fn copy_from(&mut self,o:&Self){*self=o.clone();}
 pub fn clear(&mut self){self.points.clear();self.penetration_depth=0.0;}
 /// Merge points whose plane distance is within margin of deepest (merge_points).
 pub fn merge_points(&mut self,plane:Vec4,margin:Scalar,points:&[Vec3]){
   for &p in points{let dist=-plane.plane_distance(p)+margin;
     if dist>0.0{
       if dist>self.penetration_depth{self.penetration_depth=dist;}
       if !self.points.iter().any(|q|(*q-p).length2()<1e-10){self.points.push(p);}
     }}}
 pub fn merge_points_generic<F:Fn(Vec4,Vec3)->Scalar>(&mut self,plane:Vec4,margin:Scalar,points:&[Vec3],dist_fn:F){
   for &p in points{let dist=-dist_fn(plane,p)+margin;
     if dist>0.0{if dist>self.penetration_depth{self.penetration_depth=dist;}
       if !self.points.iter().any(|q|(*q-p).length2()<1e-10){self.points.push(p);}}}}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct GimTriangle{pub vertices:[Vec3;3],pub margin:Scalar}
impl GimTriangle{
 pub fn new(a:Vec3,b:Vec3,c:Vec3,margin:Scalar)->Self{Self{vertices:[a,b,c],margin}}
 pub fn normal(&self)->Vec3{(self.vertices[1]-self.vertices[0]).cross(self.vertices[2]-self.vertices[0]).normalized()}
 pub fn plane(&self)->Vec4{let n=self.normal();Vec4::new(n.x,n.y,n.z,-n.dot(self.vertices[0]))}
 pub fn centroid(&self)->Vec3{(self.vertices[0]+self.vertices[1]+self.vertices[2])*(1.0/3.0)}
 pub fn area(&self)->Scalar{0.5*(self.vertices[1]-self.vertices[0]).cross(self.vertices[2]-self.vertices[0]).length()}
 pub fn apply_transform(&mut self,t:&Transform){for v in self.vertices.iter_mut(){*v=t.apply(*v);}}
 pub fn transformed(&self,t:&Transform)->Self{let mut r=*self;r.apply_transform(t);r}
 pub fn edge(&self,i:usize)->Vec3{self.vertices[(i+1)%3]-self.vertices[i%3]}
 pub fn edge_plane(&self,i:usize,tri_normal:Vec3)->Vec4{let e=self.edge(i);let n=e.cross(tri_normal).normalized();Vec4::new(n.x,n.y,n.z,-n.dot(self.vertices[i%3]))}
 pub fn get_uv_parameters(&self,point:Vec3)->Option<(Scalar,Scalar)>{
   let v0=self.vertices[1]-self.vertices[0];let v1=self.vertices[2]-self.vertices[0];let v2=point-self.vertices[0];
   let d00=v0.dot(v0);let d01=v0.dot(v1);let d11=v1.dot(v1);let d20=v2.dot(v0);let d21=v2.dot(v1);
   let denom=d00*d11-d01*d01;if denom.abs()<1e-14{return None;}
   let v=(d11*d20-d01*d21)/denom;let w=(d00*d21-d01*d20)/denom;Some((v,w))}
 pub fn is_point_inside(&self,point:Vec3,tri_normal:Vec3)->bool{
   (0..3).all(|i|self.edge_plane(i,tri_normal).plane_distance(point)>=-self.margin)}
 pub fn closest_point(&self,p:Vec3)->Vec3{
   // Ericson closest-point-triangle via barycentric clamping on regions
   let (a,b,c)=(self.vertices[0],self.vertices[1],self.vertices[2]);
   let ab=b-a;let ac=c-a;let ap=p-a;let d1=ab.dot(ap);let d2=ac.dot(ap);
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
   if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{return b+(c-b)*((d4-d3)/((d4-d3)+(d5-d6)));}
   let denom=1.0/(va+vb+vc);a+ab*(vb*denom)+ac*(vc*denom)}
 pub fn ray_collision(&self,origin:Vec3,dir:Vec3,tmax:Scalar)->Option<Scalar>{self.ray(origin,dir,tmax,false)}
 pub fn ray_collision_front_side(&self,origin:Vec3,dir:Vec3,tmax:Scalar)->Option<Scalar>{self.ray(origin,dir,tmax,true)}
 fn ray(&self,origin:Vec3,dir:Vec3,tmax:Scalar,front_only:bool)->Option<Scalar>{
   let e1=self.vertices[1]-self.vertices[0];let e2=self.vertices[2]-self.vertices[0];
   let pvec=dir.cross(e2);let det=e1.dot(pvec);
   if front_only&&det<1e-12{return None;}
   if det.abs()<1e-12{return None;}
   let inv=1.0/det;let tvec=origin-self.vertices[0];
   let u=tvec.dot(pvec)*inv;if u<-1e-9||u>1.0+1e-9{return None;}
   let qvec=tvec.cross(e1);let v=dir.dot(qvec)*inv;if v<-1e-9||u+v>1.0+1e-9{return None;}
   let t=e2.dot(qvec)*inv;if t>=0.0&&t<=tmax{Some(t)}else{None}}
 pub fn collide_triangle(&self,other:&GimTriangle)->Option<GimTriangleContactData>{collide_triangles(self,other)}
}
fn project(tri:&GimTriangle,axis:Vec3)->(Scalar,Scalar){let mut lo=f32::INFINITY;let mut hi=f32::NEG_INFINITY;for v in tri.vertices{let d=v.dot(axis);lo=lo.min(d);hi=hi.max(d);}(lo,hi)}
/// SAT triangle-triangle: 2 face normals + 9 edge crosses; contact points from
/// vertices inside the other triangle plus edge/triangle intersections.
pub fn collide_triangles(a:&GimTriangle,b:&GimTriangle)->Option<GimTriangleContactData>{
 let margin=a.margin+b.margin;
 let mut axes=vec![a.normal(),b.normal()];
 for i in 0..3{for j in 0..3{let ax=a.edge(i).cross(b.edge(j));if ax.length2()>1e-12{axes.push(ax.normalized());}}}
 let mut best_overlap=f32::INFINITY;let mut best_axis=Vec3::ZERO;
 let center_delta=b.centroid()-a.centroid();
 for axis in axes{if axis.length2()<1e-12{continue;}let axis=axis.normalized();
   let (loa,hia)=project(a,axis);let (lob,hib)=project(b,axis);
   let overlap=(hia.min(hib)-loa.max(lob))+margin;
   if overlap<0.0{return None;}
   if overlap<best_overlap{best_overlap=overlap;best_axis=if axis.dot(center_delta)<0.0{-axis}else{axis};}}
 let mut data=GimTriangleContactData::new(margin);
 data.penetration_depth=best_overlap;data.separating_normal=best_axis;
 let na=a.normal();let nb=b.normal();
 for &v in &a.vertices{if b.is_point_inside(v,nb)&&b.plane().plane_distance(v).abs()<=best_overlap+margin{data.points.push(v);}}
 for &v in &b.vertices{if a.is_point_inside(v,na)&&a.plane().plane_distance(v).abs()<=best_overlap+margin{data.points.push(v);}}
 // edge vs other triangle intersections
 for i in 0..3{let o=a.vertices[i];let d=a.edge(i);let len=d.length();if len>1e-12{if let Some(t)=b.ray_collision(o,d/len,len){data.points.push(o+d*(t/len));}}}
 for i in 0..3{let o=b.vertices[i];let d=b.edge(i);let len=d.length();if len>1e-12{if let Some(t)=a.ray_collision(o,d/len,len){data.points.push(o+d*(t/len));}}}
 if data.points.is_empty(){data.points.push((a.centroid()+b.centroid())*0.5);}
 Some(data)
}

/// Calculation cache: precomputed planes/edges reused across tests.
#[derive(Clone,Copy,Debug)]
pub struct GimTriangleCalculationCache{pub triangle:GimTriangle,pub normal:Vec3,pub plane:Vec4,pub edge_planes:[Vec4;3]}
impl GimTriangleCalculationCache{
 pub fn new(t:GimTriangle)->Self{let n=t.normal();Self{triangle:t,normal:n,plane:t.plane(),edge_planes:[t.edge_plane(0,n),t.edge_plane(1,n),t.edge_plane(2,n)]}}
 pub fn classify_point(&self,p:Vec3)->i32{let d=self.plane.plane_distance(p);if d>self.triangle.margin{1}else if d<-self.triangle.margin{-1}else{0}}
 pub fn points_on_same_side(&self,pts:&[Vec3])->bool{let s=self.classify_point(pts[0]);pts.iter().all(|&p|self.classify_point(p)==s||self.classify_point(p)==0)}
}
/// Hard test: full SAT with contact generation (collide_triangle_hard_test analogue).
pub fn collide_triangle_hard_test(a:&GimTriangle,b:&GimTriangle)->Option<GimTriangleContactData>{
 let ca=GimTriangleCalculationCache::new(*a);let cb=GimTriangleCalculationCache::new(*b);
 // quick reject: all of b strictly on one side of a's plane beyond margin, and vice versa
 if cb.points_on_same_side(&b.vertices)&&b.vertices.iter().all(|&v|ca.plane.plane_distance(v)>a.margin+b.margin){return None;}
 if ca.points_on_same_side(&a.vertices)&&a.vertices.iter().all(|&v|cb.plane.plane_distance(v)>a.margin+b.margin){return None;}
 collide_triangles(a,b)
}
pub fn triangle_distance(a:&GimTriangle,b:&GimTriangle)->Scalar{
 let mut best=f32::INFINITY;
 for &v in &a.vertices{best=best.min((v-b.closest_point(v)).length());}
 for &v in &b.vertices{best=best.min((v-a.closest_point(v)).length());}
 if collide_triangles(a,b).is_some(){0.0}else{best}}
#[cfg(test)] mod tests{use super::*;#[test]fn overlapping(){let a=GimTriangle::new(Vec3::ZERO,Vec3::new(2.0,0.0,0.0),Vec3::new(0.0,2.0,0.0),0.0);
 let b=GimTriangle::new(Vec3::new(0.5,0.5,-1.0),Vec3::new(0.5,0.5,1.0),Vec3::new(1.5,0.5,0.0),0.0);
 assert!(collide_triangle_hard_test(&a,&b).is_some());
 let c=GimTriangle::new(Vec3::new(10.0,0.0,0.0),Vec3::new(11.0,0.0,0.0),Vec3::new(10.0,1.0,0.0),0.0);
 assert!(collide_triangle_hard_test(&a,&c).is_none());}}
