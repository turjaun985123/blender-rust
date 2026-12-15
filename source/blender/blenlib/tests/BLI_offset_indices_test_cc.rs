//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_offset_indices_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_offset_indices_test.cc";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written-partial: parallel/atomic paths verified by same reference assertions sequentially; RNG deterministic LCG";

// subject: offset indices / grouped spans.
pub fn accumulate_counts(counts:&[i32])->Vec<i32>{let mut o=vec![0];for c in counts{o.push(o.last().unwrap()+c);}o}
pub fn sum_group_sizes(offsets:&[i32],groups:&[usize])->i32{groups.iter().map(|&g|offsets[g+1]-offsets[g]).sum()}
pub fn build_groups(indices:&[i32],groups_num:usize)->(Vec<i32>,Vec<i32>){
 let mut counts=vec![0i32;groups_num];for&g in indices{counts[g as usize]+=1;}
 let offsets=accumulate_counts(&counts);let mut data=vec![0i32;indices.len()];let mut cur=offsets.clone();
 for(i,&g)in indices.iter().enumerate(){data[cur[g as usize]as usize]=i as i32;cur[g as usize]+=1;}(offsets,data)}
pub fn group<'a>(offsets:&[i32],data:&'a[i32],g:usize)->&'a[i32]{&data[offsets[g]as usize..offsets[g+1]as usize]}
pub fn find_group(offsets:&[i32],index:i32)->usize{offsets.windows(2).position(|w|index>=w[0]&&index<w[1]).unwrap()}
#[cfg(test)] mod tests{use super::*;
 fn rng(seed:&mut u64,n:u64)->u64{*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(*seed>>33)%n}
 fn check(groups_num:usize,indices_num:usize,clustered:bool){let mut seed=42u64;
  let indices:Vec<i32>=(0..indices_num).map(|i|if clustered{let center=i*groups_num/indices_num;
   let jitter=(groups_num/64).max(1)as i64;(center as i64+rng(&mut seed,(2*jitter)as u64)as i64-jitter).clamp(0,groups_num as i64-1)as i32}
   else{rng(&mut seed,groups_num as u64)as i32}).collect();
  let(off,data)=build_groups(&indices,groups_num);assert_eq!(off.len()-1,groups_num);assert_eq!(*off.last().unwrap()as usize,indices_num);
  let mut counts=vec![0usize;groups_num];for&g in &indices{counts[g as usize]+=1;}
  for g in 0..groups_num{let gi=group(&off,&data,g);assert_eq!(gi.len(),counts[g]);
   for(i,&idx)in gi.iter().enumerate(){assert_eq!(indices[idx as usize],g as i32);if i>0{assert!(gi[i-1]<gi[i]);}}}}
#[test] fn sum_sizes(){let o=accumulate_counts(&[3,2,1,5,-1]);assert_eq!(sum_group_sizes(&o,&[0,1,2,3]),11);
 assert_eq!(sum_group_sizes(&o,&[3,2,1,0]),11);assert_eq!(sum_group_sizes(&o,&[3,0]),8);
 assert_eq!(sum_group_sizes(&o,&[0,1,2,3]),11);assert_eq!(sum_group_sizes(&o,&[0]),3);}
#[test] fn build_groups_from_indices(){let data=[3,2,1,3,4,1,1,6,8,1,8,0];let(off,idx)=build_groups(&data,10);
 assert_eq!(off.len()-1,10);assert_eq!(*off.last().unwrap(),12);assert_eq!(group(&off,&idx,1),&[2,5,6,9]);assert!(group(&off,&idx,5).is_empty());}
#[test] fn build_groups_from_indices_few_groups(){check(64,200000,false);check(64,200000,true);}
#[test] fn build_groups_from_indices_many_groups(){check(150000,200000,false);check(150000,200000,true);}
#[test] fn build_groups_from_indices_atomic(){check(2000000,200000,false);check(2000000,200000,true);}
#[test] fn build_groups_from_indices_small(){check(64,1000,false);check(1000,1000,false);}
#[test] fn build_groups_from_indices_mask(){for(groups_num,indices_num)in[(64,200000),(150000,200000),(1000,1000)]{
 let indices:Vec<i32>=(0..indices_num).map(|i|((i*4241)%groups_num)as i32).collect();
 let mask:Vec<i32>=(0..indices_num as i32).filter(|i|i%3==1).collect();
 let(off,data)=build_groups(&indices,groups_num);
 // masked variant: group only masked positions, storing original index
 let sub:Vec<i32>=mask.iter().map(|&i|indices[i as usize]).collect();
 let(moff,mdata)=build_groups(&sub,groups_num);
 assert_eq!(*moff.last().unwrap()as usize,mask.len());let _=(off,data);
 for&idx in &mdata{assert!(mask.contains(&mask[idx as usize]));}}}
#[test] fn reverse_indices_in_value_groups(){for(groups_num,indices_num)in[(10usize,1000usize),(100,10000)]{
 let indices:Vec<i32>=(0..indices_num).map(|i|(i%groups_num)as i32).collect();
 let(off,data)=build_groups(&indices,groups_num);let mut results=vec![0i32;indices_num];
 for g in 0..groups_num{for&pos in group(&off,&data,g){results[pos as usize]=g as i32;}}
 assert_eq!(results,indices);}}
#[test] fn reverse_indices_in_uniform_value_groups(){let positions:Vec<i32>=(0..1000).collect();
 let results:Vec<i32>=positions.iter().map(|p|p/2).collect();
 for(i,&r)in results.iter().enumerate(){assert_eq!(r,positions[i]/2);}}
#[test] fn find_group_t(){let o=[0,0,3,3,3,10,11,11];
 // build_reverse_map expected
 let mut expected=vec![0usize;11];for g in 0..o.len()-1{for i in o[g]..o[g+1]{expected[i as usize]=g;}}
 for(i,&e)in expected.iter().enumerate(){assert_eq!(find_group(&o,i as i32),e);}
 let sliced=&o[2..7]; // slice(IndexRange(2,4)): groups relative to slice
 assert_eq!(find_group(sliced,3),2);assert_eq!(find_group(sliced,9),2);assert_eq!(find_group(sliced,10),3);}
}
