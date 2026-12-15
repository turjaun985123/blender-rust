//! Rust conversion of upstream Blender file `source/blender/geometry/xpbd/GEO_xpbd_constraint_collision_edge.hh` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/xpbd/GEO_xpbd_constraint_collision_edge.hh";
pub const ORIGINAL_LINES: u32 = 191;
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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PlaneIntersection{pub position:Vec3,pub segment_lambda:f32}
pub fn intersect_plane(pos0:Vec3,pos1:Vec3,origin:Vec3,edge:Vec3,normal:Vec3)->Option<PlaneIntersection>{
 debug_assert!(edge.is_unit()&&normal.is_unit());
 let tangent=edge.cross(normal);
 let len=tangent.dot(pos0-pos1);
 if len.abs()<1e-9{return None;}
 let lambda=tangent.dot(pos0-origin)/len;
 if !(0.0..=1.0).contains(&lambda){return None;}
 Some(PlaneIntersection{position:Vec3::interpolate(pos0,pos1,lambda),segment_lambda:lambda})}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SegmentClosestToRay{pub segment_lambda:f32,pub ray_lambda:f32}
pub fn closest_on_segment_to_ray(pos0:Vec3,pos1:Vec3,ray_pos:Vec3,ray_dir:Vec3,clamp:bool)->SegmentClosestToRay{
 debug_assert!(ray_dir.is_unit());
 let segment=pos1-pos0;let dist0=pos0-ray_pos;
 let a=segment.dot(dist0);let b=ray_dir.dot(dist0);let c=segment.dot(ray_dir);
 let len_sq=segment.length_squared();
 if len_sq<=1e-9{return SegmentClosestToRay{segment_lambda:0.0,ray_lambda:b};}
 let mut segment_lambda=safe_divide(c*b-a,len_sq-c*c);
 if clamp{segment_lambda=segment_lambda.clamp(0.0,1.0);}
 SegmentClosestToRay{segment_lambda,ray_lambda:c*segment_lambda+b}}

/// Positional edge contact for a two-point segment against a collider edge.
pub struct CollisionEdgeConstraintSet{
 pub geo_i:usize,pub point_pairs:Vec<[i32;2]>,pub point_radii:Vec<[f32;2]>,
 pub contact_points_on_edge:Vec<Vec3>,pub contact_points_motion:Vec<Vec3>,
 pub edge_directions:Vec<Vec3>,pub edge_normals:Vec<Vec3>,pub edge_margins:Vec<f32>,
 pub compliance_terms:Vec<f32>,pub static_frictions:Vec<f32>,pub dynamic_frictions:Vec<f32>,
 pub error_scales:Vec<f32>,pub active_states:Vec<bool>,pub point_mix_factors:Vec<f32>,
 pub lambdas_normal:Vec<f32>}
