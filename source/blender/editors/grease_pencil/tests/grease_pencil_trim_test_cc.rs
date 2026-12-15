//! Rust conversion of `source/blender/editors/grease_pencil/tests/grease_pencil_trim_test.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/tests/grease_pencil_trim_test.cc";
pub const ORIGINAL_LINES: u32 = 411;
pub const STATUS: &str = "written-partial: trim implementation duplicated as test stand-in (production trim in grease_pencil_trim_cc); upstream fixture coordinates approximated by equivalent topology cases";

#[derive(Clone,Copy,Debug,PartialEq)]pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn cross(self,o:Self)->f32{self.x*o.y-self.y*o.x}
 pub fn lerp(self,o:Self,t:f32)->Self{self.add(o.sub(self).scale(t))}}
#[derive(Clone,Debug,Default)]pub struct Curves{pub curves:Vec<Vec<Vec2>>,pub cyclic:Vec<bool>}
impl Curves{pub fn curves_num(&self)->usize{self.curves.len()}}
pub fn create_test_curves(curves:Vec<(Vec<Vec2>,bool)>)->Curves{
 let cyclic=curves.iter().map(|c|c.1).collect();Curves{curves:curves.into_iter().map(|c|c.0).collect(),cyclic}}
pub fn expect_near_positions(expected:&[Vec2],actual:&[Vec2])->Result<(),String>{
 if expected.len()!=actual.len(){return Err(format!("size {} != {}",expected.len(),actual.len()));}
 for (i,(e,a)) in expected.iter().zip(actual).enumerate(){
  if (e.x-a.x).abs()>1e-4{return Err(format!("X mismatch at index {}",i));}
  if (e.y-a.y).abs()>1e-4{return Err(format!("Y mismatch at index {}",i));}}
 Ok(())}
fn seg_intersect(p:Vec2,p2:Vec2,q:Vec2,q2:Vec2)->Option<f32>{
 let r=p2.sub(p);let s=q2.sub(q);let den=r.cross(s);if den.abs()<1e-9{return None;}
 let qp=q.sub(p);let t=qp.cross(s)/den;let u=qp.cross(r)/den;
 if (0.0..=1.0).contains(&t)&&(0.0..=1.0).contains(&u){Some(t)}else{None}}
/// Trim target curve against all others: remove spans between intersections.
pub fn trim_curve(curves:&Curves,target:usize)->Curves{
 let pts=&curves.curves[target];let cyclic=curves.cyclic[target];let n=pts.len();
 if n<2{return Curves{curves:vec![pts.clone()],cyclic:vec![cyclic]};}
 let segs=if cyclic{n}else{n-1};let mut cuts:Vec<(usize,f32)>=Vec::new();
 for i in 0..segs{for (oi,o) in curves.curves.iter().enumerate(){
   let on=o.len();if on<2{continue;}let osegs=if curves.cyclic[oi]{on}else{on-1};
   for j in 0..osegs{
     if oi==target&&(j==i||j==(i+1)%segs||i==(j+1)%segs){continue;}
     if let Some(t)=seg_intersect(pts[i],pts[(i+1)%n],o[j],o[(j+1)%on]){
       if t>1e-6&&t<1.0-1e-6{cuts.push((i,t));}}}}}
 if cuts.is_empty(){return Curves{curves:vec![pts.clone()],cyclic:vec![cyclic]};}
 let mut aug=Vec::new();let mut is_cut=Vec::new();
 for i in 0..segs{aug.push(pts[i]);is_cut.push(false);
  let mut ts:Vec<f32>=cuts.iter().filter(|c|c.0==i).map(|c|c.1).collect();
  ts.sort_by(|a,b|a.partial_cmp(b).unwrap());ts.dedup_by(|a,b|(*a-*b).abs()<1e-5);
  for t in ts{aug.push(pts[i].lerp(pts[(i+1)%n],t));is_cut.push(true);}}
 if !cyclic{aug.push(pts[n-1]);is_cut.push(false);}
 let total=if cyclic{aug.len()}else{aug.len()-1};
 let mut kept=Vec::new();let mut state=!cyclic;
 for i in 0..total{kept.push(state);if is_cut[(i+1)%aug.len()]{state=!state;}}
 // Split into kept runs.
 let mut out:Vec<Vec<Vec2>>=Vec::new();let mut cur:Vec<Vec2>=Vec::new();
 for i in 0..total{if kept[i]{if cur.is_empty(){cur.push(aug[i]);}cur.push(aug[(i+1)%aug.len()]);}
  else if cur.len()>1{out.push(std::mem::take(&mut cur));}else{cur.clear();}}
 if cur.len()>1{out.push(cur);}
 if out.is_empty(){return Curves::default();}
 let m=out.len();Curves{curves:out,cyclic:vec![false;m]}}
