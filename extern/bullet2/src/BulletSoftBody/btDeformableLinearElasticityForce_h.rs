//! Rust port of `extern/bullet2/src/BulletSoftBody/btDeformableLinearElasticityForce.h` (Blender upstream 7d892b4e).
//! Corotated linear elasticity: epsilon from R^T F, P = 2 mu epsilon + lambda tr(epsilon) I.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btDeformableLinearElasticityForce.h";
pub const ORIGINAL_LINES: u32 = 462;
pub const STATUS: &str = "written-partial: USE_SVD principal-stress clamping (off upstream) and btSoftBody scratch refresh omitted; corotated linear-elastic stress, differentials, damping, energies, effective-mass Hessian and Lame/Young conversion implemented";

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

pub const TETRA_FLAT_THRESHOLD:Scalar=0.01;
fn polar_rotation(f:Mat3)->Mat3{
 if f.determinant().abs()<1e-12{return Mat3::IDENTITY;}
 let mut r=f;
 for _ in 0..50{match r.inverse(){Some(inv)=>{
   let next=(r+inv.transpose()).scaled(0.5);
   if (next-r).frobenius2()<1e-24{r=next;break;} r=next;},
  None=>return Mat3::IDENTITY}}
 r}
#[derive(Clone,Debug)]
pub struct DeformableLinearElasticityForce{
 pub mu:Scalar,pub lambda:Scalar,pub youngs_modulus:Scalar,pub poisson_ratio:Scalar,
 pub damping_alpha:Scalar,pub damping_beta:Scalar,
 pub tetras:Vec<Tetra>,pub node_count:usize,pub max_stress:Scalar}
impl Default for DeformableLinearElasticityForce{
 fn default()->Self{let mut s=Self{mu:1.0,lambda:1.0,youngs_modulus:0.0,poisson_ratio:0.0,
  damping_alpha:0.01,damping_beta:0.01,tetras:Vec::new(),node_count:0,max_stress:0.0};
  s.update_youngs_modulus_and_poisson_ratio();s}}
