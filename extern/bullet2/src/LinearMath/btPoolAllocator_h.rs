//! Rust port of Bullet LinearMath `btPoolAllocator.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btPoolAllocator.h";
pub const ORIGINAL_LINES: u32 = 130;
pub const STATUS: &str = "written";

/// btPoolAllocator: fixed-size element pool with free list. Safe arena
/// form: slots + free stack; handles are slot indices.
pub struct BtPoolAllocator<T>{
 slots:Vec<Option<T>>,free:Vec<usize>,used:usize,peak:usize}
impl<T> BtPoolAllocator<T>{
 pub fn new(initial_capacity:usize)->Self{
  Self{slots:(0..initial_capacity).map(|_|None).collect(),
       free:(0..initial_capacity).rev().collect(),used:0,peak:0}}
 pub fn alloc(&mut self,value:T)->usize{
  let id=match self.free.pop(){
   Some(id)=>id,
   None=>{let id=self.slots.len();self.slots.push(None);id}};
  self.slots[id]=Some(value);self.used+=1;
  if self.used>self.peak{self.peak=self.used;}
  id}
 pub fn free(&mut self,id:usize)->Option<T>{
  let v=self.slots.get_mut(id)?.take()?;
  self.free.push(id);self.used-=1;Some(v)}
 pub fn get(&self,id:usize)->Option<&T>{
  self.slots.get(id).and_then(|s|s.as_ref())}
 pub fn get_mut(&mut self,id:usize)->Option<&mut T>{
  self.slots.get_mut(id).and_then(|s|s.as_mut())}
 pub fn used_count(&self)->usize{self.used}
 pub fn capacity(&self)->usize{self.slots.len()}
 pub fn peak_used(&self)->usize{self.peak}
 pub fn iter(&self)->impl Iterator<Item=(usize,&T)>{
  self.slots.iter().enumerate().filter_map(|(i,s)|s.as_ref().map(|v|(i,v)))}
 pub fn clear(&mut self){
  for s in &mut self.slots{*s=None;}
  self.free=(0..self.slots.len()).rev().collect();self.used=0;}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn reuse_slots(){
  let mut p=BtPoolAllocator::new(2);
  let a=p.alloc(10);let b=p.alloc(20);let c=p.alloc(30);
  assert_eq!(p.capacity(),3);assert_eq!(p.used_count(),3);
  assert_eq!(p.free(b),Some(20));
  let d=p.alloc(40);assert_eq!(d,b); // slot reused
  assert_eq!(p.get(a),Some(&10));assert_eq!(p.get(c),Some(&30));
  assert_eq!(p.peak_used(),3);}}
