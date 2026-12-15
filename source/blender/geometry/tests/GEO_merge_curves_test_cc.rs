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
/// Merge curves by connecting each curve's end to another curve's start.
/// The first claim on a target curve wins; later branching claims are
/// ignored. Closed connection loops become cyclic curves.
pub fn curves_merge_endpoints(src:&CurvesGeometry,connect_to_curve:&[i32],flip_direction:&[bool])
 ->CurvesGeometry{
 let n=src.curves_num();
 let mut successor:Vec<Option<usize>>=vec![None;n];
 let mut claimed=vec![false;n];
 let mut self_connected=vec![false;n];
 for i in 0..n{
  let target=connect_to_curve[i];
  if target<0{continue;}
  let target=target as usize;
  if target==i{self_connected[i]=true;continue;}
  if claimed[target]{continue;}
  claimed[target]=true;successor[i]=Some(target);}
 let mut visited=vec![false;n];
 let mut chains:Vec<(Vec<usize>,bool)>=Vec::new();
 // Open chains start at curves nobody connects into, in index order.
 for start in 0..n{
  if claimed[start]||visited[start]{continue;}
  let mut chain=Vec::new();let mut cur=start;
  loop{visited[cur]=true;chain.push(cur);
   match successor[cur]{Some(next)if!visited[next]=>cur=next,_=>{break;}}}
  let cyclic=if chain.len()==1{src.cyclic[start]||self_connected[start]}else{false};
  chains.push((chain,cyclic));}
 // Remaining curves form closed loops.
 for start in 0..n{
  if visited[start]{continue;}
  let mut chain=Vec::new();let mut cur=start;
  while!visited[cur]{visited[cur]=true;chain.push(cur);
   match successor[cur]{Some(next)=>cur=next,None=>{break;}}}
  chains.push((chain,true));}
 let mut dst=CurvesGeometry{offsets:vec![0],cyclic:Vec::new(),test_index:Vec::new(),positions:Vec::new()};
 for(chain,cyclic)in chains{
  for curve in chain{
   let range=src.points_by_curve(curve);
   let mut indices:Vec<usize>=range.collect();
   if flip_direction[curve]{indices.reverse();}
   for p in indices{dst.test_index.push(src.test_index[p]);dst.positions.push(src.positions[p]);}}
  dst.offsets.push(dst.test_index.len() as i32);
  dst.cyclic.push(cyclic);}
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
