//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyConstraintSolver.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyConstraintSolver.cpp";
pub const ORIGINAL_LINES: u32 = 1752;
pub const STATUS: &str = "written-partial: contact manifold conversion, torsional/spinning friction row setup detail, cache-friendly pool allocation and SIMD paths omitted; sequential-impulse iteration, cone friction clamping, split impulse, warm starting and write-back implemented";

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
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Solver parameters (btContactSolverInfo subset).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SolverInfo{pub num_iterations:u32,pub erp:Scalar,pub erp2:Scalar,
 pub global_cfm:Scalar,pub split_impulse:bool,
 pub split_impulse_penetration_threshold:Scalar,pub warmstarting_factor:Scalar,
 pub sor:Scalar,pub max_error_reduction:Scalar,pub time_step:Scalar,
 pub restitution:Scalar,pub friction:Scalar,pub damping:Scalar}
impl Default for SolverInfo{fn default()->Self{Self{num_iterations:10,erp:0.2,erp2:0.8,
 global_cfm:0.0,split_impulse:false,split_impulse_penetration_threshold:-0.04,
 warmstarting_factor:0.85,sor:1.0,max_error_reduction:20.0,time_step:1.0/60.0,
 restitution:0.0,friction:0.3,damping:1.0}}}
/// A generalized velocity coordinate block for one solver body: either a rigid
/// body (6 spatial DOFs) or a multi-body (6 + joint DOFs). Velocities are
/// delta-vee accumulators exactly as in the original solver.
#[derive(Clone,Debug,PartialEq)]
pub struct SolverBody{pub id:u64,pub is_multi_body:bool,pub inv_mass:Scalar,
 pub inv_inertia:Vec3,pub lin_vel:Vec3,pub ang_vel:Vec3,
 pub delta_lin:Vec3,pub delta_ang:Vec3,pub joint_delta_vel:Vec<Scalar>,
 pub joint_inv_mass:Vec<Scalar>,pub push_lin:Vec3,pub push_ang:Vec3}
