//! Rust equivalent of upstream `intern/cycles/util/math.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math.h";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Umbrella header: the modules it re-exports, in upstream order.
pub const INCLUDED_MODULES:&[&str]=&[
 "types","math_base","math_int2","math_int3","math_int4","math_int8",
 "math_float2","math_float4","math_float8","math_float3","math_dual",
 "rect","math_quaternion","math_float3x3","math_spherical_harmonics"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn module_list(){assert_eq!(INCLUDED_MODULES.len(),15);
  assert_eq!(INCLUDED_MODULES[1],"math_base");}}
