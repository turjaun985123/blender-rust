//! Freestyle stroke: AdvancedFunctions0D implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/AdvancedFunctions0D.cpp";
pub const ORIGINAL_LINES: u32 = 105;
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

#[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct Interface0D{pub point:(f64,f64),pub depth:f64}
#[derive(Clone, Debug, Default, PartialEq)] pub struct Context{pub density_map:GrayImage,pub depth_map:GrayImage,pub maps:Vec<InformationMap>,pub steerable:Vec<InformationMap>,pub complete:InformationMap}
impl Context{pub fn map(&self,name:&str)->Option<&InformationMap>{self.maps.iter().find(|m|m.name==name)}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct DensityF0D{pub sigma:f64}
impl Default for DensityF0D{fn default()->Self{Self{sigma:2.0}}}
impl DensityF0D{pub fn new(sigma:f64)->Self{Self{sigma}} pub fn call(&self,ctx:&Context,it:&Interface0D)->f64{gaussian_density(&ctx.density_map,it.point.0,it.point.1,self.sigma)}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct LocalAverageDepthF0D{pub mask_size:f32}
impl Default for LocalAverageDepthF0D{fn default()->Self{Self{mask_size:5.0}}}
impl LocalAverageDepthF0D{pub fn new(mask_size:f32)->Self{Self{mask_size}} pub fn call(&self,ctx:&Context,it:&Interface0D)->f64{gaussian_density(&ctx.depth_map,it.point.0,it.point.1,(self.mask_size*0.5) as f64)}}
#[derive(Clone, Debug, PartialEq)] pub struct ReadMapPixelF0D{pub map_name:String,pub level:i32}
impl ReadMapPixelF0D{pub fn new(map_name:&str,level:i32)->Self{Self{map_name:map_name.to_string(),level}} pub fn call(&self,ctx:&Context,it:&Interface0D)->f32{ctx.map(&self.map_name).map(|m|m.read(self.level,it.point.0 as i32,it.point.1 as i32)).unwrap_or(0.0)}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct ReadSteerableViewMapPixelF0D{pub orientation:u32,pub level:i32}
impl ReadSteerableViewMapPixelF0D{pub fn new(orientation:u32,level:i32)->Self{Self{orientation,level}} pub fn call(&self,ctx:&Context,it:&Interface0D)->f32{ctx.steerable.get(self.orientation as usize).map(|m|m.read(self.level,it.point.0 as i32,it.point.1 as i32)).unwrap_or(0.0)}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct ReadCompleteViewMapPixelF0D{pub level:i32}
impl ReadCompleteViewMapPixelF0D{pub fn new(level:i32)->Self{Self{level}} pub fn call(&self,ctx:&Context,it:&Interface0D)->f32{ctx.complete.read(self.level,it.point.0 as i32,it.point.1 as i32)}}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct GetViewMapGradientNormF0D{pub level:i32}
impl GetViewMapGradientNormF0D{pub fn new(level:i32)->Self{Self{level}} pub fn call(&self,ctx:&Context,it:&Interface0D)->f32{ctx.complete.levels.get(self.level.max(0) as usize).map(|im|gradient_norm(im,it.point.0 as i32,it.point.1 as i32)).unwrap_or(0.0)}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut ctx=Context::default(); ctx.complete=InformationMap{name:"c".into(),levels:vec![GrayImage::new(3,3,0.5)]}; assert_eq!(ReadCompleteViewMapPixelF0D::new(0).call(&ctx,&Interface0D{point:(1.0,1.0),depth:0.0}),0.5); assert_eq!(GetViewMapGradientNormF0D::new(0).call(&ctx,&Interface0D{point:(1.0,1.0),depth:0.0}),0.0); }
}
