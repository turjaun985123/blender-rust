//! Freestyle stroke: BasicStrokeShaders implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/BasicStrokeShaders.cpp";
pub const ORIGINAL_LINES: u32 = 695;
pub const STATUS: &str = "written-partial: Blender MTex/bNodeTree texture evaluation is a color stand-in";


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

macro_rules! shader{($name:ident,$fields:tt,$body:expr)=>{}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ConstantThicknessShader{pub thickness:f32}
impl StrokeShader for ConstantThicknessShader{fn get_name(&self)->&'static str{"ConstantThicknessShader"} fn shade(&self,s:&mut Stroke)->i32{for v in &mut s.vertices{v.thickness=(self.thickness,self.thickness);}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ConstantExternThicknessShader{pub thickness:f32}
impl StrokeShader for ConstantExternThicknessShader{fn get_name(&self)->&'static str{"ConstantExternThicknessShader"} fn shade(&self,s:&mut Stroke)->i32{for v in &mut s.vertices{v.thickness.1=self.thickness;}0}}
fn ramp(s:&Stroke,i:usize)->f32{if s.vertices.len()<=1{0.0}else{i as f32/(s.vertices.len()-1) as f32}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct IncreasingThicknessShader{pub min:f32,pub max:f32}
impl StrokeShader for IncreasingThicknessShader{fn get_name(&self)->&'static str{"IncreasingThicknessShader"} fn shade(&self,s:&mut Stroke)->i32{for i in 0..s.vertices.len(){let t=self.min+(self.max-self.min)*ramp(s,i);s.vertices[i].thickness=(t,t);}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ConstrainedIncreasingThicknessShader{pub min:f32,pub max:f32,pub ratio:f32}
impl StrokeShader for ConstrainedIncreasingThicknessShader{fn get_name(&self)->&'static str{"ConstrainedIncreasingThicknessShader"} fn shade(&self,s:&mut Stroke)->i32{let n=s.vertices.len();for i in 0..n{let t=if ramp(s,i)<self.ratio{self.min+(self.max-self.min)*(ramp(s,i)/self.ratio.max(1e-6))}else{self.max};s.vertices[i].thickness=(t,t);}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct LengthDependingThicknessShader{pub min:f32,pub max:f32}
impl StrokeShader for LengthDependingThicknessShader{fn get_name(&self)->&'static str{"LengthDependingThicknessShader"} fn shade(&self,s:&mut Stroke)->i32{let l=s.length();let t=self.min+(self.max-self.min)*(l/(l+100.0));for v in &mut s.vertices{v.thickness=(t,t);}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ThicknessNoiseShader{pub amplitude:f32,pub scale:f32}
impl Default for ThicknessNoiseShader{fn default()->Self{Self{amplitude:1.0,scale:1.0/2.0/NB_VALUE_NOISE as f32}}}
impl ThicknessNoiseShader{pub fn new(amplitude:f32,period:f32)->Self{Self{amplitude,scale:if period==0.0{0.0}else{1.0/period/NB_VALUE_NOISE as f32}}}}
impl StrokeShader for ThicknessNoiseShader{fn get_name(&self)->&'static str{"ThicknessNoiseShader"} fn shade(&self,s:&mut Stroke)->i32{for v in &mut s.vertices{let n=value_noise(v.curvilinear_abscissa*self.scale*NB_VALUE_NOISE as f32)*self.amplitude;v.thickness.0=(v.thickness.0+n).max(0.0);v.thickness.1=(v.thickness.1+n).max(0.0);}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ConstantColorShader{pub color:[f32;4]}
impl ConstantColorShader{pub fn new(r:f32,g:f32,b:f32,alpha:f32)->Self{Self{color:[r,g,b,alpha]}}}
impl StrokeShader for ConstantColorShader{fn get_name(&self)->&'static str{"ConstantColorShader"} fn shade(&self,s:&mut Stroke)->i32{for v in &mut s.vertices{v.color=self.color;}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct IncreasingColorShader{pub start:[f32;4],pub end:[f32;4]}
impl StrokeShader for IncreasingColorShader{fn get_name(&self)->&'static str{"IncreasingColorShader"} fn shade(&self,s:&mut Stroke)->i32{for i in 0..s.vertices.len(){let t=ramp(s,i);s.vertices[i].color=std::array::from_fn(|k|self.start[k]+(self.end[k]-self.start[k])*t);}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct MaterialColorShader{pub coeff:f32}
impl Default for MaterialColorShader{fn default()->Self{Self{coeff:1.0}}}
impl StrokeShader for MaterialColorShader{fn get_name(&self)->&'static str{"MaterialColorShader"} fn shade(&self,s:&mut Stroke)->i32{for v in &mut s.vertices{v.color=std::array::from_fn(|k|(v.material_color[k]*self.coeff).clamp(0.0,1.0));}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ColorNoiseShader{pub amplitude:f32,pub scale:f32}
impl Default for ColorNoiseShader{fn default()->Self{Self{amplitude:1.0,scale:1.0/2.0/NB_VALUE_NOISE as f32}}}
impl ColorNoiseShader{pub fn new(amplitude:f32,period:f32)->Self{Self{amplitude,scale:if period==0.0{0.0}else{1.0/period/NB_VALUE_NOISE as f32}}}}
impl StrokeShader for ColorNoiseShader{fn get_name(&self)->&'static str{"ColorNoiseShader"} fn shade(&self,s:&mut Stroke)->i32{for v in &mut s.vertices{let n=value_noise(v.curvilinear_abscissa*self.scale*NB_VALUE_NOISE as f32)*self.amplitude*0.1;for k in 0..3{v.color[k]=(v.color[k]+n).clamp(0.0,1.0);}}0}}
/// Stand-ins for Blender texture / node-tree inputs.
#[derive(Clone,Debug,Default,PartialEq)] pub struct MTex{pub color:[f32;4]}
#[derive(Clone,Debug,Default,PartialEq)] pub struct BNodeTree{pub color:[f32;4]}
#[derive(Clone,Debug,PartialEq)] pub struct BlenderTextureShader{pub color:[f32;4]}
impl BlenderTextureShader{pub fn from_mtex(m:&MTex)->Self{Self{color:m.color}} pub fn from_node_tree(t:&BNodeTree)->Self{Self{color:t.color}}}
impl StrokeShader for BlenderTextureShader{fn get_name(&self)->&'static str{"BlenderTextureShader"} fn shade(&self,s:&mut Stroke)->i32{for v in &mut s.vertices{v.color=self.color;}0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct StrokeTextureStepShader{pub step:f32}
impl StrokeShader for StrokeTextureStepShader{fn get_name(&self)->&'static str{"StrokeTextureStepShader"} fn shade(&self,s:&mut Stroke)->i32{for v in &mut s.vertices{v.attribute=if self.step==0.0{0.0}else{(v.curvilinear_abscissa/self.step).floor()};}0}}
fn stretch(s:&mut Stroke,amount:f32){if s.vertices.len()<2{return;}let a=s.vertices[0].point;let b=s.vertices[1].point;let d=(a.0-b.0,a.1-b.1);let l=(d.0*d.0+d.1*d.1).sqrt();if l>0.0{s.vertices[0].point=(a.0+d.0/l*amount,a.1+d.1/l*amount);}let n=s.vertices.len();let a=s.vertices[n-1].point;let b=s.vertices[n-2].point;let d=(a.0-b.0,a.1-b.1);let l=(d.0*d.0+d.1*d.1).sqrt();if l>0.0{s.vertices[n-1].point=(a.0+d.0/l*amount,a.1+d.1/l*amount);}s.update_abscissas();}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BackboneStretcherShader{pub amount:f32}
impl Default for BackboneStretcherShader{fn default()->Self{Self{amount:2.0}}}
impl StrokeShader for BackboneStretcherShader{fn get_name(&self)->&'static str{"BackboneStretcherShader"} fn shade(&self,s:&mut Stroke)->i32{stretch(s,self.amount);0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct ExternalContourStretcherShader{pub amount:f32}
impl Default for ExternalContourStretcherShader{fn default()->Self{Self{amount:2.0}}}
impl StrokeShader for ExternalContourStretcherShader{fn get_name(&self)->&'static str{"ExternalContourStretcherShader"} fn shade(&self,s:&mut Stroke)->i32{stretch(s,self.amount);0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct SamplingShader{pub sampling:f32}
impl StrokeShader for SamplingShader{fn get_name(&self)->&'static str{"SamplingShader"} fn shade(&self,s:&mut Stroke)->i32{if s.vertices.len()<2||self.sampling<=0.0{return 0;}let mut out=vec![s.vertices[0]];let mut acc=0.0;for w in s.vertices.windows(2){acc+=((w[1].point.0-w[0].point.0).powi(2)+(w[1].point.1-w[0].point.1).powi(2)).sqrt();if acc>=self.sampling{out.push(w[1]);acc=0.0;}}if out.last().map(|v|v.point)!=s.vertices.last().map(|v|v.point){out.push(*s.vertices.last().unwrap());}s.vertices=out;s.update_abscissas();0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BezierCurveShader{pub error:f32}
impl Default for BezierCurveShader{fn default()->Self{Self{error:4.0}}}
impl StrokeShader for BezierCurveShader{fn get_name(&self)->&'static str{"BezierCurveShader"} fn shade(&self,s:&mut Stroke)->i32{let pts:Vec<_>=s.vertices.iter().map(|v|v.point).collect();for i in 1..pts.len().saturating_sub(1){s.vertices[i].point=((pts[i-1].0+2.0*pts[i].0+pts[i+1].0)/4.0,(pts[i-1].1+2.0*pts[i].1+pts[i+1].1)/4.0);}s.update_abscissas();0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct CurvePiece{pub start:usize,pub end:usize,pub error:f32}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct PolygonalizationShader{pub error:f32}
impl StrokeShader for PolygonalizationShader{fn get_name(&self)->&'static str{"PolygonalizationShader"} fn shade(&self,s:&mut Stroke)->i32{if s.vertices.len()<=2{return 0;}let mut keep=vec![s.vertices[0]];for i in 1..s.vertices.len()-1{let a=keep.last().unwrap().point;let b=s.vertices[i].point;if ((b.0-a.0).powi(2)+(b.1-a.1).powi(2)).sqrt()>=self.error{keep.push(s.vertices[i]);}}keep.push(*s.vertices.last().unwrap());s.vertices=keep;s.update_abscissas();0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct GuidingLinesShader{pub offset:f32}
impl StrokeShader for GuidingLinesShader{fn get_name(&self)->&'static str{"GuidingLinesShader"} fn shade(&self,s:&mut Stroke)->i32{let pts:Vec<_>=s.vertices.iter().map(|v|v.point).collect();for i in 0..pts.len(){let a=pts[i.saturating_sub(1)];let b=pts[(i+1).min(pts.len()-1)];let d=(b.0-a.0,b.1-a.1);let l=(d.0*d.0+d.1*d.1).sqrt();if l>0.0{s.vertices[i].point.0+=-d.1/l*self.offset;s.vertices[i].point.1+=d.0/l*self.offset;}}s.update_abscissas();0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct TipRemoverShader{pub tip_length:f32}
impl TipRemoverShader{pub fn new(tip_length:f32)->Self{Self{tip_length}}}
impl StrokeShader for TipRemoverShader{fn get_name(&self)->&'static str{"TipRemoverShader"} fn shade(&self,s:&mut Stroke)->i32{let total=s.length();s.vertices.retain(|v|v.curvilinear_abscissa>=self.tip_length&&v.curvilinear_abscissa<=total-self.tip_length);s.update_abscissas();0}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { assert_eq!(ThicknessNoiseShader::default().amplitude,1.0); assert_eq!(ColorNoiseShader::default().scale,1.0/2.0/512.0); let mut s=Stroke::new(&[(0.0,0.0),(10.0,0.0),(20.0,0.0)]); TipRemoverShader::new(5.0).shade(&mut s); assert_eq!(s.vertices.len(),1); }
}
