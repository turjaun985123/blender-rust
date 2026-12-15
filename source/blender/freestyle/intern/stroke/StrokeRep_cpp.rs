//! Rust port of `source/blender/freestyle/intern/stroke/StrokeRep.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StrokeRep.cpp";
pub const ORIGINAL_LINES: u32 = 876;
pub const STATUS: &str = "written-partial: singularity cleanup/tip UVs simplified; MTex/Material as indices";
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MediumType{Opaque,Alpha,Brush}
#[derive(Clone,Debug,Default)] pub struct StrokeVertexRep{pub point2d:Vec2,pub tex_coord:Vec2,pub tex_coord_tips:Vec2,pub color:Vec3,pub alpha:f32}
impl StrokeVertexRep{pub fn new(p:Vec2)->Self{Self{point2d:p,alpha:1.0,..Default::default()}}
 pub fn tex_coord(&self,tips:bool)->Vec2{if tips{self.tex_coord_tips}else{self.tex_coord}}
 pub fn set_tex_coord(&mut self,p:Vec2,tips:bool){if tips{self.tex_coord_tips=p;}else{self.tex_coord=p;}}}
#[derive(Clone,Debug,Default)] pub struct StrokeVertexInput{pub point2d:Vec2,pub thickness:[f32;2],pub color:[f32;3],pub alpha:f32,pub u:f32}
#[derive(Clone,Debug,Default)] pub struct Strip{pub vertices:Vec<StrokeVertexRep>}
impl Strip{
 pub fn new(inputs:&[StrokeVertexInput],tex_step:f32)->Self{let mut s=Self::default();s.create_strip(inputs);s.clean_up_singularities(inputs);s.set_vertex_color(inputs);s.compute_tex_coord(inputs,tex_step);s.compute_tex_coord_with_tips(inputs,tex_step);s}
 pub fn create_strip(&mut self,inputs:&[StrokeVertexInput]){self.vertices.clear();
  for (i,v) in inputs.iter().enumerate(){
   let dir=if inputs.len()<2{[1.0,0.0]}else{let a=inputs[i.saturating_sub(1)].point2d;let b=inputs[(i+1).min(inputs.len()-1)].point2d;let d=[b[0]-a[0],b[1]-a[1]];let l=(d[0]*d[0]+d[1]*d[1]).sqrt();if l<1e-12{[1.0,0.0]}else{[d[0]/l,d[1]/l]}};
   let n=[-dir[1],dir[0]];
   self.vertices.push(StrokeVertexRep::new([v.point2d[0]+n[0]*v.thickness[0] as Real,v.point2d[1]+n[1]*v.thickness[0] as Real]));
   self.vertices.push(StrokeVertexRep::new([v.point2d[0]-n[0]*v.thickness[1] as Real,v.point2d[1]-n[1]*v.thickness[1] as Real]));}}
 pub fn clean_up_singularities(&mut self,_:&[StrokeVertexInput]){self.vertices.dedup_by(|a,b|(a.point2d[0]-b.point2d[0]).abs()<1e-12&&(a.point2d[1]-b.point2d[1]).abs()<1e-12);}
 pub fn set_vertex_color(&mut self,inputs:&[StrokeVertexInput]){for (i,v) in self.vertices.iter_mut().enumerate(){if let Some(inp)=inputs.get(i/2){v.color=[inp.color[0] as Real,inp.color[1] as Real,inp.color[2] as Real];v.alpha=inp.alpha;}}}
 pub fn compute_tex_coord(&mut self,inputs:&[StrokeVertexInput],tex_step:f32){for (i,v) in self.vertices.iter_mut().enumerate(){let u=inputs.get(i/2).map(|x|x.u).unwrap_or(0.0);v.tex_coord=[(u*tex_step) as Real,if i%2==0{0.0}else{1.0}];}}
 pub fn compute_tex_coord_with_tips(&mut self,inputs:&[StrokeVertexInput],tex_step:f32){self.compute_tex_coord(inputs,tex_step);for v in &mut self.vertices{v.tex_coord_tips=v.tex_coord;}}
 pub fn size_strip(&self)->usize{self.vertices.len()}}
#[derive(Clone,Debug)] pub struct StrokeRep{pub strips:Vec<Strip>,pub medium:MediumType,pub texture_id:u32,pub material:Option<usize>,pub mtex:[Option<usize>;2],pub node_tree:Option<usize>,pub stroke:Option<usize>}
impl Default for StrokeRep{fn default()->Self{Self{strips:vec![],medium:MediumType::Opaque,texture_id:0,material:None,mtex:[None,None],node_tree:None,stroke:None}}}
impl StrokeRep{pub fn from_inputs(inputs:&[StrokeVertexInput])->Self{let mut r=Self::default();r.create(inputs);r}
 pub fn create(&mut self,inputs:&[StrokeVertexInput]){self.strips=if inputs.len()>=2{vec![Strip::new(inputs,1.0)]}else{vec![]};}
 pub fn render<R:FnMut(&Strip)>(&self,mut r:R){for s in &self.strips{r(s);}}
 pub fn has_tex(&self)->bool{self.texture_id!=0||self.mtex.iter().any(|m|m.is_some())}
 pub fn number_of_strips(&self)->usize{self.strips.len()}}
#[cfg(test)] mod tests{use super::*;#[test] fn strip(){let inp=vec![StrokeVertexInput{point2d:[0.0,0.0],thickness:[1.0,1.0],alpha:1.0,..Default::default()},StrokeVertexInput{point2d:[10.0,0.0],thickness:[1.0,1.0],alpha:1.0,..Default::default()}];let r=StrokeRep::from_inputs(&inp);assert_eq!(r.strips[0].size_strip(),4);}}
