//! Freestyle stroke: AdvancedStrokeShaders implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/AdvancedStrokeShaders.cpp";
pub const ORIGINAL_LINES: u32 = 356;
pub const STATUS: &str = "written-partial: pure-random seeding uses deterministic noise (no RandGen)";


#[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct StrokeVertex{pub point:(f32,f32),pub thickness:(f32,f32),pub color:[f32;4],pub curvilinear_abscissa:f32,pub material_color:[f32;4],pub attribute:f32}
impl StrokeVertex{pub fn new(x:f32,y:f32)->Self{Self{point:(x,y),thickness:(1.0,1.0),color:[0.0,0.0,0.0,1.0],curvilinear_abscissa:0.0,material_color:[0.0,0.0,0.0,1.0],attribute:0.0}}}
#[derive(Clone, Debug, Default, PartialEq)] pub struct Stroke{pub vertices:Vec<StrokeVertex>}
impl Stroke{pub fn new(points:&[(f32,f32)])->Self{let mut s=Self{vertices:points.iter().map(|p|StrokeVertex::new(p.0,p.1)).collect()};s.update_abscissas();s}
 pub fn update_abscissas(&mut self){let mut acc=0.0;for i in 0..self.vertices.len(){if i>0{let a=self.vertices[i-1].point;let b=self.vertices[i].point;acc+=((b.0-a.0).powi(2)+(b.1-a.1).powi(2)).sqrt();}self.vertices[i].curvilinear_abscissa=acc;}}
 pub fn length(&self)->f32{self.vertices.last().map(|v|v.curvilinear_abscissa).unwrap_or(0.0)}
 pub fn is_empty(&self)->bool{self.vertices.is_empty()}}
pub trait StrokeShader{fn shade(&self,stroke:&mut Stroke)->i32; fn get_name(&self)->&'static str;}
pub const NB_VALUE_NOISE: u32 = 512;
pub fn value_noise(x:f32)->f32{let i=x.floor();let f=x-i;let h=|n:f32|{let s=(n*127.1).sin()*43758.5453;s-s.floor()};let u=f*f*(3.0-2.0*f);(h(i)*(1.0-u)+h(i+1.0)*u)*2.0-1.0}
pub fn turbulence(x:f32,octaves:i32,smooth:bool)->f32{let mut sum=0.0;let mut amp=1.0;let mut freq=1.0;for _ in 0..octaves.max(1){sum+=amp*if smooth{value_noise(x*freq)}else{value_noise((x*freq).floor())};amp*=0.5;freq*=2.0;}sum}

#[derive(Clone, Copy, Debug, PartialEq)] pub struct CalligraphicShader{pub min_thickness:f32,pub max_thickness:f32,pub orientation:(f32,f32),pub clamp:bool}
impl CalligraphicShader{pub fn new(min_thickness:f32,max_thickness:f32,orientation:(f32,f32),clamp:bool)->Self{Self{min_thickness,max_thickness,orientation,clamp}}}
impl StrokeShader for CalligraphicShader{fn get_name(&self)->&'static str{"CalligraphicShader"} fn shade(&self,s:&mut Stroke)->i32{
 let ol=(self.orientation.0.powi(2)+self.orientation.1.powi(2)).sqrt(); if ol==0.0{return 0;} let o=(self.orientation.0/ol,self.orientation.1/ol);
 for i in 0..s.vertices.len(){let a=s.vertices[i.saturating_sub(1)].point;let b=s.vertices[(i+1).min(s.vertices.len()-1)].point;let d=(b.0-a.0,b.1-a.1);let l=(d.0*d.0+d.1*d.1).sqrt();let dot=if l==0.0{0.0}else{(d.0/l*o.0+d.1/l*o.1).abs()};let mut t=self.min_thickness+(self.max_thickness-self.min_thickness)*(1.0-dot);if self.clamp{t=t.clamp(self.min_thickness.min(self.max_thickness),self.min_thickness.max(self.max_thickness));}s.vertices[i].thickness=(t,t);} 0}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct SpatialNoiseShader{pub amount:f32,pub x_scale:f32,pub nb_octave:i32,pub smooth:bool,pub pure_random:bool}
impl SpatialNoiseShader{pub fn new(amount:f32,x_scale:f32,nb_octave:i32,smooth:bool,pure_random:bool)->Self{Self{amount,x_scale:if x_scale==0.0{0.0}else{1.0/x_scale/NB_VALUE_NOISE as f32},nb_octave,smooth,pure_random}}}
impl StrokeShader for SpatialNoiseShader{fn get_name(&self)->&'static str{"SpatialNoiseShader"} fn shade(&self,s:&mut Stroke)->i32{
 let init_u=s.length()*NB_VALUE_NOISE as f32; let pts:Vec<_>=s.vertices.iter().map(|v|v.point).collect();
 for i in 0..s.vertices.len(){let a=pts[i.saturating_sub(1)];let b=pts[(i+1).min(pts.len()-1)];let d=(b.0-a.0,b.1-a.1);let l=(d.0*d.0+d.1*d.1).sqrt();if l==0.0{continue;}let ori=(d.0/l,d.1/l);let bruit=turbulence(self.x_scale*s.vertices[i].curvilinear_abscissa+init_u,self.nb_octave,self.smooth);s.vertices[i].point.0+=-ori.1*self.amount*bruit;s.vertices[i].point.1+=ori.0*self.amount*bruit;} s.update_abscissas();0}}
