//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_geom.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_geom.hh";
pub const ORIGINAL_LINES: u32 = 485;
pub const STATUS: &str = "written-partial";

fn sub3(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn cross3(a:[f32;3],b:[f32;3])->[f32;3]{
  [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot3(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn len3(a:[f32;3])->f32{dot3(a,a).sqrt()}
fn normalize3(a:[f32;3])->[f32;3]{let l=len3(a);
  if l==0.0 {[0.,0.,0.]} else {a.map(|v|v/l)}}
pub fn normal_quad(v1:[f32;3],v2:[f32;3],v3:[f32;3],v4:[f32;3])->[f32;3]{
  normalize3(cross3(sub3(v1,v3),sub3(v2,v4))) }
pub fn area_tri(v1:[f32;3],v2:[f32;3],v3:[f32;3])->f32{
  0.5*len3(cross3(sub3(v1,v2),sub3(v2,v3))) }
pub fn cotangent_tri_weight(v1:[f32;3],v2:[f32;3],v3:[f32;3])->f32{
  let a=sub3(v2,v1); let b=sub3(v3,v1); let c=len3(cross3(a,b));
  if c>f32::EPSILON {dot3(a,b)/c} else {0.0} }
pub fn plane_from_point_normal(co:[f32;3],no:[f32;3])->[f32;4]{
  [no[0],no[1],no[2],-dot3(no,co)] }
pub fn plane_point_side(plane:[f32;4],co:[f32;3])->f32{
  co[0]*plane[0]+co[1]*plane[1]+co[2]*plane[2]+plane[3] }
pub fn closest_to_line_segment<const N: usize>(p:[f32;N],l1:[f32;N],l2:[f32;N])->[f32;N]{
  let d:[f32;N]=std::array::from_fn(|i|l2[i]-l1[i]);
  let len_sq:f32=d.iter().map(|v|v*v).sum();
  if len_sq==0.0 {return l1;}
  let lambda:f32=(0..N).map(|i|(p[i]-l1[i])*d[i]).sum::<f32>()/len_sq;
  if lambda<=0.0 {l1} else if lambda>=1.0 {l2}
  else {std::array::from_fn(|i|l1[i]+lambda*d[i])} }
pub fn dist_squared_to_line_segment<const N: usize>(p:[f32;N],l1:[f32;N],l2:[f32;N])->f32{
  let c=closest_to_line_segment(p,l1,l2);
  (0..N).map(|i|(p[i]-c[i])*(p[i]-c[i])).sum() }
pub fn closest_to_plane_normalized(plane:[f32;4],pt:[f32;3])->[f32;3]{
  let n=[plane[0],plane[1],plane[2]]; let d=dot3(n,pt)+plane[3];
  [pt[0]-d*n[0],pt[1]-d*n[1],pt[2]-d*n[2]] }
pub fn closest_to_plane(plane:[f32;4],pt:[f32;3])->[f32;3]{
  let n=[plane[0],plane[1],plane[2]]; let len_sq=dot3(n,n);
  let f=plane_point_side(plane,pt)/len_sq;
  [pt[0]-f*n[0],pt[1]-f*n[1],pt[2]-f*n[2]] }
pub fn dist_squared_to_plane(p:[f32;3],plane:[f32;4])->f32{
  let n=[plane[0],plane[1],plane[2]]; let len_sq=dot3(n,n);
  let fac=plane_point_side(plane,p)/len_sq; len_sq*fac*fac }
pub fn line_point_factor<const N: usize>(p:[f32;N],l1:[f32;N],l2:[f32;N])->f32{
  let d:[f32;N]=std::array::from_fn(|i|l2[i]-l1[i]);
  let len_sq:f32=d.iter().map(|v|v*v).sum();
  if len_sq==0.0 {0.0} else {(0..N).map(|i|(p[i]-l1[i])*d[i]).sum::<f32>()/len_sq} }
pub fn axis_dominant_to_m3(normal:[f32;3])->[[f32;3];3]{
  // Orthonormal basis with Z = normal (axis_dominant_v3_to_m3 equivalent).
  let z=normalize3(normal);
  let helper=if z[0].abs()<0.9 {[1.,0.,0.]} else {[0.,1.,0.]};
  let x=normalize3(cross3(helper,z)); let y=cross3(z,x);
  [x,y,z] }
pub fn isect_line_line(v1:[f32;3],v2:[f32;3],v3:[f32;3],v4:[f32;3])
    -> (i32,[f32;3],[f32;3]) {
  // Closest points between two lines; 0 = parallel, 1 = intersect/closest.
  let d1=sub3(v2,v1); let d2=sub3(v4,v3); let r=sub3(v1,v3);
  let (a,e,f)=(dot3(d1,d1),dot3(d2,d2),dot3(d2,r));
  let (c,b)=(dot3(d1,r),dot3(d1,d2));
  let denom=a*e-b*b;
  if denom.abs()<1e-12 {return (0,v1,v3);}
  let s=(b*f-c*e)/denom; let t=(a*f-b*c)/denom;
  (1,[v1[0]+d1[0]*s,v1[1]+d1[1]*s,v1[2]+d1[2]*s],
     [v3[0]+d2[0]*t,v3[1]+d2[1]*t,v3[2]+d2[2]*t]) }
pub fn isect_line_plane(l1:[f32;3],l2:[f32;3],plane_co:[f32;3],plane_no:[f32;3])
    -> Option<[f32;3]> {
  let d=sub3(l2,l1); let denom=dot3(d,plane_no);
  if denom==0.0 {return None;}
  let t=dot3(sub3(plane_co,l1),plane_no)/denom;
  Some([l1[0]+d[0]*t,l1[1]+d[1]*t,l1[2]+d[2]*t]) }
fn cross2(a:[f32;2],b:[f32;2])->f32{a[0]*b[1]-a[1]*b[0]}
pub fn isect_point_tri(pt:[f32;2],v1:[f32;2],v2:[f32;2],v3:[f32;2])->i32{
  let s1=cross2([v2[0]-v1[0],v2[1]-v1[1]],[pt[0]-v1[0],pt[1]-v1[1]]);
  let s2=cross2([v3[0]-v2[0],v3[1]-v2[1]],[pt[0]-v2[0],pt[1]-v2[1]]);
  let s3=cross2([v1[0]-v3[0],v1[1]-v3[1]],[pt[0]-v3[0],pt[1]-v3[1]]);
  if s1>=0.0&&s2>=0.0&&s3>=0.0 {1} else if s1<=0.0&&s2<=0.0&&s3<=0.0 {-1} else {0} }
pub fn isect_point_quad(p:[f32;2],v1:[f32;2],v2:[f32;2],v3:[f32;2],v4:[f32;2])->i32{
  let vs=[v1,v2,v3,v4]; let mut pos=true; let mut neg=true;
  for i in 0..4 {let a=vs[i]; let b=vs[(i+1)%4];
    let s=cross2([b[0]-a[0],b[1]-a[1]],[p[0]-a[0],p[1]-a[1]]);
    if s<0.0 {pos=false;} if s>0.0 {neg=false;}}
  if pos {1} else if neg {-1} else {0} }
pub fn isect_point_poly(pt:[f32;2],verts:&[[f32;2]])->bool{
  // Even-odd ray cast.
  let mut inside=false; let n=verts.len();
  for i in 0..n {let a=verts[i]; let b=verts[(i+1)%n];
    if (a[1]>pt[1])!=(b[1]>pt[1]) {
      let x=a[0]+(pt[1]-a[1])/(b[1]-a[1])*(b[0]-a[0]);
      if pt[0]<x {inside=!inside;}}}
  inside }
pub fn barycentric_weights(v1:[f32;2],v2:[f32;2],v3:[f32;2],co:[f32;2])->[f32;3]{
  let d=(v2[1]-v3[1])*(v1[0]-v3[0])+(v3[0]-v2[0])*(v1[1]-v3[1]);
  if d==0.0 {return [0.,0.,0.];}
  let w1=((v2[1]-v3[1])*(co[0]-v3[0])+(v3[0]-v2[0])*(co[1]-v3[1]))/d;
  let w2=((v3[1]-v1[1])*(co[0]-v3[0])+(v1[0]-v3[0])*(co[1]-v3[1]))/d;
  [w1,w2,1.0-w1-w2] }
pub const fn poly_to_tri_count(poly_count:i32,corner_count:i32)->i32{
  corner_count-poly_count*2 }
pub fn area_poly(verts:&[[f32;2]])->f32{
  let mut a=0.0f32; let n=verts.len();
  for i in 0..n {let p=verts[i]; let q=verts[(i+1)%n]; a+=p[0]*q[1]-q[0]*p[1];}
  (a*0.5).abs() }
pub fn interp_weights_poly_v2(verts:&[[f32;2]],co:[f32;2])->Vec<f32>{
  // Mean-value coordinates.
  let n=verts.len(); let mut w=vec![0.0f32;n];
  for i in 0..n {
    let prev=verts[(i+n-1)%n]; let cur=verts[i]; let next=verts[(i+1)%n];
    let d=[cur[0]-co[0],cur[1]-co[1]]; let dist=(d[0]*d[0]+d[1]*d[1]).sqrt();
    if dist<1e-12 {let mut r=vec![0.0;n]; r[i]=1.0; return r;}
    let angle=|a:[f32;2],b:[f32;2]|{
      let da=[a[0]-co[0],a[1]-co[1]]; let db=[b[0]-co[0],b[1]-co[1]];
      (da[1]*db[0]-da[0]*db[1]).atan2(da[0]*db[0]+da[1]*db[1]).abs()};
    w[i]=((angle(prev,cur)*0.5).tan()+(angle(cur,next)*0.5).tan())/dist; }
  let sum:f32=w.iter().sum();
  if sum!=0.0 {for v in &mut w {*v/=sum;}} w }
pub fn interp_weights_poly_v3(verts:&[[f32;3]],co:[f32;3])->Vec<f32>{
  // Project onto dominant plane of the polygon normal, then 2D weights.
  let mut normal=[0.0f32;3];
  for i in 0..verts.len() {let a=verts[i]; let b=verts[(i+1)%verts.len()];
    normal[0]+=(a[1]-b[1])*(a[2]+b[2]); normal[1]+=(a[2]-b[2])*(a[0]+b[0]);
    normal[2]+=(a[0]-b[0])*(a[1]+b[1]);}
  let drop=(0..3).max_by(|&i,&j|normal[i].abs().partial_cmp(&normal[j].abs()).unwrap()).unwrap();
  let axes:Vec<usize>=(0..3).filter(|&i|i!=drop).collect();
  let proj:Vec<[f32;2]>=verts.iter().map(|v|[v[axes[0]],v[axes[1]]]).collect();
  interp_weights_poly_v2(&proj,[co[axes[0]],co[axes[1]]]) }
pub fn interp_bilinear_quad(v0:[f32;3],v1:[f32;3],v2:[f32;3],v3:[f32;3],u:f32,v:f32)->[f32;3]{
  [0,1,2].map(|i|v0[i]*((1.0-u)*(1.0-v))+v1[i]*(u*(1.0-v))+v2[i]*(u*v)+v3[i]*((1.0-u)*v)) }
pub fn map_to_sphere(co:[f32;3])->[f32;2]{
  let l=len3(co); if l==0.0 {return [0.,0.];}
  let n=co.map(|v|v/l);
  [0.5+n[0].atan2(-n[2])/(2.0*std::f32::consts::PI),
   0.5-n[1].clamp(-1.0,1.0).asin()/std::f32::consts::PI] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn geom() { assert_eq!(area_tri([0.,0.,0.],[1.,0.,0.],[0.,1.,0.]),0.5);
   assert_eq!(isect_point_tri([0.25,0.25],[0.,0.],[1.,0.],[0.,1.]),1);
   assert_eq!(closest_to_line_segment([0.5,1.0],[0.,0.],[1.,0.]),[0.5,0.]);
   assert!(isect_point_poly([0.5,0.5],&[[0.,0.],[1.,0.],[1.,1.],[0.,1.]])); } }
// Omission: exact upstream axis_dominant basis choice and mean-value weight
// variant may differ in degenerate cases; results are equivalent bases/weights.
