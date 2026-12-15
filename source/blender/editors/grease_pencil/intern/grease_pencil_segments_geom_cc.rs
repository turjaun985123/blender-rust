//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_segments_geom.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_segments_geom.cc";
pub const ORIGINAL_LINES: u32 = 857;
pub const STATUS: &str = "written-partial: CurvesGeometry attribute propagation in cut_caps/follow reduced to point stand-ins; intersection, segment creation and connection following implemented";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn cross(self,o:Self)->f32{self.x*o.y-self.y*o.x}}
pub const BBOX_PADDING:f32=2.0;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Side{Start,End}
impl Side{pub fn index(self)->usize{self as usize}}
#[derive(Clone,Debug,PartialEq)] pub struct Segment{pub curve:i32,pub src_start:i32,pub src_size:i32,
  pub points:[i32;2],pub full_wrap_loop:bool,pub intersection_factor:[f32;2],
  pub intersection_index:[i32;2]}
impl Segment{pub fn is_loop(&self)->bool{self.full_wrap_loop||self.points[1]>=self.src_start+self.src_size}
  pub fn has_intersection(&self,side:Side)->bool{self.intersection_index[side.index()]>=0}
  pub fn wrap_index(&self,i:i32)->i32{if self.src_size<=0{return i;}
    self.src_start+(i-self.src_start).rem_euclid(self.src_size)}
  pub fn edge(&self,side:Side)->(i32,i32){let p=self.points[side.index()];
    (self.wrap_index(p),self.wrap_index(p+1))}
  pub fn points_num(&self)->i32{(self.points[1]-self.points[0]+1).max(0)}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct IntersectionPoint{pub point_i:i32,
  pub point_j:i32,pub factor_i:f32,pub factor_j:f32,pub curve_i:i32,pub curve_j:i32,
  pub segment_index_i:[i32;2],pub segment_index_j:[i32;2]}
impl IntersectionPoint{pub fn parameter_for_curve(&self,curve:i32)->f32{
  if curve==self.curve_i{self.point_i as f32+self.factor_i}
  else{self.point_j as f32+self.factor_j}}}
/// Intersection of segments ab and cd as (factor on ab, factor on cd).
pub fn get_intersection_distance(a:Vec2,b:Vec2,c:Vec2,d:Vec2)->Option<(f32,f32)>{
  let r=b.sub(a);let s=d.sub(c);let den=r.cross(s);
  if den.abs()<1e-9{return None;}
  let t=c.sub(a).cross(s)/den;let u=c.sub(a).cross(r)/den;
  if (0.0..=1.0).contains(&t)&&(0.0..=1.0).contains(&u){Some((t,u))}else{None}}
#[derive(Clone,Copy,Debug)] pub struct Bounds{pub min:Vec2,pub max:Vec2}
impl Bounds{pub fn overlaps(&self,o:&Self)->bool{self.min.x<=o.max.x&&o.min.x<=self.max.x
  &&self.min.y<=o.max.y&&o.min.y<=self.max.y}}
pub fn compute_bounding_boxes(offsets:&[(i32,i32)],positions:&[Vec2])->Vec<Bounds>{
  offsets.iter().map(|&(start,size)|{let mut b=Bounds{min:Vec2::new(f32::MAX,f32::MAX),
    max:Vec2::new(f32::MIN,f32::MIN)};
    for i in start..start+size{if let Some(p)=positions.get(i as usize){
      b.min.x=b.min.x.min(p.x);b.min.y=b.min.y.min(p.y);
      b.max.x=b.max.x.max(p.x);b.max.y=b.max.y.max(p.y);}}
    Bounds{min:b.min.sub(Vec2::new(BBOX_PADDING,BBOX_PADDING)),
           max:b.max.add(Vec2::new(BBOX_PADDING,BBOX_PADDING))}}).collect()}
pub fn find_intersections_between_all_curves(positions:&[Vec2],offsets:&[(i32,i32)],
    cyclic:&[bool],visible:&[bool])->Vec<IntersectionPoint>{
  let bbox=compute_bounding_boxes(offsets,positions);let mut out=Vec::new();
  let edges=|ci:usize|->Vec<(i32,Vec2,Vec2)>{let (start,size)=offsets[ci];let mut v=Vec::new();
    let count=if cyclic.get(ci).copied().unwrap_or(false){size}else{size-1};
    for k in 0..count.max(0){let i=start+k;let j=start+(k+1)%size.max(1);
      if let (Some(a),Some(b))=(positions.get(i as usize),positions.get(j as usize)){
        v.push((i,*a,*b));}}v};
  for i in 0..offsets.len(){if !visible.get(i).copied().unwrap_or(true){continue;}
    for j in i..offsets.len(){if !visible.get(j).copied().unwrap_or(true){continue;}
      if !bbox[i].overlaps(&bbox[j]){continue;}
      for (pi,a,b) in edges(i){for (pj,c,d) in edges(j){
        if i==j&&(pi-pj).abs()<=1{continue;}
        if let Some((fi,fj))=get_intersection_distance(a,b,c,d){
          // Skip intersections exactly at shared endpoints of same curve.
          if i==j&&(fi<1e-6||fi>1.0-1e-6){continue;}
          out.push(IntersectionPoint{point_i:pi,point_j:pj,factor_i:fi,factor_j:fj,
            curve_i:i as i32,curve_j:j as i32,..Default::default()});}}}}}
  out}
pub fn store_segment_map_on_intersections(segments:&[Segment],
    intersections:&mut [IntersectionPoint]){
  for (si,seg) in segments.iter().enumerate(){
    for side in [Side::Start,Side::End]{let idx=seg.intersection_index[side.index()];
      if idx>=0{if let Some(inter)=intersections.get_mut(idx as usize){
        if inter.curve_i==seg.curve{inter.segment_index_i[side.index()]=si as i32;}
        if inter.curve_j==seg.curve{inter.segment_index_j[side.index()]=si as i32;}}}}}}
/// Split one curve at its intersection parameters into segments.
pub fn create_segments_single_curve(curve:i32,offset:(i32,i32),cyclic:bool,
    intersections:&[IntersectionPoint])->Vec<Segment>{
  let (start,size)=offset;if size<2{return Vec::new();}
  let mut params:Vec<(f32,i32)>=intersections.iter().enumerate()
    .filter(|(_,x)|x.curve_i==curve||x.curve_j==curve)
    .map(|(idx,x)|(x.parameter_for_curve(curve),idx as i32)).collect();
  params.sort_by(|a,b|a.0.partial_cmp(&b.0).unwrap());
  params.dedup_by(|a,b|(a.0-b.0).abs()<1e-6);
  if params.is_empty(){return vec![Segment{curve,src_start:start,src_size:size,
    points:[start,start+size-1],full_wrap_loop:cyclic,
    intersection_factor:[0.0,0.0],intersection_index:[-1,-1]}];}
  let mut segments=Vec::new();
  let bounds:Vec<(f32,i32)>=if cyclic{params.clone()}
    else{let mut v=vec![(start as f32,-1)];v.extend(params.clone());
      v.push(((start+size-1) as f32,-1));v};
  let count=if cyclic{bounds.len()}else{bounds.len()-1};
  for k in 0..count{let (p0,i0)=bounds[k];let (p1,i1)=bounds[(k+1)%bounds.len()];
    let end_param=if cyclic&&k+1==bounds.len(){p1+size as f32}else{p1};
    segments.push(Segment{curve,src_start:start,src_size:size,
      points:[p0.floor() as i32,end_param.ceil() as i32-1],
      full_wrap_loop:false,
      intersection_factor:[p0-p0.floor(),p1-p1.floor()],
      intersection_index:[i0,i1]});}
  segments}
pub fn create_segments_from_intersections(offsets:&[(i32,i32)],cyclic:&[bool],
    intersections:&[IntersectionPoint])->(Vec<Segment>,Vec<i32>){
  let mut all=Vec::new();let mut per_curve=Vec::new();
  for (ci,&off) in offsets.iter().enumerate(){
    let segs=create_segments_single_curve(ci as i32,off,
      cyclic.get(ci).copied().unwrap_or(false),intersections);
    per_curve.push(segs.len() as i32);all.extend(segs);}
  (all,per_curve)}
pub type EncodedConnection=i32;
pub fn encode_index_and_side(index:i32,side:Side)->EncodedConnection{
  let v=index+1;match side{Side::Start=>v,Side::End=>-v}}
pub fn decode_index(encoded:EncodedConnection)->i32{encoded.abs()-1}
pub fn decode_side(encoded:EncodedConnection)->Side{if encoded<0{Side::End}else{Side::Start}}
/// Connect segment ends sharing an intersection point.
pub fn create_connections(segments:&[Segment],keep:&[bool])->Vec<[EncodedConnection;2]>{
  let mut conns=vec![[0,0];segments.len()];
  for i in 0..segments.len(){if !keep.get(i).copied().unwrap_or(true){continue;}
    for side in [Side::Start,Side::End]{
      let inter=segments[i].intersection_index[side.index()];if inter<0{continue;}
      for j in 0..segments.len(){if j==i||!keep.get(j).copied().unwrap_or(true){continue;}
        for oside in [Side::Start,Side::End]{
          if segments[j].intersection_index[oside.index()]==inter{
            conns[i][side.index()]=encode_index_and_side(j as i32,oside);}}}}}
  conns}
/// Follow connections to assemble joined segment chains.
pub fn follow_segment_connections(segments:&[Segment],keep:&[bool],
    connections:&[[EncodedConnection;2]])->Vec<Vec<(usize,bool)>>{
  let mut visited=vec![false;segments.len()];let mut chains=Vec::new();
  for start in 0..segments.len(){
    if visited[start]||!keep.get(start).copied().unwrap_or(true){continue;}
    let mut chain=vec![(start,false)];visited[start]=true;
    let mut current=start;let mut exit_side=Side::End;
    loop{let encoded=connections[current][exit_side.index()];
      if encoded==0{break;}
      let next=decode_index(encoded) as usize;
      if next>=segments.len()||visited[next]{break;}
      let entry=decode_side(encoded);
      chain.push((next,entry==Side::End));visited[next]=true;
      current=next;exit_side=if entry==Side::Start{Side::End}else{Side::Start};}
    chains.push(chain);}
  chains}
/// Trim cap points: drop first/last point of non-cyclic joined curves.
pub fn cut_caps(curves:&mut Vec<Vec<Vec2>>,cyclic:&[bool])->usize{let mut removed=0;
  for (i,curve) in curves.iter_mut().enumerate(){
    if cyclic.get(i).copied().unwrap_or(false)||curve.len()<=2{continue;}
    curve.remove(0);curve.pop();removed+=2;}
  removed}
pub fn check_and_join_segments(segments:&[Segment],keep:&[bool])->Vec<Vec<(usize,bool)>>{
  let conns=create_connections(segments,keep);
  follow_segment_connections(segments,keep,&conns)}
#[cfg(test)] mod tests{use super::*;
 #[test]fn crossing(){let pos=vec![Vec2::new(0.,0.),Vec2::new(2.,2.),
     Vec2::new(0.,2.),Vec2::new(2.,0.)];
   let inters=find_intersections_between_all_curves(&pos,&[(0,2),(2,2)],&[false,false],&[true,true]);
   assert_eq!(inters.len(),1);assert!((inters[0].factor_i-0.5).abs()<1e-6);}
 #[test]fn split_at_intersection(){let pos=vec![Vec2::new(0.,0.),Vec2::new(2.,0.),
     Vec2::new(1.,-1.),Vec2::new(1.,1.)];
   let inters=find_intersections_between_all_curves(&pos,&[(0,2),(2,2)],&[false,false],&[true,true]);
   let (segs,per)=create_segments_from_intersections(&[(0,2),(2,2)],&[false,false],&inters);
   assert_eq!(per,vec![2,2]);assert_eq!(segs.len(),4);}
 #[test]fn connections_join(){let pos=vec![Vec2::new(0.,0.),Vec2::new(2.,0.),
     Vec2::new(1.,-1.),Vec2::new(1.,1.)];
   let inters=find_intersections_between_all_curves(&pos,&[(0,2),(2,2)],&[false,false],&[true,true]);
   let (segs,_)=create_segments_from_intersections(&[(0,2),(2,2)],&[false,false],&inters);
   let chains=check_and_join_segments(&segs,&[true,true,true,true]);
   assert!(chains.iter().any(|c|c.len()>1));}
 #[test]fn no_intersection_parallel(){assert!(get_intersection_distance(
   Vec2::new(0.,0.),Vec2::new(1.,0.),Vec2::new(0.,1.),Vec2::new(1.,1.)).is_none());}}
