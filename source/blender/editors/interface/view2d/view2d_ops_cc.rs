//! View2D operators: pan, scroll, zoom, border zoom, scroller, reset.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/view2d/view2d_ops.cc";
pub const ORIGINAL_LINES: u32 = 2377;
pub const STATUS: &str = "written-partial: WM modal/event/cursor/timer integration, NDOF device, gesture handling";

pub const VIEW_ZOOMFAC_DEFAULT:f32=0.0375;
pub mod opflag{pub const BLOCKING:u32=1<<0;pub const GRAB_CURSOR_XY:u32=1<<1;
 pub const INTERNAL:u32=1<<2;pub const LOCK_BYPASS:u32=1<<3;}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum OpStatus{Finished,Cancelled,RunningModal,PassThrough}
#[derive(Clone,Debug,PartialEq)] pub struct PropDef{pub id:&'static str,pub label:&'static str,
 pub kind:&'static str,pub description:&'static str,pub default_f:f32,pub hidden:bool}
const fn prop(id:&'static str,label:&'static str,kind:&'static str)->PropDef{
 PropDef{id,label,kind,description:"",default_f:0.0,hidden:false}}
#[derive(Clone,Debug)] pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub flag:u32,pub poll:&'static str,pub props:Vec<PropDef>}
fn delta_props()->Vec<PropDef>{vec![prop("deltax","Delta X","int"),prop("deltay","Delta Y","int")]}
fn zoom_props(sign:f32)->Vec<PropDef>{["zoomfacx","zoomfacy"].iter().zip(["Zoom Factor X","Zoom Factor Y"])
 .map(|(id,label)|PropDef{default_f:sign*VIEW_ZOOMFAC_DEFAULT,..prop(id,label,"float")}).collect()}
pub fn operator_table()->Vec<OperatorDef>{
 let mut page_down=delta_props();page_down.push(PropDef{description:"Scroll down one page",..prop("page","Page","bool")});
 let mut page_up=delta_props();page_up.push(PropDef{description:"Scroll up one page",..prop("page","Page","bool")});
 vec![
  OperatorDef{idname:"VIEW2D_OT_pan",name:"Pan View",description:"Pan the view",
   flag:opflag::BLOCKING|opflag::GRAB_CURSOR_XY,poll:"view_pan_poll",props:delta_props()},
  OperatorDef{idname:"VIEW2D_OT_edge_pan",name:"View Edge Pan",
   description:"Pan the view when the mouse is held at an edge",flag:opflag::INTERNAL,
   poll:"view2d_edge_pan_poll",props:vec![]},
  OperatorDef{idname:"VIEW2D_OT_scroll_right",name:"Scroll Right",description:"Scroll the view right",
   flag:0,poll:"view_pan_poll",props:delta_props()},
  OperatorDef{idname:"VIEW2D_OT_scroll_left",name:"Scroll Left",description:"Scroll the view left",
   flag:0,poll:"view_pan_poll",props:delta_props()},
  OperatorDef{idname:"VIEW2D_OT_scroll_down",name:"Scroll Down",description:"Scroll the view down",
   flag:0,poll:"view_pan_poll",props:page_down},
  OperatorDef{idname:"VIEW2D_OT_scroll_up",name:"Scroll Up",description:"Scroll the view up",
   flag:0,poll:"view_pan_poll",props:page_up},
  OperatorDef{idname:"VIEW2D_OT_zoom_in",name:"Zoom In",description:"Zoom in the view",
   flag:0,poll:"view_zoom_poll",props:zoom_props(1.0)},
  OperatorDef{idname:"VIEW2D_OT_zoom_out",name:"Zoom Out",description:"Zoom out the view",
   flag:0,poll:"view_zoom_poll",props:zoom_props(-1.0)},
  OperatorDef{idname:"VIEW2D_OT_zoom",name:"Zoom 2D View",description:"Zoom in/out the view",
   flag:opflag::BLOCKING|opflag::GRAB_CURSOR_XY,poll:"view_zoom_poll",
   props:vec![PropDef{hidden:true,..prop("deltax","Delta X","float")},
              PropDef{hidden:true,..prop("deltay","Delta Y","float")}]},
  OperatorDef{idname:"VIEW2D_OT_zoom_border",name:"Zoom to Border",
   description:"Zoom in the view to the nearest item contained in the border",
   flag:0,poll:"view_zoom_poll",props:vec![]},
  OperatorDef{idname:"VIEW2D_OT_ndof",name:"NDOF Pan/Zoom",
   description:"Use a 3D mouse device to pan/zoom the view",flag:opflag::LOCK_BYPASS,
   poll:"view2d_poll",props:vec![]},
  OperatorDef{idname:"VIEW2D_OT_smoothview",name:"Smooth View 2D",description:"",
   flag:opflag::INTERNAL,poll:"view2d_poll",props:vec![]},
  OperatorDef{idname:"VIEW2D_OT_scroller_activate",name:"Scroller Activate",
   description:"Scroll view by mouse click and drag",flag:opflag::BLOCKING,
   poll:"scroller_activate_poll",props:vec![]},
  OperatorDef{idname:"VIEW2D_OT_reset",name:"Reset View",description:"Reset the view",
   flag:0,poll:"view2d_poll",props:vec![]},
 ]}
