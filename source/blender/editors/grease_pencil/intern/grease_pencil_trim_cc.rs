//! Rust conversion of `source/blender/editors/grease_pencil/intern/grease_pencil_trim.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_trim.cc";
pub const ORIGINAL_LINES: u32 = 600;
pub const STATUS: &str = "written-partial: lasso modal operator and screen-space projection recorded as actions; trim operates on 2D polylines instead of full CurvesGeometry attributes";

#[derive(Clone,Copy,Debug,PartialEq)]pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn cross(self,o:Self)->f32{self.x*o.y-self.y*o.x}pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
 pub fn length(self)->f32{self.dot(self).sqrt()}pub fn lerp(self,o:Self,t:f32)->Self{self.add(o.sub(self).scale(t))}}
#[derive(Clone,Debug,PartialEq)]pub struct Stroke{pub points:Vec<Vec2>,pub cyclic:bool,pub radius:Vec<f32>,pub opacity:Vec<f32>}
impl Stroke{pub fn new(points:Vec<Vec2>,cyclic:bool)->Self{let n=points.len();Self{points,cyclic,radius:vec![1.0;n],opacity:vec![1.0;n]}}}
#[derive(Clone,Copy,Debug)]pub struct InterpolatePoint{pub pos:Vec2,pub radius:f32,pub opacity:f32}
pub fn interpolate(a:&Stroke,i:usize,j:usize,t:f32)->InterpolatePoint{
 InterpolatePoint{pos:a.points[i].lerp(a.points[j],t),radius:a.radius[i]+(a.radius[j]-a.radius[i])*t,opacity:a.opacity[i]+(a.opacity[j]-a.opacity[i])*t}}
/// Segment-segment intersection parameter along first segment.
pub fn segment_intersection(p:Vec2,p2:Vec2,q:Vec2,q2:Vec2)->Option<(f32,f32)>{
 let r=p2.sub(p);let s=q2.sub(q);let den=r.cross(s);if den.abs()<1e-9{return None;}
 let qp=q.sub(p);let t=qp.cross(s)/den;let u=qp.cross(r)/den;
 if (0.0..=1.0).contains(&t)&&(0.0..=1.0).contains(&u){Some((t,u))}else{None}}
pub fn point_in_lasso(pt:Vec2,lasso:&[Vec2])->bool{
 if lasso.len()<3{return false;}let mut inside=false;let mut j=lasso.len()-1;
 for i in 0..lasso.len(){let a=lasso[i];let b=lasso[j];
  if (a.y>pt.y)!=(b.y>pt.y)&&pt.x<(b.x-a.x)*(pt.y-a.y)/(b.y-a.y)+a.x{inside=!inside;}j=i;}inside}
pub fn check_line_segment_lasso_intersection(a:Vec2,b:Vec2,lasso:&[Vec2])->bool{
 if point_in_lasso(a,lasso)||point_in_lasso(b,lasso){return true;}
 (0..lasso.len()).any(|i|segment_intersection(a,b,lasso[i],lasso[(i+1)%lasso.len()]).is_some())}
pub fn check_segments_in_lasso(stroke:&Stroke,lasso:&[Vec2])->Vec<bool>{
 let n=stroke.points.len();if n<2{return vec![];}
 let segs=if stroke.cyclic{n}else{n-1};
 (0..segs).map(|i|check_line_segment_lasso_intersection(stroke.points[i],stroke.points[(i+1)%n],lasso)).collect()}
/// Split a stroke at sorted cut parameters per segment, keeping kept spans.
pub fn create_curves_from_segments(stroke:&Stroke,kept:&[bool])->Vec<Stroke>{
 let mut out=Vec::new();let mut cur:Vec<usize>=Vec::new();let n=stroke.points.len();
 let segs=if stroke.cyclic{n}else{n.saturating_sub(1)};
 for i in 0..segs{if kept.get(i).copied().unwrap_or(false){
   if cur.is_empty(){cur.push(i);}cur.push((i+1)%n);
  }else if cur.len()>1{out.push(sub_stroke(stroke,&cur));cur.clear();}else{cur.clear();}}
 if cur.len()>1{
   if stroke.cyclic&&!out.is_empty()&&kept.first().copied().unwrap_or(false){
     // Wrap-joined span: prepend tail to first curve when contiguous.
     let tail=sub_stroke(stroke,&cur);let first=out.remove(0);
     let mut pts=tail.points;pts.extend(first.points.into_iter().skip(1));
     let mut r=tail.radius;r.extend(first.radius.into_iter().skip(1));
     let mut o=tail.opacity;o.extend(first.opacity.into_iter().skip(1));
     out.insert(0,Stroke{points:pts,cyclic:false,radius:r,opacity:o});
   }else{out.push(sub_stroke(stroke,&cur));}}
 out}
fn sub_stroke(s:&Stroke,idx:&[usize])->Stroke{Stroke{points:idx.iter().map(|&i|s.points[i]).collect(),cyclic:false,
 radius:idx.iter().map(|&i|s.radius[i]).collect(),opacity:idx.iter().map(|&i|s.opacity[i]).collect()}}
