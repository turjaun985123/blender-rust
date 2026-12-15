//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableCorotatedForce.h` (Blender upstream 7d892b4e).
//! Corotated linear elasticity on tetrahedra: P = 2 mu (F-R) + lambda (J-1) cof(F).
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableCorotatedForce.h";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written-partial: btPolarDecomposition QR internals replaced by Newton polar iteration; elastic force and first Piola stress implemented, differentials are upstream no-ops";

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

/// One tetrahedron element: node indices, inverse rest-shape matrix and
/// element measure (rest volume), as precomputed by the soft body.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Tetra{pub nodes:[usize;4],pub dm_inverse:Mat3,pub element_measure:Scalar}
impl Tetra{
 /// Build from rest positions; measure = |det(Dm)|/6.
 pub fn from_rest(nodes:[usize;4],rest:[Vec3;4])->Option<Self>{
  let dm=Mat3::from_columns(rest[1]-rest[0],rest[2]-rest[0],rest[3]-rest[0]);
  Some(Self{nodes,dm_inverse:dm.inverse()?,element_measure:dm.determinant().abs()/6.0})}
 /// Deformation gradient F = Ds * Dm^-1 from current positions.
 pub fn deformation_gradient(&self,x:&[Vec3])->Mat3{
  let ds=Mat3::from_columns(x[self.nodes[1]]-x[self.nodes[0]],
   x[self.nodes[2]]-x[self.nodes[0]],x[self.nodes[3]]-x[self.nodes[0]]);
  ds*self.dm_inverse}
 pub fn velocity_gradient(&self,v:&[Vec3])->Mat3{
  let dv=Mat3::from_columns(v[self.nodes[1]]-v[self.nodes[0]],
   v[self.nodes[2]]-v[self.nodes[0]],v[self.nodes[3]]-v[self.nodes[0]]);
  dv*self.dm_inverse}
 pub fn differential_gradient(&self,dx:&[Vec3])->Mat3{self.velocity_gradient(dx)}
 /// Scatter first Piola stress P as nodal forces: f -= scale*measure*P*Dm^-T,
 /// node 0 taking the negative sum of the other three columns.
 pub fn scatter(&self,p:Mat3,scale:Scalar,force:&mut [Vec3]){
  let g=p*self.dm_inverse.transpose();let s=scale*self.element_measure;
  force[self.nodes[0]]+=g.mul_vec(Vec3::new(1.0,1.0,1.0))*s;
  for i in 0..3{force[self.nodes[i+1]]-=g.column(i)*s;}}
}
/// Tetra scratch quantities refreshed each step (F, J, trace, cofactor).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TetraScratch{pub f:Mat3,pub j:Scalar,pub trace:Scalar,pub cof_f:Mat3,pub corotation:Mat3}
impl TetraScratch{
 pub fn from_f(f:Mat3)->Self{Self{f,j:f.determinant(),trace:f.frobenius2(),
  cof_f:f.cofactor(),corotation:Mat3::IDENTITY}}
}
/// Lame parameters from Young's modulus / Poisson ratio and back.
pub fn lame_from_young(e:Scalar,nu:Scalar)->(Scalar,Scalar){
 (e/(2.0*(1.0+nu)),e*nu/((1.0+nu)*(1.0-2.0*nu)))}
pub fn young_from_lame(mu:Scalar,lambda:Scalar)->(Scalar,Scalar){
 (mu*(3.0*lambda+2.0*mu)/(lambda+mu),lambda/(2.0*(lambda+mu)))}

/// Polar decomposition F = R*S by Newton iteration R <- (R + R^-T)/2,
/// returning (R, S, iterations). Fails (None) for near-singular F, where
/// the original falls back to identity rotation.
pub fn polar_decomposition(f:Mat3)->Option<(Mat3,Mat3,usize)>{
 if f.determinant().abs()<1e-12{return None;}
 let mut r=f;
 for it in 0..50{
  let inv_t=r.inverse()?.transpose();
  let next=(r+inv_t).scaled(0.5);
  let delta=(next-r).frobenius2();
  r=next;
  if delta<1e-24{return Some((r,r.transpose()*f,it+1));}}
 Some((r,r.transpose()*f,50))}
#[derive(Clone,Debug)]
pub struct DeformableCorotatedForce{
 pub mu:Scalar,pub lambda:Scalar,pub tetras:Vec<Tetra>,pub node_count:usize}
impl Default for DeformableCorotatedForce{
 fn default()->Self{Self{mu:1.0,lambda:1.0,tetras:Vec::new(),node_count:0}}}
