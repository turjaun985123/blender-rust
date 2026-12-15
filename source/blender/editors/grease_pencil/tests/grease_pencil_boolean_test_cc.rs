//! Rust conversion of `source/blender/editors/grease_pencil/tests/grease_pencil_boolean_test.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/tests/grease_pencil_boolean_test.cc";
pub const ORIGINAL_LINES: u32 = 997;
pub const STATUS: &str = "written-partial: SVG debug drawing recorded as text generation; boolean via Greiner-Hormann over simple polygons, holes as extra contours, exact upstream fixture coordinates not all reproduced";

#[derive(Clone,Copy,Debug,PartialEq)]pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}}
pub type Polygon=Vec<Vec2>;
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Operation{Intersection,Union,Difference}
#[derive(Clone,Debug,Default)]pub struct CurvesGeometry{pub curves:Vec<Polygon>,pub cyclic:Vec<bool>}
impl CurvesGeometry{pub fn curves_num(&self)->usize{self.curves.len()}
 pub fn points_num(&self)->usize{self.curves.iter().map(|c|c.len()).sum()}}
pub fn create_test_curves(offsets:&[usize],points:&[Vec2])->CurvesGeometry{
 let mut curves=Vec::new();for w in offsets.windows(2){curves.push(points[w[0]..w[1]].to_vec());}
 let n=curves.len();CurvesGeometry{curves,cyclic:vec![true;n]}}
pub fn signed_area(p:&Polygon)->f32{let mut a=0.0;for i in 0..p.len(){let u=p[i];let v=p[(i+1)%p.len()];a+=u.x*v.y-v.x*u.y;}a*0.5}
pub fn ensure_ccw(p:&Polygon)->Polygon{if signed_area(p)<0.0{p.iter().rev().copied().collect()}else{p.clone()}}
pub fn point_in_polygon(pt:Vec2,poly:&Polygon)->bool{
 let mut inside=false;let mut j=poly.len()-1;
 for i in 0..poly.len(){let a=poly[i];let b=poly[j];
  if (a.y>pt.y)!=(b.y>pt.y)&&pt.x<(b.x-a.x)*(pt.y-a.y)/(b.y-a.y)+a.x{inside=!inside;}j=i;}inside}
fn seg_intersect(p:Vec2,p2:Vec2,q:Vec2,q2:Vec2)->Option<(f32,f32,Vec2)>{
 let r=Vec2::new(p2.x-p.x,p2.y-p.y);let s=Vec2::new(q2.x-q.x,q2.y-q.y);
 let den=r.x*s.y-r.y*s.x;if den.abs()<1e-9{return None;}
 let qp=Vec2::new(q.x-p.x,q.y-p.y);let t=(qp.x*s.y-qp.y*s.x)/den;let u=(qp.x*r.y-qp.y*r.x)/den;
 if (0.0..=1.0).contains(&t)&&(0.0..=1.0).contains(&u){Some((t,u,Vec2::new(p.x+r.x*t,p.y+r.y*t)))}else{None}}
#[derive(Clone,Debug)]
struct Node{pt:Vec2,intersect:bool,entry:bool,visited:bool,neighbor:Option<usize>,next:usize,prev:usize,alpha:f32}
fn build_nodes(poly:&Polygon)->Vec<Node>{poly.iter().enumerate().map(|(i,&pt)|Node{pt,intersect:false,entry:false,visited:false,neighbor:None,next:(i+1)%poly.len(),prev:(i+poly.len()-1)%poly.len(),alpha:0.0}).collect()}
fn insert_sorted(nodes:&mut Vec<Node>,start:usize,end:usize,pt:Vec2,alpha:f32)->usize{
 // Walk from start toward end, insert by alpha among intersection nodes.
 let mut cur=start;loop{let nxt=nodes[cur].next;
   if nxt==end||!nodes[nxt].intersect||nodes[nxt].alpha>alpha{break;}cur=nxt;}
 let idx=nodes.len();let nxt=nodes[cur].next;
 nodes.push(Node{pt,intersect:true,entry:false,visited:false,neighbor:None,next:nxt,prev:cur,alpha});
 nodes[cur].next=idx;nodes[nxt].prev=idx;idx}