/// Insert intersection points with all other strokes, return augmented stroke
/// plus segment keep-mask (segment midpoint not inside any closed other stroke
/// is approximated by caller-supplied removal test).
pub fn trim_curve_segments(strokes:&[Stroke],target:usize)->Vec<Stroke>{
 let s=&strokes[target];let n=s.points.len();if n<2{return vec![s.clone()];}
 // Collect cuts: (segment, t)
 let mut cuts:Vec<(usize,f32)>=Vec::new();
 let segs=if s.cyclic{n}else{n-1};
 for i in 0..segs{for (oi,o) in strokes.iter().enumerate(){if oi==target{continue;}
   let on=o.points.len();if on<2{continue;}let osegs=if o.cyclic{on}else{on-1};
   for j in 0..osegs{if let Some((t,_))=segment_intersection(s.points[i],s.points[(i+1)%n],o.points[j],o.points[(j+1)%on]){
     if t>1e-6&&t<1.0-1e-6{cuts.push((i,t));}}}}}
 if cuts.is_empty(){return vec![s.clone()];}
 // Build augmented polyline with cut flags between consecutive points.
 let mut pts=Vec::new();let mut rad=Vec::new();let mut opa=Vec::new();let mut is_cut=Vec::new();
 for i in 0..segs{
   pts.push(s.points[i]);rad.push(s.radius[i]);opa.push(s.opacity[i]);is_cut.push(false);
   let mut ts:Vec<f32>=cuts.iter().filter(|c|c.0==i).map(|c|c.1).collect();
   ts.sort_by(|a,b|a.partial_cmp(b).unwrap());ts.dedup_by(|a,b|(*a-*b).abs()<1e-5);
   for t in ts{let ip=interpolate(s,i,(i+1)%n,t);pts.push(ip.pos);rad.push(ip.radius);opa.push(ip.opacity);is_cut.push(true);}}
 if !s.cyclic{pts.push(s.points[n-1]);rad.push(s.radius[n-1]);opa.push(s.opacity[n-1]);is_cut.push(false);}
 // Alternate kept/removed between cuts: span containing first point kept if
 // it starts at an endpoint; upstream removes spans between intersections.
 // Rule: toggle at each cut, starting kept for open stroke endpoint span,
 // removed for cyclic (no endpoint anchor).
 let mut kept_seg=Vec::new();let mut state=!s.cyclic;
 let total=if s.cyclic{pts.len()}else{pts.len()-1};
 for i in 0..total{kept_seg.push(state);let nxt=(i+1)%pts.len();if is_cut[nxt]{state=!state;}}
 let aug=Stroke{points:pts,cyclic:s.cyclic,radius:rad,opacity:opa};
 create_curves_from_segments(&aug,&kept_seg)}
pub fn trim_curve_segment_ends(strokes:&[Stroke],target:usize,lasso:&[Vec2])->Vec<Stroke>{
 let s=&strokes[target];let inside=check_segments_in_lasso(s,lasso);
 if inside.iter().all(|&k|!k){return vec![s.clone()];}
 let kept:Vec<bool>=inside.iter().map(|k|!k).collect();create_curves_from_segments(s,&kept)}
#[derive(Clone,Debug,PartialEq)]pub enum Action{TagGeometry,Notifier(&'static str),UndoPush}
pub fn execute_trim_on_drawing(strokes:&mut Vec<Stroke>,lasso:&[Vec2])->Vec<Action>{
 let orig=strokes.clone();let mut out=Vec::new();
 for i in 0..orig.len(){
   if lasso.len()>=3&&check_segments_in_lasso(&orig[i],lasso).iter().any(|&k|k){
     out.extend(trim_curve_segment_ends(&orig,i,lasso));
   }else{out.extend(trim_curve_segments(&orig,i));}}
 *strokes=out;vec![Action::TagGeometry,Action::UndoPush]}
pub fn stroke_trim_execute(strokes:&mut Vec<Stroke>,lasso:&[Vec2])->bool{
 if strokes.is_empty(){return false;}execute_trim_on_drawing(strokes,lasso);true}
pub fn grease_pencil_stroke_trim_exec(strokes:&mut Vec<Stroke>,lasso:&[Vec2])->(&'static str,Vec<Action>){
 if stroke_trim_execute(strokes,lasso){("FINISHED",vec![Action::Notifier("NC_GEOM|ND_DATA")])}else{("CANCELLED",vec![])}}
#[derive(Clone,Debug)]pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str,pub flag:&'static str,pub poll:&'static str}
pub const GREASE_PENCIL_OT_STROKE_TRIM:OperatorDef=OperatorDef{idname:"GREASE_PENCIL_OT_stroke_trim",name:"Grease Pencil Trim",description:"Delete stroke points in between intersecting strokes",flag:"OPTYPE_UNDO|OPTYPE_REGISTER",poll:"editable_grease_pencil"};
pub fn operatortypes()->&'static[OperatorDef]{std::slice::from_ref(&GREASE_PENCIL_OT_STROKE_TRIM)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn plus_trim(){let h=Stroke::new(vec![Vec2::new(-1.0,0.0),Vec2::new(1.0,0.0)],false);
  let v=Stroke::new(vec![Vec2::new(0.0,-1.0),Vec2::new(0.0,1.0)],false);
  let out=trim_curve_segments(&[h,v],0);assert_eq!(out.len(),1);assert!((out[0].points.last().unwrap().x).abs()<1e-5);}
 #[test]fn lasso(){assert!(point_in_lasso(Vec2::new(0.5,0.5),&[Vec2::new(0.0,0.0),Vec2::new(1.0,0.0),Vec2::new(1.0,1.0),Vec2::new(0.0,1.0)]));}}
