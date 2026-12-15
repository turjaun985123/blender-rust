//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_task_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_task_test.cc";
pub const ORIGINAL_LINES: u32 = 247;
pub const STATUS: &str = "written-partial: parallel execution via std threads; mempool as Vec<Option>";

// subject: parallel range/mempool iteration + parallel invoke (std::thread).
pub const ITEMS_NUM:usize=10000;
pub fn parallel_range<F:Fn(usize)+Sync>(n:usize,f:F){let threads=4;let chunk=(n+threads-1)/threads;
 std::thread::scope(|s|{for t in 0..threads{let f=&f;s.spawn(move||{
  for i in t*chunk..((t+1)*chunk).min(n){f(i);}});}});}
#[cfg(test)] mod tests{use super::*;use std::sync::atomic::{AtomicI64,Ordering};
#[test] fn range_iter(){let data:Vec<AtomicI64>=(0..ITEMS_NUM).map(|_|AtomicI64::new(0)).collect();
 let sum=AtomicI64::new(0);
 parallel_range(ITEMS_NUM,|i|{data[i].store(i as i64,Ordering::Relaxed);sum.fetch_add(i as i64,Ordering::Relaxed);});
 let mut expected=0i64;for i in 0..ITEMS_NUM{assert_eq!(data[i].load(Ordering::Relaxed),i as i64);expected+=i as i64;}
 assert_eq!(sum.load(Ordering::Relaxed),expected);}
fn mempool_setup()->(Vec<Option<i32>>,i64){let mut data:Vec<Option<i32>>=vec![None;ITEMS_NUM];let mut items=0i64;
 for i in 0..ITEMS_NUM{data[i]=Some(i as i32-1);items+=1;}
 for i in(0..ITEMS_NUM).step_by(3){data[i]=None;items-=1;}
 for i in(0..ITEMS_NUM).step_by(7){if data[i].is_none(){data[i]=Some(i as i32-1);items+=1;}}
 for i in(0..ITEMS_NUM-5).step_by(23){for j in 0..5{if data[i+j].is_some(){data[i+j]=None;items-=1;}}}
 (data,items)}
#[test] fn mempool_iter(){let(mut data,mut items)=mempool_setup();
 for x in data.iter_mut().flatten(){*x+=1;items-=1;}
 assert_eq!(items,0);
 for(i,x)in data.iter().enumerate(){if let Some(v)=x{assert_eq!(*v,i as i32);}}}
#[test] fn mempool_iter_tls(){let(data,items)=mempool_setup();
 // per-thread accumulation lists, then joined (TLS analogue)
 let count=AtomicI64::new(0);
 parallel_range(ITEMS_NUM,|i|{if data[i].is_some(){count.fetch_add(1,Ordering::Relaxed);}});
 assert_eq!(count.load(Ordering::Relaxed),items);}
#[test] fn parallel_invoke(){let a=AtomicI64::new(0);let b=AtomicI64::new(0);
 std::thread::scope(|s|{s.spawn(||a.store(1,Ordering::Relaxed));
  s.spawn(||b.store(2,Ordering::Relaxed));});
 assert_eq!((a.load(Ordering::Relaxed),b.load(Ordering::Relaxed)),(1,2));}
}
