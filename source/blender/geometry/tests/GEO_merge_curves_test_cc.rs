// Rust conversion of upstream Blender file `source/blender/geometry/tests/GEO_merge_curves_test.cc` (write-only batch GEO1).
// Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/tests/GEO_merge_curves_test.cc";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)]
pub struct CurvesGeometry{pub offsets:Vec<i32>,pub cyclic:Vec<bool>,pub test_index:Vec<i32>,
 pub positions:Vec<[f32;3]>}
impl CurvesGeometry{
 pub fn new(offsets:&[i32],cyclic:&[bool])->Self{
  assert!(!offsets.is_empty()&&cyclic.len()==offsets.len()-1);
  let points=*offsets.last().unwrap() as usize;
  Self{offsets:offsets.to_vec(),cyclic:cyclic.to_vec(),
   test_index:(0..points as i32).collect(),positions:vec![[0.0;3];points]}}
 pub fn points_num(&self)->usize{self.test_index.len()}
 pub fn curves_num(&self)->usize{self.cyclic.len()}
 pub fn points_by_curve(&self,curve:usize)->std::ops::Range<usize>{
  self.offsets[curve] as usize..self.offsets[curve+1] as usize}}

pub fn create_test_curves(offsets:&[i32],cyclic:&[bool])->CurvesGeometry{CurvesGeometry::new(offsets,cyclic)}
/// Port of upstream `intern/merge_curves.cc`: topological sort puts
/// connected curves into contiguous ranges (open chains are found from
/// start curves first; curves only reachable through a cycle are emitted
/// in index order, so a closed loop keeps its place relative to chains
/// that precede it), then connected ranges are joined. A joined range is
/// cyclic only when its last curve connects back to its first; a lone
/// unconnected curve keeps its source cyclic flag, while a curve whose
/// connection does not continue its range (e.g. the losing branch) ends
/// a chain and becomes non-cyclic.
const ON_STACK:u8=1;
const INSERTED:u8=2;
fn foreach_connected_curve(connect_to_curve:&[i32],flags:&mut[u8],start:usize,
 mut f:impl FnMut(usize)){
 let n=connect_to_curve.len();
 let mut stack:Vec<usize>=Vec::new();
 let mut push_curve=|curve_i:usize,stack:&mut Vec<usize>,flags:&mut[u8],
  f:&mut dyn FnMut(usize)|->bool{
  if flags[curve_i]&INSERTED!=0{return false;}
  if flags[curve_i]&ON_STACK!=0{return false;} // cycle
  stack.push(curve_i);
  flags[curve_i]|=ON_STACK;
  f(curve_i);
  true};
 push_curve(start,&mut stack,flags,&mut f);
 while let Some(&current)=stack.last(){
  let next=connect_to_curve[current];
  if next>=0&&(next as usize)<n
   &&push_curve(next as usize,&mut stack,flags,&mut f){continue;}
  flags[current]|=INSERTED;
  stack.pop();}}
fn toposort_connected_curves(connect_to_curve:&[i32])->Vec<usize>{
 let n=connect_to_curve.len();
 // Start curves are those no other curve connects into.
 let mut is_start_curve=vec![true;n];
 for&next in connect_to_curve{
  if next>=0&&(next as usize)<n{is_start_curve[next as usize]=false;}}
 // Curves reachable from a start curve must not be added before it.
 let mut flags=vec![0u8;n];
 let mut is_reachable=vec![false;n];
 for curve_i in 0..n{
  if is_start_curve[curve_i]{
   foreach_connected_curve(connect_to_curve,&mut flags,curve_i,
    |index|is_reachable[index]=true);}}
 let mut sorted_curves=Vec::with_capacity(n);
 flags.fill(0);
 for curve_i in 0..n{
  if is_start_curve[curve_i]||!is_reachable[curve_i]{
   foreach_connected_curve(connect_to_curve,&mut flags,curve_i,
    |index|sorted_curves.push(index));}}
 debug_assert_eq!(sorted_curves.len(),n);
 sorted_curves}
