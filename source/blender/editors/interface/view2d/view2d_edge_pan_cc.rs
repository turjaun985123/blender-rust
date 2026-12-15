//! Edge-pan state, speed ramp and operator properties.
//! Stand-ins replace DNA/WM/GPU types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/view2d/view2d_edge_pan.cc";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: WM timer/event integration, region lookup";

#[derive(Clone,Copy,Debug)] pub struct Rect{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum PanDir{None,Negative,Positive}
impl PanDir{pub fn sign(&self)->f32{match self{Self::None=>0.0,Self::Negative=>-1.0,Self::Positive=>1.0}}}
#[derive(Clone,Debug)]
pub struct View2DEdgePanData{
 pub speed_ramp:f32,pub max_speed:f32,pub delay:f32,pub zoom_influence:f32,
 pub widget_unit:f32,pub zoom_x:f32,pub zoom_y:f32,
 pub limits:Option<Rect>,pub start_x:Option<f64>,pub start_y:Option<f64>,
 pub last_time:Option<f64>,pub dir_x:PanDir,pub dir_y:PanDir,pub active:bool}
impl Default for View2DEdgePanData{fn default()->Self{Self{speed_ramp:1.0,max_speed:500.0,delay:1.0,
 zoom_influence:0.0,widget_unit:20.0,zoom_x:1.0,zoom_y:1.0,limits:None,start_x:None,start_y:None,
 last_time:None,dir_x:PanDir::None,dir_y:PanDir::None,active:false}}}
pub fn view2d_edge_pan_poll(has_region:bool,has_view2d:bool)->bool{has_region&&has_view2d}
pub fn smootherstep(domain_max:f32,x:f32)->f32{
 if domain_max<=0.0{return 1.0;}
 let t=(x/domain_max).clamp(0.0,1.0);t*t*t*(t*(t*6.0-15.0)+10.0)}
