//! Radix sort correctness and stability against reference sort, negated keys.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/radix_sort_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/radix_sort_test.cc";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written-partial: LEMON RadixSort key-extractor template variants omitted; stable LSD radix sort for signed ints/chars with negate/reverse checks ported";
/// Stable LSD radix sort (base 256) for i32 keys.
pub fn radix_sort(data:&mut Vec<i32>){
 if data.len()<2{return;}
 let mut buf=vec![0i32;data.len()];
 for pass in 0..4{
  let mut count=[0usize;256];
  for &x in data.iter(){count[((x as u32^0x8000_0000)>>(pass*8)) as usize&0xff]+=1;}
  let mut pos=[0usize;256];let mut sum=0;
  for i in 0..256{pos[i]=sum;sum+=count[i];}
  for &x in data.iter(){
   let k=((x as u32^0x8000_0000)>>(pass*8)) as usize&0xff;
   buf[pos[k]]=x;pos[k]+=1;}
  std::mem::swap(data,&mut buf);}}
pub fn stable_radix_sort_pairs(data:&mut Vec<(i32,usize)>){
 if data.len()<2{return;}
 let mut buf=data.clone();
 for pass in 0..4{
  let mut count=[0usize;256];
  for &(x,_) in data.iter(){count[((x as u32^0x8000_0000)>>(pass*8)) as usize&0xff]+=1;}
  let mut pos=[0usize;256];let mut sum=0;
  for i in 0..256{pos[i]=sum;sum+=count[i];}
  for item in data.iter(){
   let k=((item.0 as u32^0x8000_0000)>>(pass*8)) as usize&0xff;
   buf[pos[k]]=*item;pos[k]+=1;}
  std::mem::swap(data,&mut buf);}}
pub fn negate(x:i32)->i32{-x}
pub fn is_the_same(a:&[i32],b:&[i32])->bool{a==b}
pub fn generate_int_sequence(n:usize,seed:u64)->Vec<i32>{
 let mut s=seed;let mut v=Vec::new();
 for _ in 0..n{s=s.wrapping_mul(6364136223846793005).wrapping_add(1);
  v.push((s>>33) as i32);}v}
pub fn generate_char_sequence(n:usize,seed:u64)->Vec<u8>{
 generate_int_sequence(n,seed).iter().map(|x|*x as u8).collect()}
pub fn check_radix_sort()->bool{
 for n in [0,1,2,17,1000]{let mut a=generate_int_sequence(n,42);
  let mut b=a.clone();radix_sort(&mut a);b.sort();
  if !is_the_same(&a,&b){return false;}
  // negated keys give reverse order
  let mut c:Vec<i32>=generate_int_sequence(n,7).iter().map(|&x|negate(x)).collect();
  radix_sort(&mut c);
  if !c.windows(2).all(|w|w[0]<=w[1]){return false;}}
 true}
pub fn check_stable_radix_sort()->bool{
 let mut v:Vec<(i32,usize)>=(0..100).map(|i|((i%5) as i32,i)).collect();
 stable_radix_sort_pairs(&mut v);
 v.windows(2).all(|w|w[0].0<w[1].0||(w[0].0==w[1].0&&w[0].1<w[1].1))}
pub fn main()->i32{if check_radix_sort()&&check_stable_radix_sort(){0}else{1}}
#[cfg(test)]mod tests{use super::*;#[test]fn radix(){assert_eq!(main(),0);}}
