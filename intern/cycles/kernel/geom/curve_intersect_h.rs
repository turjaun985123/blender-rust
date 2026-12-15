//! Curve intersection: Catmull-Rom/linear bases, cylinder and ribbon tests, cone-sphere culling.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/geom/curve_intersect.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/geom/curve_intersect.h";
pub const ORIGINAL_LINES: u32 = 958;
pub const STATUS: &str = "written-partial: recursive/iterative device traversal, ribbon quad refinement, shader setup fetches";
pub type V2=[f32;2]; pub type V3=[f32;3]; pub type V4=[f32;4];
pub fn v3_add(a:V3,b:V3)->V3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:V3,b:V3)->V3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:V3,s:f32)->V3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:V3,b:V3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:V3,b:V3)->V3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:V3)->f32{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:V3)->V3{let l=v3_len(a);if l>0.0{v3_scale(a,1.0/l)}else{[0.0;3]}}
pub fn v3_lerp(a:V3,b:V3,t:f32)->V3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x<lo{lo}else if x>hi{hi}else{x}}
pub fn average3(a:V3)->f32{(a[0]+a[1]+a[2])/3.0}

pub const CURVE_NUM_BEZIER_SUBDIVISIONS:u32=3;
pub const CURVE_NUM_BEZIER_SUBDIVISIONS_UNSTABLE:u32=CURVE_NUM_BEZIER_SUBDIVISIONS+1;
pub const CURVE_NUM_BEZIER_STEPS:u32=2;
pub const CURVE_NUM_JACOBIAN_ITERATIONS:u32=5;
fn basis4(curve:&[V4;4],w:[f32;4])->V4{let mut r=[0.0;4];
  for i in 0..4{for j in 0..4{r[j]+=curve[i][j]*w[i];}}r}
pub fn catmull_rom_eval(curve:&[V4;4],u:f32)->V4{
  let u2=u*u;let u3=u2*u;
  basis4(curve,[0.5*(-u+2.0*u2-u3),0.5*(2.0-5.0*u2+3.0*u3),0.5*(u+4.0*u2-3.0*u3),0.5*(-u2+u3)])}
pub fn catmull_rom_derivative(curve:&[V4;4],u:f32)->V4{
  let u2=u*u;
  basis4(curve,[0.5*(-1.0+4.0*u-3.0*u2),0.5*(-10.0*u+9.0*u2),0.5*(1.0+8.0*u-9.0*u2),0.5*(-2.0*u+3.0*u2)])}
pub fn catmull_rom_derivative2(curve:&[V4;4],u:f32)->V4{
  basis4(curve,[0.5*(4.0-6.0*u),0.5*(-10.0+18.0*u),0.5*(8.0-18.0*u),0.5*(-2.0+6.0*u)])}
pub fn linear_eval(curve:&[V4;4],u:f32)->V4{
  let mut r=[0.0;4];for j in 0..4{r[j]=curve[1][j]+(curve[2][j]-curve[1][j])*u;}r}
pub fn linear_derivative(curve:&[V4;4])->V4{
  let mut r=[0.0;4];for j in 0..4{r[j]=curve[2][j]-curve[1][j];}r}
pub fn dnormalize(p:V3,dp:V3)->V3{
  let l=v3_len(p);if l==0.0{return [0.0;3];}
  v3_scale(v3_sub(dp,v3_scale(p,v3_dot(p,dp)/(l*l))),1.0/l)}
pub fn sqr_point_to_line_distance(p_minus_q0:V3,q1_minus_q0:V3)->f32{
  let d2=v3_dot(q1_minus_q0,q1_minus_q0);
  if d2==0.0{return v3_dot(p_minus_q0,p_minus_q0);}
  let t=v3_dot(p_minus_q0,q1_minus_q0)/d2;
  let diff=v3_sub(p_minus_q0,v3_scale(q1_minus_q0,t));v3_dot(diff,diff)}
/// Ray vs finite cylinder (caps excluded, as in the thick-curve test).
pub fn cylinder_intersect(start:V3,end:V3,radius:f32,ray_p:V3,ray_d:V3,tmin:f32,tmax:f32)->Option<f32>{
  let axis=v3_sub(end,start);let len=v3_len(axis);if len==0.0{return None;}
  let a=v3_scale(axis,1.0/len);let oc=v3_sub(ray_p,start);
  let d_perp=v3_sub(ray_d,v3_scale(a,v3_dot(ray_d,a)));
  let o_perp=v3_sub(oc,v3_scale(a,v3_dot(oc,a)));
  let qa=v3_dot(d_perp,d_perp);if qa==0.0{return None;}
  let qb=2.0*v3_dot(d_perp,o_perp);let qc=v3_dot(o_perp,o_perp)-radius*radius;
  let disc=qb*qb-4.0*qa*qc;if disc<0.0{return None;}
  let sq=disc.sqrt();
  for t in [(-qb-sq)/(2.0*qa),(-qb+sq)/(2.0*qa)]{
    if t>=tmin&&t<=tmax{let h=v3_dot(v3_add(oc,v3_scale(ray_d,t)),a);
      if h>=0.0&&h<=len{return Some(t);}}}
  None}
