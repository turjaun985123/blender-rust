//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_inplace_priority_queue_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_inplace_priority_queue_test.cc";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written-partial: heap over external values via index heap rebuilt on priority change";

// subject: InplacePriorityQueue over external values slice (max-heap of indices).
pub struct InplacePriorityQueue{active:Vec<usize>,inactive:Vec<usize>}
impl InplacePriorityQueue{pub fn new(values:&[i32])->Self{
  let mut q=Self{active:(0..values.len()).collect(),inactive:vec![]};q.rebuild(values);q}
 fn rebuild(&mut self,values:&[i32]){self.active.sort_by(|&a,&b|values[b].cmp(&values[a]));}
 pub fn peek(&self,values:&[i32])->i32{values[self.active[0]]}
 pub fn pop(&mut self,values:&[i32])->i32{let idx=self.active.remove(0);
  self.inactive.insert(0,idx);values[idx]}
 pub fn is_empty(&self)->bool{self.active.is_empty()}
 pub fn priority_changed(&mut self,values:&[i32],_index:usize){self.rebuild(values);}
 pub fn active_indices(&self)->&[usize]{&self.active}
 pub fn inactive_indices(&self)->&[usize]{&self.inactive}
 pub fn all_indices(&self)->Vec<usize>{let mut v=self.active.clone();v.extend(&self.inactive);v}}
#[cfg(test)] mod tests{use super::*;
#[test] fn build_small(){let values=[1,5,2,8,5,6,5,4,3,6,7,3];
 let mut q=InplacePriorityQueue::new(&values);
 assert_eq!(q.peek(&values),8);assert_eq!(q.pop(&values),8);
 assert_eq!(q.peek(&values),7);assert_eq!(q.pop(&values),7);
 assert_eq!(q.pop(&values),6);assert_eq!(q.pop(&values),6);assert_eq!(q.pop(&values),5);}
#[test] fn decrease_priority(){let mut values=[5,2,7,4];
 let mut q=InplacePriorityQueue::new(&values);assert_eq!(q.peek(&values),7);
 values[2]=0;assert_eq!(q.peek(&values),0);
 q.priority_changed(&values,2);assert_eq!(q.peek(&values),5);}
#[test] fn increase_priority(){let mut values=[5,2,7,4];
 let mut q=InplacePriorityQueue::new(&values);assert_eq!(q.peek(&values),7);
 values[1]=10;assert_eq!(q.peek(&values),7);
 q.priority_changed(&values,1);assert_eq!(q.peek(&values),10);}
fn rng_values(amount:i32,seed:&mut u64)->Vec<i32>{(0..amount).map(|_|{
 *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);((*seed>>33)%amount as u64)as i32}).collect()}
#[test] fn pop_all(){let mut seed=1u64;let values=rng_values(1000,&mut seed);
 let mut q=InplacePriorityQueue::new(&values);let mut last=1000;
 while !q.is_empty(){let v=q.pop(&values);assert!(v<=last);last=v;}}
#[test] fn many_priority_changes(){let mut seed=2u64;let mut values=rng_values(1000,&mut seed);
 let mut q=InplacePriorityQueue::new(&values);
 for _ in 0..1000{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
  let index=((seed>>33)%1000)as usize;
  seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
  values[index]=((seed>>33)%1000)as i32;q.priority_changed(&values,index);}
 let mut last=1000;while !q.is_empty(){let v=q.pop(&values);assert!(v<=last);last=v;}}
#[test] fn indices_access(){let values=[4,6,2,4,8,1,10,2,5];
 let mut q=InplacePriorityQueue::new(&values);
 assert_eq!(q.active_indices().len(),9);assert_eq!(q.inactive_indices().len(),0);
 assert_eq!(q.all_indices().len(),9);assert_eq!(q.pop(&values),10);
 assert_eq!(q.active_indices().len(),8);assert_eq!(q.inactive_indices().len(),1);
 assert_eq!(values[q.inactive_indices()[0]],10);assert_eq!(q.all_indices().len(),9);
 assert_eq!(q.pop(&values),8);assert_eq!(q.inactive_indices().len(),2);
 assert_eq!(values[q.inactive_indices()[0]],8);
 assert_eq!(values[q.inactive_indices()[1]],10);assert_eq!(q.all_indices().len(),9);}
}