impl SolverBody{
 pub fn rigid(id:u64,inv_mass:Scalar,inv_inertia:Vec3,lin:Vec3,ang:Vec3)->Self{
  Self{id,is_multi_body:false,inv_mass,inv_inertia,lin_vel:lin,ang_vel:ang,
   delta_lin:Vec3::ZERO,delta_ang:Vec3::ZERO,joint_delta_vel:Vec::new(),
   joint_inv_mass:Vec::new(),push_lin:Vec3::ZERO,push_ang:Vec3::ZERO}}
 pub fn multi(id:u64,joint_inv_mass:Vec<Scalar>,lin:Vec3,ang:Vec3)->Self{
  let n=joint_inv_mass.len();
  Self{id,is_multi_body:true,inv_mass:0.0,inv_inertia:Vec3::ZERO,lin_vel:lin,ang_vel:ang,
   delta_lin:Vec3::ZERO,delta_ang:Vec3::ZERO,joint_delta_vel:vec![0.0;n],
   joint_inv_mass,push_lin:Vec3::ZERO,push_ang:Vec3::ZERO}}
 pub fn num_dofs(&self)->usize{6+self.joint_delta_vel.len()}
 /// Velocity along a row Jacobian (spatial part + joint part).
 pub fn row_velocity(&self,jac_spatial_lin:Vec3,jac_spatial_ang:Vec3,jac_joint:&[Scalar])->Scalar{
  (self.lin_vel+self.delta_lin).dot(jac_spatial_lin)
  +(self.ang_vel+self.delta_ang).dot(jac_spatial_ang)
  +self.joint_delta_vel.iter().zip(jac_joint.iter()).map(|(v,j)|v*j).sum::<Scalar>()}
 /// J M^-1 J^T contribution of this body.
 pub fn jac_diag(&self,jac_lin:Vec3,jac_ang:Vec3,jac_joint:&[Scalar])->Scalar{
  let lin=jac_lin.length2()*self.inv_mass;
  let ang=jac_ang.x*jac_ang.x*self.inv_inertia.x
         +jac_ang.y*jac_ang.y*self.inv_inertia.y
         +jac_ang.z*jac_ang.z*self.inv_inertia.z;
  let joint:f64=jac_joint.iter().zip(self.joint_inv_mass.iter())
   .map(|(j,m)|j*j*m).sum();
  lin+ang+joint}
 /// applyDeltaVee: accumulate impulse * M^-1 J^T into delta velocities.
 pub fn apply_delta_vee(&mut self,jac_lin:Vec3,jac_ang:Vec3,jac_joint:&[Scalar],impulse:Scalar){
  self.delta_lin+=jac_lin*(self.inv_mass*impulse);
  self.delta_ang+=Vec3::new(jac_ang.x*self.inv_inertia.x,
   jac_ang.y*self.inv_inertia.y,jac_ang.z*self.inv_inertia.z)*impulse;
  for (dv,(j,m)) in self.joint_delta_vel.iter_mut()
    .zip(jac_joint.iter().zip(self.joint_inv_mass.iter())){*dv+=j*m*impulse;}}
 pub fn write_back(&mut self){self.lin_vel+=self.delta_lin;self.ang_vel+=self.delta_ang;
  self.delta_lin=Vec3::ZERO;self.delta_ang=Vec3::ZERO;}
}
/// One constraint row between two solver bodies (contact, friction or
/// multi-body constraint row).
#[derive(Clone,Debug,PartialEq)]
pub struct SolverRow{pub body_a:usize,pub body_b:usize,
 pub jac_lin_a:Vec3,pub jac_ang_a:Vec3,pub jac_joint_a:Vec<Scalar>,
 pub jac_lin_b:Vec3,pub jac_ang_b:Vec3,pub jac_joint_b:Vec<Scalar>,
 pub rhs:Scalar,pub rhs_penetration:Scalar,pub cfm:Scalar,
 pub lower_limit:Scalar,pub upper_limit:Scalar,
 pub applied_impulse:Scalar,pub applied_push_impulse:Scalar,
 pub friction:Scalar,pub friction_index:i32,pub is_friction:bool,
 pub jac_diag_ab_inv:Scalar,pub restitution:Scalar}
impl SolverRow{
 pub fn new(body_a:usize,body_b:usize)->Self{Self{body_a,body_b,
  jac_lin_a:Vec3::ZERO,jac_ang_a:Vec3::ZERO,jac_joint_a:Vec::new(),
  jac_lin_b:Vec3::ZERO,jac_ang_b:Vec3::ZERO,jac_joint_b:Vec::new(),
  rhs:0.0,rhs_penetration:0.0,cfm:0.0,lower_limit:0.0,upper_limit:Scalar::INFINITY,
  applied_impulse:0.0,applied_push_impulse:0.0,friction:0.0,friction_index:-1,
  is_friction:false,jac_diag_ab_inv:0.0,restitution:0.0}}
}

/// setupMultiBodyContactConstraint core: build a normal row from a contact
/// point. `rel_a`/`rel_b` are contact offsets from each COM; Jacobians are
/// (normal, rel x normal) with opposite signs on side B.
pub fn setup_contact_row(body_a:usize,body_b:usize,normal:Vec3,rel_a:Vec3,rel_b:Vec3,
  penetration:Scalar,info:&SolverInfo,restitution:Scalar,
  rel_normal_vel:Scalar)->SolverRow{
 let mut row=SolverRow::new(body_a,body_b);
 let n=normal.normalized();
 row.jac_lin_a=n;row.jac_ang_a=rel_a.cross(n);
 row.jac_lin_b=-n;row.jac_ang_b=-(rel_b.cross(n));
 let erp=if info.split_impulse{info.erp2}else{info.erp};
 let mut rhs=0.0;
 if penetration<0.0{
  rhs=(-penetration*erp/info.time_step).clamp(0.0,info.max_error_reduction);}
 if restitution>0.0&&rel_normal_vel<0.0{
  rhs=rhs.max(-restitution*rel_normal_vel);}
 if info.split_impulse&&penetration<info.split_impulse_penetration_threshold{
  row.rhs_penetration=(-penetration*info.erp2/info.time_step)
   .clamp(0.0,info.max_error_reduction);
  row.rhs=if restitution>0.0&&rel_normal_vel<0.0{-restitution*rel_normal_vel}else{0.0};}
 else{row.rhs=rhs;}
 row.cfm=info.global_cfm;row.restitution=restitution;
 row.lower_limit=0.0;row.upper_limit=Scalar::INFINITY;
 row}
