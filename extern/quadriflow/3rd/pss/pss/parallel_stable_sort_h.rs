//! Parallel stable sort (pss): merge-sort with sort/merge cut-offs, stable for equal keys.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/pss/pss/parallel_stable_sort.h` (commit 7d892b4e).
//! Third-party licence: BSD 3-clause (Intel Corporation, 2014).
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/pss/pss/parallel_stable_sort.h";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: Intel TBB task scheduling (merge_task/stable_sort_task spawn/recycle) omitted; stable merge sort with the same 500/2000 cut-offs and binary-search merge split ported sequentially";
pub const MERGE_CUT_OFF:usize=2000;
pub const SORT_CUT_OFF:usize=500;
/// Stable merge of two sorted runs into `out` (serial_move_merge).
pub fn serial_move_merge<T:Clone,F:Fn(&T,&T)->bool>(
 xs:&[T],ys:&[T],out:&mut [T],comp:&F){
 let (mut i,mut j,mut k)=(0,0,0);
 while i<xs.len()&&j<ys.len(){
  if comp(&ys[j],&xs[i]){out[k]=ys[j].clone();j+=1;}
  else{out[k]=xs[i].clone();i+=1;}
  k+=1;}
 while i<xs.len(){out[k]=xs[i].clone();i+=1;k+=1;}
 while j<ys.len(){out[k]=ys[j].clone();j+=1;k+=1;}}
fn lower_bound<T,F:Fn(&T,&T)->bool>(xs:&[T],value:&T,comp:&F)->usize{
 let (mut lo,mut hi)=(0,xs.len());
 while lo<hi{let mid=(lo+hi)/2;
  if comp(&xs[mid],value){lo=mid+1;}else{hi=mid;}}
 lo}
fn upper_bound<T,F:Fn(&T,&T)->bool>(xs:&[T],value:&T,comp:&F)->usize{
 let (mut lo,mut hi)=(0,xs.len());
 while lo<hi{let mid=(lo+hi)/2;
  if comp(value,&xs[mid]){hi=mid;}else{lo=mid+1;}}
 lo}
/// Merge with the original split rule: halve the longer run, binary-search
/// the other (upper_bound when splitting ys, lower_bound when splitting xs),
/// recursing until MERGE_CUT_OFF. Sequential here; the TBB original spawns
/// the right half as a task.
pub fn merge_task<T:Clone,F:Fn(&T,&T)->bool>(
 xs:&[T],ys:&[T],out:&mut [T],comp:&F){
 if xs.len()+ys.len()<=MERGE_CUT_OFF{
  serial_move_merge(xs,ys,out,comp);return;}
 let (xm,ym)=if xs.len()<ys.len(){
   let ym=ys.len()/2;(upper_bound(xs,&ys[ym],comp),ym)}
  else{let xm=xs.len()/2;(xm,lower_bound(ys,&xs[xm],comp))};
 let zm=xm+ym;
 let (left,right)=out.split_at_mut(zm);
 merge_task(&xs[..xm],&ys[..ym],left,comp);
 merge_task(&xs[xm..],&ys[ym..],right,comp);}
fn stable_sort_rec<T:Clone,F:Fn(&T,&T)->bool>(
 xs:&mut [T],buf:&mut [T],inplace:bool,comp:&F){
 if xs.len()<=SORT_CUT_OFF{
  // base case: insertion sort (stable), into xs or buf per `inplace`
  let src:Vec<T>=xs.to_vec();let mut sorted=src;
  for i in 1..sorted.len(){let mut j=i;
   while j>0&&comp(&sorted[j],&sorted[j-1]){sorted.swap(j,j-1);j-=1;}}
  if inplace{xs.clone_from_slice(&sorted);}
  else{buf.clone_from_slice(&sorted);}
  return;}
 let mid=xs.len()/2;
 let (xl,xr)=xs.split_at_mut(mid);
 let (bl,br)=buf.split_at_mut(mid);
 stable_sort_rec(xl,bl,!inplace,comp);
 stable_sort_rec(xr,br,!inplace,comp);
 if inplace{
  // halves are in buf; merge back into xs
  let left=bl.to_vec();let right=br.to_vec();
  merge_task(&left,&right,xs,comp);
 }else{
  let left=xl.to_vec();let right=xr.to_vec();
  merge_task(&left,&right,buf,comp);}}
/// pss::parallel_stable_sort equivalent (sequential scheduling).
pub fn parallel_stable_sort<T:Clone,F:Fn(&T,&T)->bool>(xs:&mut [T],comp:F){
 if xs.len()<2{return;}
 let mut buf=xs.to_vec();
 stable_sort_rec(xs,&mut buf,true,&comp);}
pub fn parallel_stable_sort_ord<T:Clone+Ord>(xs:&mut [T]){
 parallel_stable_sort(xs,|a,b|a<b);}
#[cfg(test)]mod tests{use super::*;
 #[test]fn stable_sort(){
  // stability: equal keys keep original order, across both cut-offs
  for n in [0usize,1,10,499,500,501,2000,5001]{
   let mut v:Vec<(i32,usize)>=(0..n).map(|i|((i%7) as i32,i)).collect();
   let mut expected=v.clone();
   expected.sort_by_key(|x|x.0); // std sort_by_key is stable
   parallel_stable_sort(&mut v,|a,b|a.0<b.0);
   assert_eq!(v,expected,"n={n}");}
  let mut v=vec![5,1,4,1,5,9,2,6];
  parallel_stable_sort_ord(&mut v);
  assert_eq!(v,vec![1,1,2,4,5,5,6,9]);}}