impl DeformableCorotatedForce{
 pub fn new(mu:Scalar,lambda:Scalar)->Self{Self{mu,lambda,..Self::default()}}
 pub fn force_type_code(&self)->i32{3} // BT_COROTATED_FORCE
 /// firstPiola: volumetric term always; deviatoric term needs rotation.
 pub fn first_piola(&self,f:Mat3)->Mat3{
  let j=f.determinant();
  let mut p=f.cofactor().scaled(self.lambda*(j-1.0));
  if self.mu>1e-12{
   let r=if j<1024.0*1e-12{Mat3::IDENTITY}
    else{polar_decomposition(f).map(|(r,_,_)|r).unwrap_or(Mat3::IDENTITY)};
   p=p+(f-r).scaled(2.0*self.mu);}
  p}
 /// Elastic energy density mu*|F-R|^2 + lambda/2 (J-1)^2.
 pub fn energy_density(&self,f:Mat3)->f64{
  let r=polar_decomposition(f).map(|(r,_,_)|r).unwrap_or(Mat3::IDENTITY);
  let j=f.determinant();
  self.mu*(f-r).frobenius2()+0.5*self.lambda*(j-1.0)*(j-1.0)}
 pub fn total_elastic_energy(&self,x:&[Vec3])->f64{
  self.tetras.iter().map(|t|t.element_measure*self.energy_density(t.deformation_gradient(x))).sum()}
 pub fn add_scaled_elastic_force(&self,scale:Scalar,x:&[Vec3],force:&mut [Vec3]){
  for t in &self.tetras{let p=self.first_piola(t.deformation_gradient(x));t.scatter(p,scale,force);}}
 pub fn add_scaled_forces(&self,scale:Scalar,x:&[Vec3],force:&mut [Vec3]){
  self.add_scaled_elastic_force(scale,x,force);}
 pub fn add_scaled_explicit_force(&self,scale:Scalar,x:&[Vec3],force:&mut [Vec3]){
  self.add_scaled_elastic_force(scale,x,force);}
 pub fn add_scaled_damping_force(&self,_scale:Scalar,_force:&mut [Vec3]){}
 /// Upstream differentials are empty bodies; kept as explicit no-ops so
 /// implicit solvers see zero stiffness from this force, as in Bullet.
 pub fn add_scaled_elastic_force_differential(&self,_s:Scalar,_dx:&[Vec3],_df:&mut [Vec3]){}
 pub fn add_scaled_damping_force_differential(&self,_s:Scalar,_dv:&[Vec3],_df:&mut [Vec3]){}
 pub fn build_damping_force_differential_diagonal(&self,_s:Scalar,_d:&mut [Vec3]){}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn unit_tetra()->(DeformableCorotatedForce,Vec<Vec3>){
  let rest=[Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)];
  let mut f=DeformableCorotatedForce::new(2.0,3.0);
  f.tetras.push(Tetra::from_rest([0,1,2,3],rest).unwrap());f.node_count=4;
  (f,rest.to_vec())}
 #[test] fn rest_state_is_force_free(){
  let (f,x)=unit_tetra();let mut force=vec![Vec3::ZERO;4];
  f.add_scaled_elastic_force(1.0,&x,&mut force);
  assert!(force.iter().all(|v|v.length()<1e-12));
  assert!(f.total_elastic_energy(&x).abs()<1e-12);}
 #[test] fn pure_rotation_is_force_free(){
  let (f,_)=unit_tetra();
  // 90-degree rotation about z: F is orthogonal, J=1, F-R=0.
  let x=vec![Vec3::ZERO,Vec3::new(0.0,1.0,0.0),Vec3::new(-1.0,0.0,0.0),Vec3::new(0.0,0.0,1.0)];
  let mut force=vec![Vec3::ZERO;4];
  f.add_scaled_elastic_force(1.0,&x,&mut force);
  assert!(force.iter().all(|v|v.length()<1e-9));}
 #[test] fn stretch_resists_and_conserves_momentum(){
  let (f,mut x)=unit_tetra();x[1].x=1.5;
  let mut force=vec![Vec3::ZERO;4];
  f.add_scaled_elastic_force(1.0,&x,&mut force);
  assert!(force[1].x<0.0);
  let total=force.iter().fold(Vec3::ZERO,|a,b|a+*b);
  assert!(total.length()<1e-12);}
 #[test] fn polar_of_scaled_rotation(){
  let f=Mat3::from_columns(Vec3::new(0.0,2.0,0.0),Vec3::new(-2.0,0.0,0.0),Vec3::new(0.0,0.0,2.0));
  let (r,s,_)=polar_decomposition(f).unwrap();
  assert!((r*s-f).frobenius2()<1e-18);
  assert!((s-Mat3::IDENTITY.scaled(2.0)).frobenius2()<1e-18);}
}
