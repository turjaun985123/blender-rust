//! Rust port of `extern/bullet2/src/BulletSoftBody/btPreconditioner.h` (Blender upstream 7d892b4e).
//! Preconditioners for the deformable KKT system: identity, mass, block-Jacobi KKT.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btPreconditioner.h";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written-partial: btSoftBody/contact-projection pointer graphs replaced by inverse-mass, diagonal-A and Lagrange-multiplier data; Default, Mass and KKT (both variants) preconditioners implemented";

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

pub type TvStack=Vec<Vec3>;
pub trait Preconditioner{
 fn apply(&self,x:&TvStack,b:&mut TvStack);
 fn reinitialize(&mut self,node_updated:bool);
}
/// Identity preconditioner.
#[derive(Clone,Copy,Debug,Default)]
pub struct DefaultPreconditioner;
impl Preconditioner for DefaultPreconditioner{
 fn apply(&self,x:&TvStack,b:&mut TvStack){
  if b.len()!=x.len(){*b=vec![Vec3::ZERO;x.len()];}
  b.copy_from_slice(x);}
 fn reinitialize(&mut self,_node_updated:bool){}
}
/// Diagonal mass preconditioner: b_i = inv_mass_i * x_i.
#[derive(Clone,Debug,Default)]
pub struct MassPreconditioner{pub inv_mass:Vec<Scalar>}
impl MassPreconditioner{
 pub fn from_inv_masses(inv_mass:Vec<Scalar>)->Self{Self{inv_mass}}
 pub fn refresh(&mut self,inv_mass:&[Scalar]){self.inv_mass=inv_mass.to_vec();}
}
impl Preconditioner for MassPreconditioner{
 fn apply(&self,x:&TvStack,b:&mut TvStack){
  if b.len()!=x.len(){*b=vec![Vec3::ZERO;x.len()];}
  for i in 0..x.len(){
   let im=self.inv_mass.get(i).copied().unwrap_or(0.0);
   b[i]=x[i]*im;}}
 fn reinitialize(&mut self,_node_updated:bool){}
}
/// One contact constraint's Lagrange-multiplier row data (see
/// btDeformableContactProjection): weights/directions over up to 3 nodes.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LagrangeRow{
 pub num_constraints:usize,pub num_nodes:usize,
 pub weights:[Scalar;3],pub dirs:[Vec3;3],pub indices:[usize;3]}
impl Default for LagrangeRow{
 fn default()->Self{Self{num_constraints:0,num_nodes:0,
  weights:[0.0;3],dirs:[Vec3::ZERO;3],indices:[0;3]}}}
/// KKT block-Jacobi preconditioner over [nodes; constraints] stacks.
/// diagA = mass (+ implicit damping diagonal), diagS = J diagA^-1 J^T diag.
#[derive(Clone,Debug)]
pub struct KktPreconditioner{
 pub inv_a:TvStack,pub inv_s:TvStack,
 pub rows:Vec<LagrangeRow>,pub dt:Scalar,pub implicit:bool,
 /// When true, constraint block also folds node block (second variant).
 pub coupled:bool}
