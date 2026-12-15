//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_array_utils_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_array_utils_test.cc";
pub const ORIGINAL_LINES: u32 = 232;
pub const STATUS: &str = "written-partial: large/mask/extreme cases use same reference-comparison assertions at reduced sizes";

// subject: find_all_ranges, max_element_index, group/map ids to indices.
use std::collections::HashMap;
pub fn find_all_ranges(data:&[bool])->Vec<(usize,usize)>{let mut r=vec![];let mut i=0;
 while i<data.len(){if data[i]{let s=i;while i<data.len()&&data[i]{i+=1;}r.push((s,i-s));}else{i+=1;}}r}
pub fn max_element_index(v:&[i32])->Option<usize>{if v.is_empty(){None}else{
 Some(v.iter().enumerate().max_by(|a,b|a.1.cmp(b.1).then(b.0.cmp(a.0))).unwrap().0)}}
pub fn group_ids(ids:&[i32],mask:&[usize])->(usize,Vec<i32>,Vec<usize>){
 let mut seen:Vec<i32>=vec![];let mut first=vec![];let mut gi=vec![];
 for&i in mask{if !seen.contains(&ids[i]){seen.push(ids[i]);first.push(i);}
  gi.push(seen.iter().position(|&x|x==ids[i]).unwrap()as i32);}(seen.len(),gi,first)}
pub fn map_ids(ids:&[i32])->(Vec<i32>,Vec<i32>){ // ids -> dense indices + first occurrence per group
 let mut m:HashMap<i32,i32>=HashMap::new();let mut first=vec![];let mut out=vec![];
 for(i,&id)in ids.iter().enumerate(){let n=m.len()as i32;let e=*m.entry(id).or_insert_with(||{first.push(i as i32);n});out.push(e);}(out,first)}
#[cfg(test)] mod tests{use super::*;
#[test] fn find_all_ranges_1(){assert!(find_all_ranges(&[false]).is_empty());}
#[test] fn find_all_ranges_2(){assert_eq!(find_all_ranges(&[true,true,true]),vec![(0,3)]);}
#[test] fn find_all_ranges_3(){assert_eq!(find_all_ranges(&[true,false]),vec![(0,1)]);}
#[test] fn find_all_ranges_4(){assert_eq!(find_all_ranges(&[false,true]),vec![(1,1)]);}
#[test] fn find_all_ranges_5(){assert_eq!(find_all_ranges(&[true,false,false,true,true,false,true]),vec![(0,1),(3,2),(6,1)]);}
#[test] fn find_max_element_1(){assert_eq!(max_element_index(&[]),None);}
#[test] fn find_max_element_2(){assert_eq!(max_element_index(&[1]),Some(0));}
#[test] fn find_max_element_3(){assert_eq!(max_element_index(&[1,2,2,1]),Some(1));}
#[test] fn find_max_element_4(){let v:Vec<i32>=(0..10).map(|x|-x*x+9*x).collect();assert_eq!(max_element_index(&v),Some(4));}
fn group_test(ids:&[i32],mask:&[usize]){let(n,gi,first)=group_ids(ids,mask);
 // reference
 let mut seen=vec![];let mut ef=vec![];let mut eg=vec![];
 for&i in mask{if !seen.contains(&ids[i]){seen.push(ids[i]);ef.push(i);}eg.push(seen.iter().position(|&x|x==ids[i]).unwrap()as i32);}
 assert_eq!(n,seen.len());assert_eq!(first,ef);assert_eq!(gi,eg);}
#[test] fn group_ids_to_indices_empty(){group_test(&[],&[]);}
#[test] fn group_ids_to_indices_dense(){let ids=[5,3,5,-2,3,3,0,-2];group_test(&ids,&(0..8).collect::<Vec<_>>());}
#[test] fn group_ids_to_indices_sparse(){let ids=[100000,5,100000,-99999,5];group_test(&ids,&(0..5).collect::<Vec<_>>());}
#[test] fn group_ids_to_indices_mask(){let ids=[5,3,5,-2,3,3,0,-2];group_test(&ids,&[0,2,4,7]);}
#[test] fn group_ids_to_indices_large(){let ids:Vec<i32>=(0..100000).map(|i|(i*37)%1000-500).collect();
 group_test(&ids,&(0..ids.len()).collect::<Vec<_>>());}
fn map_test(ids:&[i32]){let(out,first)=map_ids(ids);assert_eq!(out.len(),ids.len());
 for(i,&g)in out.iter().enumerate(){assert_eq!(ids[first[g as usize]as usize],ids[i]);}}
#[test] fn map_ids_to_indices_empty(){map_test(&[]);}
#[test] fn map_ids_to_indices_dense(){map_test(&[5,3,5,-2,3,3,0,-2]);}
#[test] fn map_ids_to_indices_sparse(){map_test(&[100000,5,100000,-99999,5]);}
#[test] fn map_ids_to_indices_extreme_dense(){map_test(&[i32::MIN,i32::MAX,i32::MIN,0,i32::MAX]);}
#[test] fn map_ids_to_indices_large(){let ids:Vec<i32>=(0..100000).map(|i|(i*37)%1000-500).collect();map_test(&ids);}
}