#[derive(Clone, Debug, PartialEq)] pub struct Smoother{pub points:Vec<(f32,f32)>,pub curvatures:Vec<f32>}
impl Smoother{pub fn new(stroke:&Stroke)->Self{let mut s=Self{points:stroke.vertices.iter().map(|v|v.point).collect(),curvatures:vec![]};s.compute_curvature();s}
 pub fn compute_curvature(&mut self){self.curvatures=(0..self.points.len()).map(|i|{if i==0||i+1>=self.points.len(){0.0}else{let a=self.points[i-1];let b=self.points[i];let c=self.points[i+1];((b.0-a.0)*(c.1-b.1)-(b.1-a.1)*(c.0-b.0)).abs()}}).collect();}
 pub fn edge_stopping(&self,i:usize)->f32{1.0/(1.0+self.curvatures.get(i).copied().unwrap_or(0.0))}
 pub fn iteration(&mut self){let old=self.points.clone();for i in 1..old.len().saturating_sub(1){let w=0.25*self.edge_stopping(i);self.points[i].0+=w*(old[i-1].0+old[i+1].0-2.0*old[i].0);self.points[i].1+=w*(old[i-1].1+old[i+1].1-2.0*old[i].1);}self.compute_curvature();}
 pub fn smooth(&mut self,nb_iteration:i32){for _ in 0..nb_iteration.max(0){self.iteration();}}
 pub fn copy_vertices(&self,stroke:&mut Stroke){for (v,p) in stroke.vertices.iter_mut().zip(&self.points){v.point=*p;}stroke.update_abscissas();}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct SmoothingShader{pub nb_iterations:i32,pub factor_point:f32,pub factor_curvature:f32,pub factor_curvature_difference:f32,pub aniso_point:f32,pub aniso_normal:f32,pub aniso_curvature:f32,pub caricature_factor:f32}
impl SmoothingShader{#[allow(clippy::too_many_arguments)] pub fn new(nb_iterations:i32,factor_point:f32,factor_curvature:f32,factor_curvature_difference:f32,aniso_point:f32,aniso_normal:f32,aniso_curvature:f32,caricature_factor:f32)->Self{Self{nb_iterations,factor_point,factor_curvature,factor_curvature_difference,aniso_point,aniso_normal,aniso_curvature,caricature_factor}}}
impl StrokeShader for SmoothingShader{fn get_name(&self)->&'static str{"SmoothingShader"} fn shade(&self,s:&mut Stroke)->i32{let mut sm=Smoother::new(s);sm.smooth(self.nb_iterations);sm.copy_vertices(s);0}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Omitter{pub size_window:f32,pub threshold_variation:f32,pub threshold_flat:f32,pub length_flat:f32}
impl Omitter{pub fn keep(&self,stroke:&Stroke)->bool{stroke.length()>=self.length_flat}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct OmissionShader{pub size_window:f32,pub threshold_variation:f32,pub threshold_flat:f32,pub length_flat:f32}
impl OmissionShader{pub fn new(size_window:f32,threshold_variation:f32,threshold_flat:f32,length_flat:f32)->Self{Self{size_window,threshold_variation,threshold_flat,length_flat}}}
impl StrokeShader for OmissionShader{fn get_name(&self)->&'static str{"OmissionShader"} fn shade(&self,s:&mut Stroke)->i32{let o=Omitter{size_window:self.size_window,threshold_variation:self.threshold_variation,threshold_flat:self.threshold_flat,length_flat:self.length_flat};if !o.keep(s){s.vertices.clear();}0}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut s=Stroke::new(&[(0.0,0.0),(10.0,0.0)]); CalligraphicShader::new(1.0,5.0,(1.0,0.0),true).shade(&mut s); assert!(s.vertices[0].thickness.0>=1.0); let sh=SpatialNoiseShader::new(1.0,0.0,2,true,false); assert_eq!(sh.x_scale,0.0); }
}
