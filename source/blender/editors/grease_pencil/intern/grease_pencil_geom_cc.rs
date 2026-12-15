// Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_geom.cc` (upstream 7d892b4e).
// Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_geom.cc";
pub const ORIGINAL_LINES: u32 = 1228;
pub const STATUS: &str = "written-partial: BVH tree replaced by bbox index, curve_fit_nd and full attribute propagation omitted; outline/perimeter and merge logic implemented over point stand-ins";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
 pub fn cross(self,o:Self)->f32{self.x*o.y-self.y*o.x}
 pub fn len(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.len();if l>1e-9{self.scale(1.0/l)}else{Self::default()}}
 pub fn perp(self)->Self{Self::new(-self.y,self.x)}
 pub fn dist(self,o:Self)->f32{self.sub(o).len()}
 pub fn lerp(self,o:Self,t:f32)->Self{self.add(o.sub(self).scale(t))}}
#[derive(Clone,Debug,Default)] pub struct Curve{pub points:Vec<Vec2>,pub radii:Vec<f32>,pub cyclic:bool,pub material:i32}
impl Curve{pub fn len(&self)->f32{let mut s=0.0;for w in self.points.windows(2){s+=w[0].dist(w[1]);}
   if self.cyclic&&self.points.len()>2{s+=self.points.last().unwrap().dist(self.points[0]);}s}}
fn point_line_dist(p:Vec2,a:Vec2,b:Vec2)->f32{let ab=b.sub(a);let l=ab.len();
  if l<1e-9{return p.dist(a);} ab.cross(p.sub(a)).abs()/l}
/// Ramer-Douglas-Peucker; returns kept indices (endpoints always kept).
pub fn ramer_douglas_peucker(points:&[Vec2],epsilon:f32)->Vec<usize>{
  if points.len()<=2{return (0..points.len()).collect();}
  let mut keep=vec![false;points.len()];keep[0]=true;keep[points.len()-1]=true;
  let mut stack=vec![(0usize,points.len()-1)];
  while let Some((a,b))=stack.pop(){if b<=a+1{continue;}
    let (mut best,mut bd)=(a,0.0f32);
    for i in a+1..b{let d=point_line_dist(points[i],points[a],points[b]);if d>bd{bd=d;best=i;}}
    if bd>epsilon{keep[best]=true;stack.push((a,best));stack.push((best,b));}}
  keep.iter().enumerate().filter(|(_,k)|**k).map(|(i,_)|i).collect()}
/// Indices where direction change exceeds `angle_deg` (corners for fill/trim).
pub fn polyline_detect_corners(points:&[Vec2],angle_deg:f32,cyclic:bool)->Vec<usize>{
  let n=points.len();if n<3{return Vec::new();}let thresh=angle_deg.to_radians().cos();let mut out=Vec::new();
  let range:Vec<usize>=if cyclic{(0..n).collect()}else{(1..n-1).collect()};
  for i in range{let prev=points[(i+n-1)%n];let next=points[(i+1)%n];
    let a=points[i].sub(prev).normalized();let b=next.sub(points[i]).normalized();
    if a.len()>0.0&&b.len()>0.0&&a.dot(b)<thresh{out.push(i);}}out}
/// Greedy merge of points closer than distance; returns kept indices.
pub fn merge_by_distance(points:&[Vec2],distance:f32)->Vec<usize>{
  let mut kept:Vec<usize>=Vec::new();
  for (i,p) in points.iter().enumerate(){
    if kept.last().is_some_and(|&k|points[k].dist(*p)<distance)&&i+1<points.len(){continue;}
    kept.push(i);}kept}
pub fn curves_merge_by_distance(curves:&[Curve],distance:f32)->Vec<Curve>{
  curves.iter().map(|c|{let idx=merge_by_distance(&c.points,distance);
    Curve{points:idx.iter().map(|&i|c.points[i]).collect(),
      radii:idx.iter().map(|&i|c.radii.get(i).copied().unwrap_or(0.01)).collect(),
      cyclic:c.cyclic,material:c.material}}).filter(|c|c.points.len()>=2||c.cyclic).collect()}
