//! Freestyle stroke: AdvancedPredicates1D header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/AdvancedPredicates1D.h";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written";


#[derive(Clone, Debug, Default, PartialEq)] pub struct GrayImage{pub width:usize,pub height:usize,pub pixels:Vec<f32>}
impl GrayImage{pub fn new(width:usize,height:usize,fill:f32)->Self{Self{width,height,pixels:vec![fill;width*height]}}
 pub fn pixel(&self,x:i32,y:i32)->f32{if x<0||y<0||x as usize>=self.width||y as usize>=self.height{0.0}else{self.pixels[y as usize*self.width+x as usize]}}
 pub fn set(&mut self,x:usize,y:usize,v:f32){if x<self.width&&y<self.height{self.pixels[y*self.width+x]=v;}}}
#[derive(Clone, Debug, Default, PartialEq)] pub struct InformationMap{pub name:String,pub levels:Vec<GrayImage>}
impl InformationMap{pub fn read(&self,level:i32,x:i32,y:i32)->f32{let l=level.max(0) as usize; self.levels.get(l).or_else(||self.levels.last()).map(|im|im.pixel(x>>level.max(0),y>>level.max(0))).unwrap_or(0.0)}}
pub fn gaussian_density(map:&GrayImage,x:f64,y:f64,sigma:f64)->f64{
 let s=if sigma<=0.0{2.0}else{sigma}; let r=(3.0*s).ceil() as i32; let mut sum=0.0; let mut wsum=0.0;
 for dy in -r..=r{for dx in -r..=r{let w=(-((dx*dx+dy*dy) as f64)/(2.0*s*s)).exp(); sum+=w*map.pixel(x as i32+dx,y as i32+dy) as f64; wsum+=w;}}
 if wsum==0.0{0.0}else{sum/wsum}}
