//! Freestyle stroke: ContextFunctions implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/ContextFunctions.cpp";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written-partial: global Canvas singleton passed explicitly";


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

#[derive(Clone,Debug,Default,PartialEq)] pub struct FEdge{pub id:u64}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Canvas{pub width:u32,pub height:u32,pub timestamp:u32,pub maps:Vec<InformationMap>,pub complete:InformationMap,pub steerable:Vec<InformationMap>,pub selected:Option<FEdge>}
impl Canvas{pub fn border(&self)->((i32,i32),(i32,i32)){((0,0),(self.width as i32,self.height as i32))}
 pub fn load_map(&mut self,_file:&str,name:&str,nb_levels:u32,_sigma:f32){self.maps.push(InformationMap{name:name.to_string(),levels:vec![GrayImage::default();nb_levels.max(1) as usize]});}
 pub fn read_map_pixel(&self,name:&str,level:i32,x:i32,y:i32)->f32{self.maps.iter().find(|m|m.name==name).map(|m|m.read(level,x,y)).unwrap_or(0.0)}}
pub fn get_time_stamp_cf(canvas:&Canvas)->u32{canvas.timestamp}
pub fn get_canvas_width_cf(canvas:&Canvas)->u32{canvas.width}
pub fn get_canvas_height_cf(canvas:&Canvas)->u32{canvas.height}
pub fn get_border_cf(canvas:&Canvas)->((i32,i32),(i32,i32)){canvas.border()}
pub fn load_map_cf(canvas:&mut Canvas,file:&str,name:&str,nb_levels:u32,sigma:f32){canvas.load_map(file,name,nb_levels,sigma);}
pub fn read_map_pixel_cf(canvas:&Canvas,name:&str,level:i32,x:u32,y:u32)->f32{canvas.read_map_pixel(name,level,x as i32,y as i32)}
pub fn read_complete_view_map_pixel_cf(canvas:&Canvas,level:i32,x:u32,y:u32)->f32{canvas.complete.read(level,x as i32,y as i32)}
pub fn read_directional_view_map_pixel_cf(canvas:&Canvas,orientation:i32,level:i32,x:u32,y:u32)->f32{canvas.steerable.get(orientation.max(0) as usize).map(|m|m.read(level,x as i32,y as i32)).unwrap_or(0.0)}
pub fn get_selected_fedge_cf(canvas:&Canvas)->Option<&FEdge>{canvas.selected.as_ref()}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut c=Canvas{width:10,height:10,..Default::default()}; load_map_cf(&mut c,"f","m",2,2.0); assert_eq!(read_map_pixel_cf(&c,"m",0,0,0),0.0); assert_eq!(get_border_cf(&c),((0,0),(10,10))); assert!(get_selected_fedge_cf(&c).is_none()); }
}