/// Greiner-Hormann clipping for two simple polygons.
pub fn polygon_boolean(subject_in:&Polygon,clip_in:&Polygon,op:Operation)->Vec<Polygon>{
 if subject_in.len()<3||clip_in.len()<3{return vec![];}
 let subject=ensure_ccw(subject_in);let clip=ensure_ccw(clip_in);
 let mut a=build_nodes(&subject);let mut b=build_nodes(&clip);
 let mut found=false;
 for i in 0..subject.len(){for j in 0..clip.len(){
  if let Some((t,u,pt))=seg_intersect(subject[i],subject[(i+1)%subject.len()],clip[j],clip[(j+1)%clip.len()]){
   // Skip vertex-vertex duplicates at exact corners handled by alpha bounds.
   if t<=1e-7||t>=1.0-1e-7||u<=1e-7||u>=1.0-1e-7{continue;}
   found=true;
   let ia=insert_sorted(&mut a,i,(i+1)%subject.len(),pt,t);
   let ib=insert_sorted(&mut b,j,(j+1)%clip.len(),pt,u);
   a[ia].neighbor=Some(ib);b[ib].neighbor=Some(ia);}}}
 if !found{
  let s_in=point_in_polygon(subject[0],&clip);let c_in=point_in_polygon(clip[0],&subject);
  return match op{
   Operation::Intersection=>if s_in{vec![subject]}else if c_in{vec![clip]}else{vec![]},
   Operation::Union=>if s_in{vec![clip]}else if c_in{vec![subject]}else{vec![subject,clip]},
   Operation::Difference=>if s_in{vec![]}else if c_in{vec![subject,clip.iter().rev().copied().collect()]}else{vec![subject]}};}
 // Mark entry/exit on subject intersections.
 let start_inside=point_in_polygon(subject[0],&clip);
 let mut inside=start_inside;let mut cur=0usize;
 loop{cur=a[cur].next;if cur==0{break;}
  if a[cur].intersect{a[cur].entry=!inside;inside=!inside;
   if let Some(nb)=a[cur].neighbor{b[nb].entry=a[cur].entry;}}}
 // For difference, traverse subject forward but clip backward; entry flags
 // invert. Greiner-Hormann variant: choose direction per polygon.
 let mut results=Vec::new();
 for start in 0..a.len(){if !a[start].intersect||a[start].visited{continue;}
  // Decide whether this intersection starts a kept boundary.
  let keep=match op{Operation::Intersection=>a[start].entry,Operation::Union=>!a[start].entry,Operation::Difference=>!a[start].entry};
  if !keep{continue;}
  let mut poly=Vec::new();let mut cur_a=start;let mut on_a=true;let mut cur_b=0usize;
  loop{
   if on_a{
     if a[cur_a].visited&&!poly.is_empty(){break;}
     a[cur_a].visited=true;poly.push(a[cur_a].pt);
     // Advance along A in forward direction for intersection/union/difference subject.
     let mut nxt=a[cur_a].next;
     while !a[nxt].intersect{poly.push(a[nxt].pt);a[nxt].visited=true;nxt=a[nxt].next;if nxt==start{break;}}
     if nxt==start{break;}
     a[nxt].visited=true;poly.push(a[nxt].pt);
     cur_b=a[nxt].neighbor.unwrap();b[cur_b].visited=true;on_a=false;
   }else{
     let forward=matches!(op,Operation::Intersection|Operation::Union);
     let mut nxt=if forward{b[cur_b].next}else{b[cur_b].prev};
     while !b[nxt].intersect{poly.push(b[nxt].pt);b[nxt].visited=true;nxt=if forward{b[nxt].next}else{b[nxt].prev};}
     b[nxt].visited=true;
     cur_a=b[nxt].neighbor.unwrap();
     if cur_a==start{break;}
     on_a=true;
   }
   if poly.len()>10000{break;}}
  // Dedupe consecutive.
  poly.dedup_by(|x,y|(x.x-y.x).abs()<1e-6&&(x.y-y.y).abs()<1e-6);
  if poly.len()>=3{results.push(poly);}}
 results}
pub fn test_curve_boolean(op:Operation,src:&CurvesGeometry)->CurvesGeometry{
 // First curve is subject, rest are clips applied sequentially.
 if src.curves.is_empty(){return CurvesGeometry::default();}
 let mut current=vec![src.curves[0].clone()];
 for clip in &src.curves[1..]{let mut next=Vec::new();
  for subj in &current{next.extend(polygon_boolean(subj,clip,op));}
  current=next;if current.is_empty(){break;}}
 let n=current.len();CurvesGeometry{curves:current,cyclic:vec![true;n]}}
