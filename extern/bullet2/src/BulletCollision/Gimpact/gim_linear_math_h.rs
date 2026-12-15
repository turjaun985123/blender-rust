//! GImpact linear-math macros as typed vector/matrix operations
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_linear_math.h";
pub const ORIGINAL_LINES: u32 = 1488;
pub const STATUS: &str = "written-partial: full 2x2/2x3/4x4 macro matrix family and quaternion-transform macro variants not all ported; Vec2/3/4, Mat3/Mat4, quaternion core ported";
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

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:Scalar,pub y:Scalar}
impl Vec2{pub fn new(x:Scalar,y:Scalar)->Self{Self{x,y}} pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y}
 pub fn length(self)->Scalar{self.dot(self).sqrt()} pub fn normalized(self)->Self{let l=self.length();if l>1e-12{Self::new(self.x/l,self.y/l)}else{Self::default()}}
 pub fn perp(self)->Self{Self::new(-self.y,self.x)} pub fn cross(self,o:Self)->Scalar{self.x*o.y-self.y*o.x}}
impl std::ops::Add for Vec2{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}}
impl std::ops::Sub for Vec2{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}}
impl std::ops::Mul<Scalar> for Vec2{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s)}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec4{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Vec4{pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn from_vec3(v:Vec3,w:Scalar)->Self{Self::new(v.x,v.y,v.z,w)}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w}
 pub fn length(self)->Scalar{self.dot(self).sqrt()}
 pub fn plane_distance(self,p:Vec3)->Scalar{self.x*p.x+self.y*p.y+self.z*p.z+self.w}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Mat3{pub rows:[Vec3;3]}
impl Mat3{
 pub fn identity()->Self{Self{rows:[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)]}}
 pub fn zero()->Self{Self{rows:[Vec3::ZERO;3]}}
 pub fn from_columns(c:[Vec3;3])->Self{Self{rows:[Vec3::new(c[0].x,c[1].x,c[2].x),Vec3::new(c[0].y,c[1].y,c[2].y),Vec3::new(c[0].z,c[1].z,c[2].z)]}}
 pub fn column(&self,i:usize)->Vec3{Vec3::new(self.rows[0].axis(i),self.rows[1].axis(i),self.rows[2].axis(i))}
 pub fn transpose(&self)->Self{Self::from_columns(self.rows)}
 pub fn mul_vec(&self,v:Vec3)->Vec3{Vec3::new(self.rows[0].dot(v),self.rows[1].dot(v),self.rows[2].dot(v))}
 pub fn mul_mat(&self,o:&Self)->Self{let c=[o.column(0),o.column(1),o.column(2)];Self{rows:[Vec3::new(self.rows[0].dot(c[0]),self.rows[0].dot(c[1]),self.rows[0].dot(c[2])),Vec3::new(self.rows[1].dot(c[0]),self.rows[1].dot(c[1]),self.rows[1].dot(c[2])),Vec3::new(self.rows[2].dot(c[0]),self.rows[2].dot(c[1]),self.rows[2].dot(c[2]))]}}
 pub fn scale(&self,s:Scalar)->Self{Self{rows:[self.rows[0]*s,self.rows[1]*s,self.rows[2]*s]}}
 pub fn determinant(&self)->Scalar{self.rows[0].dot(self.rows[1].cross(self.rows[2]))}
 pub fn inverse(&self)->Option<Self>{let d=self.determinant();if d.abs()<1e-14{return None;}
   let r0=self.rows[1].cross(self.rows[2]);let r1=self.rows[2].cross(self.rows[0]);let r2=self.rows[0].cross(self.rows[1]);
   Some(Self::from_columns([r0*(1.0/d),r1*(1.0/d),r2*(1.0/d)]).transpose())}
 pub fn rot_x(a:Scalar)->Self{let(c,s)=(a.cos(),a.sin());Self{rows:[Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,c,-s),Vec3::new(0.0,s,c)]}}
 pub fn rot_y(a:Scalar)->Self{let(c,s)=(a.cos(),a.sin());Self{rows:[Vec3::new(c,0.0,s),Vec3::new(0.0,1.0,0.0),Vec3::new(-s,0.0,c)]}}
 pub fn rot_z(a:Scalar)->Self{let(c,s)=(a.cos(),a.sin());Self{rows:[Vec3::new(c,-s,0.0),Vec3::new(s,c,0.0),Vec3::new(0.0,0.0,1.0)]}}
 pub fn from_axis_angle(axis:Vec3,a:Scalar)->Self{let u=axis.normalized();let(c,s)=(a.cos(),a.sin());let t=1.0-c;
  Self{rows:[Vec3::new(t*u.x*u.x+c,t*u.x*u.y-s*u.z,t*u.x*u.z+s*u.y),Vec3::new(t*u.x*u.y+s*u.z,t*u.y*u.y+c,t*u.y*u.z-s*u.x),Vec3::new(t*u.x*u.z-s*u.y,t*u.y*u.z+s*u.x,t*u.z*u.z+c)]}}
 pub fn orthonormalized(&self)->Self{let x=self.rows[0].normalized();let z=x.cross(self.rows[1]).normalized();let y=z.cross(x);Self{rows:[x,y,z]}}
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Mat4{pub m:[[Scalar;4];4]}
impl Mat4{
 pub fn identity()->Self{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}Self{m}}
 pub fn from_transform(t:&Transform)->Self{let mut r=Self::identity();for i in 0..3{r.m[i]=[t.basis[i].x,t.basis[i].y,t.basis[i].z,t.origin.axis(i)];}r}
 pub fn mul_mat(&self,o:&Self)->Self{let mut m=[[0.0;4];4];for i in 0..4{for j in 0..4{m[i][j]=(0..4).map(|k|self.m[i][k]*o.m[k][j]).sum();}}Self{m}}
 pub fn mul_vec4(&self,v:Vec4)->Vec4{let a=[v.x,v.y,v.z,v.w];let r:[Scalar;4]=std::array::from_fn(|i|(0..4).map(|k|self.m[i][k]*a[k]).sum());Vec4::new(r[0],r[1],r[2],r[3])}
 pub fn transform_point(&self,p:Vec3)->Vec3{let v=self.mul_vec4(Vec4::from_vec3(p,1.0));if v.w.abs()>1e-12{Vec3::new(v.x/v.w,v.y/v.w,v.z/v.w)}else{Vec3::new(v.x,v.y,v.z)}}
 pub fn transpose(&self)->Self{Self{m:std::array::from_fn(|i|std::array::from_fn(|j|self.m[j][i]))}}
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Quat{
 pub fn identity()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}
 pub fn from_axis_angle(axis:Vec3,a:Scalar)->Self{let u=axis.normalized();let s=(a*0.5).sin();Self{x:u.x*s,y:u.y*s,z:u.z*s,w:(a*0.5).cos()}}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();if l>1e-12{Self{x:self.x/l,y:self.y/l,z:self.z/l,w:self.w/l}}else{Self::identity()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn mul(self,o:Self)->Self{Self{x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}}
 pub fn rotate(self,v:Vec3)->Vec3{let qv=Vec3::new(self.x,self.y,self.z);v+qv.cross(qv.cross(v)+v*self.w)*2.0}
 pub fn to_mat3(self)->Mat3{let q=self.normalized();Mat3{rows:[Vec3::new(1.0-2.0*(q.y*q.y+q.z*q.z),2.0*(q.x*q.y-q.z*q.w),2.0*(q.x*q.z+q.y*q.w)),Vec3::new(2.0*(q.x*q.y+q.z*q.w),1.0-2.0*(q.x*q.x+q.z*q.z),2.0*(q.y*q.z-q.x*q.w)),Vec3::new(2.0*(q.x*q.z-q.y*q.w),2.0*(q.y*q.z+q.x*q.w),1.0-2.0*(q.x*q.x+q.y*q.y))]}}
 pub fn slerp(self,o:Self,t:Scalar)->Self{let mut dot=self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w;let mut oo=o;if dot<0.0{dot=-dot;oo=Self{x:-o.x,y:-o.y,z:-o.z,w:-o.w};}
  if dot>0.9995{return Self{x:self.x+(oo.x-self.x)*t,y:self.y+(oo.y-self.y)*t,z:self.z+(oo.z-self.z)*t,w:self.w+(oo.w-self.w)*t}.normalized();}
  let th=dot.clamp(-1.0,1.0).acos();let s=th.sin();let a=((1.0-t)*th).sin()/s;let b=(t*th).sin()/s;
  Self{x:self.x*a+oo.x*b,y:self.y*a+oo.y*b,z:self.z*a+oo.z*b,w:self.w*a+oo.w*b}}
}
pub fn vec_blend(a:Vec3,b:Vec3,t:Scalar)->Vec3{a.lerp(b,t)}
pub fn vec_major_axis(v:Vec3)->usize{v.max_axis()}
pub fn vec_minor_axes(v:Vec3)->(usize,usize){match v.max_axis(){0=>(1,2),1=>(0,2),_=>(0,1)}}
pub fn vec_near_equal(a:Vec3,b:Vec3,eps:Scalar)->bool{(a-b).length2()<=eps*eps}
pub fn impact_parameter_sq(dir:Vec3,pos:Vec3)->Scalar{let d=dir.normalized();(pos-d*pos.dot(d)).length2()}
#[cfg(test)] mod tests{use super::*;#[test]fn mat_inverse_roundtrip(){let m=Mat3::rot_z(0.3).mul_mat(&Mat3::rot_x(-0.2));let v=Vec3::new(1.0,2.0,3.0);let back=m.inverse().unwrap().mul_vec(m.mul_vec(v));assert!((back-v).length()<1e-5);}
#[test]fn quat_rotates(){let q=Quat::from_axis_angle(Vec3::new(0.0,0.0,1.0),std::f32::consts::FRAC_PI_2);assert!((q.rotate(Vec3::new(1.0,0.0,0.0))-Vec3::new(0.0,1.0,0.0)).length()<1e-6);}}
