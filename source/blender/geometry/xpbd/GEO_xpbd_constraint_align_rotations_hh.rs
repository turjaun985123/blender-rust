//! Rust conversion of upstream Blender file `source/blender/geometry/xpbd/GEO_xpbd_constraint_align_rotations.hh` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/xpbd/GEO_xpbd_constraint_align_rotations.hh";
pub const ORIGINAL_LINES: u32 = 62;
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

#[derive(Clone,Copy,Debug,Default)]
pub struct AlignRotationsConstraintResult{pub delta_lambda:Vec4,pub offset0:Quat,pub offset1:Quat,pub residual_error_squared:f32}
pub fn evaluate_align_rotations_constraint(r0:Quat,r1:Quat,inertia0:Vec3,inertia1:Vec3,
 rest_rotation:Quat,compliance_term:f32,lambda_prev:Vec4)->AlignRotationsConstraintResult{
 let inv0=safe_rcp(0.5*(inertia0.x+inertia0.y+inertia0.z));
 let inv1=safe_rcp(0.5*(inertia1.x+inertia1.y+inertia1.z));
 if inv0==0.0&&inv1==0.0{return AlignRotationsConstraintResult::default();}
 let rest=rest_rotation.to_vec4();
 let rot_diff=(r0.invert_normalized()*r1).to_vec4();
 let residual=if (rot_diff-rest).length_squared()<(rot_diff+rest).length_squared(){rot_diff-rest}else{rot_diff+rest};
 let error_squared=(residual+lambda_prev*compliance_term).length_squared();
 let delta_lambda=(-residual-lambda_prev*compliance_term)/(inv0+inv1+compliance_term);
 AlignRotationsConstraintResult{delta_lambda,
  offset0:r1*Quat::from_vec4(delta_lambda*inv0).conjugate(),
  offset1:r0*Quat::from_vec4(delta_lambda*inv1),residual_error_squared:error_squared}}

#[cfg(test)]mod tests{use super::*;
#[test]fn pinned(){let r=evaluate_align_rotations_constraint(Quat::identity(),Quat::identity(),
 Vec3::splat(f32::INFINITY),Vec3::splat(f32::INFINITY),Quat::identity(),0.0,Vec4::ZERO);
 assert_eq!(r.delta_lambda,Vec4::ZERO);}
#[test]fn aligned(){let r=evaluate_align_rotations_constraint(Quat::identity(),Quat::identity(),
 Vec3::splat(2.0),Vec3::splat(2.0),Quat::identity(),0.0,Vec4::ZERO);
 assert!(r.residual_error_squared<1e-12);}}