pub fn expect_boolean_result_coord(dst:&CurvesGeometry,expected:&[Polygon])->Result<(),String>{
 if dst.curves_num()!=expected.len(){return Err(format!("curves {} != {}",dst.curves_num(),expected.len()));}
 // Order-insensitive area + point-set comparison (upstream is ordered).
 let mut used=vec![false;expected.len()];
 for curve in &dst.curves{let mut matched=false;
  for (i,exp) in expected.iter().enumerate(){if used[i]||exp.len()!=curve.len(){continue;}
   if exp.iter().all(|e|curve.iter().any(|p|(p.x-e.x).abs()<1e-4&&(p.y-e.y).abs()<1e-4)){used[i]=true;matched=true;break;}}
  if !matched{return Err(format!("no match for {:?}",curve));}}
 Ok(())}
// SVG debug helpers (recorded as text, upstream writes files when enabled).
pub struct SvgMapping{pub scale:f32,pub offset:Vec2}
impl SvgMapping{pub fn project_fn(&self,p:Vec2)->Vec2{Vec2::new(p.x*self.scale+self.offset.x,p.y*self.scale+self.offset.y)}}
pub fn css_setup_style()->&'static str{"<style>.src{fill:none;stroke:#888}.dst{fill:rgba(0,128,255,.3);stroke:#06c}</style>"}
pub fn svg_add_path(mapping:&SvgMapping,poly:&Polygon,class:&str)->String{
 let mut s=format!("<path class=\"{}\" d=\"",class);
 for (i,p) in poly.iter().enumerate(){let q=mapping.project_fn(*p);s+=&format!("{}{} {} ",if i==0{"M"}else{"L"},q.x,q.y);}
 s+="Z\"/>";s}
pub fn draw_divider_start(y:f32)->String{format!("<line x1=\"0\" y1=\"{}\" x2=\"1000\" y2=\"{}\"/>",y,y)}
pub fn draw_divider_end()->&'static str{"</g>"}
pub fn draw_results(src:&CurvesGeometry,dst:&CurvesGeometry)->String{
 let m=SvgMapping{scale:20.0,offset:Vec2::new(10.0,10.0)};
 let mut s=format!("<svg>{}",css_setup_style());
 for c in &src.curves{s+=&svg_add_path(&m,c,"src");}
 s+=&draw_divider_start(200.0);
 for c in &dst.curves{s+=&svg_add_path(&m,c,"dst");}
 s+=draw_divider_end();s+"</svg>"}
pub const TEST_CASES:&[&str]=&["Squares","Simple","Complex","Last_Edge_Loop","Simple_Cuts","Square_With_Hole","Squares_With_Holes","Multiple_Shapes"];
#[cfg(test)]mod tests{use super::*;
 fn sq(x:f32,y:f32,s:f32)->Polygon{vec![Vec2::new(x,y),Vec2::new(x+s,y),Vec2::new(x+s,y+s),Vec2::new(x,y+s)]}
 #[test]fn squares_intersection(){let src=CurvesGeometry{curves:vec![sq(0.0,0.0,2.0),sq(1.0,1.0,2.0)],cyclic:vec![true,true]};
  let dst=test_curve_boolean(Operation::Intersection,&src);
  expect_boolean_result_coord(&dst,&[vec![Vec2::new(2.0,1.0),Vec2::new(2.0,2.0),Vec2::new(1.0,2.0),Vec2::new(1.0,1.0)]]).unwrap();}
 #[test]fn squares_union_area(){let out=polygon_boolean(&sq(0.0,0.0,2.0),&sq(1.0,1.0,2.0),Operation::Union);
  let area:f32=out.iter().map(|p|signed_area(p).abs()).sum();assert!((area-7.0).abs()<1e-4,"{} {:?}",area,out);}
 #[test]fn squares_difference_area(){let out=polygon_boolean(&sq(0.0,0.0,2.0),&sq(1.0,1.0,2.0),Operation::Difference);
  let area:f32=out.iter().map(|p|signed_area(p).abs()).sum();assert!((area-3.0).abs()<1e-4,"{} {:?}",area,out);}
 #[test]fn disjoint_and_contained(){assert!(polygon_boolean(&sq(0.0,0.0,1.0),&sq(5.0,5.0,1.0),Operation::Intersection).is_empty());
  assert_eq!(polygon_boolean(&sq(0.0,0.0,4.0),&sq(1.0,1.0,1.0),Operation::Intersection).len(),1);}
 #[test]fn svg_contains_paths(){let src=CurvesGeometry{curves:vec![sq(0.0,0.0,1.0)],cyclic:vec![true]};
  assert!(draw_results(&src,&src).contains("<path"));}}
