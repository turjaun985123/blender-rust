//! Image-texture include shim: CPU fallback when not on GPU.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/image.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/image.h";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";
pub const CPU_COMPAT_HEADER:&str="kernel/device/cpu/compat.h";
pub const CPU_GLOBALS_HEADER:&str="kernel/device/cpu/globals.h";
pub const UTIL_IMAGE_HEADER:&str="kernel/util/image.h";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImageSource{PredefinedByDevice,CpuHeaders}
pub fn image_source(kernel_gpu:bool)->ImageSource{
  if kernel_gpu{ImageSource::PredefinedByDevice}else{ImageSource::CpuHeaders}}
pub fn included_headers(kernel_gpu:bool)->&'static [&'static str]{
  if kernel_gpu{&[]}else{&[CPU_COMPAT_HEADER,CPU_GLOBALS_HEADER,UTIL_IMAGE_HEADER]}}
#[cfg(test)]mod tests{use super::*;
#[test]fn shim(){assert_eq!(image_source(false),ImageSource::CpuHeaders);
assert_eq!(included_headers(false)[2],UTIL_IMAGE_HEADER);}}
