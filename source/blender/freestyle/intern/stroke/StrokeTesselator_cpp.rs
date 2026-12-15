//! Rust port of `source/blender/freestyle/intern/stroke/StrokeTesselator.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StrokeTesselator.cpp";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: caps/joins as plain triangle strip";
pub type Real=f64; pub type Vec2=[Real;2]; pub type Vec3=[Real;3];
pub fn v3_add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:Vec3,s:Real)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:Vec3,b:Vec3)->Real{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:Vec3)->Real{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:Vec3)->Vec3{let l=v3_len(a);if l<1e-12{[0.0;3]}else{v3_scale(a,1.0/l)}}
pub fn v3_lerp(a:Vec3,b:Vec3,t:Real)->Vec3{v3_add(a,v3_scale(v3_sub(b,a),t))}
pub fn v2_lerp(a:Vec2,b:Vec2,t:Real)->Vec2{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t]}

#[derive(Clone,Debug,Default)] pub struct TesselatedStroke{pub triangles:Vec<[Vec2;3]>,pub strip:Vec<Vec2>}
pub fn tesselate(points:&[Vec2],thickness:f32)->TesselatedStroke{let mut out=TesselatedStroke::default();
 for (i,p) in points.iter().enumerate(){let dir=if points.len()<2{[1.0,0.0]}else{let a=points[i.saturating_sub(1)];let b=points[(i+1).min(points.len()-1)];let d=[b[0]-a[0],b[1]-a[1]];let l=(d[0]*d[0]+d[1]*d[1]).sqrt();if l<1e-12{[1.0,0.0]}else{[d[0]/l,d[1]/l]}};
  let n=[-dir[1],dir[0]];let h=thickness as Real/2.0;out.strip.push([p[0]+n[0]*h,p[1]+n[1]*h]);out.strip.push([p[0]-n[0]*h,p[1]-n[1]*h]);}
 for w in out.strip.windows(3){out.triangles.push([w[0],w[1],w[2]]);}out}
pub struct StrokeTesselator{pub thickness:f32} impl StrokeTesselator{pub fn tesselate(&self,p:&[Vec2])->TesselatedStroke{tesselate(p,self.thickness)}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_eq!(tesselate(&[[0.0,0.0],[1.0,0.0]],2.0).strip.len(),4);}}
