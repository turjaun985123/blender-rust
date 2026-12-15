//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/cmake/version.cmake` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/cmake/version.cmake";
pub const ORIGINAL_LINES: u32 = 1;
pub const STATUS: &str = "written";

pub const LEMON_VERSION:&str="1.3.1";
pub fn version_parts()->(u32,u32,u32){
 let mut it=LEMON_VERSION.split('.').map(|s|s.parse().unwrap_or(0));
 (it.next().unwrap_or(0),it.next().unwrap_or(0),it.next().unwrap_or(0))}
pub fn cache_entry()->String{
 format!("SET(LEMON_VERSION \"{LEMON_VERSION}\" CACHE STRING \"LEMON version string.\")")}
#[cfg(test)] mod tests{use super::*;
 #[test] fn version(){assert_eq!(version_parts(),(1,3,1));
  assert!(cache_entry().contains("1.3.1"));}
}
