//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/importer_mesh_utils.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/importer_mesh_utils.cc";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written-partial: constrained-Delaunay face repair replaced by ear clipping; object matrix application modelled as point transform";

pub type Vec3=[f32;3];
pub fn face_normal(positions:&[Vec3],face:&[i32])->Vec3{
 let mut n=[0.;3];
 for i in 0..face.len(){let a=positions[face[i]as usize];let b=positions[face[(i+1)%face.len()]as usize];
  n[0]+=(a[1]-b[1])*(a[2]+b[2]);n[1]+=(a[2]-b[2])*(a[0]+b[0]);n[2]+=(a[0]-b[0])*(a[1]+b[1]);}
 let len=(n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
 if len>0.{[n[0]/len,n[1]/len,n[2]/len]}else{n}}
/// Repair a self-intersecting/invalid face by projecting to its dominant
/// plane and ear-clipping; returns faces as indices into `face_verts`.
/// (Upstream uses constrained Delaunay; ear clipping is the pure stand-in.)
pub fn fixup_invalid_face(positions:&[Vec3],face_verts:&[i32])->Vec<Vec<i32>>{
 if face_verts.len()<3{return Vec::new();}
 let n=face_normal(positions,face_verts);
 let drop=if n[0].abs()>=n[1].abs()&&n[0].abs()>=n[2].abs(){0}else if n[1].abs()>=n[2].abs(){1}else{2};
 let proj:Vec<[f32;2]>=face_verts.iter().map(|&v|{let p=positions[v as usize];
  match drop{0=>[p[1],p[2]],1=>[p[0],p[2]],_=>[p[0],p[1]]}}).collect();
 let signed_area2: f32=(0..proj.len()).map(|i|{let a=proj[i];let b=proj[(i+1)%proj.len()];a[0]*b[1]-b[0]*a[1]}).sum();
 let mut idx:Vec<usize>=(0..face_verts.len()).collect();
 if signed_area2<0.{idx.reverse();}
 let cross=|a:[f32;2],b:[f32;2],c:[f32;2]|(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
 let mut faces=Vec::new();let mut guard=0;
 while idx.len()>3&&guard<10000{guard+=1;let mut clipped=false;
  for i in 0..idx.len(){let prev=idx[(i+idx.len()-1)%idx.len()];let cur=idx[i];let next=idx[(i+1)%idx.len()];
   if cross(proj[prev],proj[cur],proj[next])<=0.{continue;}
   let contains=idx.iter().any(|&j|j!=prev&&j!=cur&&j!=next
     &&cross(proj[prev],proj[cur],proj[j])>=0.&&cross(proj[cur],proj[next],proj[j])>=0.&&cross(proj[next],proj[prev],proj[j])>=0.);
   if contains{continue;}
   faces.push(vec![prev as i32,cur as i32,next as i32]);idx.remove(i);clipped=true;break;}
  if !clipped{break;}}
 if idx.len()==3{faces.push(idx.iter().map(|&i|i as i32).collect());}
 faces}
pub fn axis_vector(axis:i32)->Vec3{match axis{0=>[1.,0.,0.],1=>[0.,1.,0.],2=>[0.,0.,1.],3=>[-1.,0.,0.],4=>[0.,-1.,0.],_=>[0.,0.,-1.]}}
/// Convert an imported point from file axes to Blender (+Y forward, +Z up).
pub fn transform_point(p:Vec3,forward_axis:i32,up_axis:i32,global_scale:f32)->Vec3{
 let f=axis_vector(forward_axis);let u=axis_vector(up_axis);
 let r=[f[1]*u[2]-f[2]*u[1],f[2]*u[0]-f[0]*u[2],f[0]*u[1]-f[1]*u[0]];
 let dot=|a:Vec3|a[0]*p[0]+a[1]*p[1]+a[2]*p[2];
 [dot(r)*global_scale,dot(f)*global_scale,dot(u)*global_scale]}
pub fn get_geometry_name(full_name:&str,separator:char)->String{
 if separator=='\0'{return full_name.to_string();}
 match full_name.rfind(separator){Some(pos)=>full_name[pos+separator.len_utf8()..].to_string(),None=>full_name.to_string()}}

#[cfg(test)]mod tests{use super::*;
#[test]fn fixup_quad(){let pos=vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]];
 let faces=fixup_invalid_face(&pos,&[0,1,2,3]);assert_eq!(faces.len(),2);}
#[test]fn fixup_too_small(){assert!(fixup_invalid_face(&[[0.;3]],&[0,0]).is_empty());}
#[test]fn transform_default(){assert_eq!(transform_point([1.,2.,3.],5,1,1.),[1.,-3.,2.]);}
#[test]fn names(){assert_eq!(get_geometry_name("Cube",'\0'),"Cube");assert_eq!(get_geometry_name("a_Cube",'_'),"Cube");}
}
