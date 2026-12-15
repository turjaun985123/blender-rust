//! Rust port of `source/blender/freestyle/intern/stroke/Stroke.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Stroke.cpp";
pub const ORIGINAL_LINES: u32 = 1017;
pub const STATUS: &str = "written-partial: render via closure; sampling iterator materialised in resample";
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

use std::collections::HashMap;
#[derive(Clone,Debug)] pub struct StrokeAttribute{pub color:[f32;3],pub alpha:f32,pub thickness:[f32;2],pub visible:bool,pub u:f32,pub real_attrs:HashMap<String,f32>,pub vec2_attrs:HashMap<String,[f32;2]>,pub vec3_attrs:HashMap<String,[f32;3]>}
impl Default for StrokeAttribute{fn default()->Self{Self{color:[0.0;3],alpha:1.0,thickness:[1.0,1.0],visible:true,u:0.0,real_attrs:HashMap::new(),vec2_attrs:HashMap::new(),vec3_attrs:HashMap::new()}}}
impl StrokeAttribute{pub fn new(r:f32,g:f32,b:f32,alpha:f32,t0:f32,t1:f32)->Self{Self{color:[r,g,b],alpha,thickness:[t0,t1],..Default::default()}}
 pub fn interpolate(a:&Self,b:&Self,t:f32)->Self{let l=|x:f32,y:f32|x+(y-x)*t;Self{color:[l(a.color[0],b.color[0]),l(a.color[1],b.color[1]),l(a.color[2],b.color[2])],alpha:l(a.alpha,b.alpha),thickness:[l(a.thickness[0],b.thickness[0]),l(a.thickness[1],b.thickness[1])],visible:a.visible&&b.visible,u:l(a.u,b.u),real_attrs:a.real_attrs.clone(),vec2_attrs:a.vec2_attrs.clone(),vec3_attrs:a.vec3_attrs.clone()}}
 pub fn get_real(&self,n:&str)->Option<f32>{self.real_attrs.get(n).copied()} pub fn set_real(&mut self,n:&str,v:f32){self.real_attrs.insert(n.into(),v);}
 pub fn get_vec2(&self,n:&str)->Option<[f32;2]>{self.vec2_attrs.get(n).copied()} pub fn set_vec2(&mut self,n:&str,v:[f32;2]){self.vec2_attrs.insert(n.into(),v);}
 pub fn get_vec3(&self,n:&str)->Option<[f32;3]>{self.vec3_attrs.get(n).copied()} pub fn set_vec3(&mut self,n:&str,v:[f32;3]){self.vec3_attrs.insert(n.into(),v);}
 pub fn is_available_real(&self,n:&str)->bool{self.real_attrs.contains_key(n)}}
