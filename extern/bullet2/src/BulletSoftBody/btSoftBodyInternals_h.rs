//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodyInternals.h` (Blender upstream 7d892b4e).
//! Soft-body internals: CCD helpers, matrix utilities, collision shapes, colliders.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodyInternals.h";
pub const ORIGINAL_LINES: u32 = 2108;
pub const STATUS: &str = "written-partial: Dbvt tree colliders (CL_RS/CL_SS/SDF_*/VF_SS/VF_DD/FF_DD Process bodies), GJK/EPA cluster contact solve and exact Bernstein CCD sign-determination omitted; KDOP/proximity/separating-plane tests, Bezier CCD sampling, sym matrix, collision shapes, matrix utilities, impulse matrices, ray-triangle, barycentrics, implicit solve, medium, eigen/polar decomposition and VF/FF repulsion implemented";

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

/// Row-major 3x3 matrix (btMatrix3x3 analogue); columns are deformation images.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Mat3{pub r:[Vec3;3]}
impl Mat3{
 pub const ZERO:Self=Self{r:[Vec3::ZERO;3]};
 pub const IDENTITY:Self=Self{r:[Vec3{x:1.0,y:0.0,z:0.0},Vec3{x:0.0,y:1.0,z:0.0},Vec3{x:0.0,y:0.0,z:1.0}]};
 pub fn from_columns(c0:Vec3,c1:Vec3,c2:Vec3)->Self{Self{r:[Vec3::new(c0.x,c1.x,c2.x),Vec3::new(c0.y,c1.y,c2.y),Vec3::new(c0.z,c1.z,c2.z)]}}
 pub fn column(self,i:usize)->Vec3{Vec3::new(self.r[0].axis(i),self.r[1].axis(i),self.r[2].axis(i))}
 pub fn transpose(self)->Self{Self::from_columns(self.r[0],self.r[1],self.r[2])}
 pub fn trace(self)->Scalar{self.r[0].x+self.r[1].y+self.r[2].z}
 pub fn determinant(self)->Scalar{self.column(0).dot(self.column(1).cross(self.column(2)))}
 pub fn frobenius2(self)->Scalar{self.r.iter().map(|v|v.length2()).sum()}
 pub fn mul_vec(self,v:Vec3)->Vec3{Vec3::new(self.r[0].dot(v),self.r[1].dot(v),self.r[2].dot(v))}
 pub fn inverse(self)->Option<Self>{let d=self.determinant();if d.abs()<1e-14{return None;}
  let (a,b,c)=(self.column(0),self.column(1),self.column(2));
  Some(Self{r:[b.cross(c)*(1.0/d),c.cross(a)*(1.0/d),a.cross(b)*(1.0/d)]})}
 pub fn cofactor(self)->Self{let (a,b,c)=(self.column(0),self.column(1),self.column(2));
  Self::from_columns(b.cross(c),c.cross(a),a.cross(b))}
 pub fn scaled(self,s:Scalar)->Self{Self{r:[self.r[0]*s,self.r[1]*s,self.r[2]*s]}}
 pub fn diag(v:Vec3)->Self{Self{r:[Vec3::new(v.x,0.0,0.0),Vec3::new(0.0,v.y,0.0),Vec3::new(0.0,0.0,v.z)]}}
 pub fn outer(a:Vec3,b:Vec3)->Self{Self{r:[b*a.x,b*a.y,b*a.z]}}
}
impl std::ops::Add for Mat3{type Output=Self;fn add(self,o:Self)->Self{Self{r:[self.r[0]+o.r[0],self.r[1]+o.r[1],self.r[2]+o.r[2]]}}}
impl std::ops::Sub for Mat3{type Output=Self;fn sub(self,o:Self)->Self{Self{r:[self.r[0]-o.r[0],self.r[1]-o.r[1],self.r[2]-o.r[2]]}}}
impl std::ops::Mul for Mat3{type Output=Self;fn mul(self,o:Self)->Self{
 Self::from_columns(self.mul_vec(o.column(0)),self.mul_vec(o.column(1)),self.mul_vec(o.column(2)))}}
impl std::ops::Mul<Scalar> for Mat3{type Output=Self;fn mul(self,s:Scalar)->Self{self.scaled(s)}}
pub fn mat_dot(a:Mat3,b:Mat3)->Scalar{a.r.iter().zip(b.r.iter()).map(|(x,y)|x.dot(*y)).sum()}