#[derive(Clone,Copy,Debug,Default)] pub struct Rctf{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
impl Rctf{pub fn width(&self)->f32{self.xmax-self.xmin}pub fn height(&self)->f32{self.ymax-self.ymin}
 pub fn center(&self)->(f32,f32){((self.xmin+self.xmax)/2.0,(self.ymin+self.ymax)/2.0)}}
#[derive(Clone,Debug)] pub struct View{pub tot:Rctf,pub cur:Rctf,pub mask_w:f32,pub mask_h:f32,
 pub lock_zoom_x:bool,pub lock_zoom_y:bool,pub lock_ofs_x:bool,pub lock_ofs_y:bool,
 pub minzoom:f32,pub maxzoom:f32,pub page_size_y:f32}
impl Default for View{fn default()->Self{let r=Rctf{xmin:0.0,xmax:100.0,ymin:0.0,ymax:100.0};
 Self{tot:r,cur:r,mask_w:100.0,mask_h:100.0,lock_zoom_x:false,lock_zoom_y:false,
 lock_ofs_x:false,lock_ofs_y:false,minzoom:0.01,maxzoom:1000.0,page_size_y:0.0}}}
impl View{
 pub fn scale_x(&self)->f32{self.mask_w/self.cur.width().max(f32::EPSILON)}
 pub fn scale_y(&self)->f32{self.mask_h/self.cur.height().max(f32::EPSILON)}
 pub fn clamp_cur(&mut self){
  for (lo,hi,tlo,thi,locked) in [
   (&mut self.cur.xmin,&mut self.cur.xmax,self.tot.xmin,self.tot.xmax,self.lock_ofs_x),
   (&mut self.cur.ymin,&mut self.cur.ymax,self.tot.ymin,self.tot.ymax,self.lock_ofs_y)]{
   if locked{continue;}
   let size=*hi-*lo;
   if size>=thi-tlo{let c=(tlo+thi)/2.0;*lo=c-size/2.0;*hi=c+size/2.0;}
   else if *lo<tlo{*hi+=tlo-*lo;*lo=tlo;}
   else if *hi>thi{*lo-=*hi-thi;*hi=thi;}}}
 pub fn pan_pixels(&mut self,dx:f32,dy:f32){
  if !self.lock_ofs_x{let d=-dx/self.scale_x();self.cur.xmin+=d;self.cur.xmax+=d;}
  if !self.lock_ofs_y{let d=-dy/self.scale_y();self.cur.ymin+=d;self.cur.ymax+=d;}
  self.clamp_cur();}
 pub fn zoom_step(&mut self,facx:f32,facy:f32,anchor:Option<(f32,f32)>){
  // fac is the per-step zoom increment; negative zooms out symmetrically.
  let conv=|f:f32|if f>=0.0{1.0/(1.0+f)}else{1.0-f};
  let c=anchor.unwrap_or_else(||self.cur.center());
  if !self.lock_zoom_x{let k=conv(facx);
   self.cur.xmin=c.0+(self.cur.xmin-c.0)*k;self.cur.xmax=c.0+(self.cur.xmax-c.0)*k;}
  if !self.lock_zoom_y{let k=conv(facy);
   self.cur.ymin=c.1+(self.cur.ymin-c.1)*k;self.cur.ymax=c.1+(self.cur.ymax-c.1)*k;}
  self.clamp_zoom();self.clamp_cur();}
 fn clamp_zoom(&mut self){
  let zx=self.scale_x().clamp(self.minzoom,self.maxzoom);
  let zy=self.scale_y().clamp(self.minzoom,self.maxzoom);
  let c=self.cur.center();
  if !self.lock_zoom_x{let w=self.mask_w/zx;self.cur.xmin=c.0-w/2.0;self.cur.xmax=c.0+w/2.0;}
  if !self.lock_zoom_y{let h=self.mask_h/zy;self.cur.ymin=c.1-h/2.0;self.cur.ymax=c.1+h/2.0;}}
 pub fn border_zoom(&mut self,border:Rctf){
  if border.width()<=0.0||border.height()<=0.0{return;}
  let aspect=self.mask_w/self.mask_h.max(1.0);
  let mut r=border;
  if r.width()/r.height()<aspect{let w=r.height()*aspect;let c=r.center().0;r.xmin=c-w/2.0;r.xmax=c+w/2.0;}
  else{let h=r.width()/aspect;let c=r.center().1;r.ymin=c-h/2.0;r.ymax=c+h/2.0;}
  self.cur=r;self.clamp_zoom();self.clamp_cur();}
 pub fn reset(&mut self){self.cur=self.tot;}
 pub fn page_height(&self)->f32{if self.page_size_y!=0.0{self.page_size_y}else{self.cur.height()}}
}
pub fn view2d_poll(has_region:bool,has_view2d:bool)->bool{has_region&&has_view2d}
pub fn view_pan_poll(v:&View)->bool{!(v.lock_ofs_x&&v.lock_ofs_y)}
pub fn view_zoom_poll(v:&View)->bool{!(v.lock_zoom_x&&v.lock_zoom_y)}
pub fn view_zoom_axis_lock_defaults(space:&str)->[bool;2]{
 // Sequencer does not zoom vertically by default.
 if space=="SEQUENCE_EDITOR"{[true,false]}else{[true,true]}}
