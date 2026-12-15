//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_segments_intern.hh` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_segments_intern.hh";
pub const ORIGINAL_LINES: u32 = 197;
pub const STATUS: &str = "written";

pub const BBOX_PADDING:i32=2;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Side{Start=0,End=1}
impl Side{pub fn index(self)->usize{self as usize}
  pub fn other(self)->Self{match self{Self::Start=>Self::End,Self::End=>Self::Start}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct IndexRange{pub start:i32,pub size:i32}
impl IndexRange{pub fn new(start:i32,size:i32)->Self{Self{start,size}}
  pub fn end(&self)->i32{self.start+self.size}
  pub fn contains(&self,i:i32)->bool{i>=self.start&&i<self.end()}}
/// Curve segment (point range) with end intersection points; may wrap past curve end.
#[derive(Clone,Debug,PartialEq)] pub struct Segment{pub curve:i32,pub src_points:IndexRange,
  pub points:[i32;2],pub full_wrap_loop:bool,pub intersection_factor:[f32;2],
  pub intersection_index:[i32;2]}
impl Default for Segment{fn default()->Self{Self{curve:-1,src_points:IndexRange::new(0,0),
  points:[-1,-1],full_wrap_loop:false,intersection_factor:[0.0,0.0],intersection_index:[-1,-1]}}}
impl Segment{
  pub fn from_curve(curve:i32,points:IndexRange,cyclic:bool)->Self{
    Self{curve,src_points:points,points:[points.start,points.end()-1],
      full_wrap_loop:cyclic,..Default::default()}}
  pub fn from_intersections(curve:i32,points:IndexRange,point_start:Option<i32>,
      point_end:Option<i32,factor_start:Option<f32>,factor_end:Option<f32>,
      inter_start:Option<i32>,inter_end:Option<i32>)->Self{
    Self{curve,src_points:points,
      points:[point_start.unwrap_or(points.start),point_end.unwrap_or(points.end()-1)],
      full_wrap_loop:false,
      intersection_factor:[factor_start.unwrap_or(0.0),factor_end.unwrap_or(0.0)],
      intersection_index:[inter_start.unwrap_or(-1),inter_end.unwrap_or(-1)]}}
  pub fn is_loop(&self)->bool{self.full_wrap_loop
    ||(self.points[1]>=self.src_points.end()&&self.src_points.size>0)}
  pub fn has_intersection(&self,side:Side)->bool{self.intersection_index[side.index()]>=0}
  pub fn edge(&self,side:Side)->(i32,i32){let p=self.points[side.index()];
    (self.wrap_index(p),self.wrap_index(p+1))}
  pub fn wrap_index(&self,i:i32)->i32{let n=self.src_points.size;
    if n<=0{return i;}self.src_points.start+(i-self.src_points.start).rem_euclid(n)}
  pub fn point_range(&self)->IndexRange{
    IndexRange::new(self.points[0],(self.points[1]-self.points[0]+1).max(0))}
  pub fn points_num(&self)->i32{self.point_range().size}
  pub fn foreach_point(&self,mut f:impl FnMut(i32,i64)){
    let range=self.point_range();
    for pos in 0..range.size as i64{f(self.wrap_index(range.start+pos as i32),pos);}}
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct IntersectionPoint{pub point_i:i32,pub point_j:i32,
  pub factor_i:f32,pub factor_j:f32,pub curve_i:i32,pub curve_j:i32,
  pub segment_index_i:[i32;2],pub segment_index_j:[i32;2]}
impl Default for IntersectionPoint{fn default()->Self{Self{point_i:-1,point_j:-1,factor_i:-1.0,
  factor_j:-1.0,curve_i:-1,curve_j:-1,segment_index_i:[-1,-1],segment_index_j:[-1,-1]}}}
impl IntersectionPoint{
  pub fn point_for_curve(&self,curve:i32)->i32{if curve==self.curve_i{self.point_i}else{self.point_j}}
  pub fn factor_for_curve(&self,curve:i32)->f32{if curve==self.curve_i{self.factor_i}else{self.factor_j}}
  pub fn parameter_for_curve(&self,curve:i32)->f32{
    self.point_for_curve(curve) as f32+self.factor_for_curve(curve)}
  pub fn other_curve(&self,curve:i32)->i32{if curve==self.curve_i{self.curve_j}else{self.curve_i}}}
pub fn create_intersection(point_i:i32,point_j:i32,factor_i:f32,factor_j:f32,
    curve_i:i32,curve_j:i32)->IntersectionPoint{
  IntersectionPoint{point_i,point_j,factor_i,factor_j,curve_i,curve_j,..Default::default()}}
pub type EncodedConnection=i32;
pub const SEGMENT_CONNECTION_NULL:EncodedConnection=0;
/// Side stored as sign; index shifted by one so segment zero is valid.
pub fn encode_index_and_side(index:i32,side:Side)->EncodedConnection{
  let v=index+1;match side{Side::Start=>v,Side::End=>-v}}
pub fn decode_index(encoded:EncodedConnection)->i32{encoded.abs()-1}
pub fn decode_side(encoded:EncodedConnection)->Side{
  if encoded<0{Side::End}else{Side::Start}}
pub type SegmentConnections=[EncodedConnection;2];
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Bounds{pub min:Vec2,pub max:Vec2}
impl Bounds{pub fn padded(&self,pad:f32)->Self{Self{
    min:Vec2{x:self.min.x-pad,y:self.min.y-pad},
    max:Vec2{x:self.max.x+pad,y:self.max.y+pad}}}
  pub fn overlaps(&self,o:&Self)->bool{self.min.x<=o.max.x&&o.min.x<=self.max.x
    &&self.min.y<=o.max.y&&o.min.y<=self.max.y}}
pub fn compute_bounding_boxes(points_by_curve:&[IndexRange],positions:&[Vec2])->Vec<Bounds>{
  points_by_curve.iter().map(|r|{let mut b=Bounds{min:Vec2{x:f32::MAX,y:f32::MAX},
    max:Vec2{x:f32::MIN,y:f32::MIN}};
    for i in r.start..r.end(){if let Some(p)=positions.get(i as usize){
      b.min.x=b.min.x.min(p.x);b.min.y=b.min.y.min(p.y);
      b.max.x=b.max.x.max(p.x);b.max.y=b.max.y.max(p.y);}}
    b.padded(BBOX_PADDING as f32)}).collect()}
/// Function declarations from the header, as a trait implemented by the
/// segments geometry module over its own curve stand-ins.
pub trait SegmentGeometry{
  fn cut_caps(&mut self,segments:&[Segment],reversed:&[bool],cyclic:&[bool]);
  fn find_intersections(&self,positions:&[Vec2],points_by_curve:&[IndexRange],
    cyclic:&[bool],visible:&[bool])->Vec<IntersectionPoint>;
  fn create_segments(&self,intersections:&[IntersectionPoint],
    points_by_curve:&[IndexRange],cyclic:&[bool])->Vec<Segment>;
  fn follow_connections(&self,segments:&[Segment],keep:&[bool],
    connections:&[SegmentConnections])->(Vec<Segment>,Vec<bool>,Vec<bool>);}
#[cfg(test)] mod tests{use super::*;
 #[test]fn encode_roundtrip(){for side in [Side::Start,Side::End]{
   let e=encode_index_and_side(0,side);assert_ne!(e,SEGMENT_CONNECTION_NULL);
   assert_eq!(decode_index(e),0);assert_eq!(decode_side(e),side);}}
 #[test]fn wrap_index(){let s=Segment::from_curve(0,IndexRange::new(10,4),true);
   assert_eq!(s.wrap_index(14),10);assert_eq!(s.wrap_index(9),13);assert!(s.is_loop());}
 #[test]fn intersection_params(){let i=create_intersection(2,5,0.25,0.5,0,1);
   assert_eq!(i.parameter_for_curve(1),5.5);assert_eq!(i.other_curve(0),1);}
 #[test]fn bbox_padding(){let pos=vec![Vec2{x:0.,y:0.},Vec2{x:10.,y:5.}];
   let b=compute_bounding_boxes(&[IndexRange::new(0,2)],&pos);
   assert_eq!(b[0].min.x,-2.0);assert_eq!(b[0].max.x,12.0);}
 #[test]fn foreach_wraps(){let mut s=Segment::from_curve(0,IndexRange::new(0,4),true);
   s.points=[3,5];let mut seen=vec![];s.foreach_point(|i,_|seen.push(i));
   assert_eq!(seen,vec![3,0,1]);}}