impl View2DEdgePanData{
 pub fn init(&mut self,speed_ramp:f32,max_speed:f32,delay:f32,zoom_influence:f32){
  debug_assert!(speed_ramp>0.0);
  self.speed_ramp=speed_ramp.max(f32::EPSILON);self.max_speed=max_speed;
  self.delay=delay;self.zoom_influence=zoom_influence.clamp(0.0,1.0);self.active=true;}
 pub fn set_limits(&mut self,limits:Rect){self.limits=Some(limits);}
 pub fn reset(&mut self){self.start_x=None;self.start_y=None;self.last_time=None;
  self.dir_x=PanDir::None;self.dir_y=PanDir::None;}
 pub fn cancel(&mut self){self.reset();self.active=false;}
 fn manage_delay_timers(&mut self,dx:PanDir,dy:PanDir,now:f64){
  if dx==PanDir::None{self.start_x=None;}else if self.start_x.is_none()||self.dir_x!=dx{self.start_x=Some(now);}
  if dy==PanDir::None{self.start_y=None;}else if self.start_y.is_none()||self.dir_y!=dy{self.start_y=Some(now);}
  self.dir_x=dx;self.dir_y=dy;}
 fn speed(&self,coord:f32,horizontal:bool,now:f64)->f32{
  let Some(l)=self.limits else{return 0.0};
  let (lo,hi,start,zoom)=if horizontal{(l.xmin,l.xmax,self.start_x,self.zoom_x)}
   else{(l.ymin,l.ymax,self.start_y,self.zoom_y)};
  let distance=if coord<lo{lo-coord}else if coord>hi{coord-hi}else{0.0};
  let distance_factor=(distance/(self.speed_ramp*self.widget_unit)).clamp(0.0,1.0);
  let delay_factor=if self.delay>0.01{
    smootherstep(self.delay,start.map(|s|(now-s) as f32).unwrap_or(0.0))}else{1.0};
  let zoom_factor=1.0+self.zoom_influence.clamp(0.0,1.0)*(zoom-1.0);
  distance_factor*delay_factor*zoom_factor*self.max_speed*self.widget_unit/20.0}
 /// Returns view-space delta to apply this tick.
 pub fn apply(&mut self,xy:(f32,f32),now:f64)->(f32,f32){
  if !self.active{return (0.0,0.0);}
  let Some(l)=self.limits else{return (0.0,0.0)};
  let dx_dir=if xy.0<l.xmin{PanDir::Negative}else if xy.0>l.xmax{PanDir::Positive}else{PanDir::None};
  let dy_dir=if xy.1<l.ymin{PanDir::Negative}else if xy.1>l.ymax{PanDir::Positive}else{PanDir::None};
  self.manage_delay_timers(dx_dir,dy_dir,now);
  let dt=self.last_time.map(|t|(now-t).max(0.0) as f32).unwrap_or(0.0);
  self.last_time=Some(now);
  let dx=if dx_dir!=PanDir::None{dt*self.speed(xy.0,true,now)*dx_dir.sign()}else{0.0};
  let dy=if dy_dir!=PanDir::None{dt*self.speed(xy.1,false,now)*dy_dir.sign()}else{0.0};
  (dx,dy)}
 pub fn apply_event(&mut self,xy:(f32,f32),now:f64,is_timer:bool)->(f32,f32){
  if is_timer{self.apply(xy,now)}else{self.last_time=Some(now);(0.0,0.0)}}
}
#[derive(Clone,Debug,PartialEq)] pub struct EdgePanProps{pub speed_ramp:f32,pub max_speed:f32,pub delay:f32,pub zoom_influence:f32}
impl Default for EdgePanProps{fn default()->Self{Self{speed_ramp:1.0,max_speed:500.0,delay:1.0,zoom_influence:0.0}}}
pub const EDGE_PAN_PROP_DEFS:&[(&str,&str,&str)]=&[
 ("speed_ramp","Speed Ramp","Width of the zone in UI units where speed increases with distance from the edge"),
 ("max_speed","Maximum Speed","Maximum speed in UI units per second"),
 ("delay","Delay","Delay in seconds before maximum speed is reached"),
 ("zoom_influence","Zoom Influence","Influence of the zoom factor on scroll speed")];
pub fn view2d_edge_pan_operator_properties()->EdgePanProps{EdgePanProps::default()}
pub fn view2d_edge_pan_operator_properties_ex(speed_ramp:f32,max_speed:f32,delay:f32,zoom_influence:f32)->EdgePanProps{
 EdgePanProps{speed_ramp,max_speed,delay,zoom_influence}}
pub fn view2d_edge_pan_operator_init(props:&EdgePanProps)->View2DEdgePanData{
 let mut d=View2DEdgePanData::default();
 d.init(props.speed_ramp,props.max_speed,props.delay,props.zoom_influence);d}
#[cfg(test)] mod tests{use super::*;
 #[test] fn smootherstep_ends(){assert_eq!(smootherstep(1.0,0.0),0.0);assert_eq!(smootherstep(1.0,2.0),1.0);
  assert!((smootherstep(1.0,0.5)-0.5).abs()<1e-6);}
 #[test] fn inside_no_pan(){let mut d=view2d_edge_pan_operator_init(&EdgePanProps::default());
  d.set_limits(Rect{xmin:0.0,xmax:100.0,ymin:0.0,ymax:100.0});
  assert_eq!(d.apply((50.0,50.0),0.0),(0.0,0.0));assert_eq!(d.apply((50.0,50.0),1.0),(0.0,0.0));}
 #[test] fn outside_pans_after_delay(){let mut p=EdgePanProps::default();p.delay=0.0;
  let mut d=view2d_edge_pan_operator_init(&p);
  d.set_limits(Rect{xmin:0.0,xmax:100.0,ymin:0.0,ymax:100.0});
  let _=d.apply((120.0,50.0),0.0);let (dx,dy)=d.apply((120.0,50.0),0.1);
  assert!(dx>0.0&&dy==0.0);}}
