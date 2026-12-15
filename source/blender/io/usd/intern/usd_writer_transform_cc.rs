//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_transform.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_transform.cc";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str = "written-partial: pxr Xformable authoring, axis-conversion matrix and instancing/id-property writes omitted; parent-relative/root/animated logic and op decomposition implemented";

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
#[derive(Clone,Debug)]
pub struct HierarchyContext{pub matrix_world:Mat4,pub parent_matrix_inv_world:Mat4,pub has_export_parent:bool,pub is_point_proto:bool,pub is_point_instance:bool,pub has_duplicator:bool,pub has_physics:bool,pub moves_in_time:bool}
impl Default for HierarchyContext{fn default()->Self{Self{matrix_world:identity(),parent_matrix_inv_world:identity(),has_export_parent:false,is_point_proto:false,is_point_instance:false,has_duplicator:false,has_physics:false,moves_in_time:false}}}
#[derive(Clone,Debug,Default)]
pub struct ExportParams{pub convert_orientation:bool,pub convert_scene_units_meters:bool,pub root_prim_path:String,pub meters_per_unit:f64,pub xform_op_mode:XformOpMode}
impl Default for XformOpMode{fn default()->Self{Self::Trs}}
pub fn should_apply_root_xform(p:&ExportParams,c:&HierarchyContext)->bool{
 if !(p.convert_orientation||!p.convert_scene_units_meters){return false;}
 if !p.root_prim_path.is_empty(){return false;}
 if c.has_export_parent{return false;}
 true}
pub fn check_is_animated(c:&HierarchyContext)->bool{c.has_duplicator||c.has_physics||c.moves_in_time}
pub fn parent_relative_matrix(p:&ExportParams,c:&HierarchyContext,axis_conversion:Option<&Mat4>)->Mat4{
 let mut world=c.matrix_world;
 if should_apply_root_xform(p,c){
  if p.convert_orientation{if let Some(m)=axis_conversion{world=mul(m,&world);}}
  if !p.convert_scene_units_meters&&p.meters_per_unit!=0.0{let s=(1.0/p.meters_per_unit)as f32;world=mul(&from_scale([s,s,s]),&world);}
 }
 mul(&c.parent_matrix_inv_world,&world)}
pub fn decompose(m:&Mat4)->(Vec3,[f32;4],Vec3,Vec3){
 let loc=[m[3][0],m[3][1],m[3][2]];
 let scale=[0,1,2].map(|i|(m[i][0]*m[i][0]+m[i][1]*m[i][1]+m[i][2]*m[i][2]).sqrt());
 let r=[[m[0][0]/scale[0].max(1e-8),m[0][1]/scale[0].max(1e-8),m[0][2]/scale[0].max(1e-8)],[m[1][0]/scale[1].max(1e-8),m[1][1]/scale[1].max(1e-8),m[1][2]/scale[1].max(1e-8)],[m[2][0]/scale[2].max(1e-8),m[2][1]/scale[2].max(1e-8),m[2][2]/scale[2].max(1e-8)]];
 // Euler XYZ (degrees) from basis rows.
 let sy=(-r[0][2]).clamp(-1.,1.);let y=sy.asin();
 let (x,z)=if y.cos().abs()>1e-6{((r[1][2]).atan2(r[2][2]),(r[0][1]).atan2(r[0][0]))}else{((-r[2][1]).atan2(r[1][1]),0.)};
 let euler=[x.to_degrees(),y.to_degrees(),z.to_degrees()];
 let trace=r[0][0]+r[1][1]+r[2][2];
 let q=if trace>0.{let s=(trace+1.).sqrt()*2.;[s/4.,(r[2][1]-r[1][2])/s,(r[0][2]-r[2][0])/s,(r[1][0]-r[0][1])/s]}
 else if r[0][0]>r[1][1]&&r[0][0]>r[2][2]{let s=(1.+r[0][0]-r[1][1]-r[2][2]).sqrt()*2.;[(r[2][1]-r[1][2])/s,s/4.,(r[0][1]+r[1][0])/s,(r[0][2]+r[2][0])/s]}
 else if r[1][1]>r[2][2]{let s=(1.+r[1][1]-r[0][0]-r[2][2]).sqrt()*2.;[(r[0][2]-r[2][0])/s,(r[0][1]+r[1][0])/s,s/4.,(r[1][2]+r[2][1])/s]}
 else{let s=(1.+r[2][2]-r[0][0]-r[1][1]).sqrt()*2.;[(r[1][0]-r[0][1])/s,(r[0][2]+r[2][0])/s,(r[1][2]+r[2][1])/s,s/4.]};
 (loc,q,euler,scale)}
pub fn set_xform_ops(m:&Mat4,mode:XformOpMode)->Vec<XformOp>{
 match mode{XformOpMode::Mat=>vec![XformOp::Transform(*m)],
 XformOpMode::Trs=>{let(l,_,e,s)=decompose(m);vec![XformOp::Translate(l),XformOp::RotateXyzDeg(e),XformOp::Scale(s)]}
 XformOpMode::Tos=>{let(l,q,_,s)=decompose(m);vec![XformOp::Translate(l),XformOp::Orient(q),XformOp::Scale(s)]}}}
/// Returns ops to author, or None when skipped (point proto/instance, or
/// static identity).
pub fn do_write(p:&ExportParams,c:&HierarchyContext,axis_conversion:Option<&Mat4>)->Option<Vec<XformOp>>{
 if c.is_point_proto||c.is_point_instance{return None;}
 let m=parent_relative_matrix(p,c,axis_conversion);
 if check_is_animated(c)||!is_identity(&m,1e-9){Some(set_xform_ops(&m,p.xform_op_mode))}else{None}}
#[cfg(test)]mod tests{use super::*;
#[test]fn static_identity_skipped(){assert!(do_write(&ExportParams::default(),&HierarchyContext::default(),None).is_none());}
#[test]fn animated_identity_written(){let mut c=HierarchyContext::default();c.moves_in_time=true;assert_eq!(do_write(&ExportParams::default(),&c,None).unwrap().len(),3);}
#[test]fn root_rules(){let mut p=ExportParams::default();p.convert_orientation=true;let c=HierarchyContext::default();assert!(should_apply_root_xform(&p,&c));let mut c2=c.clone();c2.has_export_parent=true;assert!(!should_apply_root_xform(&p,&c2));p.root_prim_path="/root".into();assert!(!should_apply_root_xform(&p,&c));}
#[test]fn invert_roundtrip(){let m=mul(&from_scale([2.,3.,4.]),&identity());let inv=invert(&m).unwrap();assert!(is_identity(&mul(&m,&inv),1e-5));}
}