impl CollisionEdgeConstraintSet{
 pub const DEBUG_NAME:&'static str="Collision Plane";
 pub fn constraints_num(&self)->usize{self.point_pairs.len()}
 pub fn reset_force(&mut self,i:usize){self.active_states[i]=false;self.lambdas_normal[i]=0.0;}
 pub fn reset_forces(&mut self){for i in 0..self.constraints_num(){self.reset_force(i);}}
 pub fn solve_single(&mut self,params:&ConstraintSetParams,updater:&mut GaussSeidelUpdater,i:usize){
  let [p0,p1]=[self.point_pairs[i][0] as usize,self.point_pairs[i][1] as usize];
  let pos0=params.position(self.geo_i,p0);let pos1=params.position(self.geo_i,p1);
  let edge_pos=self.contact_points_on_edge[i];
  let edge_dir=self.edge_directions[i];let edge_nor=self.edge_normals[i];
  let compliance=self.compliance_terms[i];
  let inv_m0=params.inv_mass(self.geo_i,p0);let inv_m1=params.inv_mass(self.geo_i,p1);
  debug_assert!(edge_dir.is_unit()&&edge_nor.is_unit());
  if inv_m0<=0.0&&inv_m1<=0.0{self.active_states[i]=false;return;}
  let closest=closest_on_segment_to_ray(pos0,pos1,edge_pos,edge_dir,true);
  let segment_factor=closest.segment_lambda;
  self.point_mix_factors[i]=segment_factor;
  let weight0=(1.0-segment_factor)*inv_m0;
  let weight1=segment_factor*inv_m1;
  if weight0<=0.0&&weight1<=0.0{self.active_states[i]=false;return;}
  let closest_on_segment=Vec3::interpolate(pos0,pos1,segment_factor);
  let closest_on_ray=edge_pos+edge_dir*closest.ray_lambda;
  let mut seg_nor=closest_on_ray-closest_on_segment;
  if let Some(hit)=intersect_plane(pos0,pos1,edge_pos,edge_dir,edge_nor){
   if (hit.position-edge_pos).dot(edge_nor)<0.0{
    seg_nor=edge_dir*(2.0*edge_dir.dot(seg_nor))-seg_nor;}}
  let (seg_nor,_seg_dist)=seg_nor.normalize_and_get_length();
  let radius=self.point_radii[i][0]*(1.0-segment_factor)+self.point_radii[i][1]*segment_factor;
  let distance=(closest_on_segment+seg_nor*radius)-(closest_on_ray+edge_nor*self.edge_margins[i]);
  let residual=-distance.dot(seg_nor);
  if residual>=0.0{self.active_states[i]=false;return;}
  let gradient=-seg_nor;
  let denom=weight0+weight1+compliance;
  let err=residual+compliance*self.lambdas_normal[i];
  let delta=-residual/denom;
  let mut offset0=gradient*(delta*weight0);
  let mut offset1=gradient*(delta*weight1);
  self.lambdas_normal[i]+=delta;
  let velocity=Vec3::interpolate(pos0-params.prev_position(self.geo_i,p0),
   pos1-params.prev_position(self.geo_i,p1),segment_factor)-self.contact_points_motion[i];
  let velocity_tangent=velocity-gradient*velocity.dot(gradient);
  let lambda_tangent_sq=(velocity_tangent/denom).length_squared();
  let mu_lambda=self.static_frictions[i]*self.lambdas_normal[i];
  if lambda_tangent_sq<mu_lambda*mu_lambda{
   offset0-=velocity_tangent*(weight0/denom);
   offset1-=velocity_tangent*(weight1/denom);}
  self.active_states[i]=true;
  updater.update_position(self.geo_i,p0,offset0);
  updater.update_position(self.geo_i,p1,offset1);
  updater.add_residual_error(self.geo_i,err*err*self.error_scales[i]);}
 pub fn color_constraints(&self)->ConstraintColoring{color_binary(&self.point_pairs)}}
#[cfg(test)]mod tests{use super::*;
#[test]fn separated_is_inactive(){
 let geo=GeometryRef{positions:vec![Vec3::new(0.0,1.0,0.0),Vec3::new(1.0,1.0,0.0)],
  prev_positions:vec![Vec3::new(0.0,1.0,0.0),Vec3::new(1.0,1.0,0.0)],inv_masses:vec![1.0,1.0],..Default::default()};
 let params=ConstraintSetParams::new(vec![geo.clone()],0.1);let mut geos=vec![geo];
 let mut set=CollisionEdgeConstraintSet{geo_i:0,point_pairs:vec![[0,1]],point_radii:vec![[0.0,0.0]],
  contact_points_on_edge:vec![Vec3::ZERO],contact_points_motion:vec![Vec3::ZERO],
  edge_directions:vec![Vec3::new(1.0,0.0,0.0)],edge_normals:vec![Vec3::new(0.0,1.0,0.0)],
  edge_margins:vec![0.0],compliance_terms:vec![0.0],static_frictions:vec![0.0],
  dynamic_frictions:vec![0.0],error_scales:vec![1.0],active_states:vec![true],
  point_mix_factors:vec![0.0],lambdas_normal:vec![0.0]};
 let mut u=GaussSeidelUpdater::new(&mut geos);set.solve_single(&params,&mut u,0);
 assert!(!set.active_states[0]);}}
