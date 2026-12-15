//! Local intersection record selection (closest hits kept, sorted insertion).
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/geom_intersect.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/geom_intersect.h";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LocalIntersection{pub t:f32,pub object:i32,pub prim:i32,pub u:f32,pub v:f32}
/// Index at which a new hit is recorded: append while there is room,
/// otherwise evict the farthest hit when the new one is closer.
pub fn record_index(hits:&[LocalIntersection],max_hits:usize,t:f32)->Option<usize>{
  if max_hits==0{return None;}
  if hits.len()<max_hits{return Some(hits.len());}
  let (mut far,mut far_t)=(0usize,f32::NEG_INFINITY);
  for (i,h) in hits.iter().enumerate(){if h.t>far_t{far_t=h.t;far=i;}}
  if t<far_t{Some(far)}else{None}}
pub fn record(hits:&mut Vec<LocalIntersection>,max_hits:usize,hit:LocalIntersection)->bool{
  match record_index(hits,max_hits,hit.t){
    Some(i)=>{if i==hits.len(){hits.push(hit);}else{hits[i]=hit;}true}None=>false}}
pub fn sort_hits(hits:&mut [LocalIntersection]){
  hits.sort_by(|a,b|a.t.partial_cmp(&b.t).unwrap_or(core::cmp::Ordering::Equal));}
pub fn closest(hits:&[LocalIntersection])->Option<LocalIntersection>{
  hits.iter().copied().min_by(|a,b|a.t.partial_cmp(&b.t).unwrap_or(core::cmp::Ordering::Equal))}
#[cfg(test)]mod tests{use super::*;
#[test]fn rec(){let mut h=Vec::new();
for t in [5.0,3.0,4.0,9.0]{record(&mut h,3,LocalIntersection{t,..Default::default()});}
sort_hits(&mut h);assert_eq!(h.iter().map(|x|x.t).collect::<Vec<_>>(),vec![3.0,4.0,5.0]);
assert_eq!(record_index(&h,0,1.0),None);}}
