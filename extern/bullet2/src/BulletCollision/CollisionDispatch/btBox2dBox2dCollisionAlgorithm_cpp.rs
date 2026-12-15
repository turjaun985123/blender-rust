//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btBox2dBox2dCollisionAlgorithm.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btBox2dBox2dCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 411;
pub const STATUS: &str = "written-partial: btManifoldResult plumbing and 3D wrapper transform extraction not ported; ClipSegmentToLine/EdgeSeparation/FindMaxSeparation/FindIncidentEdge/b2CollidePolygons logic ported in 2D";

pub type Vec2=[f32;2];
fn sub(a:Vec2,b:Vec2)->Vec2{[a[0]-b[0],a[1]-b[1]]}
fn add(a:Vec2,b:Vec2)->Vec2{[a[0]+b[0],a[1]+b[1]]}
fn scale(a:Vec2,s:f32)->Vec2{[a[0]*s,a[1]*s]}
fn dot(a:Vec2,b:Vec2)->f32{a[0]*b[0]+a[1]*b[1]}
fn cross(a:Vec2,b:Vec2)->f32{a[0]*b[1]-a[1]*b[0]}
fn perp(a:Vec2)->Vec2{[a[1],-a[0]]} // right-hand normal
#[derive(Clone,Copy,Debug)]
pub struct ClipVertex{pub v:Vec2,pub id:u32}
/// 2D box (OBB) as polygon with outward edge normals.
#[derive(Clone,Debug)]
pub struct Box2d{pub center:Vec2,pub axis_x:Vec2,pub axis_y:Vec2,pub half:Vec2}
impl Box2d{
 pub fn vertices(&self)->[Vec2;4]{
   let (hx,hy)=(scale(self.axis_x,self.half[0]),scale(self.axis_y,self.half[1]));
   [add(self.center,add(hx,hy)),add(self.center,sub(hy,hx)),
    sub(self.center,add(hx,hy)),add(self.center,sub(hx,hy))]}
 pub fn normals(&self)->[Vec2;4]{[self.axis_x,self.axis_y,
   scale(self.axis_x,-1.0),scale(self.axis_y,-1.0)]}
 pub fn support(&self,dir:Vec2)->Vec2{
   *self.vertices().iter().max_by(|a,b|
     dot(**a,dir).partial_cmp(&dot(**b,dir)).unwrap()).unwrap()}
}
/// ClipSegmentToLine: keep portion of segment with dot(n,p) <= offset.
pub fn clip_segment_to_line(v_in:[ClipVertex;2],normal:Vec2,offset:f32)
  ->Vec<ClipVertex>{
  let mut out=Vec::new();
  let d0=dot(normal,v_in[0].v)-offset;
  let d1=dot(normal,v_in[1].v)-offset;
  if d0<=0.0{out.push(v_in[0]);}
  if d1<=0.0{out.push(v_in[1]);}
  if d0*d1<0.0{let t=d0/(d0-d1);
    out.push(ClipVertex{v:add(v_in[0].v,scale(sub(v_in[1].v,v_in[0].v),t)),id:0});}
  out}
/// EdgeSeparation: max separation of poly2 vertices behind edge of poly1.
pub fn edge_separation(poly1:&Box2d,edge:usize,poly2:&Box2d)->f32{
  let n=poly1.normals()[edge];let v=poly1.vertices()[edge];
  poly2.vertices().iter().map(|p|dot(n,sub(*p,v)))
    .fold(f32::MIN,f32::max)}
/// FindMaxSeparation: (edge index, separation) for the best axis.
pub fn find_max_separation(poly1:&Box2d,poly2:&Box2d)->(usize,f32){
  let mut best=(0usize,f32::MIN);
  for e in 0..4{let s=edge_separation(poly1,e,poly2);
    if s>best.1{best=(e,s);}}best}