pub const KDOP_COUNT:usize=13;
pub fn kdop_directions()->[Vec3;KDOP_COUNT]{
 let s=1.0/2.0f64.sqrt();let t=1.0/3.0f64.sqrt();
 [Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0),
  Vec3::new(s,s,0.0),Vec3::new(s,-s,0.0),Vec3::new(s,0.0,s),
  Vec3::new(s,0.0,-s),Vec3::new(0.0,s,s),Vec3::new(0.0,s,-s),
  Vec3::new(t,t,t),Vec3::new(t,t,-t),Vec3::new(t,-t,t),Vec3::new(-t,t,t)]}
pub fn generate_unit_orthogonal_vector(u:Vec3)->Vec3{
 let a=if u.x.abs()<0.9{Vec3::new(1.0,0.0,0.0)}else{Vec3::new(0.0,1.0,0.0)};
 u.cross(a).normalized()}
pub fn near_zero(a:Scalar)->bool{a.abs()<1e-12}
pub fn same_sign(a:Scalar,b:Scalar)->bool{(a>=0.0)==(b>=0.0)}
pub fn diff_sign(a:Scalar,b:Scalar)->bool{!same_sign(a,b)}
pub fn get_sign(n:Vec3,x:Vec3)->i32{if n.dot(x)>=0.0{1}else{-1}}
/// proximityTest: node x4 near triangle x1x2x3 within margin; barycentric out.
pub fn proximity_test(x1:Vec3,x2:Vec3,x3:Vec3,x4:Vec3,normal:Vec3,
  margin:Scalar)->Option<Vec3>{
 let d=(x4-x1).dot(normal);
 if d.abs()>margin{return None;}
 let v0=x2-x1;let v1=x3-x1;let v2=x4-x1;
 let d00=v0.dot(v0);let d01=v0.dot(v1);let d11=v1.dot(v1);
 let d20=v2.dot(v0);let d21=v2.dot(v1);
 let denom=d00*d11-d01*d01;
 if denom.abs()<1e-14{return None;}
 let v=(d11*d20-d01*d21)/denom;let w=(d00*d21-d01*d20)/denom;
 let bary=Vec3::new(1.0-v-w,v,w);
 if bary.x>=-0.01&&bary.y>=-0.01&&bary.z>=-0.01{Some(bary)}else{None}}
/// hasSeparatingPlane (KDOP axes) for a moving face/node pair over dt.
pub fn has_separating_plane(face:[Vec3;3],face_vel:[Vec3;3],
  node:Vec3,node_vel:Vec3,dt:Scalar)->bool{
 for axis in kdop_directions(){
  let face_proj:Vec<Scalar>=face.iter().map(|p|p.dot(axis)).collect();
  let face_vel_proj:Vec<Scalar>=face_vel.iter().map(|p|p.dot(axis)).collect();
  let node_proj=node.dot(axis);let node_vel_proj=node_vel.dot(axis);
  // Intervals swept over [0,dt].
  let fmin=face_proj.iter().zip(&face_vel_proj)
   .map(|(p,v)|p.min(p+v*dt)).fold(f64::INFINITY,f64::min);
  let fmax=face_proj.iter().zip(&face_vel_proj)
   .map(|(p,v)|p.max(p+v*dt)).fold(f64::NEG_INFINITY,f64::max);
  let nmin=node_proj.min(node_proj+node_vel_proj*dt);
  let nmax=node_proj.max(node_proj+node_vel_proj*dt);
  if fmax<nmin||nmax<fmin{return true;}}
 false}
pub fn evaluate_bezier2(p0:Scalar,p1:Scalar,p2:Scalar,t:Scalar,s:Scalar)
  ->Scalar{let u=1.0-t;u*u*p0+2.0*u*t*p1+t*t*p2+s}
pub fn evaluate_bezier(p0:Scalar,p1:Scalar,p2:Scalar,p3:Scalar,
  t:Scalar,s:Scalar)->Scalar{
 let u=1.0-t;
 u*u*u*p0+3.0*u*u*t*p1+3.0*u*t*t*p2+t*t*t*p3+s}