/// addMultiBodyFrictionConstraint core: tangent row whose limit is set from
/// the normal row's applied impulse (Coulomb cone), via friction_index.
pub fn setup_friction_row(body_a:usize,body_b:usize,tangent:Vec3,rel_a:Vec3,rel_b:Vec3,
  friction:Scalar,friction_index:i32,info:&SolverInfo)->SolverRow{
 let mut row=SolverRow::new(body_a,body_b);
 let t=tangent.normalized();
 row.jac_lin_a=t;row.jac_ang_a=rel_a.cross(t);
 row.jac_lin_b=-t;row.jac_ang_b=-(rel_b.cross(t));
 row.is_friction=true;row.friction=friction;row.friction_index=friction_index;
 row.cfm=info.global_cfm;
 row.lower_limit=Scalar::NEG_INFINITY;row.upper_limit=Scalar::INFINITY;
 row}
/// Two orthonormal tangents for a contact normal.
pub fn friction_tangents(normal:Vec3)->(Vec3,Vec3){
 let n=normal.normalized();
 let helper=if n.x.abs()<0.9{Vec3::new(1.0,0.0,0.0)}else{Vec3::new(0.0,1.0,0.0)};
 let t1=n.cross(helper).normalized();let t2=n.cross(t1);(t1,t2)}
/// solveGroupCacheFriendlySetup: compute jacDiagABInv for every row and apply
/// warm-start impulses.
pub fn setup_rows(bodies:&mut [SolverBody],rows:&mut [SolverRow],info:&SolverInfo){
 for row in rows.iter_mut(){
  let diag=bodies[row.body_a].jac_diag(row.jac_lin_a,row.jac_ang_a,&row.jac_joint_a)
          +bodies[row.body_b].jac_diag(row.jac_lin_b,row.jac_ang_b,&row.jac_joint_b);
  row.jac_diag_ab_inv=if diag+row.cfm>1e-12{1.0/(diag+row.cfm)}else{0.0};
  row.applied_impulse*=info.warmstarting_factor;
  row.applied_push_impulse*=info.warmstarting_factor;}
 // Apply warm-start delta-vee (needs bodies mutably, rows immutably).
 let warm:Vec<(usize,usize,Vec3,Vec3,Vec<Scalar>,Vec3,Vec3,Vec<Scalar>,Scalar)>=rows.iter()
  .filter(|r|r.applied_impulse!=0.0)
  .map(|r|(r.body_a,r.body_b,r.jac_lin_a,r.jac_ang_a,r.jac_joint_a.clone(),
           r.jac_lin_b,r.jac_ang_b,r.jac_joint_b.clone(),r.applied_impulse)).collect();
 for (a,b,jla,jaa,jja,jlb,jab,jjb,imp) in warm{
  bodies[a].apply_delta_vee(jla,jaa,&jja,imp);
  bodies[b].apply_delta_vee(jlb,jab,&jjb,imp);}}
