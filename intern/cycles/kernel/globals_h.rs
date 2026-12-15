//! KernelGlobals include shim: CPU fallback when not on GPU.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/globals.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/globals.h";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";
pub const CPU_COMPAT_HEADER:&str="kernel/device/cpu/compat.h";
pub const CPU_GLOBALS_HEADER:&str="kernel/device/cpu/globals.h";
/// Which definition of KernelGlobals a translation unit sees.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GlobalsSource{PredefinedByDevice,CpuHeaders}
pub fn globals_source(kernel_gpu:bool)->GlobalsSource{
  if kernel_gpu{GlobalsSource::PredefinedByDevice}else{GlobalsSource::CpuHeaders}}
pub fn included_headers(kernel_gpu:bool)->&'static [&'static str]{
  if kernel_gpu{&[]}else{&[CPU_COMPAT_HEADER,CPU_GLOBALS_HEADER]}}
#[cfg(test)]mod tests{use super::*;
#[test]fn shim(){assert_eq!(globals_source(true),GlobalsSource::PredefinedByDevice);
assert_eq!(included_headers(false).len(),2);assert!(included_headers(true).is_empty());}}
