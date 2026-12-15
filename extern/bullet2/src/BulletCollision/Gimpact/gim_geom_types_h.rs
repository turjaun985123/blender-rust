//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/gim_geom_types.h` (Blender upstream 7d892b4e).
//! License: GIMPACT tri-license LGPL/zlib/BSD (Francisco Leon Najera, 2006). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_geom_types.h";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";
// Scalar/vector/matrix typedefs of gim_geom_types.h.
pub type GReal=f32; pub type GReal2=f64;
pub type GShort=i16; pub type GUShort=u16;
pub type GInt=i32; pub type GUInt=u32;
pub type Vec2s=[GShort;2]; pub type Vec3s=[GShort;3]; pub type Vec4s=[GShort;4];
pub type Vec2us=[GUShort;2]; pub type Vec3us=[GUShort;3]; pub type Vec4us=[GUShort;4];
pub type Vec2i=[GInt;2]; pub type Vec3i=[GInt;3]; pub type Vec4i=[GInt;4];
pub type Vec2ui=[GUInt;2]; pub type Vec3ui=[GUInt;3]; pub type Vec4ui=[GUInt;4];
pub type Vec2f=[GReal;2]; pub type Vec3f=[GReal;3]; pub type Vec4f=[GReal;4];
pub type Vec2d=[GReal2;2]; pub type Vec3d=[GReal2;3]; pub type Vec4d=[GReal2;4];
pub type Mat2f=[[GReal;2];2]; pub type Mat3f=[[GReal;3];3];
pub type Mat4f=[[GReal;4];4]; pub type Quatf=[GReal;4];
pub fn vec3f_dot(a:Vec3f,b:Vec3f)->GReal{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vec3f_cross(a:Vec3f,b:Vec3f)->Vec3f{
 [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vec3f_add(a:Vec3f,b:Vec3f)->Vec3f{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vec3f_sub(a:Vec3f,b:Vec3f)->Vec3f{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vec3f_scale(a:Vec3f,s:GReal)->Vec3f{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vec3f_length(a:Vec3f)->GReal{vec3f_dot(a,a).sqrt()}
pub fn mat3f_mul_vec(m:Mat3f,v:Vec3f)->Vec3f{
 [vec3f_dot(m[0],v),vec3f_dot(m[1],v),vec3f_dot(m[2],v)]}
pub fn mat3f_identity()->Mat3f{[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}
/// aabb3f.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb3f{pub min:Vec3f,pub max:Vec3f}
impl Aabb3f{pub fn overlaps(self,o:Self)->bool{
  self.min[0]<=o.max[0]&&o.min[0]<=self.max[0]
  &&self.min[1]<=o.max[1]&&o.min[1]<=self.max[1]
  &&self.min[2]<=o.max[2]&&o.min[2]<=self.max[2]}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn types(){assert_eq!(vec3f_dot([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0);
  assert_eq!(mat3f_mul_vec(mat3f_identity(),[1.0,2.0,3.0]),[1.0,2.0,3.0]);}}