/// FindIncidentEdge: edge of poly most anti-parallel to normal.
pub fn find_incident_edge(poly:&Box2d,normal:Vec2)->[ClipVertex;2]{
  let normals=poly.normals();let verts=poly.vertices();
  let mut best=0usize;let mut best_dot=f32::MAX;
  for i in 0..4{let d=dot(normal,normals[i]);
    if d<best_dot{best_dot=d;best=i;}}
  [ClipVertex{v:verts[best],id:best as u32},
   ClipVertex{v:verts[(best+1)%4],id:((best+1)%4) as u32}]}
#[derive(Clone,Copy,Debug)]
pub struct Contact2d{pub point:Vec2,pub normal:Vec2,pub separation:f32}
/// b2CollidePolygons: SAT + incident-edge clipping -> up to 2 contacts.
pub fn b2_collide_polygons(poly_a:&Box2d,poly_b:&Box2d)->Vec<Contact2d>{
  let (edge_a,sep_a)=find_max_separation(poly_a,poly_b);
  if sep_a>0.0{return Vec::new();}
  let (edge_b,sep_b)=find_max_separation(poly_b,poly_a);
  if sep_b>0.0{return Vec::new();}
  // Reference polygon = smaller separation (with relative tolerance).
  let (reference,incident,edge,flip)=
    if sep_b>sep_a+0.01{(poly_b,poly_a,edge_b,true)}
    else{(poly_a,poly_b,edge_a,false)};
  let normal=reference.normals()[edge];
  let ref_v=reference.vertices()[edge];
  let tangent=perp(normal);
  let incident_edge=find_incident_edge(incident,normal);
  // Clip by side planes of the reference edge.
  let ref_next=reference.vertices()[(edge+1)%4];
  let side_offset1=dot(tangent,ref_v);
  let side_offset2=-dot(tangent,ref_next);
  let clipped=clip_segment_to_line(incident_edge,scale(tangent,-1.0),-side_offset1);
  if clipped.len()<2{return Vec::new();}
  let clipped=clip_segment_to_line([clipped[0],clipped[1]],tangent,-side_offset2);
  if clipped.len()<2{return Vec::new();}
  let front_offset=dot(normal,ref_v);
  let mut contacts=Vec::new();
  for cv in clipped{
    let separation=dot(normal,cv.v)-front_offset;
    if separation<=0.0{
      contacts.push(Contact2d{point:cv.v,
        normal:if flip{scale(normal,-1.0)}else{normal},separation});}}
  contacts}
pub struct BtBox2dBox2dCollisionAlgorithmImpl{
  pub own_manifold:bool,pub manifold:Option<i64>,pub contacts:Vec<Contact2d>}
impl BtBox2dBox2dCollisionAlgorithmImpl{
 pub fn new(manifold:Option<i64>)->Self{
   Self{own_manifold:manifold.is_none(),manifold,contacts:Vec::new()}}
 pub fn process_collision(&mut self,a:&Box2d,b:&Box2d)->&[Contact2d]{
   self.contacts=b2_collide_polygons(a,b);&self.contacts}
 pub fn calculate_time_of_impact(&self,_a:&Box2d,_b:&Box2d)->f32{1.0}
}
#[cfg(test)]mod tests{use super::*;
 fn axis_box(c:Vec2,h:Vec2)->Box2d{Box2d{center:c,axis_x:[1.0,0.0],axis_y:[0.0,1.0],half:h}}
 #[test]fn face_contact(){let a=axis_box([0.0,0.0],[1.0,1.0]);
   let b=axis_box([1.5,0.0],[1.0,1.0]);
   let cs=b2_collide_polygons(&a,&b);
   assert!(!cs.is_empty());
   assert!(cs.iter().all(|c|(c.separation+0.5).abs()<1e-5));
   assert!(b2_collide_polygons(&a,&axis_box([5.0,0.0],[1.0,1.0])).is_empty());}
 #[test]fn clip(){let seg=[ClipVertex{v:[-1.0,0.0],id:0},ClipVertex{v:[1.0,0.0],id:1}];
   let out=clip_segment_to_line(seg,[1.0,0.0],0.0);
   assert_eq!(out.len(),2);assert!(out.iter().any(|v|v.v[0].abs()<1e-6));}}