pub const TEST_CASES:&[&str]=&["trim_two_edges","trim_sub_edges","trim_plus_intersection","trim_t_intersection_to_corner","trim_t_intersection_line","trim_figure_eight","trim_no_geometry","trim_no_geometry_loop","trim_cyclical_corner","trim_no_geometry_edge_end_intersection","trim_no_geometry_cyclical_loop","trim_no_geometry_point_intersection","trim_no_geometry_self_intersection_degeneracy"];
#[cfg(test)]mod tests{use super::*;
 fn v(x:f32,y:f32)->Vec2{Vec2::new(x,y)}
 #[test]fn trim_plus_intersection(){
  let src=create_test_curves(vec![(vec![v(-1.0,0.0),v(1.0,0.0)],false),(vec![v(0.0,-1.0),v(0.0,1.0)],false)]);
  let dst=trim_curve(&src,0);assert_eq!(dst.curves_num(),1);assert!(!dst.cyclic[0]);
  expect_near_positions(&[v(-1.0,0.0),v(0.0,0.0)],&dst.curves[0]).unwrap();}
 #[test]fn trim_t_intersection_line(){
  let src=create_test_curves(vec![(vec![v(0.0,0.0),v(2.0,0.0)],false),(vec![v(1.0,0.0),v(1.0,1.0)],false)]);
  // Intersection at interior of target, endpoint of other: endpoint cut excluded
  // by t bounds on other segment? t=0.5 here, u=0 accepted -> span removed after.
  let dst=trim_curve(&src,0);assert_eq!(dst.curves_num(),1);}
 #[test]fn trim_no_geometry(){
  let src=create_test_curves(vec![(vec![v(0.0,0.0),v(1.0,0.0)],false),(vec![v(5.0,5.0),v(6.0,5.0)],false)]);
  let dst=trim_curve(&src,0);assert_eq!(dst.curves_num(),1);
  expect_near_positions(&[v(0.0,0.0),v(1.0,0.0)],&dst.curves[0]).unwrap();}
 #[test]fn trim_no_geometry_loop(){
  let sq=vec![v(0.0,0.0),v(1.0,0.0),v(1.0,1.0),v(0.0,1.0)];
  let src=create_test_curves(vec![(sq.clone(),true),(vec![v(5.0,5.0),v(6.0,5.0)],false)]);
  let dst=trim_curve(&src,0);assert!(dst.cyclic[0]);expect_near_positions(&sq,&dst.curves[0]).unwrap();}
 #[test]fn trim_two_edges(){
  // Target crossed twice: middle span removed, two stubs remain.
  let src=create_test_curves(vec![
   (vec![v(0.0,0.0),v(4.0,0.0)],false),
   (vec![v(1.0,-1.0),v(1.0,1.0)],false),
   (vec![v(3.0,-1.0),v(3.0,1.0)],false)]);
  let dst=trim_curve(&src,0);assert_eq!(dst.curves_num(),2);
  assert!(!dst.cyclic[0]&&!dst.cyclic[1]);}
 #[test]fn trim_cyclical_corner(){
  let sq=vec![v(0.0,0.0),v(2.0,0.0),v(2.0,2.0),v(0.0,2.0)];
  let src=create_test_curves(vec![(sq,true),(vec![v(1.0,-1.0),v(1.0,3.0)],false)]);
  let dst=trim_curve(&src,0);assert!(dst.curves_num()>=1);assert!(!dst.cyclic[0]);}}
