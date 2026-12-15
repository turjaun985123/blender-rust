//! Port of upstream Blender file `source/blender/blenlib/tests/performance/BLI_group_indices.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/performance/BLI_group_indices.cc";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: performance tables as ignored tests at reduced sizes with correctness assertions";

// subject: count_indices / build_groups_from_indices (performance tables upstream).
pub const GROUP_COUNTS:&[i64]=&[8,64,512,4096,32768,262144,1048576,4194304];
pub const INDEX_COUNTS:&[i64]=&[100000,1000000,10000000];
pub fn make_random_indices(groups:i64,n:i64,seed:&mut u64)->Vec<i32>{
 (0..n).map(|_|{*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
  ((*seed>>33)%groups as u64)as i32}).collect()}
pub fn make_clustered_indices(groups:i64,n:i64,seed:&mut u64)->Vec<i32>{
 let jitter=((groups as f64).sqrt()as i64).max(1);
 (0..n).map(|i|{let center=i*groups/n;*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
  let v=center+((*seed>>33)%(2*jitter)as u64)as i64-jitter;v.clamp(0,groups-1)as i32}).collect()}
pub fn count_indices(indices:&[i32],counts:&mut[i32]){for c in counts.iter_mut(){*c=0;}
 for&i in indices{counts[i as usize]+=1;}}
pub fn build_groups(indices:&[i32],groups:usize)->(Vec<i32>,Vec<i32>){
 let mut counts=vec![0i32;groups];count_indices(indices,&mut counts);
 let mut offsets=vec![0i32;groups+1];for i in 0..groups{offsets[i+1]=offsets[i]+counts[i];}
 let mut data=vec![0i32;indices.len()];let mut cur=offsets.clone();
 for(i,&g)in indices.iter().enumerate(){data[cur[g as usize]as usize]=i as i32;cur[g as usize]+=1;}
 (offsets,data)}
#[cfg(test)] mod tests{use super::*;
#[test] #[ignore] fn count_indices_perf(){let mut seed=1u64;
 for&groups in GROUP_COUNTS{for&n in INDEX_COUNTS{
  for indices in[make_random_indices(groups,n,&mut seed),make_clustered_indices(groups,n,&mut seed)]{
   let mut counts=vec![0i32;groups as usize];count_indices(&indices,&mut counts);
   assert_eq!(counts.iter().sum::<i32>()as i64,n);}}}}
#[test] #[ignore] fn build_groups_from_indices_perf(){let mut seed=2u64;
 for&groups in GROUP_COUNTS{for&n in INDEX_COUNTS{
  let indices=make_clustered_indices(groups,n,&mut seed);
  let(offsets,data)=build_groups(&indices,groups as usize);
  assert_eq!(*offsets.last().unwrap()as i64,n);assert_eq!(data.len()as i64,n);}}}
#[test] fn count_and_build_small(){let mut seed=3u64;
 let indices=make_random_indices(64,100000,&mut seed);
 let mut counts=vec![0i32;64];count_indices(&indices,&mut counts);
 assert_eq!(counts.iter().sum::<i32>(),100000);
 let(offsets,_)=build_groups(&indices,64);assert_eq!(*offsets.last().unwrap(),100000);}
}
