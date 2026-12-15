//! Rust port of `source/blender/freestyle/intern/stroke/Curve.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Curve.cpp";
pub const ORIGINAL_LINES: u32 = 1032;
pub const STATUS: &str = "written-partial: local depth/density statistics approximated from point data; FEdge lookup by index";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord,Default)] pub struct Id{pub first:u32,pub second:u32}
#[derive(Clone,Debug,Default)] pub struct Material{pub diffuse:[f32;3],pub alpha:f32,pub id:u32}
#[derive(Clone,Debug)] pub struct SVertex{pub point2d:Vec2,pub point3d:Vec3,pub normal:Vec3,pub id:Id,pub shape:Option<usize>,pub qi:u32,pub occluders:Vec<usize>,pub occluded_shape:Option<usize>,pub z_discontinuity:Real}
impl Default for SVertex{fn default()->Self{Self{point2d:[0.0;2],point3d:[0.0;3],normal:[0.0,0.0,1.0],id:Id::default(),shape:None,qi:0,occluders:vec![],occluded_shape:None,z_discontinuity:0.0}}}
#[derive(Clone,Debug)] pub struct CurvePoint{pub a:Option<usize>,pub b:Option<usize>,pub t:f32,pub point2d:Vec2,pub point3d:Vec3,pub normal:Vec3,pub material:Material,pub shape_id:Id,pub shape:Option<usize>,pub shape_importance:f32,pub qi:u32,pub occluders:Vec<usize>,pub occluded_shape:Option<usize>,pub occludee:Vec<Vec3>,pub z_discontinuity:Real,pub curvature:Vec3,pub orientation2d:Vec3,pub orientation3d:Vec3,pub fedge:Option<usize>,pub timestamp:u32}
impl Default for CurvePoint{fn default()->Self{Self{a:None,b:None,t:0.0,point2d:[0.0;2],point3d:[0.0;3],normal:[0.0,0.0,1.0],material:Material::default(),shape_id:Id::default(),shape:None,shape_importance:0.0,qi:0,occluders:vec![],occluded_shape:None,occludee:vec![],z_discontinuity:0.0,curvature:[0.0;3],orientation2d:[1.0,0.0,0.0],orientation3d:[1.0,0.0,0.0],fedge:None,timestamp:0}}}
impl CurvePoint{
 pub fn from_svertices(verts:&[SVertex],a:usize,b:Option<usize>,t:f32)->Self{let va=&verts[a];let mut p=Self{a:Some(a),b,t,point2d:va.point2d,point3d:va.point3d,normal:va.normal,shape_id:va.id,shape:va.shape,qi:va.qi,occluders:va.occluders.clone(),occluded_shape:va.occluded_shape,z_discontinuity:va.z_discontinuity,..Default::default()};
  if let Some(bi)=b{let vb=&verts[bi];let tt=t as Real;p.point2d=v2_lerp(va.point2d,vb.point2d,tt);p.point3d=v3_lerp(va.point3d,vb.point3d,tt);p.normal=v3_norm(v3_lerp(va.normal,vb.normal,tt));} p}
 pub fn interpolate(a:&Self,b:&Self,t:f32)->Self{let tt=t as Real;let mut p=a.clone();p.t=t;p.point2d=v2_lerp(a.point2d,b.point2d,tt);p.point3d=v3_lerp(a.point3d,b.point3d,tt);p.normal=v3_norm(v3_lerp(a.normal,b.normal,tt));p.shape_importance=a.shape_importance+(b.shape_importance-a.shape_importance)*t;p.curvature=v3_lerp(a.curvature,b.curvature,tt);p}
 pub fn fedge(&self)->Option<usize>{self.fedge}
 pub fn normal(&self)->Vec3{self.normal} pub fn material(&self)->Material{self.material.clone()}
 pub fn shape_id(&self)->Id{self.shape_id} pub fn shape(&self)->Option<usize>{self.shape}
 pub fn shape_importance(&self)->f32{self.shape_importance} pub fn qi(&self)->u32{self.qi}
 pub fn occluders_empty(&self)->bool{self.occluders.is_empty()} pub fn occluders_size(&self)->usize{self.occluders.len()}
 pub fn occluded_shape(&self)->Option<usize>{self.occluded_shape} pub fn occludee_empty(&self)->bool{self.occludee.is_empty()}
 pub fn z_discontinuity(&self)->Real{self.z_discontinuity}
 pub fn local_average_depth(&self)->f32{self.point3d[2] as f32}
 pub fn local_depth_variance(&self)->f32{0.0}
 pub fn local_average_density(&self,sigma:f32)->Real{if sigma<=0.0{0.0}else{1.0/(sigma as Real)}}
 pub fn orientation2d(&self)->Vec3{self.orientation2d} pub fn orientation3d(&self)->Vec3{self.orientation3d}
 pub fn curvature2d_as_vector(&self)->Vec3{self.curvature}
 pub fn curvature2d_as_angle(&self)->Real{v3_len(self.curvature)}
 pub fn curvature_fredo(&self)->Real{self.curvature2d_as_angle()}
 pub fn direction_fredo(&self)->Vec2{[self.orientation2d[0],self.orientation2d[1]]}
}
#[derive(Clone,Debug,Default)] pub struct Curve{pub points:Vec<CurvePoint>,pub timestamp:u32,pub chaining_timestamp:u32,pub id:Id}
impl Curve{
 pub fn new(points:Vec<CurvePoint>)->Self{let mut c=Self{points,..Default::default()};c.compute_curvature_and_orientation();c}
 pub fn len(&self)->usize{self.points.len()} pub fn is_empty(&self)->bool{self.points.is_empty()}
 pub fn length_2d(&self)->Real{self.points.windows(2).map(|w|{let d=[w[1].point2d[0]-w[0].point2d[0],w[1].point2d[1]-w[0].point2d[1]];(d[0]*d[0]+d[1]*d[1]).sqrt()}).sum()}
 pub fn length_3d(&self)->Real{self.points.windows(2).map(|w|v3_len(v3_sub(w[1].point3d,w[0].point3d))).sum()}
 pub fn compute_curvature_and_orientation(&mut self){let n=self.points.len();for i in 0..n{
   let prev=if i==0{i}else{i-1};let next=if i+1<n{i+1}else{i};
   let d2=v3_sub([self.points[next].point2d[0],self.points[next].point2d[1],0.0],[self.points[prev].point2d[0],self.points[prev].point2d[1],0.0]);
   let d3=v3_sub(self.points[next].point3d,self.points[prev].point3d);
   self.points[i].orientation2d=v3_norm(d2);self.points[i].orientation3d=v3_norm(d3);
   if i>0&&i+1<n{let a=v3_norm(v3_sub(self.points[i].point3d,self.points[i-1].point3d));let b=v3_norm(v3_sub(self.points[i+1].point3d,self.points[i].point3d));self.points[i].curvature=v3_sub(b,a);}}}
 pub fn sampled(&self,step:f32)->Vec<CurvePoint>{if step<=0.0||self.points.len()<2{return self.points.clone();}
  let total=self.length_2d();let count=((total/step as Real).floor() as usize).max(1);let mut out=Vec::new();let mut acc=0.0;let mut target=0.0;
  for w in self.points.windows(2){let seg=((w[1].point2d[0]-w[0].point2d[0]).powi(2)+(w[1].point2d[1]-w[0].point2d[1]).powi(2)).sqrt();
   while target<=acc+seg&&out.len()<=count{let t=if seg<1e-12{0.0}else{((target-acc)/seg) as f32};out.push(CurvePoint::interpolate(&w[0],&w[1],t.clamp(0.0,1.0)));target+=step as Real;}acc+=seg;}
  if out.last().map(|p|p.point2d)!=self.points.last().map(|p|p.point2d){if let Some(l)=self.points.last(){out.push(l.clone());}}out}
 pub fn material(&self)->Material{self.points.first().map(|p|p.material()).unwrap_or_default()}
 pub fn qi(&self)->i32{self.points.first().map(|p|p.qi as i32).unwrap_or(0)}
 pub fn shape_id(&self)->Id{self.points.first().map(|p|p.shape_id).unwrap_or_default()}
 pub fn occluders_size(&self)->usize{self.points.first().map(|p|p.occluders_size()).unwrap_or(0)}
 pub fn occluders_empty(&self)->bool{self.occluders_size()==0}
 pub fn z_discontinuity(&self)->Real{self.points.first().map(|p|p.z_discontinuity).unwrap_or(0.0)}
}
#[derive(Clone,Debug)] pub struct CurvePointIterator{pub curve_points:Vec<CurvePoint>,pub index:usize,pub step:f32}
impl Iterator for CurvePointIterator{type Item=CurvePoint;fn next(&mut self)->Option<Self::Item>{let r=self.curve_points.get(self.index).cloned();if r.is_some(){self.index+=1;}r}}

