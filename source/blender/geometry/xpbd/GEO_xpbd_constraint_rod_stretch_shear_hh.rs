//! Rust conversion of upstream Blender file `source/blender/geometry/xpbd/GEO_xpbd_constraint_rod_stretch_shear.hh` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/xpbd/GEO_xpbd_constraint_rod_stretch_shear.hh";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written";


#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn splat(v:f32)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length_squared(self)->f32{self.dot(self)}
 pub fn length(self)->f32{self.length_squared().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>0.0{self*(1.0/l)}else{Self::ZERO}}
 pub fn normalize_and_get_length(self)->(Self,f32){let l=self.length();if l>0.0{(self*(1.0/l),l)}else{(Self::ZERO,0.0)}}
 pub fn interpolate(a:Self,b:Self,t:f32)->Self{a+(b-a)*t}
 pub fn is_unit(self)->bool{(self.length()-1.0).abs()<1e-4}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec3{type Output=Self;fn div(self,s:f32)->Self{Self::new(self.x/s,self.y/s,self.z/s)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec4{pub w:f32,pub x:f32,pub y:f32,pub z:f32}
impl Vec4{
 pub const ZERO:Self=Self{w:0.0,x:0.0,y:0.0,z:0.0};
 pub fn new(w:f32,x:f32,y:f32,z:f32)->Self{Self{w,x,y,z}}
 pub fn length_squared(self)->f32{self.w*self.w+self.x*self.x+self.y*self.y+self.z*self.z}
}
impl std::ops::Add for Vec4{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.w+o.w,self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec4{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.w-o.w,self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec4{type Output=Self;fn neg(self)->Self{Self::new(-self.w,-self.x,-self.y,-self.z)}}
impl std::ops::Mul<f32> for Vec4{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.w*s,self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec4{type Output=Self;fn div(self,s:f32)->Self{Self::new(self.w/s,self.x/s,self.y/s,self.z/s)}}
impl std::ops::AddAssign for Vec4{fn add_assign(&mut self,o:Self){*self=*self+o;}}
/// Quaternion in Blender component order (w, x, y, z).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub w:f32,pub x:f32,pub y:f32,pub z:f32}
impl Default for Quat{fn default()->Self{Self::ZERO}}
impl Quat{
 pub const ZERO:Self=Self{w:0.0,x:0.0,y:0.0,z:0.0};
 pub fn new(w:f32,x:f32,y:f32,z:f32)->Self{Self{w,x,y,z}}
 pub fn identity()->Self{Self::new(1.0,0.0,0.0,0.0)}
 pub fn from_vec4(v:Vec4)->Self{Self::new(v.w,v.x,v.y,v.z)}
 pub fn to_vec4(self)->Vec4{Vec4::new(self.w,self.x,self.y,self.z)}
 pub fn conjugate(self)->Self{Self::new(self.w,-self.x,-self.y,-self.z)}
 pub fn length(self)->f32{self.to_vec4().length_squared().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>0.0{Self::from_vec4(self.to_vec4()/l)}else{Self::ZERO}}
 pub fn invert_normalized(self)->Self{self.conjugate()}
 pub fn transform_point(self,p:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);let t=q.cross(p)*2.0;p+t*self.w+q.cross(t)}
}
impl std::ops::Mul for Quat{type Output=Self;fn mul(self,o:Self)->Self{Self::new(
 self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z,
 self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
 self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
 self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w)}}
pub fn safe_rcp(v:f32)->f32{if v==0.0{0.0}else{1.0/v}}
pub fn safe_divide(a:f32,b:f32)->f32{if b==0.0{0.0}else{a/b}}

#[derive(Clone,Debug,Default)]
pub struct GeometryRef{
 pub positions:Vec<Vec3>,pub velocities:Vec<Vec3>,pub prev_positions:Vec<Vec3>,pub inv_masses:Vec<f32>,
 pub rotations:Vec<Quat>,pub angular_velocities:Vec<Vec3>,pub prev_rotations:Vec<Quat>,
 pub moments_of_inertia:Vec<Vec3>,pub inv_moments_of_inertia:Vec<Vec3>,
}
impl GeometryRef{pub fn size(&self)->usize{self.positions.len()}}

#[derive(Clone,Debug)]
pub struct ConstraintSetParams{
 geos:Vec<GeometryRef>,pub delta_time:f32,pub compliance_term_factor:f32,pub dynamic_friction_factor:f32,
}
impl ConstraintSetParams{
 pub fn new(geos:Vec<GeometryRef>,delta_time:f32)->Self{Self{geos,delta_time,
  compliance_term_factor:safe_rcp(delta_time*delta_time),dynamic_friction_factor:safe_rcp(delta_time)}}
 pub fn geometry_refs(&self)->&[GeometryRef]{&self.geos}
 pub fn positions(&self,g:usize)->&[Vec3]{&self.geos[g].positions}
 pub fn position(&self,g:usize,p:usize)->Vec3{self.geos[g].positions[p]}
 pub fn rotations(&self,g:usize)->&[Quat]{&self.geos[g].rotations}
 pub fn rotation(&self,g:usize,p:usize)->Quat{self.geos[g].rotations[p]}
 pub fn prev_positions(&self,g:usize)->&[Vec3]{&self.geos[g].prev_positions}
 pub fn prev_position(&self,g:usize,p:usize)->Vec3{self.geos[g].prev_positions[p]}
 pub fn prev_rotations(&self,g:usize)->&[Quat]{&self.geos[g].prev_rotations}
 pub fn prev_rotation(&self,g:usize,p:usize)->Quat{self.geos[g].prev_rotations[p]}
 pub fn velocities(&self,g:usize)->&[Vec3]{&self.geos[g].velocities}
 pub fn velocity(&self,g:usize,p:usize)->Vec3{self.geos[g].velocities[p]}
 pub fn angular_velocities(&self,g:usize)->&[Vec3]{&self.geos[g].angular_velocities}
 pub fn angular_velocity(&self,g:usize,p:usize)->Vec3{self.geos[g].angular_velocities[p]}
 pub fn inv_masses(&self,g:usize)->&[f32]{&self.geos[g].inv_masses}
 pub fn inv_mass(&self,g:usize,p:usize)->f32{self.geos[g].inv_masses[p]}
 pub fn moments_of_inertia(&self,g:usize)->&[Vec3]{&self.geos[g].moments_of_inertia}
 pub fn moment_of_inertia(&self,g:usize,p:usize)->Vec3{self.geos[g].moments_of_inertia[p]}
 pub fn inv_moments_of_inertia(&self,g:usize)->&[Vec3]{&self.geos[g].inv_moments_of_inertia}
 pub fn inv_moment_of_inertia(&self,g:usize,p:usize)->Vec3{self.geos[g].inv_moments_of_inertia[p]}
}

pub trait PositionUpdater{
 fn update_position(&mut self,geo_i:usize,point_i:usize,offset:Vec3);
 fn update_rotation(&mut self,geo_i:usize,point_i:usize,offset:Quat);
 fn add_residual_error(&mut self,geo_i:usize,error_squared:f32);
}
pub fn apply_rotation_offset(rotation:Quat,offset:Vec4)->Quat{
 Quat::from_vec4(rotation.to_vec4()+offset).normalized()}
pub struct GaussSeidelUpdater<'a>{geos:&'a mut [GeometryRef],total_error_squared:f32,total_error_count:i32}
impl<'a> GaussSeidelUpdater<'a>{
 pub fn new(geos:&'a mut [GeometryRef])->Self{Self{geos,total_error_squared:0.0,total_error_count:0}}
 pub fn total_error_squared(&self)->f32{self.total_error_squared}
 pub fn total_error_count(&self)->i32{self.total_error_count}
}
impl PositionUpdater for GaussSeidelUpdater<'_>{
 fn update_position(&mut self,g:usize,p:usize,offset:Vec3){self.geos[g].positions[p]+=offset;}
 fn update_rotation(&mut self,g:usize,p:usize,offset:Quat){
  let r=self.geos[g].rotations[p];self.geos[g].rotations[p]=apply_rotation_offset(r,offset.to_vec4());}
 fn add_residual_error(&mut self,_g:usize,e:f32){self.total_error_squared+=e;self.total_error_count+=1;}
}
pub trait VelocityUpdaterTrait{
 fn update_velocity(&mut self,geo_i:usize,point_i:usize,offset:Vec3);
 fn update_angular_velocity(&mut self,geo_i:usize,point_i:usize,offset:Vec3);
}
pub struct VelocityUpdater<'a>{geos:&'a mut [GeometryRef]}
impl<'a> VelocityUpdater<'a>{pub fn new(geos:&'a mut [GeometryRef])->Self{Self{geos}}}
impl VelocityUpdaterTrait for VelocityUpdater<'_>{
 fn update_velocity(&mut self,g:usize,p:usize,o:Vec3){self.geos[g].velocities[p]+=o;}
 fn update_angular_velocity(&mut self,g:usize,p:usize,o:Vec3){self.geos[g].angular_velocities[p]+=o;}
}

#[derive(Clone,Debug,Default,PartialEq)]
pub struct ConstraintColoring{pub colors:Vec<Vec<usize>>}
pub fn color_greedy(groups:&[Vec<i32>])->ConstraintColoring{
 if groups.is_empty(){return ConstraintColoring::default();}
 let mut assigned=vec![usize::MAX;groups.len()];
 for i in 0..groups.len(){
  let mut used=Vec::new();
  for j in 0..i{if groups[i].iter().any(|p|groups[j].contains(p))&&!used.contains(&assigned[j]){used.push(assigned[j]);}}
  let mut c=0;while used.contains(&c){c+=1;}assigned[i]=c;
 }
 let n=assigned.iter().max().map(|m|m+1).unwrap_or(0);
 let mut colors=vec![Vec::new();n];
 for(i,c)in assigned.into_iter().enumerate(){colors[c].push(i);}
 ConstraintColoring{colors}}
pub fn color_unary(points:&[i32])->ConstraintColoring{color_greedy(&points.iter().map(|p|vec![*p]).collect::<Vec<_>>())}
pub fn color_binary(pairs:&[[i32;2]])->ConstraintColoring{color_greedy(&pairs.iter().map(|p|p.to_vec()).collect::<Vec<_>>())}
pub fn color_all_independent(n:usize)->ConstraintColoring{ConstraintColoring{colors:vec![(0..n).collect()]}}

#[derive(Clone,Copy,Debug,Default)]
pub struct RodStretchAndShearConstraintResult{pub delta_lambda_pos:Vec3,pub delta_lambda_rot:Vec3,
 pub offset0:Vec3,pub offset1:Vec3,pub offset_rot:Quat,pub residual_error_squared:f32}
pub fn evaluate_rod_stretch_and_shear_constraint(p0:Vec3,p1:Vec3,rot:Quat,inv_m0:f32,inv_m1:f32,
 inertia:Vec3,rest_length:f32,compliance_term:f32,lambda_pos_prev:Vec3,lambda_rot_prev:Vec3)
 ->RodStretchAndShearConstraintResult{
 let inv_lumped=safe_rcp(0.5*(inertia.x+inertia.y+inertia.z));
 if inv_m0==0.0&&inv_m1==0.0&&inv_lumped==0.0{return RodStretchAndShearConstraintResult::default();}
 let p_diff=p1-p0;let p_len=p_diff.length();
 let forward_rest=rot.transform_point(Vec3::new(0.0,0.0,rest_length));
 let forward=rot.transform_point(Vec3::new(0.0,0.0,p_len));
 let residual_pos=p_diff-forward_rest;
 let residual_rot=p_diff-forward;
 let err=residual_pos+lambda_pos_prev*compliance_term;
 let weight_sum=inv_m0+inv_m1+4.0*inv_lumped*rest_length*rest_length;
 let weight_sum_rot=inv_m0+inv_m1+4.0*inv_lumped*p_len*p_len;
 let delta_lambda_pos=(-residual_pos-lambda_pos_prev*compliance_term)/(weight_sum+compliance_term);
 let delta_lambda_rot=(-residual_rot-lambda_rot_prev*compliance_term)/(weight_sum_rot+compliance_term);
 let spin=delta_lambda_rot*(-inv_lumped*p_len);
 RodStretchAndShearConstraintResult{delta_lambda_pos,delta_lambda_rot,
  offset0:delta_lambda_pos*(-inv_m0),offset1:delta_lambda_pos*inv_m1,
  offset_rot:Quat::new(0.0,spin.x,spin.y,spin.z)*rot*Quat::new(0.0,0.0,0.0,-1.0),
  residual_error_squared:err.length_squared()}}
pub struct RodStretchAndShearConstraintSet{pub geo_i:usize,pub curves_range:std::ops::Range<i32>,
 pub points_by_curve:Vec<i32>,pub rest_lengths:Vec<f32>,pub compliances:Vec<f32>,pub error_scale:f32,
 pub lambdas_pos:Vec<Vec3>,pub lambdas_rot:Vec<Vec3>}
impl RodStretchAndShearConstraintSet{
 pub const DEBUG_NAME:&'static str="Rod Stretch and Shear";
 pub fn constraints_num(&self)->usize{(self.curves_range.end-self.curves_range.start).max(0) as usize}
 fn points(&self,curve_i:i32)->std::ops::Range<usize>{
  self.points_by_curve[curve_i as usize] as usize..self.points_by_curve[curve_i as usize+1] as usize}
 pub fn reset_force(&mut self,i:usize){
  let curve_i=self.curves_range.start+i as i32;
  for p in self.points(curve_i){self.lambdas_pos[p]=Vec3::ZERO;self.lambdas_rot[p]=Vec3::ZERO;}}
 pub fn reset_forces(&mut self){for i in 0..self.constraints_num(){self.reset_force(i);}}
 pub fn solve_single(&mut self,params:&ConstraintSetParams,updater:&mut GaussSeidelUpdater,i:usize){
  let curve_i=self.curves_range.start+i as i32;
  let points=self.points(curve_i);
  let first=self.points(self.curves_range.start).start;
  if points.end-points.start<2{return;}
  for p0 in points.start..points.end-1{
   let p1=p0+1;
   let compliance=self.compliances[p0-first];
   let r=evaluate_rod_stretch_and_shear_constraint(params.position(self.geo_i,p0),
    params.position(self.geo_i,p1),params.rotation(self.geo_i,p0),
    params.inv_mass(self.geo_i,p0),params.inv_mass(self.geo_i,p1),
    params.moment_of_inertia(self.geo_i,p0),self.rest_lengths[p1],
    compliance*params.compliance_term_factor,self.lambdas_pos[p1],self.lambdas_rot[p1]);
   self.lambdas_pos[p1]+=r.delta_lambda_pos;
   self.lambdas_rot[p1]+=r.delta_lambda_rot;
   updater.update_position(self.geo_i,p0,r.offset0);
   updater.update_position(self.geo_i,p1,r.offset1);
   updater.update_rotation(self.geo_i,p0,r.offset_rot);
   updater.add_residual_error(self.geo_i,r.residual_error_squared*self.error_scale);}}
 pub fn color_constraints(&self)->ConstraintColoring{color_all_independent(self.constraints_num())}}
#[cfg(test)]mod tests{use super::*;
#[test]fn rest_rod_no_error(){
 let r=evaluate_rod_stretch_and_shear_constraint(Vec3::ZERO,Vec3::new(0.0,0.0,1.0),
  Quat::identity(),1.0,1.0,Vec3::splat(2.0),1.0,0.0,Vec3::ZERO,Vec3::ZERO);
 assert!(r.residual_error_squared<1e-12);}}