impl KktPreconditioner{
 pub fn new(dt:Scalar,implicit:bool)->Self{Self{inv_a:Vec::new(),inv_s:Vec::new(),
  rows:Vec::new(),dt,implicit,coupled:false}}
 /// buildDiagonalA: mass per node; implicit adds -dt*damping diagonal
 /// supplied by the forces (already signed by caller convention).
 pub fn build_diagonal_a(&self,inv_mass:&[Scalar],damping_diag:Option<&TvStack>)->TvStack{
  let mut diag:TvStack=inv_mass.iter().map(|im|
   if *im==0.0{Vec3::ZERO}else{Vec3::new(1.0/im,1.0/im,1.0/im)}).collect();
  if self.implicit{
   if let Some(dd)=damping_diag{
    for (d,extra) in diag.iter_mut().zip(dd){*d+=*extra*(-self.dt);}}}
  diag}
 /// buildDiagonalS from inv_A and the constraint rows.
 pub fn build_diagonal_s(&self,inv_a:&TvStack)->TvStack{
  self.rows.iter().map(|lm|{
   let mut t=Vec3::ZERO;
   for j in 0..lm.num_constraints.min(3){
    let mut sum=0.0;
    for i in 0..lm.num_nodes.min(3){
     let ia=inv_a.get(lm.indices[i]).copied().unwrap_or(Vec3::ZERO);
     for d in 0..3{
      sum+=ia.axis(d)*lm.dirs[j].axis(d)*lm.dirs[j].axis(d)
       *lm.weights[i]*lm.weights[i];}}
    match j{0=>t.x=sum,1=>t.y=sum,_=>t.z=sum}}
   t}).collect()}
 fn invert_diag(diag:&TvStack)->TvStack{
  diag.iter().map(|v|Vec3::new(
   if v.x==0.0{0.0}else{1.0/v.x},
   if v.y==0.0{0.0}else{1.0/v.y},
   if v.z==0.0{0.0}else{1.0/v.z})).collect()}
 pub fn reinitialize_with(&mut self,inv_mass:&[Scalar],
   damping_diag:Option<&TvStack>,rows:Vec<LagrangeRow>){
  self.rows=rows;
  let diag_a=self.build_diagonal_a(inv_mass,damping_diag);
  self.inv_a=Self::invert_diag(&diag_a);
  let diag_s=self.build_diagonal_s(&self.inv_a.clone());
  self.inv_s=Self::invert_diag(&diag_s);}
}
impl Preconditioner for KktPreconditioner{
 fn apply(&self,x:&TvStack,b:&mut TvStack){
  if b.len()!=x.len(){*b=vec![Vec3::ZERO;x.len()];}
  let offset=self.inv_a.len();
  for i in 0..offset.min(x.len()){b[i]=x[i].component_mul(self.inv_a[i]);}
  for i in 0..self.inv_s.len(){
   if offset+i<x.len(){b[offset+i]=x[offset+i].component_mul(self.inv_s[i]);}}
  if self.coupled{
   // Fold node solution into constraint rows: b_c += sum w_i (b_i . dir).
   for (c,lm) in self.rows.iter().enumerate(){
    if offset+c>=b.len(){break;}
    let mut add=Vec3::ZERO;
    for d in 0..lm.num_constraints.min(3){
     let mut sum=0.0;
     for i in 0..lm.num_nodes.min(3){
      if lm.indices[i]<offset{
       sum+=lm.weights[i]*b[lm.indices[i]].dot(lm.dirs[d]);}}
     match d{0=>add.x=sum,1=>add.y=sum,_=>add.z=sum}}
    b[offset+c]+=add;}}}
 fn reinitialize(&mut self,_node_updated:bool){}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn mass_preconditioner_scales(){
  let p=MassPreconditioner::from_inv_masses(vec![0.5,0.0]);
  let x=vec![Vec3::new(2.0,4.0,6.0),Vec3::new(1.0,1.0,1.0)];
  let mut b=Vec::new();p.apply(&x,&mut b);
  assert_eq!(b[0],Vec3::new(1.0,2.0,3.0));assert_eq!(b[1],Vec3::ZERO);}
 #[test] fn kkt_diagonals(){
  let mut p=KktPreconditioner::new(0.01,false);
  let row=LagrangeRow{num_constraints:1,num_nodes:2,
   weights:[0.5,0.5,0.0],
   dirs:[Vec3::new(0.0,1.0,0.0),Vec3::ZERO,Vec3::ZERO],
   indices:[0,1,0]};
  // masses 2 and 4 -> inv_A = inv_mass; S = .25*.5+.25*.25=.1875
  p.reinitialize_with(&[0.5,0.25],None,vec![row]);
  assert_eq!(p.inv_a[0],Vec3::new(0.5,0.5,0.5));
  assert!((p.inv_s[0].x-1.0/0.1875).abs()<1e-12);
  let x=vec![Vec3::new(2.0,0.0,0.0),Vec3::ZERO,Vec3::new(0.1875,0.0,0.0)];
  let mut b=Vec::new();p.apply(&x,&mut b);
  assert_eq!(b[0].x,1.0);assert!((b[2].x-1.0).abs()<1e-12);}
 #[test] fn pinned_node_zero_inverse(){
  let mut p=KktPreconditioner::new(0.01,true);
  p.reinitialize_with(&[0.0],None,vec![]);
  assert_eq!(p.inv_a[0],Vec3::ZERO);}
}
