//! Rust conversion of upstream Blender file `source/blender/geometry/xpbd/GEO_xpbd_constraint_set_params.hh` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/xpbd/GEO_xpbd_constraint_set_params.hh";
pub const ORIGINAL_LINES: u32 = 166;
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

#[cfg(test)]mod tests{use super::*;#[test]fn factors(){let p=ConstraintSetParams::new(vec![],0.5);
assert!((p.compliance_term_factor-4.0).abs()<1e-6);assert!((p.dynamic_friction_factor-2.0).abs()<1e-6);}
#[test]fn zero_dt(){let p=ConstraintSetParams::new(vec![],0.0);assert_eq!(p.compliance_term_factor,0.0);}}
