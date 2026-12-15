//! Build description of the OSL kernel library as data.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/osl/CMakeLists.txt`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Spectrum=[f32;3];
pub const PI:f32=std::f32::consts::PI; pub const TAU:f32=std::f32::consts::TAU;
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn mul(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn neg(a:Vec3)->Vec3{scale(a,-1.0)}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn len2(a:Vec3)->f32{dot(a,a)} pub fn length(a:Vec3)->f32{len2(a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{a}}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn saturate(x:f32)->f32{clampf(x,0.0,1.0)}
pub fn smoothstep(x:f32)->f32{let t=saturate(x);t*t*(3.0-2.0*t)}
pub fn orthonormals(n:Vec3)->(Vec3,Vec3){let a=if n[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};let t=normalize(cross(a,n));(t,cross(n,t))}
pub fn to_global(local:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{add(add(scale(x,local[0]),scale(y,local[1])),scale(z,local[2]))}
pub fn sample_uniform_disk(r:Vec2)->Vec2{let rad=r[0].max(0.0).sqrt();let phi=TAU*r[1];[rad*phi.cos(),rad*phi.sin()]}
pub fn sample_cos_hemisphere(n:Vec3,r:Vec2)->(Vec3,f32){let d=sample_uniform_disk(r);let z=(1.0-d[0]*d[0]-d[1]*d[1]).max(0.0).sqrt();let(t,b)=orthonormals(n);(to_global([d[0],d[1],z],t,b,n),z/PI)}
pub fn sample_uniform_sphere(r:Vec2)->Vec3{let z=1.0-2.0*r[0];let phi=TAU*r[1];let s=(1.0-z*z).max(0.0).sqrt();[s*phi.cos(),s*phi.sin(),z]}
pub fn sample_uniform_cone(axis:Vec3,one_minus_cos:f32,r:Vec2)->(Vec3,f32,f32){
 let cos_t=1.0-r[0]*one_minus_cos;let sin_t=(1.0-cos_t*cos_t).max(0.0).sqrt();let phi=TAU*r[1];
 let(t,b)=orthonormals(axis);let d=to_global([sin_t*phi.cos(),sin_t*phi.sin(),cos_t],t,b,axis);
 let pdf=if one_minus_cos>0.0{1.0/(TAU*one_minus_cos)}else{0.0};(d,cos_t,pdf)}
pub fn sin_sqr_to_one_minus_cos(s:f32)->f32{1.0-(1.0-s.clamp(0.0,1.0)).sqrt()}
pub fn pdf_cos_hemisphere(n:Vec3,d:Vec3)->f32{dot(n,d).max(0.0)/PI}
pub fn mis_weight(pdf_a:f32,pdf_b:f32)->f32{let a=pdf_a*pdf_a;let b=pdf_b*pdf_b;if a+b>0.0{a/(a+b)}else{0.0}}

pub const INCLUDE_DIRS:&[&str]=&["../.."];
pub const SYSTEM_INCLUDE_DIRS:&[&str]=&[];
pub const SOURCES:&[&str]=&["closures.cpp","globals.cpp","services.cpp"];
pub const HEADER_SOURCES:&[&str]=&["closures_setup.h","closures_template.h",
    "compat.h","globals.h","osl.h","services.h","services_shared.h","types.h"];
pub const PUBLIC_LIBRARIES:&[&str]=&["cycles_scene","bf::dependencies::optional::osl"];
pub const PRIVATE_LIBRARIES:&[&str]=&["bf::dependencies::openimageio",
    "bf::dependencies::optional::pugixml"];
pub const LIBRARY_NAME:&str="cycles_kernel_osl";
#[derive(Clone,Debug,PartialEq)]
pub struct LibrarySpec{pub name:&'static str,pub sources:Vec<&'static str>,
    pub headers:Vec<&'static str>,pub public_libs:Vec<&'static str>,
    pub private_libs:Vec<&'static str>,pub include_dirs:Vec<&'static str>}
pub fn library_spec()->LibrarySpec{LibrarySpec{name:LIBRARY_NAME,
    sources:SOURCES.to_vec(),headers:HEADER_SOURCES.to_vec(),
    public_libs:PUBLIC_LIBRARIES.to_vec(),
    private_libs:PRIVATE_LIBRARIES.to_vec(),
    include_dirs:INCLUDE_DIRS.to_vec()}}
pub fn all_files()->Vec<&'static str>{
    let mut v=SOURCES.to_vec();v.extend(HEADER_SOURCES);v}
pub fn is_header(name:&str)->bool{HEADER_SOURCES.contains(&name)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn spec(){let s=library_spec();
   assert_eq!(s.name,"cycles_kernel_osl");
   assert_eq!(s.sources.len(),3);assert_eq!(s.headers.len(),8);
   assert!(is_header("osl.h")&&!is_header("closures.cpp"));}
 #[test]fn libs(){assert!(PUBLIC_LIBRARIES.contains(&"cycles_scene"));
   assert_eq!(all_files().len(),11);}}