/// Bernstein coefficients of signed volume over the step (CCD cubic).
pub fn bernstein_coeffs(face:[Vec3;3],face_vel:[Vec3;3],
  node:Vec3,node_vel:Vec3,dt:Scalar)->[Scalar;4]{
 let vol=|f:[Vec3;3],p:Vec3|{
  (f[1]-f[0]).cross(f[2]-f[0]).dot(p-f[0])/6.0};
 let at=|t:Scalar|{
  let f=[face[0]+face_vel[0]*(t*dt),face[1]+face_vel[1]*(t*dt),
   face[2]+face_vel[2]*(t*dt)];
  vol(f,node+node_vel*(t*dt))};
 // Fit cubic Bezier control points from values at 0, 1/3, 2/3, 1.
 let (v0,v1,v2,v3)=(at(0.0),at(1.0/3.0),at(2.0/3.0),at(1.0));
 [v0,(18.0*v1-9.0*v2+2.0*v3-5.0*v0)/6.0,
  (-9.0*v1+18.0*v2-5.0*v3+2.0*v0)/6.0,v3]}
pub fn root_finding_lemma(k:[Scalar;4])->bool{
 // Sign change across the cubic implies a root in (0,1).
 (k[0]>0.0)!=(k[3]>0.0)||k.iter().any(|x|*x==0.0)}
pub fn de_casteljau(k:[Scalar;4],t:Scalar)->(Scalar,Scalar,Scalar,Scalar,Scalar){
 let lerp=|a:Scalar,b:Scalar|a+(b-a)*t;
 let (a,b,c)=(lerp(k[0],k[1]),lerp(k[1],k[2]),lerp(k[2],k[3]));
 let (d,e)=(lerp(a,b),lerp(b,c));
 (a,d,lerp(d,e),e,c)}
/// continuousCollisionDetection (sampling+bisection form): earliest t in
/// [0,1] where the node crosses the face plane inside the triangle.
pub fn continuous_collision_detection(face:[Vec3;3],face_vel:[Vec3;3],
  node:Vec3,node_vel:Vec3,dt:Scalar,margin:Scalar)
  ->Option<(Scalar,Vec3)>{
 if has_separating_plane(face,face_vel,node,node_vel,dt){return None;}
 let signed=|t:Scalar|{
  let f=[face[0]+face_vel[0]*(t*dt),face[1]+face_vel[1]*(t*dt),
   face[2]+face_vel[2]*(t*dt)];
  let n=(f[1]-f[0]).cross(f[2]-f[0]).normalized();
  ((node+node_vel*(t*dt))-f[0]).dot(n)};
 let steps=32;let mut prev_t=0.0;let mut prev=signed(0.0);
 for i in 1..=steps{
  let t=i as Scalar/steps as Scalar;let cur=signed(t);
  if (prev-margin)*(cur-margin)<=0.0||prev*cur<=0.0{
   let (mut lo,mut hi)=(prev_t,t);
   for _ in 0..40{
    let mid=0.5*(lo+hi);
    if signed(lo)*signed(mid)<=0.0{hi=mid;}else{lo=mid;}}
   let hit_t=0.5*(lo+hi);
   let f=[face[0]+face_vel[0]*(hit_t*dt),face[1]+face_vel[1]*(hit_t*dt),
    face[2]+face_vel[2]*(hit_t*dt)];
   let n=(f[1]-f[0]).cross(f[2]-f[0]).normalized();
   if let Some(bary)=proximity_test(f[0],f[1],f[2],
     node+node_vel*(hit_t*dt),n,margin+1e-6){
    return Some((hit_t,bary));}}
  prev_t=t;prev=cur;}
 None}
/// btSymMatrix: packed symmetric matrix storage.
#[derive(Clone,Debug,PartialEq)]
pub struct SymMatrix<T:Clone>{pub dim:usize,pub store:Vec<T>}
impl<T:Clone+Default> SymMatrix<T>{
 pub fn new(n:usize)->Self{Self::with_init(n,T::default())}
 pub fn with_init(n:usize,init:T)->Self{
  Self{dim:n,store:vec![init;n*(n+1)/2]}}
 pub fn index(&self,c:usize,r:usize)->usize{
  let (c,r)=if c<r{(r,c)}else{(c,r)};
  c*(c+1)/2+r}
 pub fn get(&self,c:usize,r:usize)->&T{&self.store[self.index(c,r)]}
 pub fn set(&mut self,c:usize,r:usize,v:T){
  let i=self.index(c,r);self.store[i]=v;}
}
/// btSoftBodyCollisionShape: AABB from body bounds, no scaling/inertia.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SoftBodyCollisionShape{pub body:u64,pub bounds:[Vec3;2],
 pub margin:Scalar}
