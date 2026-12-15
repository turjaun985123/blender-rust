// Port of upstream Blender file `source/blender/blenlib/tests/BLI_index_mask_expression_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_index_mask_expression_test.cc";
pub const ORIGINAL_LINES: u32 = 341;
pub const STATUS: &str = "written-partial: Benchmark is #if 0 upstream (ported as ignored); segment counts via upstream storage-segment construction";

// subject: IndexMask as sorted Vec<i64>; merge/intersect/subtract/complement.
pub type Mask=Vec<i64>;
pub fn mask(items:&[i64])->Mask{let mut v=items.to_vec();v.sort();v.dedup();v}
pub fn range(start:i64,size:i64)->Mask{(start..start+size).collect()}
pub fn merge(ms:&[&Mask])->Mask{let mut v:Mask=ms.iter().flat_map(|m|m.iter().cloned()).collect();v.sort();v.dedup();v}
pub fn intersect(ms:&[&Mask])->Mask{ms[0].iter().cloned().filter(|x|ms[1..].iter().all(|m|m.binary_search(x).is_ok())).collect()}
pub fn subtract(a:&Mask,bs:&[&Mask])->Mask{a.iter().cloned().filter(|x|bs.iter().all(|m|m.binary_search(x).is_err())).collect()}
/// Upstream `IndexMask::segments_num()`: the number of storage
/// segments, *not* the number of contiguous runs. A segment holds up
/// to `max_segment_size` (16384) indices as int16 offsets from the
/// segment's first index, so scattered indices such as {3, 5, 6} or
/// {3, 4, 6, 9} live in a single segment. Construction
/// (`segments_from_indices` in intern/index_mask.cc) splits the
/// indices in chunks of `max_segment_size` via
/// `unique_sorted_indices::split_to_ranges_and_spans` with a range
/// threshold of 64, further splits span segments whose value span
/// reaches `max_segment_size`, and finally consolidates adjacent
/// range segments that are contiguous and jointly span less than
/// `max_segment_size` (`consolidate_index_mask_segments`).
pub fn segments(m:&Mask)->usize{
 const MAX_SEGMENT_SIZE:i64=16384;
 const RANGE_THRESHOLD:i64=64;
 // One storage segment: (first, last, is_range). Span segments are
 // kept as their index list until the value-span split below.
 enum Seg{Range(i64,i64),Span(Vec<i64>)}
 fn is_range(v:&[i64])->bool{v[v.len()-1]-v[0]==v.len() as i64-1}
 fn size_of_next_range(v:&[i64])->usize{
  let mut size=1;while size<v.len()&&v[size]==v[0]+size as i64{size+=1;}size}
 fn size_until_next_range(v:&[i64],min_range_size:i64)->usize{
  let mut current=1i64;let mut last=v[0];
  for i in 1..v.len(){let value=v[i];
   if value==last+1{current+=1;
    if current>=min_range_size{return i+1-min_range_size as usize;}}
   else{current=1;}
   last=value;}
  v.len()}
 let mut segs:Vec<Seg>=Vec::new();
 for chunk in m.chunks(MAX_SEGMENT_SIZE as usize){
  let mut rest=chunk;
  while !rest.is_empty(){
   if is_range(rest){segs.push(Seg::Range(rest[0],rest[rest.len()-1]));break;}
   // Upstream `take_front(range_threshold)` clamps to the span size.
   let front=&rest[..(RANGE_THRESHOLD as usize).min(rest.len())];
   if is_range(front){
    let size=size_of_next_range(rest);
    segs.push(Seg::Range(rest[0],rest[size-1]));
    rest=&rest[size..];continue;}
   let size=size_until_next_range(rest,RANGE_THRESHOLD);
   let part=&rest[..size];
   if is_range(part){segs.push(Seg::Range(part[0],part[part.len()-1]));}
   else{segs.push(Seg::Span(part.to_vec()));}
   rest=&rest[size..];}}
 // Split span segments by value span; collect (first,last,is_range).
 let mut flat:Vec<(i64,i64,bool)>=Vec::new();
 for seg in segs{match seg{
  Seg::Range(first,last)=>flat.push((first,last,true)),
  Seg::Span(indices)=>{
   let mut rest:&[i64]=&indices;
   while !rest.is_empty(){
    let offset=rest[0];
    let size=rest.iter().take(MAX_SEGMENT_SIZE as usize)
     .position(|&v|v-offset>=MAX_SEGMENT_SIZE).unwrap_or(rest.len().min(MAX_SEGMENT_SIZE as usize));
    flat.push((rest[0],rest[size-1],is_range(&rest[..size])));
    rest=&rest[size..];}}}}
 // Consolidate adjacent contiguous range segments (upstream merges
 // a group while the joint span stays below max_segment_size).
 let mut count=0usize;let mut i=0;
 while i<flat.len(){
  count+=1;
  if flat[i].2{
   let first=flat[i].0;let mut last=flat[i].1;
   while i+1<flat.len()&&flat[i+1].2&&last+1==flat[i+1].0
    &&flat[i+1].1-first+1<MAX_SEGMENT_SIZE{
    i+=1;last=flat[i].1;}}
  i+=1;}
 count}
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