impl DeformableLinearElasticityForce{
 pub fn new(mu:Scalar,lambda:Scalar,damping_alpha:Scalar,damping_beta:Scalar)->Self{
  let mut s=Self{mu,lambda,damping_alpha,damping_beta,..Self::default()};
  s.update_youngs_modulus_and_poisson_ratio();s}
 pub fn force_type_code(&self)->i32{5} // BT_LINEAR_ELASTICITY_FORCE
 pub fn update_youngs_modulus_and_poisson_ratio(&mut self){
  let (e,nu)=young_from_lame(self.mu,self.lambda);
  self.youngs_modulus=e;self.poisson_ratio=nu;}
 pub fn update_lame_parameters(&mut self){
  let (mu,lambda)=lame_from_young(self.youngs_modulus,self.poisson_ratio);
  self.mu=mu;self.lambda=lambda;}
 pub fn set_youngs_modulus(&mut self,e:Scalar){self.youngs_modulus=e;self.update_lame_parameters();}
 pub fn set_poisson_ratio(&mut self,nu:Scalar){self.poisson_ratio=nu;self.update_lame_parameters();}
 pub fn set_damping(&mut self,alpha:Scalar,beta:Scalar){
  self.damping_alpha=alpha;self.damping_beta=beta;}
 pub fn set_lame_parameters(&mut self,mu:Scalar,lambda:Scalar){
  self.mu=mu;self.lambda=lambda;self.update_youngs_modulus_and_poisson_ratio();}
 fn scratch(&self,t:&Tetra,x:&[Vec3])->TetraScratch{
  let mut s=TetraScratch::from_f(t.deformation_gradient(x));
  s.corotation=polar_rotation(s.f);s}
 /// Small-strain tensor in the corotated frame.
 pub fn strain(&self,s:&TetraScratch)->Mat3{
  let cf=s.corotation.transpose()*s.f;
  (cf+cf.transpose()).scaled(0.5)-Mat3::IDENTITY}
 pub fn first_piola(&self,s:&TetraScratch)->Mat3{
  let eps=self.strain(s);
  eps.scaled(2.0*self.mu)+Mat3::IDENTITY.scaled(self.lambda*eps.trace())}
 pub fn first_piola_differential(&self,df:Mat3)->Mat3{
  (df+df.transpose()).scaled(self.mu)+Mat3::IDENTITY.scaled(self.lambda*df.trace())}
 pub fn first_piola_damping_differential(&self,df:Mat3)->Mat3{
  (df+df.transpose()).scaled(self.damping_beta*self.mu)
   +Mat3::IDENTITY.scaled(self.damping_beta*self.lambda*df.trace())}
 pub fn elastic_energy_density(&self,s:&TetraScratch)->f64{
  let eps=self.strain(s);
  self.mu*eps.frobenius2()+0.5*self.lambda*eps.trace().powi(2)}
 pub fn total_elastic_energy(&self,x:&[Vec3])->f64{
  self.tetras.iter().map(|t|t.element_measure*
   self.elastic_energy_density(&self.scratch(t,x))).sum()}
 /// Damping energy as upstream: -0.5 * sum(dampingForce . v) / dt form,
 /// here returned as the Rayleigh dissipation rate (dt folded by caller
 /// when dt==0 we return the rate itself).
 pub fn total_damping_energy(&self,dt:Scalar,v:&[Vec3])->f64{
  let mut force=vec![Vec3::ZERO;v.len()];
  self.add_scaled_damping_force(0.5,v,&mut force);
  let rate:f64=force.iter().zip(v).map(|(f,vel)|-f.dot(*vel)).sum();
  if dt!=0.0{rate/dt}else{rate}}
 pub fn add_scaled_elastic_force(&self,scale:Scalar,x:&[Vec3],force:&mut [Vec3]){
  for t in &self.tetras{let s=self.scratch(t,x);
   t.scatter(s.corotation*self.first_piola(&s),scale,force);}}
 pub fn add_scaled_damping_force(&self,scale:Scalar,v:&[Vec3],force:&mut [Vec3]){
  for t in &self.tetras{
   // Flat tetras are skipped upstream (J below threshold): the caller
   // passes positions through velocity_gradient only, so flatness is
   // judged by the caller via `add_scaled_damping_force_checked`.
   let dv=t.velocity_gradient(v);
   t.scatter(self.first_piola_damping_differential(dv),scale,force);}}
 pub fn add_scaled_damping_force_checked(&self,scale:Scalar,x:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  for t in &self.tetras{
   if t.deformation_gradient(x).determinant()<TETRA_FLAT_THRESHOLD{continue;}
   let dv=t.velocity_gradient(v);
   t.scatter(self.first_piola_damping_differential(dv),scale,force);}}
 pub fn add_scaled_forces(&self,scale:Scalar,x:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  self.add_scaled_elastic_force(scale,x,force);
  self.add_scaled_damping_force_checked(scale,x,v,force);}
 pub fn add_scaled_explicit_force(&self,scale:Scalar,x:&[Vec3],v:&[Vec3],force:&mut [Vec3]){
  self.add_scaled_forces(scale,x,v,force);}
 pub fn add_scaled_elastic_force_differential(&self,scale:Scalar,x:&[Vec3],dx:&[Vec3],df:&mut [Vec3]){
  for t in &self.tetras{let s=self.scratch(t,x);
   let d_f=s.corotation.transpose()*t.differential_gradient(dx);
   let dp=self.first_piola_differential(d_f);
   t.scatter(s.corotation*dp,scale,df);}}
 pub fn add_scaled_damping_force_differential(&self,scale:Scalar,x:&[Vec3],dv:&[Vec3],df:&mut [Vec3]){
  if self.damping_alpha==0.0&&self.damping_beta==0.0{return;}
  for t in &self.tetras{
   if t.deformation_gradient(x).determinant()<TETRA_FLAT_THRESHOLD{continue;}
   let dp=self.first_piola_damping_differential(t.differential_gradient(dv));
   t.scatter(dp,scale,df);}}
 pub fn build_damping_force_differential_diagonal(&self,_s:Scalar,_d:&mut [Vec3]){}
 /// addScaledHessian: accumulate outer products of nodal force vectors
 /// into per-node effective-mass matrices, plus alpha mass damping.
 pub fn add_scaled_hessian(&self,scale:Scalar,x:&[Vec3],inv_mass:&[Scalar],
   effective_mass:&mut [Mat3]){
  for t in &self.tetras{let s=self.scratch(t,x);
   let g=s.corotation*self.first_piola(&s)*t.dm_inverse.transpose();
   let s1=scale*(scale+self.damping_beta)*t.element_measure;
   let f0=g.mul_vec(Vec3::new(-1.0,-1.0,-1.0));
   effective_mass[t.nodes[0]]=effective_mass[t.nodes[0]]+Mat3::outer(f0,f0).scaled(s1);
   for i in 0..3{let c=g.column(i);
    effective_mass[t.nodes[i+1]]=effective_mass[t.nodes[i+1]]+Mat3::outer(c,c).scaled(s1);}}
  for (i,im) in inv_mass.iter().enumerate(){
   if *im>0.0&&i<effective_mass.len(){
    effective_mass[i]=effective_mass[i]
     +Mat3::IDENTITY.scaled(scale*(1.0/im)*self.damping_alpha);}}}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn fixture()->(DeformableLinearElasticityForce,Vec<Vec3>){
  let rest=[Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)];
  let mut f=DeformableLinearElasticityForce::new(2.0,3.0,0.01,0.01);
  f.tetras.push(Tetra::from_rest([0,1,2,3],rest).unwrap());f.node_count=4;
  (f,rest.to_vec())}
 #[test] fn rest_and_rotation_force_free(){
  let (f,x)=fixture();let mut force=vec![Vec3::ZERO;4];
  f.add_scaled_elastic_force(1.0,&x,&mut force);
  assert!(force.iter().all(|v|v.length()<1e-12));
  let rot=vec![Vec3::ZERO,Vec3::new(0.0,1.0,0.0),Vec3::new(-1.0,0.0,0.0),Vec3::new(0.0,0.0,1.0)];
  let mut force=vec![Vec3::ZERO;4];
  f.add_scaled_elastic_force(1.0,&rot,&mut force);
  assert!(force.iter().all(|v|v.length()<1e-9));}
 #[test] fn uniaxial_strain_stress(){
  let (f,mut x)=fixture();x[1].x=1.1;
  let s=f.scratch(&f.tetras[0],&x);let p=f.first_piola(&s);
  // epsilon_xx=0.1, trace=0.1: Pxx=2*2*0.1+3*0.1=0.7, Pyy=0.3.
  assert!((p.r[0].x-0.7).abs()<1e-12);assert!((p.r[1].y-0.3).abs()<1e-12);
  assert!(f.total_elastic_energy(&x)>0.0);}
 #[test] fn hessian_accumulates_psd(){
  let (f,mut x)=fixture();x[1].x=1.2;
  let mut eff=vec![Mat3::ZERO;4];
  f.add_scaled_hessian(0.1,&x,&[1.0;4],&mut eff);
  for m in &eff{assert!(m.trace()>0.0);}}
}