#[derive(Clone,Debug,Default)] pub struct StrokeVertex{pub point2d:Vec2,pub point3d:Vec3,pub normal:Vec3,pub attribute:StrokeAttribute,pub qi:u32,pub shape_id:u32,pub curvature:Vec3,pub orientation2d:Vec3,pub orientation3d:Vec3}
impl StrokeVertex{pub fn interpolate(a:&Self,b:&Self,t:f32)->Self{Self{point2d:v2_lerp(a.point2d,b.point2d,t as Real),point3d:v3_lerp(a.point3d,b.point3d,t as Real),normal:v3_norm(v3_lerp(a.normal,b.normal,t as Real)),attribute:StrokeAttribute::interpolate(&a.attribute,&b.attribute,t),qi:a.qi,shape_id:a.shape_id,curvature:v3_lerp(a.curvature,b.curvature,t as Real),orientation2d:a.orientation2d,orientation3d:a.orientation3d}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MediumType{Opaque,Alpha,Brush}
#[derive(Clone,Debug)] pub struct Stroke{pub vertices:Vec<StrokeVertex>,pub length:f32,pub medium:MediumType,pub timestamp:u32,pub chaining_timestamp:u32,pub id:u32,pub shaders:Vec<usize>}
impl Default for Stroke{fn default()->Self{Self{vertices:vec![],length:0.0,medium:MediumType::Opaque,timestamp:0,chaining_timestamp:0,id:0,shaders:vec![]}}}
impl Stroke{pub fn new(vertices:Vec<StrokeVertex>)->Self{let mut s=Self{vertices,..Default::default()};s.update_length();s.compute_curvature_and_orientation();s}
 pub fn update_length(&mut self){self.length=self.vertices.windows(2).map(|w|((w[1].point2d[0]-w[0].point2d[0]).powi(2)+(w[1].point2d[1]-w[0].point2d[1]).powi(2)).sqrt() as f32).sum();
  let mut acc=0.0f32;for i in 0..self.vertices.len(){if i>0{let a=self.vertices[i-1].point2d;let b=self.vertices[i].point2d;acc+=((b[0]-a[0]).powi(2)+(b[1]-a[1]).powi(2)).sqrt() as f32;}self.vertices[i].attribute.u=if self.length>0.0{acc/self.length}else{0.0};}}
 pub fn set_length(&mut self,l:f32){self.length=l;}
 pub fn compute_sampling(&self,n:usize)->f32{if n<=1{self.length}else{self.length/(n-1) as f32}}
 pub fn resample_n(&mut self,n:usize)->usize{if n<2||self.vertices.len()<2{return self.vertices.len();}
  let total=self.length as Real;let mut out=Vec::new();
  for k in 0..n{let target=total*k as Real/(n-1) as Real;out.push(self.point_at_arclength(target));}
  self.vertices=out;self.update_length();n}
 pub fn resample_step(&mut self,step:f32)->usize{if step<=0.0{return self.vertices.len();}let n=((self.length/step).floor() as usize+1).max(2);self.resample_n(n)}
 fn point_at_arclength(&self,target:Real)->StrokeVertex{let mut acc=0.0;for w in self.vertices.windows(2){let seg=((w[1].point2d[0]-w[0].point2d[0]).powi(2)+(w[1].point2d[1]-w[0].point2d[1]).powi(2)).sqrt();
   if acc+seg>=target{let t=if seg<1e-12{0.0}else{((target-acc)/seg) as f32};return StrokeVertex::interpolate(&w[0],&w[1],t.clamp(0.0,1.0));}acc+=seg;}
  self.vertices.last().cloned().unwrap_or_default()}
 pub fn remove_all_vertices(&mut self){self.vertices.clear();self.length=0.0;}
 pub fn remove_vertex(&mut self,i:usize){if i<self.vertices.len(){self.vertices.remove(i);self.update_length();}}
 pub fn insert_vertex(&mut self,v:StrokeVertex,i:usize){self.vertices.insert(i.min(self.vertices.len()),v);self.update_length();}
 pub fn scale_thickness(&mut self,f:f32){for v in &mut self.vertices{v.attribute.thickness[0]*=f;v.attribute.thickness[1]*=f;}}
 pub fn compute_curvature_and_orientation(&mut self){let n=self.vertices.len();for i in 0..n{let p=if i==0{i}else{i-1};let q=if i+1<n{i+1}else{i};
   self.vertices[i].orientation2d=v3_norm([self.vertices[q].point2d[0]-self.vertices[p].point2d[0],self.vertices[q].point2d[1]-self.vertices[p].point2d[1],0.0]);
   self.vertices[i].orientation3d=v3_norm(v3_sub(self.vertices[q].point3d,self.vertices[p].point3d));
   if i>0&&i+1<n{let a=v3_norm(v3_sub(self.vertices[i].point3d,self.vertices[i-1].point3d));let b=v3_norm(v3_sub(self.vertices[i+1].point3d,self.vertices[i].point3d));self.vertices[i].curvature=v3_sub(b,a);}}}
 pub fn qi(&self)->i32{self.vertices.first().map(|v|v.qi as i32).unwrap_or(0)}
 pub fn shape_id(&self)->u32{self.vertices.first().map(|v|v.shape_id).unwrap_or(0)}
 pub fn render<R:FnMut(&Stroke)>(&self,mut r:R){r(self);} pub fn render_basic<R:FnMut(&Stroke)>(&self,mut r:R){r(self);}
}
#[cfg(test)] mod tests{use super::*;#[test] fn resample(){let mut s=Stroke::new(vec![StrokeVertex{point2d:[0.0,0.0],..Default::default()},StrokeVertex{point2d:[10.0,0.0],..Default::default()}]);assert_eq!(s.resample_n(3),3);assert!((s.vertices[1].point2d[0]-5.0).abs()<1e-9);}}