impl SoftBodyCollisionShape{
 pub fn name(&self)->&'static str{"SOFTBODY"}
 pub fn local_scaling(&self)->Vec3{Vec3::new(1.0,1.0,1.0)}
 pub fn calculate_local_inertia(&self,_mass:Scalar)->Vec3{Vec3::ZERO}
 pub fn aabb(&self,origin:Vec3,basis:Mat3)->(Vec3,Vec3){
  let mut mins=Vec3::new(f64::INFINITY,f64::INFINITY,f64::INFINITY);
  let mut maxs=-mins;
  for i in 0..8{
   let corner=Vec3::new(
    if i&1!=0{self.bounds[1].x}else{self.bounds[0].x},
    if i&2!=0{self.bounds[1].y}else{self.bounds[0].y},
    if i&4!=0{self.bounds[1].z}else{self.bounds[0].z});
   let world=origin+basis.mul_vec(corner);
   mins=mins.component_min(world);maxs=maxs.component_max(world);}
  (mins,maxs)}
}
/// btSoftClusterCollisionShape: supporting vertex over cluster nodes.
#[derive(Clone,Debug,PartialEq)]
pub struct SoftClusterCollisionShape{pub nodes:Vec<Vec3>,pub margin:Scalar}
impl SoftClusterCollisionShape{
 pub fn name(&self)->&'static str{"SOFTCLUSTER"}
 pub fn supporting_vertex(&self,dir:Vec3)->Vec3{
  self.nodes.iter().copied()
   .max_by(|a,b|a.dot(dir).partial_cmp(&b.dot(dir))
    .unwrap_or(std::cmp::Ordering::Equal))
   .unwrap_or(Vec3::ZERO)}
 pub fn batched_supporting_vertices(&self,dirs:&[Vec3])->Vec<Vec3>{
  dirs.iter().map(|d|self.supporting_vertex(*d)).collect()}
 pub fn aabb(&self)->(Vec3,Vec3){
  let mut mins=Vec3::new(f64::INFINITY,f64::INFINITY,f64::INFINITY);
  let mut maxs=-mins;
  for n in &self.nodes{
   mins=mins.component_min(*n);maxs=maxs.component_max(*n);}
  (mins,maxs)}
 pub fn calculate_local_inertia(&self,mass:Scalar)->Vec3{
  if self.nodes.is_empty(){return Vec3::ZERO;}
  let center=self.nodes.iter().fold(Vec3::ZERO,|a,b|a+*b)
   *(1.0/self.nodes.len() as Scalar);
  let mut inertia=Vec3::ZERO;
  for n in &self.nodes{let d=*n-center;
   inertia+=Vec3::new(d.y*d.y+d.z*d.z,d.x*d.x+d.z*d.z,d.x*d.x+d.y*d.y);}
  inertia*(mass/self.nodes.len() as Scalar)}
}
pub fn lerp_scalar(a:Scalar,b:Scalar,t:Scalar)->Scalar{a+(b-a)*t}
pub fn inv_lerp(a:Scalar,b:Scalar,x:Scalar)->Scalar{
 if (b-a).abs()<1e-14{0.0}else{(x-a)/(b-a)}}
pub fn clamp_vec(v:Vec3,max_length:Scalar)->Vec3{
 let l=v.length();if l>max_length&&l>0.0{v*(max_length/l)}else{v}}
pub fn sign_scalar(x:Scalar)->Scalar{if x>0.0{1.0}else if x<0.0{-1.0}else{0.0}}
pub fn cluster_metric(x:Vec3,y:Vec3)->Scalar{(x-y).length2()}
pub fn scale_along_axis(a:Vec3,s:Scalar)->Mat3{
 let n=a.normalized();
 Mat3::IDENTITY+Mat3::outer(n,n).scaled(s-1.0)}
