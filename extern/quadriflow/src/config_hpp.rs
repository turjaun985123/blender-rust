//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/config.hpp";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

pub const GRAIN_SIZE:i32=1024;
pub const WITH_SCALE:bool=false; pub const WITH_CUDA:bool=false;
#[cfg(feature="log_output")] #[macro_export] macro_rules! lprintf{($($t:tt)*)=>{print!($($t)*)}}
#[cfg(not(feature="log_output"))] #[macro_export] macro_rules! lprintf{($($t:tt)*)=>{()}}
pub fn get_current_time64()->u64{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d|d.as_millis() as u64).unwrap_or(0)}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(GRAIN_SIZE,1024);assert!(get_current_time64()>0);}}