pub fn view2d_scroll_delta_y_snap_page_size(delta:f32,page:f32)->f32{
 if page<=0.0{delta}else{(delta/page).round()*page}}
#[derive(Clone,Debug,Default)] pub struct PanData{pub invoke_event:i32,pub last:(i32,i32),
 pub total_delta:(i32,i32),pub active:bool}
impl PanData{
 pub fn invoke(&mut self,event:i32,xy:(i32,i32))->OpStatus{
  self.invoke_event=event;self.last=xy;self.active=true;OpStatus::RunningModal}
 pub fn modal(&mut self,v:&mut View,event:i32,xy:(i32,i32),esc:i32)->OpStatus{
  if !self.active{return OpStatus::Cancelled;}
  if event==self.invoke_event||event==esc{self.active=false;return OpStatus::Finished;}
  let d=(xy.0-self.last.0,xy.1-self.last.1);self.last=xy;
  self.total_delta.0+=d.0;self.total_delta.1+=d.1;
  v.pan_pixels(d.0 as f32,d.1 as f32);OpStatus::RunningModal}
 pub fn cancel(&mut self){self.active=false;}}
#[derive(Clone,Debug,Default)] pub struct ZoomData{pub invoke_event:i32,pub last:(i32,i32),
 pub total_delta:(f32,f32),pub zoom_to_mouse:bool,pub active:bool}
impl ZoomData{
 pub fn modal(&mut self,v:&mut View,event:i32,xy:(i32,i32),esc:i32,anchor:(f32,f32))->OpStatus{
  if event==self.invoke_event||event==esc{self.active=false;return OpStatus::Finished;}
  let zoomfac=(0.001*v.maxzoom).clamp(0.001,0.01);
  let facx=zoomfac*(xy.0-self.last.0) as f32;
  let facy=zoomfac*(xy.1-self.last.1) as f32;
  self.last=xy;self.total_delta.0+=facx;self.total_delta.1+=facy;
  v.zoom_step(facx,facy,if self.zoom_to_mouse{Some(anchor)}else{None});
  OpStatus::RunningModal}}