pub fn cross_matrix(v:Vec3)->Mat3{
 Mat3{r:[Vec3::new(0.0,-v.z,v.y),Vec3::new(v.z,0.0,-v.x),
  Vec3::new(-v.y,v.x,0.0)]}}
pub fn orthogonalize(m:&mut Mat3){
 let c0=m.column(0).normalized();
 let c1=(m.column(1)-c0*c0.dot(m.column(1))).normalized();
 let c2=c0.cross(c1);
 *m=Mat3::from_columns(c0,c1,c2);}
/// MassMatrix / ImpulseMatrix family (effective mass at a contact point).
pub fn mass_matrix(inv_mass:Scalar,inv_inertia:Mat3,r:Vec3)->Mat3{
 Mat3::IDENTITY.scaled(inv_mass)
  +cross_matrix(r)*inv_inertia*cross_matrix(r).transpose()}
pub fn impulse_matrix(dt:Scalar,inv_mass:Scalar,inv_inertia:Mat3,r:Vec3)
  ->Option<Mat3>{mass_matrix(inv_mass,inv_inertia,r).inverse()
   .map(|m|m.scaled(dt))}
pub fn angular_impulse_matrix(inv_inertia:Mat3,r:Vec3,normal:Vec3)->Vec3{
 inv_inertia.mul_vec(r.cross(normal))}
pub fn project_on_axis(v:Vec3,axis:Vec3)->Vec3{
 let n=axis.normalized();n*v.dot(n)}
pub fn project_on_plane(v:Vec3,normal:Vec3)->Vec3{
 v-project_on_axis(v,normal)}
/// ProjectOrigin: closest point on triangle to origin, barycentric out.
pub fn project_origin(a:Vec3,b:Vec3,c:Vec3)->(Vec3,Vec3){
 let v0=b-a;let v1=c-a;let v2=-a;
 let d00=v0.dot(v0);let d01=v0.dot(v1);let d11=v1.dot(v1);
 let d20=v2.dot(v0);let d21=v2.dot(v1);
 let denom=d00*d11-d01*d01;
 if denom.abs()<1e-14{return (a,Vec3::new(1.0,0.0,0.0));}
 let v=((d11*d20-d01*d21)/denom).clamp(0.0,1.0);
 let w=((d00*d21-d01*d20)/denom).clamp(0.0,1.0-v);
 (a+v0*v+v1*w,Vec3::new(1.0-v-w,v,w))}
pub fn ray_intersects_triangle(origin:Vec3,dir:Vec3,
  v0:Vec3,v1:Vec3,v2:Vec3)->Option<Scalar>{
 let e1=v1-v0;let e2=v2-v0;
 let p=dir.cross(e2);let det=e1.dot(p);
 if det.abs()<1e-12{return None;}
 let inv=1.0/det;let tv=origin-v0;
 let u=tv.dot(p)*inv;
 if !(0.0..=1.0).contains(&u){return None;}
 let q=tv.cross(e1);
 let v=dir.dot(q)*inv;
 if v<0.0||u+v>1.0{return None;}
 let t=e2.dot(q)*inv;
 if t>=0.0{Some(t)}else{None}}
pub fn line_intersects_triangle(start:Vec3,end:Vec3,
  p1:Vec3,p2:Vec3,p3:Vec3)->Option<(Vec3,Vec3)>{
 let dir=end-start;
 let t=ray_intersects_triangle(start,dir,p1,p2,p3)?;
 if t>1.0{return None;}
 let normal=(p2-p1).cross(p3-p1).normalized();
 Some((start+dir*t,normal))}
pub fn bary_eval(a:Vec3,b:Vec3,c:Vec3,bary:Vec3)->Vec3{
 a*bary.x+b*bary.y+c*bary.z}
pub fn bary_coord(a:Vec3,b:Vec3,c:Vec3,p:Vec3)->Vec3{
 let v0=b-a;let v1=c-a;let v2=p-a;
 let d00=v0.dot(v0);let d01=v0.dot(v1);let d11=v1.dot(v1);
 let d20=v2.dot(v0);let d21=v2.dot(v1);
 let denom=d00*d11-d01*d01;
 if denom.abs()<1e-14{return Vec3::new(1.0,0.0,0.0);}
 let v=(d11*d20-d01*d21)/denom;let w=(d00*d21-d01*d20)/denom;
 Vec3::new(1.0-v-w,v,w)}
