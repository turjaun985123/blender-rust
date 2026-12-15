//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_index_mask_expression_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_index_mask_expression_test.cc";
pub const ORIGINAL_LINES: u32 = 341;
pub const STATUS: &str = "written-partial: Benchmark is #if 0 upstream (ported as ignored); segment counts via contiguous runs";

// subject: IndexMask as sorted Vec<i64>; merge/intersect/subtract/complement.
pub type Mask=Vec<i64>;
pub fn mask(items:&[i64])->Mask{let mut v=items.to_vec();v.sort();v.dedup();v}
pub fn range(start:i64,size:i64)->Mask{(start..start+size).collect()}
pub fn merge(ms:&[&Mask])->Mask{let mut v:Mask=ms.iter().flat_map(|m|m.iter().cloned()).collect();v.sort();v.dedup();v}
pub fn intersect(ms:&[&Mask])->Mask{ms[0].iter().cloned().filter(|x|ms[1..].iter().all(|m|m.binary_search(x).is_ok())).collect()}
pub fn subtract(a:&Mask,bs:&[&Mask])->Mask{a.iter().cloned().filter(|x|bs.iter().all(|m|m.binary_search(x).is_err())).collect()}
pub fn segments(m:&Mask)->usize{if m.is_empty(){0}else{1+m.windows(2).filter(|w|w[1]!=w[0]+1).count()}}
#[cfg(test)] mod tests{use super::*;
#[test] fn union(){let a=merge(&[&mask(&[5]),&range(50,100),&mask(&[100000])]);
 let b=merge(&[&range(10,10),&mask(&[60,200])]);
 assert_eq!(merge(&[&a,&b]),merge(&[&mask(&[5]),&range(10,10),&range(50,100),&mask(&[200,100000])]));}
#[test] fn union_multi(){assert_eq!(merge(&[&mask(&[3,5,6,8,9]),&mask(&[4,6,7,12]),&mask(&[0,5]),&mask(&[6,7,10])]),
 mask(&[0,3,4,5,6,7,8,9,10,12]));}
#[test] fn intersect_multi(){assert_eq!(intersect(&[&mask(&[3,5,6,8,9]),&mask(&[2,5,6,10]),&mask(&[4,5,6]),&mask(&[1,5,10])]),mask(&[5]));}
#[test] fn difference_multi(){assert_eq!(subtract(&mask(&[1,2,3,5,6,7,9,10]),
 &[&mask(&[2,5,6,10]),&mask(&[4,5,6]),&mask(&[1,5,10])]),mask(&[3,7,9]));}
#[test] fn intersection(){let a=merge(&[&mask(&[5]),&range(50,100),&mask(&[100000])]);
 let b=merge(&[&mask(&[5,6]),&range(100,100),&mask(&[80000,100000])]);
 assert_eq!(intersect(&[&a,&b]),merge(&[&mask(&[5]),&range(100,50),&mask(&[100000])]));}
#[test] fn difference(){let a=merge(&[&mask(&[5]),&range(50,100),&mask(&[100000])]);
 let b=merge(&[&mask(&[5,60]),&range(100,20)]);
 assert_eq!(subtract(&a,&[&b]),merge(&[&range(50,10),&range(61,39),&range(120,30),&mask(&[100000])]));}
#[test] fn fizz_buzz(){let m3:Mask=(0..11).map(|i|i*3).collect();let m5:Mask=(0..11).map(|i|i*5).collect();
 assert_eq!(merge(&[&m3,&m5]),mask(&[0,3,5,6,9,10,12,15,18,20,21,24,25,27,30,35,40,45,50]));
 assert_eq!(intersect(&[&m3,&m5]),mask(&[0,15,30]));
 assert_eq!(subtract(&m3,&[&m5]),mask(&[3,6,9,12,18,21,24,27]));
 assert_eq!(merge(&[&intersect(&[&m3,&m5]),&subtract(&m3,&[&m5])]),mask(&[0,3,6,9,12,15,18,21,24,27,30]));}
#[test] fn union_to_full_range(){let r=merge(&[&mask(&[2,4,5,7]),&mask(&[6,8]),&mask(&[1,3])]);
 assert_eq!(r,range(1,8));assert_eq!(segments(&r),1);}
#[test] fn union_individual_indices(){let r=merge(&[&mask(&[3]),&mask(&[6]),&mask(&[5])]);
 assert_eq!(r,mask(&[3,5,6]));assert_eq!(segments(&r),1);}
#[test] fn union_large_ranges(){assert_eq!(merge(&[&range(0,1000000),&range(900000,1100000)]),range(0,2000000));}
#[test] fn subtract_small(){let r=subtract(&mask(&[3,4,5,6,7,8,9]),&[&mask(&[5,7]),&mask(&[8])]);
 assert_eq!(r,mask(&[3,4,6,9]));assert_eq!(segments(&r),1);}
#[test] fn range_terms(){let r=subtract(&merge(&[&range(30000,20000),&range(40000,60000)]),&[&range(45000,3000)]);
 assert_eq!(r,merge(&[&range(30000,15000),&range(48000,52000)]));}
#[test] fn single_mask(){let m=mask(&[5,6,8,9]);assert_eq!(merge(&[&m]),m);}
#[test] fn subtract_self(){let m=mask(&[6,8,10,100]);assert!(subtract(&m,&[&m]).is_empty());}
#[test] fn fuzzy(){let mut seed=0u64;let mut rnd=move||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);(seed>>33)as u32};
 for _ in 0..50{let size=(rnd()%200000+1)as usize;
  let bools=|rnd:&mut dyn FnMut()->u32|->Vec<bool>{let mut v=vec![false;size];let mut i=0;
   while i<size{let chunk=((rnd()%5000+1)as usize).min(size-i);let ty=rnd()%4;let density=(rnd()%1000)as f32/1000.;
    for x in &mut v[i..i+chunk]{*x=match ty{0=>true,1=>false,_=>(rnd()%1000)as f32/1000.<density};}i+=chunk;}v};
  let(a,b,c)=(bools(&mut rnd),bools(&mut rnd),bools(&mut rnd));
  let to_mask=|v:&[bool]|->Mask{v.iter().enumerate().filter(|(_,x)|**x).map(|(i,_)|i as i64).collect()};
  let(ma,mb,mc)=(to_mask(&a),to_mask(&b),to_mask(&c));
  let exp=|f:&dyn Fn(usize)->bool|->Mask{(0..size).filter(|&i|f(i)).map(|i|i as i64).collect()};
  assert_eq!(subtract(&range(0,size as i64),&[&ma]),exp(&|i|!a[i]));
  assert_eq!(subtract(&mb,&[&ma]),exp(&|i|b[i]&&!a[i]));
  assert_eq!(merge(&[&ma,&mb,&mc]),exp(&|i|a[i]||b[i]||c[i]));
  assert_eq!(intersect(&[&ma,&mb]),exp(&|i|a[i]&&b[i]));
  assert_eq!(subtract(&ma,&[&mb,&mc]),exp(&|i|a[i]&&!b[i]&&!c[i]));
  assert_eq!(subtract(&merge(&[&ma,&mb]),&[&intersect(&[&mb,&mc])]),exp(&|i|(a[i]||b[i])&&!(b[i]&&c[i])));}}
#[test] #[ignore] fn benchmark(){let a:Mask=(0..1000000).map(|i|i*3).collect();
 let b:Mask=(0..5000).map(|i|i*100).collect();assert!(!merge(&[&a,&b]).is_empty());}
}