pub fn gradient_norm(map:&GrayImage,x:i32,y:i32)->f32{let gx=map.pixel(x+1,y)-map.pixel(x-1,y);let gy=map.pixel(x,y+1)-map.pixel(x,y-1);(gx*gx+gy*gy).sqrt()}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub enum IntegrationType{#[default]Mean,Min,Max}
pub fn integrate(values:&[f64],kind:IntegrationType)->f64{if values.is_empty(){0.0}else{match kind{IntegrationType::Mean=>values.iter().sum::<f64>()/values.len() as f64,IntegrationType::Min=>values.iter().copied().fold(f64::INFINITY,f64::min),IntegrationType::Max=>values.iter().copied().fold(f64::NEG_INFINITY,f64::max)}}}
#[derive(Clone, Debug, Default, PartialEq)] pub struct Interface1D{pub points:Vec<(f64,f64)>}
impl Interface1D{pub fn sample(&self,step:f32)->Vec<(f64,f64)>{if self.points.len()<2{return self.points.clone();} let step=(step as f64).max(0.01); let mut out=vec![self.points[0]]; let mut acc=0.0; for w in self.points.windows(2){let d=((w[1].0-w[0].0).powi(2)+(w[1].1-w[0].1).powi(2)).sqrt(); acc+=d; if acc>=step{out.push(w[1]);acc=0.0;}} if out.last()!=self.points.last(){out.push(*self.points.last().unwrap());} out}}
#[derive(Clone, Debug, Default, PartialEq)] pub struct Context{pub density_map:GrayImage,pub depth_map:GrayImage,pub steerable:Vec<InformationMap>,pub complete:InformationMap}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct DensityF1D{pub sigma:f64,pub integration:IntegrationType,pub sampling:f32}
impl Default for DensityF1D{fn default()->Self{Self{sigma:2.0,integration:IntegrationType::Mean,sampling:2.0}}}
impl DensityF1D{pub fn new(sigma:f64,integration:IntegrationType,sampling:f32)->Self{Self{sigma,integration,sampling}} pub fn call(&self,ctx:&Context,inter:&Interface1D)->f64{integrate(&inter.sample(self.sampling).iter().map(|p|gaussian_density(&ctx.density_map,p.0,p.1,self.sigma)).collect::<Vec<_>>(),self.integration)}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct LocalAverageDepthF1D{pub sigma:f64,pub integration:IntegrationType}
impl LocalAverageDepthF1D{pub fn new(sigma:f64,integration:IntegrationType)->Self{Self{sigma,integration}} pub fn call(&self,ctx:&Context,inter:&Interface1D)->f64{integrate(&inter.sample(2.0).iter().map(|p|gaussian_density(&ctx.depth_map,p.0,p.1,self.sigma)).collect::<Vec<_>>(),self.integration)}}
macro_rules! map_f1d{($name:ident,$field:ident)=>{#[derive(Clone,Copy,Debug,PartialEq)] pub struct $name{pub level:i32,pub integration:IntegrationType,pub sampling:f32}
impl $name{pub fn new(level:i32,integration:IntegrationType,sampling:f32)->Self{Self{level,integration,sampling}} pub fn call(&self,ctx:&Context,inter:&Interface1D)->f64{integrate(&inter.sample(self.sampling).iter().map(|p|ctx.$field.read(self.level,p.0 as i32,p.1 as i32) as f64).collect::<Vec<_>>(),self.integration)}}}}
map_f1d!(GetCompleteViewMapDensityF1D,complete);
#[derive(Clone, Copy, Debug, PartialEq)] pub struct GetDirectionalViewMapDensityF1D{pub orientation:u32,pub level:i32,pub integration:IntegrationType,pub sampling:f32}
impl GetDirectionalViewMapDensityF1D{pub fn new(orientation:u32,level:i32,integration:IntegrationType,sampling:f32)->Self{Self{orientation,level,integration,sampling}} pub fn call(&self,ctx:&Context,inter:&Interface1D)->f64{integrate(&inter.sample(self.sampling).iter().map(|p|ctx.steerable.get(self.orientation as usize).map(|m|m.read(self.level,p.0 as i32,p.1 as i32)).unwrap_or(0.0) as f64).collect::<Vec<_>>(),self.integration)}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct GetSteerableViewMapDensityF1D{pub level:i32,pub integration:IntegrationType,pub sampling:f32}
impl GetSteerableViewMapDensityF1D{pub fn new(level:i32,integration:IntegrationType,sampling:f32)->Self{Self{level,integration,sampling}} pub fn call(&self,ctx:&Context,inter:&Interface1D)->f64{integrate(&inter.sample(self.sampling).iter().map(|p|ctx.steerable.iter().map(|m|m.read(self.level,p.0 as i32,p.1 as i32)).fold(0.0f32,f32::max) as f64).collect::<Vec<_>>(),self.integration)}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct GetViewMapGradientNormF1D{pub level:i32,pub integration:IntegrationType,pub sampling:f32}
impl GetViewMapGradientNormF1D{pub fn new(level:i32,integration:IntegrationType,sampling:f32)->Self{Self{level,integration,sampling}} pub fn call(&self,ctx:&Context,inter:&Interface1D)->f64{integrate(&inter.sample(self.sampling).iter().map(|p|ctx.complete.levels.get(self.level.max(0) as usize).map(|im|gradient_norm(im,p.0 as i32,p.1 as i32)).unwrap_or(0.0) as f64).collect::<Vec<_>>(),self.integration)}}

#[derive(Clone,Copy,Debug,PartialEq)] pub struct DensityLowerThanUP1D{pub threshold:f64,pub sigma:f64}
impl DensityLowerThanUP1D{pub fn new(threshold:f64,sigma:f64)->Self{Self{threshold,sigma}} pub fn with_default_sigma(threshold:f64)->Self{Self::new(threshold,2.0)}
 pub fn get_name(&self)->&'static str{"DensityLowerThanUP1D"}
 pub fn call(&self,ctx:&Context,inter:&Interface1D)->bool{DensityF1D::new(self.sigma,IntegrationType::Mean,2.0).call(ctx,inter)<self.threshold}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let p=DensityLowerThanUP1D::with_default_sigma(0.5); assert_eq!(p.sigma,2.0); assert!(p.call(&Context::default(),&Interface1D{points:vec![(0.0,0.0)]})); }
}