/// Returns (joined ranges as offsets into the sorted curve order, cyclic
/// flag per joined range); port of upstream `find_connected_ranges`.
fn find_connected_ranges(src:&CurvesGeometry,old_by_new_map:&[usize],
 connect_to_curve:&[i32])->(Vec<usize>,Vec<bool>){
 let n=src.curves_num();
 let mut new_by_old_map=vec![0usize;n];
 for(dst_i,&src_i)in old_by_new_map.iter().enumerate(){new_by_old_map[src_i]=dst_i;}
 let mut joined_curve_offsets:Vec<usize>=Vec::new();
 let mut joined_cyclic:Vec<bool>=Vec::new();
 let mut start_index:Option<usize>=None;
 for dst_i in 0..n{
  let src_i=old_by_new_map[dst_i];
  if start_index.is_none(){
   joined_curve_offsets.push(0);
   joined_cyclic.push(src.cyclic[src_i]);
   start_index=Some(dst_i);}
  *joined_curve_offsets.last_mut().unwrap()+=1;
  let src_connect_to=connect_to_curve[src_i];
  let is_connected=src_connect_to>=0&&(src_connect_to as usize)<n;
  let dst_connect_to=if is_connected{new_by_old_map[src_connect_to as usize] as i32}
   else{-1};
  // End of chain unless the connection continues to the next curve.
  if dst_connect_to!=dst_i as i32+1{
   let is_chain=is_connected||dst_i!=start_index.unwrap();
   if is_chain{
    *joined_cyclic.last_mut().unwrap()=dst_connect_to==start_index.unwrap() as i32;}
   start_index=None;}}
 joined_curve_offsets.push(0);
 // Accumulate counts to offsets.
 let mut accumulated=0usize;
 for offset in &mut joined_curve_offsets{
  let count=*offset;*offset=accumulated;accumulated+=count;}
 (joined_curve_offsets,joined_cyclic)}
pub fn curves_merge_endpoints(src:&CurvesGeometry,connect_to_curve:&[i32],flip_direction:&[bool])
 ->CurvesGeometry{
 debug_assert_eq!(connect_to_curve.len(),src.curves_num());
 let old_by_new_map=toposort_connected_curves(connect_to_curve);
 let(joined_curve_offsets,joined_cyclic)=
  find_connected_ranges(src,&old_by_new_map,connect_to_curve);
 let mut dst=CurvesGeometry{offsets:vec![0],cyclic:joined_cyclic,
  test_index:Vec::new(),positions:Vec::new()};
 for range_i in 0..joined_curve_offsets.len()-1{
  for&curve in &old_by_new_map[joined_curve_offsets[range_i]..joined_curve_offsets[range_i+1]]{
   let range=src.points_by_curve(curve);
   let mut indices:Vec<usize>=range.collect();
   if flip_direction[curve]{indices.reverse();}
   for p in indices{dst.test_index.push(src.test_index[p]);dst.positions.push(src.positions[p]);}}
  dst.offsets.push(dst.test_index.len() as i32);}
 dst}
#[cfg(test)]mod tests{use super::*;
fn run(connect:&[i32],flip:&[bool],cyclic:&[bool])->CurvesGeometry{
 curves_merge_endpoints(&create_test_curves(&[0,3,6,9,12],cyclic),connect,flip)}
const CYC:&[bool]=&[false,true,true,false];
#[test]fn no_connections(){let d=run(&[-1;4],&[false;4],CYC);
 assert_eq!(d.offsets,vec![0,3,6,9,12]);assert_eq!(d.cyclic,CYC);}
#[test]fn connect_single_curve(){let d=run(&[-1,-1,-1,1],&[false;4],CYC);
 assert_eq!(d.offsets,vec![0,3,6,12]);assert_eq!(d.cyclic,vec![false,true,false]);
 assert_eq!(d.test_index,vec![0,1,2,6,7,8,9,10,11,3,4,5]);}
#[test]fn reverse_curves(){let d=run(&[-1;4],&[false,true,false,true],CYC);
 assert_eq!(d.test_index,vec![0,1,2,5,4,3,6,7,8,11,10,9]);}
#[test]fn connect_and_reverse(){let d=run(&[3,0,-1,-1],&[true,false,true,false],CYC);
 assert_eq!(d.offsets,vec![0,9,12]);assert_eq!(d.cyclic,vec![false,true]);
 assert_eq!(d.test_index,vec![3,4,5,2,1,0,9,10,11,8,7,6]);}
#[test]fn cyclic_connection(){let d=run(&[-1,3,-1,1],&[false;4],CYC);
 assert_eq!(d.offsets,vec![0,3,9,12]);assert_eq!(d.cyclic,vec![false,true,true]);
 assert_eq!(d.test_index,vec![0,1,2,3,4,5,9,10,11,6,7,8]);}
#[test]fn self_connect(){let d=run(&[-1,1,2,-1],&[false;4],&[false;4]);
 assert_eq!(d.cyclic,vec![false,true,true,false]);
 assert_eq!(d.test_index,(0..12).collect::<Vec<_>>());}
#[test]fn merge_all(){let d=run(&[2,0,3,1],&[false;4],CYC);
 assert_eq!(d.offsets,vec![0,12]);assert_eq!(d.cyclic,vec![true]);
 assert_eq!(d.test_index,vec![0,1,2,6,7,8,9,10,11,3,4,5]);}
#[test]fn branching(){let d=run(&[2,2,-1,-1],&[false;4],CYC);
 assert_eq!(d.offsets,vec![0,6,9,12]);assert_eq!(d.cyclic,vec![false,false,false]);
 assert_eq!(d.test_index,vec![0,1,2,6,7,8,3,4,5,9,10,11]);}}
