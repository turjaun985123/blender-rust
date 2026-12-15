//! Cryptomatte slot accumulation, sorting and post pass.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/cryptomatte_passes.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/cryptomatte_passes.h";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";
pub const ID_NONE:f32=0.0;
#[derive(Clone,Copy,Debug,Default,PartialEq)]pub struct CryptoSlot{pub id:f32,pub weight:f32}
/// Add weight to the slot for `id`, claim an empty slot, or fold into the
/// last slot when the table is full. Zero weight is a no-op.
pub fn write_slots(slots:&mut [CryptoSlot],id:f32,weight:f32){
  if weight==0.0||slots.is_empty(){return;}
  let n=slots.len();
  for i in 0..n{
    if slots[i].id==ID_NONE{slots[i]=CryptoSlot{id,weight};return;}
    if slots[i].id==id||i==n-1{slots[i].weight+=weight;return;}}}
/// Insertion sort by descending weight; stops at the first empty slot.
pub fn sort_slots(slots:&mut [CryptoSlot]){
  for slot in 1..slots.len(){
    if slots[slot].id==ID_NONE{return;}
    let mut i=slot;
    while i>0&&slots[i].weight>slots[i-1].weight{slots.swap(i,i-1);i-=1;}}}
pub fn post(buffer:&mut [f32],pixel_index:usize,pass_stride:usize,pass_cryptomatte:usize,depth:usize){
  let base=pixel_index*pass_stride+pass_cryptomatte; let num=2*depth;
  if base+num*2>buffer.len(){return;}
  let mut slots:Vec<CryptoSlot>=(0..num).map(|i|CryptoSlot{id:buffer[base+i*2],weight:buffer[base+i*2+1]}).collect();
  sort_slots(&mut slots);
  for (i,s) in slots.iter().enumerate(){buffer[base+i*2]=s.id;buffer[base+i*2+1]=s.weight;}}
#[cfg(test)]mod tests{use super::*;
#[test]fn slots(){let mut s=vec![CryptoSlot::default();3];
write_slots(&mut s,1.0,0.2);write_slots(&mut s,2.0,0.5);write_slots(&mut s,1.0,0.1);write_slots(&mut s,3.0,0.0);
assert_eq!(s[2].id,ID_NONE);sort_slots(&mut s);assert_eq!(s[0].id,2.0);assert!((s[1].weight-0.3).abs()<1e-6);
write_slots(&mut s,9.0,1.0);write_slots(&mut s,8.0,1.0);assert_eq!(s[2].id,9.0);}}