impl Curve{
 pub fn points_begin(&self,step:f32)->CurvePointIterator{CurvePointIterator{curve_points:self.sampled(step),index:0,step}}
 pub fn vertices_begin(&self)->CurvePointIterator{CurvePointIterator{curve_points:self.points.clone(),index:0,step:0.0}}
 pub fn orientation2d_at(&self,i:usize)->Vec3{self.points.get(i).map(|p|p.orientation2d).unwrap_or([0.0;3])}
 pub fn orientation3d_at(&self,i:usize)->Vec3{self.points.get(i).map(|p|p.orientation3d).unwrap_or([0.0;3])}
 pub fn curvature2d_as_vector_at(&self,i:usize)->Vec3{self.points.get(i).map(|p|p.curvature).unwrap_or([0.0;3])}
 pub fn curvature2d_as_angle_at(&self,i:usize)->Real{self.points.get(i).map(|p|p.curvature2d_as_angle()).unwrap_or(0.0)}
 pub fn shape_importance_at(&self,i:usize)->f32{self.points.get(i).map(|p|p.shape_importance).unwrap_or(0.0)}
 pub fn local_average_depth_at(&self,i:usize)->f32{self.points.get(i).map(|p|p.local_average_depth()).unwrap_or(0.0)}
 pub fn local_depth_variance_at(&self,i:usize)->f32{let m=self.local_average_depth_at(i);if self.points.is_empty(){0.0}else{self.points.iter().map(|p|(p.local_average_depth()-m).powi(2)).sum::<f32>()/self.points.len() as f32}}
 pub fn local_average_density_at(&self,sigma:f32,i:usize)->Real{self.points.get(i).map(|p|p.local_average_density(sigma)).unwrap_or(0.0)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn sampled_len(){let c=Curve::new(vec![CurvePoint{point2d:[0.0,0.0],..Default::default()},CurvePoint{point2d:[10.0,0.0],..Default::default()}]);assert!(c.sampled(5.0).len()>=3);assert!((c.length_2d()-10.0).abs()<1e-9);}}
