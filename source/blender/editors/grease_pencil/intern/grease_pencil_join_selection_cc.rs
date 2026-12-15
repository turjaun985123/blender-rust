// Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_join_selection.cc` (upstream 7d892b4e).
// Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_join_selection.cc";
pub const ORIGINAL_LINES: u32 = 629;
pub const STATUS: &str = "written-partial: RNA enum/operator registration and depsgraph tagging recorded as actions; full attribute-domain copying reduced to point/handle/color stand-ins";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn dist(self,o:Self)->f32{let d=Vec3::new(self.x-o.x,self.y-o.y,self.z-o.z);
   (d.x*d.x+d.y*d.y+d.z*d.z).sqrt()}}
#[derive(Clone,Debug,Default)] pub struct Curve{pub points:Vec<Vec3>,pub selected:Vec<bool>,
  pub handle_left:Vec<Vec3>,pub handle_right:Vec<Vec3>,pub cyclic:bool,pub material:i32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ActionOnNextRange{Nothing,ReverseExisting,ReverseAddition,ReverseBoth}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ActiveLayerBehavior{JoinStrokes,SplitAndCopy,SplitPoints}
impl ActiveLayerBehavior{pub fn identifier(self)->&'static str{match self{
  Self::JoinStrokes=>"JOINSTROKES",Self::SplitAndCopy=>"SPLITCOPY",Self::SplitPoints=>"SPLITPOINTS"}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct PointsRange{pub curve:usize,pub start:usize,pub end:usize}
impl PointsRange{pub fn len(&self)->usize{self.end.saturating_sub(self.start)}
  pub fn is_full_curve(&self,curve:&Curve)->bool{self.start==0&&self.end>=curve.points.len()}}
/// Contiguous selected runs per curve; cyclic curves merge wrap-around runs.
pub fn retrieve_selection_ranges(curves:&[Curve])->Vec<PointsRange>{
  let mut out=Vec::new();
  for (ci,c) in curves.iter().enumerate(){let n=c.points.len();let mut i=0;
    while i<n{if c.selected.get(i).copied().unwrap_or(false){let s=i;
      while i<n&&c.selected.get(i).copied().unwrap_or(false){i+=1;}
      out.push(PointsRange{curve:ci,start:s,end:i});}else{i+=1;}}
    if c.cyclic&&out.len()>=2{let last=*out.last().unwrap();let first_idx=out.iter().position(|r|r.curve==ci).unwrap();
      let first=out[first_idx];
      if first.start==0&&last.end==n&&first_idx!=out.len()-1{
        // Represent wrap as one range extending past end (indices wrap on copy).
        out[first_idx]=PointsRange{curve:ci,start:last.start,end:n+first.end};
        out.pop();}}}
  out}
pub fn range_points(curve:&Curve,range:PointsRange,reverse:bool)->Vec<Vec3>{
  let n=curve.points.len();if n==0{return Vec::new();}
  let mut pts:Vec<Vec3>=(range.start..range.end).map(|i|curve.points[i%n]).collect();
  if reverse{pts.reverse();}pts}
pub fn swap_handle_attributes(left:&mut [Vec3],right:&mut [Vec3]){
  for (l,r) in left.iter_mut().zip(right.iter_mut()){std::mem::swap(l,r);}}
pub fn reverse_points(curve:&mut Curve,start:usize,end:usize){
  let end=end.min(curve.points.len());if end<=start{return;}
  curve.points[start..end].reverse();
  if curve.handle_left.len()>=end{curve.handle_left[start..end].reverse();}
  if curve.handle_right.len()>=end{curve.handle_right[start..end].reverse();}
  let (left_end, right_end) = (end.min(curve.handle_left.len()),
                               end.min(curve.handle_right.len()));
  swap_handle_attributes(&mut curve.handle_left[start..left_end],
                         &mut curve.handle_right[start..right_end]);}
fn endpoints(curves:&[Curve],r:PointsRange)->(Vec3,Vec3){
  let pts=range_points(&curves[r.curve],r,false);
  (*pts.first().unwrap_or(&Vec3::default()),*pts.last().unwrap_or(&Vec3::default()))}
/// Greedy nearest-endpoint ordering; returns (range, reversed) sequence.
pub fn order_ranges(curves:&[Curve],ranges:&[PointsRange])->Vec<(PointsRange,bool)>{
  let mut remaining:Vec<PointsRange>=ranges.to_vec();let mut out=Vec::new();
  if remaining.is_empty(){return out;}
  let first=remaining.remove(0);out.push((first,false));
  while !remaining.is_empty(){
    let (lr,rev)=*out.last().unwrap();let (ls,le)=endpoints(curves,lr);
    let tail=if rev{ls}else{le};
    let mut best=(0usize,false,f32::MAX);
    for (i,r) in remaining.iter().enumerate(){let (s,e)=endpoints(curves,*r);
      if tail.dist(s)<best.2{best=(i,false,tail.dist(s));}
      if tail.dist(e)<best.2{best=(i,true,tail.dist(e));}}
    let r=remaining.remove(best.0);out.push((r,best.1));}
  out}