pub fn half_plane_intersect(p:V3,n:V3,ray_d:V3)->V2{
  let denom=v3_dot(n,ray_d);if denom==0.0{return [f32::INFINITY,f32::INFINITY];}
  let t=-v3_dot(n,p)/denom;[t,denom]}
pub fn cylinder_culling_test(p1:V2,p2:V2,r:f32)->bool{
  // Both endpoints on the same outside half-plane culls the segment.
  (p1[0]<-r&&p2[0]<-r)||(p1[1]<-r&&p2[1]<-r)}
/// Ribbon: intersect ray with the camera-facing quad strip of one segment.
pub fn ribbon_intersect(p0:V3,p1:V3,r0:f32,r1:f32,ray_p:V3,ray_d:V3,tmin:f32,tmax:f32)->Option<(f32,f32)>{
  let axis=v3_sub(p1,p0);let side=v3_norm(v3_cross(axis,ray_d));
  if v3_len(side)==0.0{return None;}
  let a=v3_add(p0,v3_scale(side,r0));let b=v3_sub(p0,v3_scale(side,r0));
  let c=v3_add(p1,v3_scale(side,r1));
  // Solve ray_p + t d = a + u (b-a) + v (c-a).
  let e1=v3_sub(b,a);let e2=v3_sub(c,a);
  let pv=v3_cross(ray_d,e2);let det=v3_dot(e1,pv);if det.abs()<1e-12{return None;}
  let inv=1.0/det;let tv=v3_sub(ray_p,a);
  let u=v3_dot(tv,pv)*inv;if !(0.0..=1.0).contains(&u){return None;}
  let qv=v3_cross(tv,e1);let v=v3_dot(ray_d,qv)*inv;if !(0.0..=1.0).contains(&v){return None;}
  let t=v3_dot(e2,qv)*inv;
  if t>=tmin&&t<=tmax{Some((t,v))}else{None}}
pub fn cone_sphere_intersect(curve:&[V4;4],ray_p:V3,ray_d:V3,tmax:f32)->bool{
  let center=[(curve[1][0]+curve[2][0])*0.5,(curve[1][1]+curve[2][1])*0.5,(curve[1][2]+curve[2][2])*0.5];
  let radius=v3_len(v3_sub([curve[2][0],curve[2][1],curve[2][2]],[curve[1][0],curve[1][1],curve[1][2]]))*0.5
    +curve[1][3].max(curve[2][3]);
  let oc=v3_sub(center,ray_p);let tca=v3_dot(oc,ray_d);
  if tca<-radius||tca>tmax+radius{return false;}
  v3_dot(oc,oc)-tca*tca<=radius*radius}
/// Sampled thick-curve intersection over Catmull-Rom subdivisions.
pub fn curve_intersect_sampled(curve:&[V4;4],ray_p:V3,ray_d:V3,tmin:f32,tmax:f32)->Option<(f32,f32)>{
  let steps=1usize<<CURVE_NUM_BEZIER_SUBDIVISIONS;
  let mut prev=catmull_rom_eval(curve,0.0);let mut best:Option<(f32,f32)>=None;
  for i in 1..=steps{let u=i as f32/steps as f32;let cur=catmull_rom_eval(curve,u);
    let r=(prev[3]+cur[3])*0.5;
    if let Some(t)=cylinder_intersect([prev[0],prev[1],prev[2]],[cur[0],cur[1],cur[2]],r,ray_p,ray_d,tmin,tmax){
      if best.map(|(bt,_)|t<bt).unwrap_or(true){best=Some((t,u));}}
    prev=cur;}
  best}
#[cfg(test)]mod tests{use super::*;
#[test]fn basis(){let c=[[0.0,0.0,0.0,0.1],[0.0,0.0,0.0,0.1],[1.0,0.0,0.0,0.1],[2.0,0.0,0.0,0.1]];
assert!((catmull_rom_eval(&c,0.0)[0]).abs()<1e-6);assert!((catmull_rom_eval(&c,1.0)[0]-1.0).abs()<1e-6);
assert!((linear_eval(&c,0.5)[0]-0.5).abs()<1e-6);}
#[test]fn hit(){let c=[[0.0,0.0,0.0,0.1],[0.0,0.0,0.0,0.1],[1.0,0.0,0.0,0.1],[2.0,0.0,0.0,0.1]];
let hit=curve_intersect_sampled(&c,[0.5,0.0,1.0],[0.0,0.0,-1.0],0.0,10.0);
assert!(hit.is_some());assert!((hit.unwrap().0-0.9).abs()<0.05);
assert!(ribbon_intersect([0.0,0.0,0.0],[1.0,0.0,0.0],0.1,0.1,[0.5,0.0,1.0],[0.0,0.0,-1.0],0.0,10.0).is_some());}}
