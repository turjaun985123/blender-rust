//! OptiX kernel build description as data plus plan logic.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/device/optix/CMakeLists.txt`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/optix/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written";
pub const INCLUDE_DIRS:&[&str]=&["../../.."];
pub const BASE_SOURCES:&[&str]=&["kernel.cu","kernel_mnee.cu","kernel_shader_raytrace.cu"];
pub const OSL_SOURCES:&[&str]=&["../../osl/services_optix.cu","kernel_osl.cu","kernel_osl_camera.cu","kernel_osl_mnee.cu","kernel_osl_shader_raytrace.cu","kernel_osl_shadow.cu","kernel_osl_shadow_curve.cu","kernel_osl_volume.cu"];
pub const HEADERS:&[&str]=&["bvh.h","compat.h","globals.h"];
pub const ARCH_CANDIDATES:&[&str]=&["compute_50","compute_75"];
pub const INSTALL_SOURCE_DIR:&str="source/kernel/device/optix";
#[derive(Clone,Debug,PartialEq)]
pub struct KernelTarget{pub name:&'static str,pub input:&'static str,pub flags:&'static str}
pub fn version_code(major:u32,minor:u32,patch:u32)->u32{major*10000+minor*100+patch}
pub fn sources(with_osl:bool)->Vec<&'static str>{let mut v:Vec<_>=BASE_SOURCES.to_vec();if with_osl{v.extend_from_slice(OSL_SOURCES);}v}
pub fn pick_arch(available:&[bool])->Option<&'static str>{
  for (i,ok) in available.iter().enumerate(){if *ok{return ARCH_CANDIDATES.get(i).copied();}}None}
pub fn targets(with_osl:bool)->Vec<KernelTarget>{
  let mut v=vec![KernelTarget{name:"kernel_optix",input:"kernel.cu",flags:""},
    KernelTarget{name:"kernel_optix_mnee",input:"kernel_mnee.cu",flags:""},
    KernelTarget{name:"kernel_optix_shader_raytrace",input:"kernel_shader_raytrace.cu",flags:"--keep-device-functions"}];
  if with_osl{for (n,i) in [("kernel_optix_osl","kernel_osl.cu"),("kernel_optix_osl_shader_raytrace","kernel_osl_shader_raytrace.cu"),("kernel_optix_osl_mnee","kernel_osl_mnee.cu"),("kernel_optix_osl_shadow","kernel_osl_shadow.cu"),("kernel_optix_osl_shadow_curve","kernel_osl_shadow_curve.cu"),("kernel_optix_osl_volume","kernel_osl_volume.cu"),("kernel_optix_osl_camera","kernel_osl_camera.cu"),("kernel_optix_osl_services","../../osl/services_optix.cu")]{
    v.push(KernelTarget{name:n,input:i,flags:"--relocatable-device-code=true"});}}
  v}
pub fn ptx_output(build_dir:&str,name:&str)->String{format!("{build_dir}/{name}.ptx")}
pub fn compressed_output(build_dir:&str,name:&str)->String{format!("{}.zst",ptx_output(build_dir,name))}
pub fn nvcc_flags(optix_include:&str,source_root:&str,arch:&str,extra:&str,osl:Option<(u32,u32)>)->Vec<String>{
  let mut v=vec!["--ptx".to_string(),format!("-arch={arch}"),"-I".into(),optix_include.into(),"-I".into(),source_root.into()];
  if !extra.is_empty(){v.push(extra.into());}
  if let Some((o,i))=osl{v.push(format!("-D OSL_LIBRARY_VERSION_CODE={o}"));v.push(format!("-D OIIO_VERSION={i}"));}
  v}
pub fn enabled(with_cuda_binaries:bool,with_optix:bool)->bool{with_cuda_binaries&&with_optix}
#[cfg(test)]mod tests{use super::*;
#[test]fn plan(){assert_eq!(version_code(1,13,5),11305);assert_eq!(sources(false).len(),3);assert_eq!(sources(true).len(),11);
assert_eq!(targets(true).len(),11);assert_eq!(pick_arch(&[false,true]),Some("compute_75"));assert_eq!(pick_arch(&[false,false]),None);
assert!(compressed_output("/b","kernel_optix").ends_with(".ptx.zst"));assert!(enabled(true,true)&&!enabled(true,false));}}
