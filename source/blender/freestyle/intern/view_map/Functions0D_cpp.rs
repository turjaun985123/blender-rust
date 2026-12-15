//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Functions0D.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Functions0D.cpp";
pub const ORIGINAL_LINES: u32 = 380;
pub const STATUS: &str = "written-partial: ViewEdge/FEdge pointer traversal replaced by slices; Python exceptions become Err(-1)";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Copy,Debug,Default)]
pub struct Point0D{pub p3:Vec3,pub p2:Vec3,pub z_disc:f64,pub orientation2d:Vec3}
fn neighbour(pts:&[Point0D],i:usize)->Option<(Point0D,Point0D,Point0D)>{
 if pts.is_empty()||i>=pts.len(){return None;}
 let a=if i==0{pts[i]}else{pts[i-1]};
 let c=if i+1>=pts.len(){pts[i]}else{pts[i+1]};
 Some((a,pts[i],c))}
pub fn vertex_orientation3d(pts:&[Point0D],i:usize)->Result<Vec3,i32>{
 let(a,b,c)=neighbour(pts,i).ok_or(-1)?;
 let ab=normalize3(sub3(b.p3,a.p3));let bc=normalize3(sub3(c.p3,b.p3));
 Ok(normalize3(add3(ab,bc)))}
pub fn vertex_orientation2d(pts:&[Point0D],i:usize)->Result<Vec2,i32>{
 let(a,b,c)=neighbour(pts,i).ok_or(-1)?;
 let n=|x:Vec3,y:Vec3|{let d=[y[0]-x[0],y[1]-x[1]];let l=(d[0]*d[0]+d[1]*d[1]).sqrt();if l==0.0{[0.0,0.0]}else{[d[0]/l,d[1]/l]}};
 let ab=n(a.p2,b.p2);let bc=n(b.p2,c.p2);let s=[ab[0]+bc[0],ab[1]+bc[1]];
 let l=(s[0]*s[0]+s[1]*s[1]).sqrt();Ok(if l==0.0{s}else{[s[0]/l,s[1]/l]})}
/// Angle between segment normals; 0 with fewer than 3 distinct points,
/// Err(-1) when both segment normals vanish (upstream raises).
pub fn curvature2d_angle(pts:&[Point0D],i:usize)->Result<f64,i32>{
 if pts.len()<3||i>=pts.len(){return Ok(0.0);}
 let v=if i==0{1}else if i+1>=pts.len(){pts.len()-2}else{i};
 let(a,b,c)=(pts[v-1],pts[v],pts[v+1]);
 let normal=|x:Point0D,y:Point0D|{let d=[y.p2[0]-x.p2[0],y.p2[1]-x.p2[1]];let n=[-d[1],d[0]];
  let l=(n[0]*n[0]+n[1]*n[1]).sqrt();if l==0.0{[0.0,0.0]}else{[n[0]/l,n[1]/l]}};
 let n1=normal(a,b);let n2=normal(b,c);
 if n1==[0.0,0.0]&&n2==[0.0,0.0]{return Err(-1);}
 Ok((n1[0]*n2[0]+n1[1]*n2[1]).clamp(-1.0,1.0).acos())}
pub fn z_discontinuity(fe1:f64,fe2:Option<f64>)->f64{match fe2{Some(x)=>(fe1+x)/2.0,None=>fe1}}
pub fn normal2d(e1:Vec3,e2:Option<Vec3>)->Vec2{
 let mut n=[e1[1],-e1[0]];if let Some(e)=e2{n[0]+=e[1];n[1]+=-e[0];}
 let l=(n[0]*n[0]+n[1]*n[1]).sqrt();if l==0.0{n}else{[n[0]/l,n[1]/l]}}
pub fn quantitative_invisibility(qi1:u32,_qi2:Option<u32>)->u32{qi1}
pub fn curve_nature(n1:u32,n2:Option<u32>)->u32{n1|n2.unwrap_or(0)}
pub fn occluders_sorted(mut v:Vec<usize>)->Vec<usize>{v.sort_unstable();v.dedup();v}
#[cfg(test)]mod tests{use super::*;
 #[test]fn right_angle(){let p=|x,y|Point0D{p2:[x,y,0.0],..Default::default()};
  let pts=vec![p(0.0,0.0),p(1.0,0.0),p(1.0,1.0)];
  assert!((curvature2d_angle(&pts,1).unwrap()-std::f64::consts::FRAC_PI_2).abs()<1e-12);
  assert_eq!(z_discontinuity(2.0,Some(4.0)),3.0);}}