/// resolveSingleConstraintRowGeneric: one PGS update of a row.
pub fn resolve_row(bodies:&mut [SolverBody],row:&mut SolverRow,info:&SolverInfo)->Scalar{
 let rel_vel=bodies[row.body_a].row_velocity(row.jac_lin_a,row.jac_ang_a,&row.jac_joint_a)
            +bodies[row.body_b].row_velocity(row.jac_lin_b,row.jac_ang_b,&row.jac_joint_b);
 let lambda=-(rel_vel-row.rhs)*row.jac_diag_ab_inv*info.sor;
 let old=row.applied_impulse;
 row.applied_impulse=(old+lambda).clamp(row.lower_limit,row.upper_limit);
 let delta=row.applied_impulse-old;
 if delta!=0.0{
  let (a,b)=(row.body_a,row.body_b);
  let (jla,jaa,jja)=(row.jac_lin_a,row.jac_ang_a,row.jac_joint_a.clone());
  let (jlb,jab,jjb)=(row.jac_lin_b,row.jac_ang_b,row.jac_joint_b.clone());
  bodies[a].apply_delta_vee(jla,jaa,&jja,delta);
  bodies[b].apply_delta_vee(jlb,jab,&jjb,delta);}
 delta}
/// resolveConeFrictionConstraintRows: clamp the pair of tangent impulses to
/// the friction cone mu * normal_impulse (circular cone, not box).
pub fn clamp_cone_friction(rows:&mut [SolverRow]){
 let normals:Vec<Scalar>=rows.iter().map(|r|r.applied_impulse).collect();
 let mut i=0;
 while i<rows.len(){
  if rows[i].is_friction&&i+1<rows.len()&&rows[i+1].is_friction
     &&rows[i].friction_index==rows[i+1].friction_index
     &&rows[i].friction_index>=0{
   let mu=rows[i].friction;
   let limit=mu*normals[rows[i].friction_index as usize].max(0.0);
   let mag=(rows[i].applied_impulse.powi(2)+rows[i+1].applied_impulse.powi(2)).sqrt();
   if mag>limit&&mag>0.0{let s=limit/mag;
    rows[i].applied_impulse*=s;rows[i+1].applied_impulse*=s;}
   i+=2;}
  else{i+=1;}}}
/// solveSingleIteration: friction rows first get their Coulomb limits from
/// the current normal impulses, then every row is resolved once.
pub fn solve_single_iteration(bodies:&mut [SolverBody],rows:&mut [SolverRow],
  info:&SolverInfo)->Scalar{
 let normals:Vec<Scalar>=rows.iter().map(|r|r.applied_impulse).collect();
 for row in rows.iter_mut(){
  if row.is_friction&&row.friction_index>=0{
   let limit=row.friction*normals[row.friction_index as usize].max(0.0);
   row.lower_limit=-limit;row.upper_limit=limit;}}
 let mut max_delta=0.0f64;
 for i in 0..rows.len(){
  // Split borrow: take the row out by index through a raw split.
  let (head,tail)=rows.split_at_mut(i);
  let _=head;let row=&mut tail[0];
  let d=resolve_row(bodies,row,info).abs();
  if d>max_delta{max_delta=d;}}
 clamp_cone_friction(rows);
 max_delta}
/// Split-impulse push pass: resolve rhs_penetration into push velocities,
/// which move positions but not real velocities.
pub fn solve_push_iteration(bodies:&mut [SolverBody],rows:&mut [SolverRow],
  info:&SolverInfo){
 for i in 0..rows.len(){
  if rows[i].rhs_penetration==0.0{continue;}
  let row=&rows[i];
  let rel=bodies[row.body_a].push_lin.dot(row.jac_lin_a)
         +bodies[row.body_a].push_ang.dot(row.jac_ang_a)
         +bodies[row.body_b].push_lin.dot(row.jac_lin_b)
         +bodies[row.body_b].push_ang.dot(row.jac_ang_b);
  let lambda=-(rel-row.rhs_penetration)*row.jac_diag_ab_inv*info.sor;
  let old=rows[i].applied_push_impulse;
  rows[i].applied_push_impulse=(old+lambda).max(0.0);
  let delta=rows[i].applied_push_impulse-old;
  if delta!=0.0{
   let r=&rows[i];let (a,b)=(r.body_a,r.body_b);
   let (jla,jaa,jlb,jab)=(r.jac_lin_a,r.jac_ang_a,r.jac_lin_b,r.jac_ang_b);
   let ima=bodies[a].inv_mass;let imb=bodies[b].inv_mass;
   bodies[a].push_lin+=jla*(ima*delta);bodies[b].push_lin+=jlb*(imb*delta);
   let iia=bodies[a].inv_inertia;let iib=bodies[b].inv_inertia;
   bodies[a].push_ang+=Vec3::new(jaa.x*iia.x,jaa.y*iia.y,jaa.z*iia.z)*delta;
   bodies[b].push_ang+=Vec3::new(jab.x*iib.x,jab.y*iib.y,jab.z*iib.z)*delta;}}}