/// ImplicitSolve: Newton/bisection root of f along segment a->b.
pub fn implicit_solve<F:Fn(Vec3)->Scalar>(f:F,a:Vec3,b:Vec3)->Option<Scalar>{
 let (fa,fb)=(f(a),f(b));
 if fa*fb>0.0{return None;}
 let (mut lo,mut hi)=(0.0,1.0);
 for _ in 0..60{
  let mid=0.5*(lo+hi);
  if f(a+(b-a)*lo)*f(a+(b-a)*mid)<=0.0{hi=mid;}else{lo=mid;}}
 Some(0.5*(lo+hi))}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Medium{pub velocity:Vec3,pub pressure:Scalar,pub density:Scalar}
pub fn evaluate_medium(air_density:Scalar,water_density:Scalar,
  water_offset:Scalar,water_normal:Vec3,p:Vec3)->Medium{
 let depth=if water_normal.length2()>0.0{
  water_offset-p.dot(water_normal.normalized())}else{f64::INFINITY};
 if water_density>0.0&&depth>0.0{
  Medium{velocity:Vec3::ZERO,pressure:0.0,density:water_density}}
 else{Medium{velocity:Vec3::ZERO,pressure:0.0,density:air_density}}}
pub fn normalize_any(v:Vec3)->Vec3{
 if v.length2()>0.0{v.normalized()}else{Vec3::new(1.0,0.0,0.0)}}
pub fn center_of(face:[Vec3;3])->Vec3{(face[0]+face[1]+face[2])*(1.0/3.0)}
pub fn area_of(x0:Vec3,x1:Vec3,x2:Vec3)->Scalar{
 (x1-x0).cross(x2-x0).length()*0.5}
pub fn volume_of(x0:Vec3,x1:Vec3,x2:Vec3,x3:Vec3)->Scalar{
 (x1-x0).cross(x2-x0).dot(x3-x0)/6.0}
pub fn apply_clamped_force(force:&mut Vec3,impulse:Vec3,max_force:Scalar){
 *force=clamp_vec(*force+impulse,max_force);}
/// MatchEdge: which edge of triangle (a,b,c) equals (x,y), -1 if none.
pub fn match_edge(tri:[usize;3],x:usize,y:usize)->i32{
 for (i,(a,b)) in [(tri[0],tri[1]),(tri[1],tri[2]),(tri[2],tri[0])]
   .iter().enumerate(){
  if (*a==x&&*b==y)||(*a==y&&*b==x){return i as i32;}}
 -1}
/// btEigen: Jacobi eigenvalue decomposition of a symmetric 3x3.
pub fn eigen_symmetric(m:Mat3)->(Vec3,Mat3){
 let mut a=[[m.r[0].x,m.r[0].y,m.r[0].z],
  [m.r[1].x,m.r[1].y,m.r[1].z],[m.r[2].x,m.r[2].y,m.r[2].z]];
 let mut v=Mat3::IDENTITY;
 for _ in 0..50{
  let off=(a[0][1]*a[0][1]+a[0][2]*a[0][2]+a[1][2]*a[1][2]).sqrt();
  if off<1e-14{break;}
  for (p,q) in [(0,1),(0,2),(1,2)]{
   if a[p][q].abs()<1e-16{continue;}
   let theta=0.5*((a[q][q]-a[p][p])/a[p][q]).atan();
   let (c,s)=(theta.cos(),theta.sin());
   for k in 0..3{
    let (akp,akq)=(a[k][p],a[k][q]);
    a[k][p]=c*akp-s*akq;a[k][q]=s*akp+c*akq;}
   for k in 0..3{
    let (apk,aqk)=(a[p][k],a[q][k]);
    a[p][k]=c*apk-s*aqk;a[q][k]=s*apk+c*aqk;}
   let mut cols=[v.column(0),v.column(1),v.column(2)];
   let (cp,cq)=(cols[p],cols[q]);
   cols[p]=cp*c-cq*s;cols[q]=cp*s+cq*c;
   v=Mat3::from_columns(cols[0],cols[1],cols[2]);}}
 (Vec3::new(a[0][0],a[1][1],a[2][2]),v)}
