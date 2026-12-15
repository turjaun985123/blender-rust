//! Freestyle stroke: Canvas implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Canvas.cpp";
pub const ORIGINAL_LINES: u32 = 478;
pub const STATUS: &str = "written-partial: GPU/render-target pixel readback and map file loading are stand-ins";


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

#[derive(Clone,Debug,Default,PartialEq)] pub struct StyleModule{pub name:String,pub visible:bool,pub modified:bool}
impl StyleModule{pub fn new(name:&str)->Self{Self{name:name.to_string(),visible:true,modified:false}}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct StrokeLayer{pub strokes:Vec<Stroke>}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ViewEdge{pub id:u64}
#[derive(Clone,Debug,Default,PartialEq)] pub struct FEdge{pub id:u64}
#[derive(Clone,Debug,Default,PartialEq)] pub struct RGBImage{pub width:usize,pub height:usize,pub pixels:Vec<[f32;4]>}
#[derive(Clone,Debug,Default,PartialEq)] pub struct QImage{pub width:usize,pub height:usize}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ImagePyramid{pub levels:Vec<GrayImage>}
#[derive(Clone,Debug,Default,PartialEq)] pub struct SteerableViewMap{pub orientations:Vec<InformationMap>,pub complete:InformationMap}
impl SteerableViewMap{pub fn read_complete_view_map_pixel(&self,level:i32,x:i32,y:i32)->f32{self.complete.read(level,x,y)}
 pub fn read_steerable_view_map_pixel(&self,orientation:i32,level:i32,x:i32,y:i32)->f32{self.orientations.get(orientation.max(0) as usize).map(|m|m.read(level,x,y)).unwrap_or(0.0)}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ViewMap{pub width:usize,pub height:usize}
pub trait StrokeRenderer{fn render_stroke(&mut self,stroke:&Stroke);}
#[derive(Default)] pub struct RecordingRenderer{pub rendered:usize}
impl StrokeRenderer for RecordingRenderer{fn render_stroke(&mut self,_:&Stroke){self.rendered+=1;}}
pub fn ltstr(a:&str,b:&str)->bool{a<b}
#[derive(Clone,Debug,PartialEq)] pub struct Canvas{pub width:u32,pub height:u32,pub style_modules:Vec<StyleModule>,pub layers:Vec<StrokeLayer>,pub maps:Vec<InformationMap>,pub density_map:Option<InformationMap>,pub steerable:SteerableViewMap,pub selected_fedge:Option<FEdge>,pub record:bool,pub stroke_count:usize,pub maps_path:Option<String>}
impl Default for Canvas{fn default()->Self{Self{width:0,height:0,style_modules:vec![],layers:vec![],maps:vec![],density_map:None,steerable:SteerableViewMap::default(),selected_fedge:None,record:false,stroke_count:0,maps_path:None}}}
impl Canvas{pub fn new(width:u32,height:u32)->Self{Self{width,height,..Default::default()}}
 pub fn width(&self)->u32{self.width} pub fn height(&self)->u32{self.height}
 pub fn border(&self)->((i32,i32),(i32,i32)){((0,0),(self.width as i32,self.height as i32))}
 pub fn scene_3d_bbox(&self)->([f64;3],[f64;3]){([0.0;3],[self.width as f64,self.height as f64,0.0])}
 pub fn pre_draw(&mut self){} pub fn post_draw(&mut self){self.stroke_count=self.layers.iter().map(|l|l.strokes.len()).sum();}
 pub fn draw(&mut self){self.pre_draw();self.post_draw();}
 pub fn clear(&mut self){self.layers.clear();self.stroke_count=0;}
 pub fn erase(&mut self){self.clear();}
 pub fn push_back_style_module(&mut self,m:StyleModule){self.style_modules.push(m);}
 pub fn insert_style_module(&mut self,index:usize,m:StyleModule){let i=index.min(self.style_modules.len());self.style_modules.insert(i,m);}
 pub fn remove_style_module(&mut self,index:usize){if index<self.style_modules.len(){self.style_modules.remove(index);}}
 pub fn swap_style_modules(&mut self,i1:usize,i2:usize){if i1<self.style_modules.len()&&i2<self.style_modules.len(){self.style_modules.swap(i1,i2);}}
 pub fn replace_style_module(&mut self,index:usize,m:StyleModule){if index<self.style_modules.len(){self.style_modules[index]=m;}}
 pub fn set_visible(&mut self,index:usize,visible:bool){if let Some(m)=self.style_modules.get_mut(index){m.visible=visible;}}
 pub fn set_modified(&mut self,index:usize,modified:bool){if let Some(m)=self.style_modules.get_mut(index){m.modified=modified;}}
 pub fn reset_modified(&mut self,modified:bool){for m in &mut self.style_modules{m.modified=modified;}}
 pub fn causal_style_modules(&self,index:usize)->Vec<usize>{(0..=index.min(self.style_modules.len().saturating_sub(1))).collect()}
 pub fn get_current_style_module(&mut self)->Option<&mut StyleModule>{self.style_modules.last_mut()}
 pub fn get_record_flag(&self)->bool{self.record} pub fn get_stroke_count(&self)->usize{self.stroke_count}
 pub fn selected_fedge(&self)->Option<&FEdge>{self.selected_fedge.as_ref()}
 pub fn set_selected_fedge(&mut self,e:Option<FEdge>){self.selected_fedge=e;}
 pub fn set_density_map(&mut self,m:InformationMap){self.density_map=Some(m);}
 pub fn add_layer(&mut self,layer:StrokeLayer){self.stroke_count+=layer.strokes.len();self.layers.push(layer);}
 pub fn render<R:StrokeRenderer>(&mut self,renderer:&mut R){for layer in &self.layers{for s in &layer.strokes{renderer.render_stroke(s);}}}
 pub fn render_basic<R:StrokeRenderer>(&mut self,renderer:&mut R){self.render(renderer);}
 pub fn load_map(&mut self,file_name:&str,map_name:&str,nb_levels:u32,sigma:f32){let _=(file_name,sigma);let levels=(0..nb_levels.max(1)).map(|l|GrayImage::new((self.width>>l).max(1) as usize,(self.height>>l).max(1) as usize,0.0)).collect();self.maps.retain(|m|m.name!=map_name);self.maps.push(InformationMap{name:map_name.to_string(),levels});}
 pub fn read_map_pixel(&self,map_name:&str,level:i32,x:i32,y:i32)->f32{self.maps.iter().find(|m|m.name==map_name).map(|m|m.read(level,x,y)).unwrap_or(0.0)}
 pub fn read_color_pixels(&self,_x:i32,_y:i32,w:i32,h:i32)->RGBImage{RGBImage{width:w.max(0) as usize,height:h.max(0) as usize,pixels:vec![[0.0,0.0,0.0,1.0];(w.max(0)*h.max(0)) as usize]}}
 pub fn read_depth_pixels(&self,_x:i32,_y:i32,w:i32,h:i32)->GrayImage{GrayImage::new(w.max(0) as usize,h.max(0) as usize,0.0)}
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut c=Canvas::new(100,50); c.push_back_style_module(StyleModule::new("a")); c.push_back_style_module(StyleModule::new("b")); c.swap_style_modules(0,1); assert_eq!(c.style_modules[0].name,"b"); c.load_map("f","density",3,2.0); assert_eq!(c.read_map_pixel("density",0,0,0),0.0); let mut r=RecordingRenderer::default(); c.add_layer(StrokeLayer{strokes:vec![Stroke::new(&[(0.0,0.0)])]}); c.render(&mut r); assert_eq!(r.rendered,1); }
}