/// Join curve endpoints within distance (either orientation), repeatedly.
pub fn curves_merge_endpoints(curves:Vec<Curve>,distance:f32)->Vec<Curve>{
  let mut curves=curves;let mut merged=true;
  while merged{merged=false;
    'outer:for i in 0..curves.len(){for j in i+1..curves.len(){
      let (a,b)=(&curves[i],&curves[j]);
      if a.points.is_empty()||b.points.is_empty(){continue;}
      let combos=[(a.points.last().unwrap().dist(b.points[0]),false,false),
        (a.points.last().unwrap().dist(*b.points.last().unwrap()),false,true),
        (a.points[0].dist(b.points[0]),true,false),
        (a.points[0].dist(*b.points.last().unwrap()),true,true)];
      if let Some(&(_,rev_a,rev_b))=combos.iter().min_by(|x,y|x.0.partial_cmp(&y.0).unwrap()){
        if combos.iter().map(|c|c.0).fold(f32::MAX,f32::min)<=distance{
          let mut bj=curves.remove(j);let mut ai=curves.remove(i);
          if rev_a{ai.points.reverse();ai.radii.reverse();}
          if rev_b{bj.points.reverse();bj.radii.reverse();}
          ai.points.extend(bj.points);ai.radii.extend(bj.radii);ai.cyclic=false;
          curves.push(ai);merged=true;break 'outer;}}}}}
  curves}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CapType{Round,Flat}
pub fn generate_circle(center:Vec2,radius:f32,segments:usize)->Vec<Vec2>{
  (0..segments.max(3)).map(|i|{let a=i as f32/segments.max(3) as f32*std::f32::consts::TAU;
    center.add(Vec2::new(a.cos(),a.sin()).scale(radius))}).collect()}
pub fn generate_arc(center:Vec2,radius:f32,start:f32,end:f32,segments:usize)->Vec<Vec2>{
  (0..=segments.max(1)).map(|i|{let a=start+(end-start)*i as f32/segments.max(1) as f32;
    center.add(Vec2::new(a.cos(),a.sin()).scale(radius))}).collect()}
fn offset_side(curve:&Curve,side:f32)->Vec<Vec2>{let n=curve.points.len();let mut out=Vec::with_capacity(n);
  for i in 0..n{let prev=curve.points[i.saturating_sub(1)];let next=curve.points[(i+1).min(n-1)];
    let dir=next.sub(prev).normalized();let r=curve.radii.get(i).copied().unwrap_or(0.01);
    out.push(curve.points[i].add(dir.perp().scale(side*r)));}out}
/// Stroke perimeter: left offsets, end cap, reversed right offsets, start cap.
pub fn create_curve_outline(curve:&Curve,cap:CapType)->Vec<Vec2>{
  if curve.points.len()<2{return curve.points.first().map(|p|generate_circle(*p,curve.radii.first().copied().unwrap_or(0.01),12)).unwrap_or_default();}
  let left=offset_side(curve,1.0);let mut right=offset_side(curve,-1.0);right.reverse();
  let mut out=left.clone();
  if cap==CapType::Round{let end=*curve.points.last().unwrap();
    let r=curve.radii.last().copied().unwrap_or(0.01);
    let dir=end.sub(curve.points[curve.points.len()-2]).normalized();
    for i in 1..8{let a=i as f32/8.0*std::f32::consts::PI;
      out.push(end.add(dir.scale(a.cos()*r)).add(dir.perp().scale(a.sin()*r)));}}
  out.extend(right);
  if cap==CapType::Round{let start=curve.points[0];let r=curve.radii.first().copied().unwrap_or(0.01);
    let dir=curve.points[1].sub(start).normalized();
    for i in 1..8{let a=i as f32/8.0*std::f32::consts::PI;
      out.push(start.sub(dir.scale(a.cos()*r)).sub(dir.perp().scale(a.sin()*r)));}}
  out}
pub fn polygon_area(points:&[Vec2])->f32{let mut a=0.0;
  for i in 0..points.len(){let p=points[i];let q=points[(i+1)%points.len()];a+=p.cross(q);}a*0.5}
#[derive(Clone,Copy,Debug)] pub struct Bounds{pub min:Vec2,pub max:Vec2}
impl Bounds{pub fn of(points:&[Vec2])->Self{let mut b=Self{min:Vec2::new(f32::MAX,f32::MAX),max:Vec2::new(f32::MIN,f32::MIN)};
   for p in points{b.min.x=b.min.x.min(p.x);b.min.y=b.min.y.min(p.y);b.max.x=b.max.x.max(p.x);b.max.y=b.max.y.max(p.y);}b}
  pub fn contains(&self,p:Vec2,pad:f32)->bool{p.x>=self.min.x-pad&&p.x<=self.max.x+pad&&p.y>=self.min.y-pad&&p.y<=self.max.y+pad}
  pub fn overlaps(&self,o:&Self)->bool{self.min.x<=o.max.x&&o.min.x<=self.max.x&&self.min.y<=o.max.y&&o.min.y<=self.max.y}}
#[derive(Clone,Debug,Default)] pub struct Curves2dIndex{pub bounds:Vec<Bounds>}
impl Curves2dIndex{pub fn build(curves:&[Curve])->Self{Self{bounds:curves.iter().map(|c|Bounds::of(&c.points)).collect()}}
  pub fn query_point(&self,p:Vec2,pad:f32)->Vec<usize>{self.bounds.iter().enumerate()
    .filter(|(_,b)|b.contains(p,pad)).map(|(i,_)|i).collect()}}
pub fn segment_intersection(a:Vec2,b:Vec2,c:Vec2,d:Vec2)->Option<(f32,f32,Vec2)>{
  let r=b.sub(a);let s=d.sub(c);let den=r.cross(s);if den.abs()<1e-9{return None;}
  let t=c.sub(a).cross(s)/den;let u=c.sub(a).cross(r)/den;
  if (0.0..=1.0).contains(&t)&&(0.0..=1.0).contains(&u){Some((t,u,a.add(r.scale(t))))}else{None}}
pub fn find_curve_intersections(curves:&[Curve])->Vec<(usize,usize,Vec2)>{
  let idx=Curves2dIndex::build(curves);let mut out=Vec::new();
  for i in 0..curves.len(){for j in i+1..curves.len(){
    if !idx.bounds[i].overlaps(&idx.bounds[j]){continue;}
    for a in curves[i].points.windows(2){for b in curves[j].points.windows(2){
      if let Some((_,_,p))=segment_intersection(a[0],a[1],b[0],b[1]){out.push((i,j,p));}}}}}out}
pub fn closest_point_on_curve(curve:&Curve,p:Vec2)->Option<(usize,f32,Vec2)>{
  let mut best=None;let mut bd=f32::MAX;
  for (i,w) in curve.points.windows(2).enumerate(){let ab=w[1].sub(w[0]);let l2=ab.dot(ab);
    let t=if l2>0.0{(p.sub(w[0]).dot(ab)/l2).clamp(0.0,1.0)}else{0.0};
    let q=w[0].lerp(w[1],t);let d=p.dist(q);if d<bd{bd=d;best=Some((i,t,q));}}best}
#[cfg(test)] mod tests{use super::*;
 #[test]fn rdp(){let pts=vec![Vec2::new(0.,0.),Vec2::new(1.,0.01),Vec2::new(2.,0.),Vec2::new(3.,1.)];
   assert_eq!(ramer_douglas_peucker(&pts,0.1),vec![0,2,3]);}
 #[test]fn corner(){let pts=vec![Vec2::new(0.,0.),Vec2::new(1.,0.),Vec2::new(1.,1.)];
   assert_eq!(polyline_detect_corners(&pts,30.,false),vec![1]);}
 #[test]fn outline_area(){let c=Curve{points:vec![Vec2::new(0.,0.),Vec2::new(2.,0.)],radii:vec![0.5,0.5],cyclic:false,material:0};
   assert!(polygon_area(&create_curve_outline(&c,CapType::Flat)).abs()>1.9);}
 #[test]fn merge_endpoints(){let a=Curve{points:vec![Vec2::new(0.,0.),Vec2::new(1.,0.)],radii:vec![0.1,0.1],cyclic:false,material:0};
   let b=Curve{points:vec![Vec2::new(2.,0.),Vec2::new(1.05,0.)],radii:vec![0.1,0.1],cyclic:false,material:0};
   let m=curves_merge_endpoints(vec![a,b],0.1);assert_eq!(m.len(),1);assert_eq!(m[0].points.len(),4);}}