pub fn action_for(tail:Vec3,next_start:Vec3,next_end:Vec3)->ActionOnNextRange{
  if tail.dist(next_end)<tail.dist(next_start){ActionOnNextRange::ReverseAddition}else{ActionOnNextRange::Nothing}}
/// Build the joined stroke from selected ranges.
pub fn join_selection(curves:&[Curve],behavior:ActiveLayerBehavior)->Option<Curve>{
  let ranges=retrieve_selection_ranges(curves);
  if ranges.is_empty(){return None;}
  if behavior==ActiveLayerBehavior::SplitPoints&&ranges.iter().all(|r|r.len()<2){return None;}
  let ordered=order_ranges(curves,&ranges);
  let mut points=Vec::new();let mut material=0;
  for (idx,(r,rev)) in ordered.iter().enumerate(){
    material=curves[r.curve].material;
    let pts=range_points(&curves[r.curve],*r,*rev);
    for (k,p) in pts.into_iter().enumerate(){
      // Drop duplicated junction point when ranges touch.
      if idx>0&&k==0&&points.last().is_some_and(|q:&Vec3|q.dist(p)<1e-6){continue;}
      points.push(p);}}
  if points.len()<2{return None;}
  let n=points.len();
  Some(Curve{selected:vec![true;n],handle_left:points.clone(),handle_right:points.clone(),
    points,cyclic:false,material})}
pub fn clear_selection(curves:&mut [Curve]){for c in curves{for s in &mut c.selected{*s=false;}}}
/// Remove selected points (SplitPoints/SplitAndCopy source cleanup).
pub fn remove_selected_points(curves:&mut Vec<Curve>)->usize{let mut removed=0;
  for c in curves.iter_mut(){let mut i=0;
    while i<c.points.len(){if c.selected.get(i).copied().unwrap_or(false){
      c.points.remove(i);if i<c.selected.len(){c.selected.remove(i);}
      if i<c.handle_left.len(){c.handle_left.remove(i);}
      if i<c.handle_right.len(){c.handle_right.remove(i);}removed+=1;}else{i+=1;}}}
  curves.retain(|c|c.points.len()>=2||c.cyclic);removed}
pub fn append_strokes(dst:&mut Vec<Curve>,other:Vec<Curve>){dst.extend(other);}
pub fn exec_join(curves:&mut Vec<Curve>,behavior:ActiveLayerBehavior)->Vec<String>{
  let Some(joined)=join_selection(curves,behavior)else{return vec!["report:no selection".into()]};
  match behavior{
    ActiveLayerBehavior::JoinStrokes=>{remove_selected_points(curves);}
    ActiveLayerBehavior::SplitPoints=>{remove_selected_points(curves);}
    ActiveLayerBehavior::SplitAndCopy=>{clear_selection(curves);}}
  curves.push(joined);
  vec!["tag:depsgraph".into(),"undo:Join Selection".into()]}
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str}
pub const OPERATORS:&[OperatorDef]=&[OperatorDef{idname:"GREASE_PENCIL_OT_join_selection",
  name:"Join Selection",description:"New stroke from selected points/strokes"}];
#[cfg(test)] mod tests{use super::*;
 fn curve(pts:&[(f32,f32)],sel:&[bool])->Curve{Curve{points:pts.iter().map(|p|Vec3::new(p.0,p.1,0.)).collect(),
   selected:sel.to_vec(),handle_left:vec![],handle_right:vec![],cyclic:false,material:0}}
 #[test]fn ranges(){let c=curve(&[(0.,0.),(1.,0.),(2.,0.),(3.,0.)],&[true,true,false,true]);
   assert_eq!(retrieve_selection_ranges(&[c]).len(),2);}
 #[test]fn join_reverses_nearest(){let a=curve(&[(0.,0.),(1.,0.)],&[true,true]);
   let b=curve(&[(3.,0.),(2.,0.)],&[true,true]);
   let j=join_selection(&[a,b],ActiveLayerBehavior::JoinStrokes).unwrap();
   assert_eq!(j.points.iter().map(|p|p.x).collect::<Vec<_>>(),vec![0.,1.,2.,3.]);}
 #[test]fn split_copy_keeps_source(){let mut cs=vec![curve(&[(0.,0.),(1.,0.),(2.,0.)],&[true,true,false])];
   exec_join(&mut cs,ActiveLayerBehavior::SplitAndCopy);assert_eq!(cs.len(),2);assert_eq!(cs[0].points.len(),3);}
 #[test]fn cyclic_wrap_range(){let mut c=curve(&[(0.,0.),(1.,0.),(2.,0.),(3.,0.)],&[true,false,false,true]);
   c.cyclic=true;let r=retrieve_selection_ranges(&[c]);assert_eq!(r.len(),1);assert_eq!(r[0].len(),2);}}