/// solveGroup: setup, iterate, write back delta velocities.
pub fn solve_group(bodies:&mut [SolverBody],rows:&mut [SolverRow],
  info:&SolverInfo)->u32{
 setup_rows(bodies,rows,info);
 let mut done=0;
 for _ in 0..info.num_iterations{
  let max_delta=solve_single_iteration(bodies,rows,info);
  done+=1;
  if max_delta<1e-10{break;}}
 if info.split_impulse{
  for _ in 0..info.num_iterations{solve_push_iteration(bodies,rows,info);}}
 for b in bodies.iter_mut(){b.write_back();}
 done}
#[cfg(test)] mod tests{use super::*;
 fn two_bodies()->Vec<SolverBody>{vec![
  SolverBody::rigid(1,1.0,Vec3::new(1.0,1.0,1.0),Vec3::new(0.0,-1.0,0.0),Vec3::ZERO),
  SolverBody::rigid(2,0.0,Vec3::ZERO,Vec3::ZERO,Vec3::ZERO)]}
 #[test] fn contact_stops_fall(){let info=SolverInfo::default();
  let mut bodies=two_bodies();
  let mut rows=vec![setup_contact_row(0,1,Vec3::new(0.0,1.0,0.0),
   Vec3::ZERO,Vec3::ZERO,-0.01,&info,0.0,-1.0)];
  solve_group(&mut bodies,&mut rows,&info);
  assert!(bodies[0].lin_vel.y>=-0.001);
  assert!(rows[0].applied_impulse>0.0);}
 #[test] fn friction_limited_by_cone(){let info=SolverInfo::default();
  let mut bodies=vec![
   SolverBody::rigid(1,1.0,Vec3::new(1.0,1.0,1.0),Vec3::new(5.0,-1.0,0.0),Vec3::ZERO),
   SolverBody::rigid(2,0.0,Vec3::ZERO,Vec3::ZERO,Vec3::ZERO)];
  let (t1,t2)=friction_tangents(Vec3::new(0.0,1.0,0.0));
  let mut rows=vec![
   setup_contact_row(0,1,Vec3::new(0.0,1.0,0.0),Vec3::ZERO,Vec3::ZERO,0.0,&info,0.0,-1.0),
   setup_friction_row(0,1,t1,Vec3::ZERO,Vec3::ZERO,0.5,0,&info),
   setup_friction_row(0,1,t2,Vec3::ZERO,Vec3::ZERO,0.5,0,&info)];
  solve_group(&mut bodies,&mut rows,&info);
  let fric=(rows[1].applied_impulse.powi(2)+rows[2].applied_impulse.powi(2)).sqrt();
  assert!(fric<=0.5*rows[0].applied_impulse+1e-6);
  assert!(bodies[0].lin_vel.x<5.0);}
 #[test] fn multibody_joint_row(){let info=SolverInfo::default();
  let mut bodies=vec![SolverBody::multi(1,vec![0.5],Vec3::ZERO,Vec3::ZERO),
                      SolverBody::rigid(2,0.0,Vec3::ZERO,Vec3::ZERO,Vec3::ZERO)];
  bodies[0].joint_delta_vel[0]=0.0;
  let mut row=SolverRow::new(0,1);
  row.jac_joint_a=vec![1.0];row.rhs=2.0;
  row.lower_limit=-100.0;row.upper_limit=100.0;
  let mut rows=vec![row];
  solve_group(&mut bodies,&mut rows,&info);
  assert!((bodies[0].joint_delta_vel[0]-2.0).abs()<1e-6);}}
