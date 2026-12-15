//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_transform.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_transform.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: pxr Xformable replaced by local op model";

pub type Mat4=[[f32;4];4]; pub type Vec3=[f32;3];
pub fn identity()->Mat4{let mut m=[[0.;4];4];for i in 0..4{m[i][i]=1.;}m}
pub fn mul(a:&Mat4,b:&Mat4)->Mat4{let mut o=[[0.;4];4];for i in 0..4{for j in 0..4{for k in 0..4{o[i][j]+=a[i][k]*b[k][j];}}}o}
pub fn from_scale(s:Vec3)->Mat4{let mut m=identity();m[0][0]=s[0];m[1][1]=s[1];m[2][2]=s[2];m}
pub fn is_identity(m:&Mat4,eps:f32)->bool{let id=identity();(0..4).all(|i|(0..4).all(|j|(m[i][j]-id[i][j]).abs()<=eps))}
pub fn invert(m:&Mat4)->Option<Mat4>{ // Gauss-Jordan
 let mut a=*m;let mut inv=identity();
 for col in 0..4{let piv=(col..4).max_by(|&x,&y|a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
  if a[piv][col].abs()<1e-12{return None;} a.swap(col,piv);inv.swap(col,piv);
  let d=a[col][col];for j in 0..4{a[col][j]/=d;inv[col][j]/=d;}
  for row in 0..4{if row!=col{let f=a[row][col];for j in 0..4{a[row][j]-=f*a[col][j];inv[row][j]-=f*inv[col][j];}}}}
 Some(inv)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum XformOpMode{Trs=0,Tos=1,Mat=2}
#[derive(Clone,Debug,PartialEq)]
pub enum XformOp{Translate(Vec3),RotateXyzDeg(Vec3),Orient([f32;4]),Scale(Vec3),Transform(Mat4)}
#[derive(Clone,Debug,Default)]
pub struct HierarchyContext{pub matrix_world:Mat4,pub parent_matrix_inv_world:Mat4,pub has_export_parent:bool,pub is_point_proto:bool,pub is_point_instance:bool,pub has_duplicator:bool,pub has_physics:bool,pub moves_in_time:bool}
impl Default for Mat4Wrap{fn default()->Self{Self(identity())}}
#[derive(Clone,Debug)]pub struct Mat4Wrap(pub Mat4);
pub struct UsdTransformWriter{pub mode:XformOpMode}
#[cfg(test)]mod tests{use super::*;#[test]fn modes(){assert_eq!(XformOpMode::Mat as i32,2);}}
