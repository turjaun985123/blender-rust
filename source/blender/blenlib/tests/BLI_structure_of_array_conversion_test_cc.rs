//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_structure_of_array_conversion_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_structure_of_array_conversion_test.cc";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written";

// subject: AoS<->SoA transpose for 3/4-component 4-byte values.
pub fn aos_to_soa<const N:usize>(v:&[[i32;N]])->Vec<Vec<i32>>{
 let mut c=vec![vec![0;v.len()];N];for(i,x)in v.iter().enumerate(){for k in 0..N{c[k][i]=x[k];}}c}
pub fn soa_to_aos<const N:usize>(c:&[Vec<i32>])->Vec<[i32;N]>{
 let n=c.first().map_or(0,|v|v.len());(0..n).map(|i|std::array::from_fn(|k|c[k][i])).collect()}
#[cfg(test)] mod tests{use super::*;
fn data<const N:usize>(n:usize)->Vec<[i32;N]>{(0..n).map(|i|std::array::from_fn(|k|(i*N+k)as i32)).collect()}
#[test] fn aos_to_soa_3x4byte(){let v=data::<3>(100);let c=aos_to_soa(&v);
 for i in 0..100{for k in 0..3{assert_eq!(c[k][i],v[i][k]);}}}
#[test] fn soa_to_aos_3x4byte(){let v=data::<3>(100);assert_eq!(soa_to_aos::<3>(&aos_to_soa(&v)),v);}
#[test] fn aos_to_soa_4x4byte(){let v=data::<4>(100);let c=aos_to_soa(&v);
 for i in 0..100{for k in 0..4{assert_eq!(c[k][i],v[i][k]);}}}
#[test] fn soa_to_aos_4x4byte(){let v=data::<4>(100);assert_eq!(soa_to_aos::<4>(&aos_to_soa(&v)),v);}
#[test] fn roundtrip_3x4byte_int(){let v=data::<3>(1000);assert_eq!(soa_to_aos::<3>(&aos_to_soa(&v)),v);}
#[test] fn roundtrip_4x4byte_int(){let v=data::<4>(1000);assert_eq!(soa_to_aos::<4>(&aos_to_soa(&v)),v);}
}