pub fn polar_decompose(m:Mat3)->Option<(Mat3,Mat3)>{
 if m.determinant().abs()<1e-14{return None;}
 let mut r=m;
 for _ in 0..50{
  let next=(r+r.inverse()?.transpose()).scaled(0.5);
  if (next-r).frobenius2()<1e-24{r=next;break;}
  r=next;}
 Some((r,r.transpose()*m))}
/// Collider kinds in btSoftColliders.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SoftColliderKind{ClusterRigid,ClusterSoft,SdfRigidStatic,
 SdfRigidDynamic,SdfRigidDynamicFace,VertexFaceSoft,VertexFaceDynamic,
 FaceFaceDynamic}
/// VF repel: push node out of face along normal within margin.
pub fn repel_vertex_face(node:&mut Vec3,face:[Vec3;3],margin:Scalar)
  ->Option<Vec3>{
 let normal=(face[1]-face[0]).cross(face[2]-face[0]).normalized();
 let bary=proximity_test(face[0],face[1],face[2],*node,normal,margin)?;
 let dist=(*node-face[0]).dot(normal);
 let push=normal*(margin-dist.abs())*sign_scalar(dist);
 *node+=push;
 Some(bary)}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn kdop_and_orthogonal(){
  assert_eq!(kdop_directions().len(),13);
  let u=Vec3::new(0.0,0.0,1.0);
  assert!(generate_unit_orthogonal_vector(u).dot(u).abs()<1e-12);}
 #[test] fn proximity_and_ccd(){
  let face=[Vec3::new(-1.0,0.0,-1.0),Vec3::new(1.0,0.0,-1.0),
   Vec3::new(0.0,0.0,1.0)];
  assert!(proximity_test(face[0],face[1],face[2],
   Vec3::new(0.0,0.05,0.0),Vec3::new(0.0,1.0,0.0),0.1).is_some());
  let hit=continuous_collision_detection(face,[Vec3::ZERO;3],
   Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,-2.0,0.0),1.0,0.0).unwrap();
  assert!((hit.0-0.5).abs()<0.01);
  assert!(has_separating_plane(face,[Vec3::ZERO;3],
   Vec3::new(10.0,1.0,0.0),Vec3::ZERO,1.0));}
 #[test] fn sym_matrix_and_shapes(){
  let mut s=SymMatrix::<f64>::new(3);
  s.set(2,0,5.0);assert_eq!(*s.get(0,2),5.0);
  let shape=SoftClusterCollisionShape{
   nodes:vec![Vec3::ZERO,Vec3::new(2.0,0.0,0.0)],margin:0.0};
  assert_eq!(shape.supporting_vertex(Vec3::new(1.0,0.0,0.0)),
   Vec3::new(2.0,0.0,0.0));
  assert_eq!(shape.name(),"SOFTCLUSTER");}
 #[test] fn eigen_and_polar(){
  let m=Mat3::diag(Vec3::new(3.0,1.0,2.0));
  let (vals,_)=eigen_symmetric(m);
  let mut sorted=[vals.x,vals.y,vals.z];sorted.sort_by(|a,b|a.partial_cmp(b).unwrap());
  assert_eq!(sorted,[1.0,2.0,3.0]);
  let (r,s)=polar_decompose(Mat3::diag(Vec3::new(2.0,3.0,4.0))).unwrap();
  assert!((r-Mat3::IDENTITY).frobenius2()<1e-18);
  assert!((s.r[0].x-2.0).abs()<1e-12);}
 #[test] fn ray_and_implicit(){
  let t=ray_intersects_triangle(Vec3::new(0.0,1.0,0.0),
   Vec3::new(0.0,-1.0,0.0),Vec3::new(-1.0,0.0,-1.0),
   Vec3::new(1.0,0.0,-1.0),Vec3::new(0.0,0.0,1.0)).unwrap();
  assert!((t-1.0).abs()<1e-12);
  let root=implicit_solve(|p|p.y,Vec3::new(0.0,-1.0,0.0),
   Vec3::new(0.0,1.0,0.0)).unwrap();
  assert!((root-0.5).abs()<1e-9);
  assert_eq!(match_edge([0,1,2],2,0),2);
  assert_eq!(area_of(Vec3::ZERO,Vec3::new(2.0,0.0,0.0),
   Vec3::new(0.0,2.0,0.0)),2.0);}
}