#[derive(Clone,Debug)] pub struct SmoothViewStore{pub from:Rctf,pub to:Rctf,pub duration:f32,pub elapsed:f32}
impl SmoothViewStore{
 pub fn step(&mut self,dt:f32)->Rctf{
  self.elapsed+=dt;let t=if self.duration<=0.0{1.0}else{(self.elapsed/self.duration).clamp(0.0,1.0)};
  let e=t*t*(3.0-2.0*t);let l=|a:f32,b:f32|a+(b-a)*e;
  Rctf{xmin:l(self.from.xmin,self.to.xmin),xmax:l(self.from.xmax,self.to.xmax),
       ymin:l(self.from.ymin,self.to.ymin),ymax:l(self.from.ymax,self.to.ymax)}}
 pub fn done(&self)->bool{self.elapsed>=self.duration}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ScrollHandle{MinOutside,Min,Bar,Max,MaxOutside}
pub fn scrollbar_zone_get(coord:i32,bar_min:i32,bar_max:i32)->ScrollHandle{
 let handle=8;
 if coord<bar_min-handle{ScrollHandle::MinOutside}
 else if coord<bar_min{ScrollHandle::Min}
 else if coord<=bar_max{ScrollHandle::Bar}
 else if coord<=bar_max+handle{ScrollHandle::Max}
 else{ScrollHandle::MaxOutside}}
#[derive(Clone,Debug)] pub struct ScrollerMove{pub scroller:char,pub zone:ScrollHandle,
 pub scrollbar_width:i32,pub orig:i32,pub active:bool}
impl ScrollerMove{
 pub fn apply(&self,v:&mut View,delta_px:f32){
  // Dragging the bar pans; dragging a handle zooms that axis.
  match self.zone{
   ScrollHandle::Bar=>{if self.scroller=='h'{v.pan_pixels(-delta_px,0.0);}else{v.pan_pixels(0.0,-delta_px);}}
   ScrollHandle::Min|ScrollHandle::Max=>{
    let f=delta_px*0.01;
    if self.scroller=='h'{v.zoom_step(f,0.0,None);}else{v.zoom_step(0.0,f,None);}}
   ScrollHandle::MinOutside|ScrollHandle::MaxOutside=>{
    let page=v.page_height();
    if self.scroller=='v'{v.pan_pixels(0.0,if self.zone==ScrollHandle::MinOutside{page}else{-page});}
    else{v.pan_pixels(if self.zone==ScrollHandle::MinOutside{page}else{-page},0.0);}}}}}
pub fn scroll_exec(v:&mut View,dir:(i32,i32),deltax:i32,deltay:i32,page:bool)->OpStatus{
 let mut dy=deltay as f32;
 if page{dy=v.page_height()*v.scale_y();}
 v.pan_pixels(dir.0 as f32*deltax as f32,dir.1 as f32*dy);OpStatus::Finished}
pub fn ndof_apply(v:&mut View,pan:(f32,f32),zoom:f32)->OpStatus{
 if pan!=(0.0,0.0)&&view_pan_poll(v){v.pan_pixels(pan.0,pan.1);}
 if zoom!=0.0&&view_zoom_poll(v){v.zoom_step(zoom,zoom,None);}
 OpStatus::Finished}
#[cfg(test)] mod tests{use super::*;
 #[test] fn table_complete(){let t=operator_table();assert_eq!(t.len(),14);
  assert!(t.iter().any(|o|o.idname=="VIEW2D_OT_scroller_activate"));}
 #[test] fn zoom_in_shrinks_cur(){let mut v=View::default();v.tot=Rctf{xmin:-1000.0,xmax:1000.0,ymin:-1000.0,ymax:1000.0};
  let w=v.cur.width();v.zoom_step(VIEW_ZOOMFAC_DEFAULT,VIEW_ZOOMFAC_DEFAULT,None);
  assert!(v.cur.width()<w);}
 #[test] fn pan_modal_exit(){let mut v=View::default();let mut p=PanData::default();
  p.invoke(1,(0,0));assert_eq!(p.modal(&mut v,2,(10,0),27),OpStatus::RunningModal);
  assert_eq!(p.modal(&mut v,1,(10,0),27),OpStatus::Finished);}
 #[test] fn zone(){assert_eq!(scrollbar_zone_get(50,40,60),ScrollHandle::Bar);
  assert_eq!(scrollbar_zone_get(0,40,60),ScrollHandle::MinOutside);}}
