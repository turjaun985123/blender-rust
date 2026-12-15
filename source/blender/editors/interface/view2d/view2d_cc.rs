//! View2D core: rect validation, masks, mapping, zoom/pan limits.
//! Stand-ins replace DNA/WM/GPU types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/view2d/view2d.cc";
pub const ORIGINAL_LINES: u32 = 2181;
pub const STATUS: &str = "written-partial: GPU grid/scroller drawing, WM sync/notifiers, region/context integration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Rctf{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
impl Rctf{
 pub fn new(xmin:f32,xmax:f32,ymin:f32,ymax:f32)->Self{Self{xmin,xmax,ymin,ymax}}
 pub fn width(&self)->f32{self.xmax-self.xmin}
 pub fn height(&self)->f32{self.ymax-self.ymin}
 pub fn center(&self)->(f32,f32){((self.xmin+self.xmax)*0.5,(self.ymin+self.ymax)*0.5)}
 pub fn contains(&self,x:f32,y:f32)->bool{x>=self.xmin&&x<=self.xmax&&y>=self.ymin&&y<=self.ymax}
 pub fn translate(&mut self,dx:f32,dy:f32){self.xmin+=dx;self.xmax+=dx;self.ymin+=dy;self.ymax+=dy;}
 pub fn is_valid(&self)->bool{self.width()>0.0&&self.height()>0.0&&self.xmin.is_finite()&&self.ymax.is_finite()}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Rcti{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl Rcti{pub fn width(&self)->i32{self.xmax-self.xmin} pub fn height(&self)->i32{self.ymax-self.ymin}
 pub fn contains(&self,x:i32,y:i32)->bool{x>=self.xmin&&x<=self.xmax&&y>=self.ymin&&y<=self.ymax}}

pub mod scroll{pub const HORIZONTAL:u32=1<<0;pub const VERTICAL:u32=1<<1;pub const LEFT:u32=1<<2;
 pub const RIGHT:u32=1<<3;pub const BOTTOM:u32=1<<4;pub const TOP:u32=1<<5;
 pub const HORIZONTAL_HIDE:u32=1<<6;pub const VERTICAL_HIDE:u32=1<<7;
 pub const HORIZONTAL_FULLR:u32=1<<8;pub const VERTICAL_FULLR:u32=1<<9;
 pub const HORIZONTAL_HANDLES:u32=1<<10;pub const VERTICAL_HANDLES:u32=1<<11;}
pub mod keep{pub const ASPECT:u32=1<<0;pub const LIMIT_ZOOM:u32=1<<1;pub const LOCK_ZOOM_X:u32=1<<2;
 pub const LOCK_ZOOM_Y:u32=1<<3;pub const LOCK_OFS_X:u32=1<<4;pub const LOCK_OFS_Y:u32=1<<5;}
pub mod align{pub const NO_NEG_X:u32=1<<0;pub const NO_POS_X:u32=1<<1;pub const NO_NEG_Y:u32=1<<2;pub const NO_POS_Y:u32=1<<3;}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CommonView{Standard,List,Stack,Header,Panels}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum KeepTot{Free,Bounds,Strict}

#[derive(Clone,Debug)]
pub struct View2D{pub tot:Rctf,pub cur:Rctf,pub mask:Rcti,pub hor:Rcti,pub vert:Rcti,
 pub winx:i32,pub winy:i32,pub scroll:u32,pub keepzoom:u32,pub keepofs:u32,pub align:u32,
 pub keeptot:KeepTot,pub minzoom:f32,pub maxzoom:f32,pub page_size_y:f32,
 pub is_init:bool,pub sync_locked:bool,pub zoom_cache:Option<(f32,f32)>}
impl Default for View2D{fn default()->Self{Self{tot:Rctf::default(),cur:Rctf::default(),mask:Rcti::default(),
 hor:Rcti::default(),vert:Rcti::default(),winx:0,winy:0,scroll:0,keepzoom:0,keepofs:0,align:0,
 keeptot:KeepTot::Free,minzoom:0.01,maxzoom:1000.0,page_size_y:0.0,is_init:false,sync_locked:false,zoom_cache:None}}}

pub fn clamp_float_to_int(v:f32)->i32{if !v.is_finite(){0}else{v.clamp(i32::MIN as f32,i32::MAX as f32) as i32}}
pub fn clamp_rctf_to_rcti(r:&Rctf)->Rcti{Rcti{xmin:clamp_float_to_int(r.xmin),xmax:clamp_float_to_int(r.xmax),
 ymin:clamp_float_to_int(r.ymin),ymax:clamp_float_to_int(r.ymax)}}
pub fn view2d_page_size_y(v:&View2D)->f32{if v.page_size_y!=0.0{v.page_size_y}else{v.mask.height() as f32}}
pub fn view2d_scroll_mapped(mut s:u32)->u32{
 if s&scroll::HORIZONTAL_FULLR!=0{s&=!scroll::HORIZONTAL;}
 if s&scroll::VERTICAL_FULLR!=0{s&=!scroll::VERTICAL;} s}
pub fn view2d_mask_from_win(v:&View2D)->Rcti{Rcti{xmin:0,ymin:0,xmax:v.winx-1,ymax:v.winy-1}}

impl View2D{
 pub fn region_reinit(&mut self,winx:i32,winy:i32,kind:CommonView){
  let do_init=!self.is_init; self.winx=winx.max(1); self.winy=winy.max(1);
  match kind{
   CommonView::Standard=>{self.keepzoom=keep::ASPECT|keep::LIMIT_ZOOM;self.minzoom=0.01;self.maxzoom=1000.0;
    self.align=align::NO_NEG_X|align::NO_NEG_Y;self.keeptot=KeepTot::Bounds;
    if do_init{self.tot=Rctf::new(0.0,(winx-1) as f32,0.0,(winy-1) as f32);self.cur=self.tot;}}
   CommonView::List=>{self.lock_zoom();self.align=align::NO_NEG_X|align::NO_POS_Y;self.keeptot=KeepTot::Strict;}
   CommonView::Stack|CommonView::Header|CommonView::Panels=>{self.lock_zoom();
    self.align=align::NO_NEG_X|align::NO_NEG_Y;self.keeptot=KeepTot::Strict;
    if do_init&&kind==CommonView::Header{self.tot=Rctf::new(0.0,winx as f32,0.0,winy as f32);self.cur=self.tot;}}
  }
  self.is_init=true; self.masks(None); self.cur_rect_validate_resize(false);
 }
 fn lock_zoom(&mut self){self.keepzoom=keep::LOCK_ZOOM_X|keep::LOCK_ZOOM_Y|keep::LIMIT_ZOOM|keep::ASPECT;
  self.minzoom=1.0;self.maxzoom=1.0;}
 pub fn masks(&mut self,mask_scroll:Option<Rcti>){
  self.mask=view2d_mask_from_win(self); let ms=mask_scroll.unwrap_or(self.mask);
  if self.scroll&scroll::HORIZONTAL_HIDE!=0&&self.scroll&scroll::HORIZONTAL_HANDLES==0{
   if self.tot.width()>self.cur.width(){self.scroll&=!scroll::HORIZONTAL_FULLR;}
   else{self.scroll|=scroll::HORIZONTAL_FULLR;}}
  if self.scroll&scroll::VERTICAL_HIDE!=0&&self.scroll&scroll::VERTICAL_HANDLES==0{
   if self.tot.height()+0.01>self.cur.height(){self.scroll&=!scroll::VERTICAL_FULLR;}
   else{self.scroll|=scroll::VERTICAL_FULLR;}}
  let (sw,sh)=self.scroller_size();
  if self.scroll&scroll::LEFT!=0{self.vert=ms;self.vert.xmax=self.vert.xmin+sw;}
  else if self.scroll&scroll::RIGHT!=0{self.vert=ms;self.vert.xmin=self.vert.xmax-sw;}
  if self.scroll&scroll::BOTTOM!=0{self.hor=ms;self.hor.ymax=self.hor.ymin+sh;}
  else if self.scroll&scroll::TOP!=0{self.hor=ms;self.hor.ymin=self.hor.ymax-sh;}
 }
 pub fn scroller_size(&self)->(i32,i32){(12,12)}
 pub fn scale_x(&self)->f32{if self.cur.width()==0.0{1.0}else{self.mask.width() as f32/self.cur.width()}}
 pub fn scale_y(&self)->f32{if self.cur.height()==0.0{1.0}else{self.mask.height() as f32/self.cur.height()}}
 pub fn zoom(&self)->(f32,f32){(self.scale_x(),self.scale_y())}
 pub fn cur_rect_validate_resize(&mut self,resize:bool){
  if !self.cur.is_valid(){self.cur=self.tot;}
  if self.keepzoom&keep::ASPECT!=0&&self.mask.height()>0{
   let aspect=self.mask.width() as f32/self.mask.height() as f32;
   let h=self.cur.width()/aspect.max(f32::EPSILON); let cy=self.cur.center().1;
   if resize{self.cur.ymin=cy-h*0.5;self.cur.ymax=cy+h*0.5;}}
  self.clamp_zoom(); self.cur_rect_clamp_y(); self.apply_align(); self.clamp_to_tot();
 }
 pub fn cur_rect_validate(&mut self){self.cur_rect_validate_resize(false)}
 fn clamp_zoom(&mut self){
  if self.keepzoom&keep::LIMIT_ZOOM==0{return;}
  for axis in 0..2{
   let (mask,cur)=if axis==0{(self.mask.width() as f32,self.cur.width())}else{(self.mask.height() as f32,self.cur.height())};
   if mask<=0.0||cur<=0.0{continue;}
   let z=mask/cur; let cz=z.clamp(self.minzoom.max(f32::EPSILON),self.maxzoom.max(self.minzoom));
   if (z-cz).abs()>f32::EPSILON{let f=z/cz;let c=self.cur.center();
    if axis==0{let w=self.cur.width()*f;self.cur.xmin=c.0-w/2.0;self.cur.xmax=c.0+w/2.0;}
    else{let h=self.cur.height()*f;self.cur.ymin=c.1-h/2.0;self.cur.ymax=c.1+h/2.0;}}}
 }
 pub fn cur_rect_clamp_y(&mut self){
  if self.cur.height()>self.tot.height()&&self.keeptot==KeepTot::Strict{
   let cy=self.tot.center().1;let h=self.cur.height();self.cur.ymin=cy-h/2.0;self.cur.ymax=cy+h/2.0;}}
 fn apply_align(&mut self){
  if self.align&align::NO_NEG_X!=0&&self.cur.xmin<0.0{let d=-self.cur.xmin;self.cur.translate(d,0.0);}
  if self.align&align::NO_POS_X!=0&&self.cur.xmax>0.0{let d=-self.cur.xmax;self.cur.translate(d,0.0);}
  if self.align&align::NO_NEG_Y!=0&&self.cur.ymin<0.0{let d=-self.cur.ymin;self.cur.translate(0.0,d);}
  if self.align&align::NO_POS_Y!=0&&self.cur.ymax>0.0{let d=-self.cur.ymax;self.cur.translate(0.0,d);}
 }
 fn clamp_to_tot(&mut self){
  if self.keeptot==KeepTot::Free||!self.tot.is_valid(){return;}
  let dx=if self.cur.width()>=self.tot.width(){self.tot.center().0-self.cur.center().0}
   else if self.cur.xmin<self.tot.xmin{self.tot.xmin-self.cur.xmin}
   else if self.cur.xmax>self.tot.xmax{self.tot.xmax-self.cur.xmax}else{0.0};
  let dy=if self.cur.height()>=self.tot.height(){self.tot.center().1-self.cur.center().1}
   else if self.cur.ymin<self.tot.ymin{self.tot.ymin-self.cur.ymin}
   else if self.cur.ymax>self.tot.ymax{self.tot.ymax-self.cur.ymax}else{0.0};
  if self.keepofs&keep::LOCK_OFS_X==0{self.cur.translate(dx,0.0);}
  if self.keepofs&keep::LOCK_OFS_Y==0{self.cur.translate(0.0,dy);}
 }
 pub fn cur_rect_changed(&self,old:&Rctf)->bool{self.cur!=*old}
 pub fn cur_rect_reset(&mut self){self.cur=self.tot;self.zoom_cache_reset();self.cur_rect_validate();}
 pub fn tot_rect_set(&mut self,tot:Rctf){self.tot=tot;self.cur_rect_validate();}
 pub fn tot_rect_set_resize(&mut self,width:i32,height:i32,resize:bool){
  self.tot.xmax=self.tot.xmin+width as f32;self.tot.ymax=self.tot.ymin+height as f32;
  if resize{self.cur=self.tot;} self.masks(None);self.cur_rect_validate_resize(resize);}
 pub fn zoom_cache_reset(&mut self){self.zoom_cache=None;}
 pub fn pan(&mut self,dx_px:f32,dy_px:f32){
  let dx=if self.keepofs&keep::LOCK_OFS_X!=0{0.0}else{-dx_px/self.scale_x().max(f32::EPSILON)};
  let dy=if self.keepofs&keep::LOCK_OFS_Y!=0{0.0}else{-dy_px/self.scale_y().max(f32::EPSILON)};
  self.cur.translate(dx,dy);self.cur_rect_validate();}
 pub fn zoom_at(&mut self,factor_x:f32,factor_y:f32,anchor_view:(f32,f32)){
  let fx=if self.keepzoom&keep::LOCK_ZOOM_X!=0{1.0}else{factor_x.max(0.001)};
  let fy=if self.keepzoom&keep::LOCK_ZOOM_Y!=0{1.0}else{factor_y.max(0.001)};
  self.cur.xmin=anchor_view.0-(anchor_view.0-self.cur.xmin)/fx;
  self.cur.xmax=anchor_view.0+(self.cur.xmax-anchor_view.0)/fx;
  self.cur.ymin=anchor_view.1-(anchor_view.1-self.cur.ymin)/fy;
  self.cur.ymax=anchor_view.1+(self.cur.ymax-anchor_view.1)/fy;
  self.zoom_cache=Some(self.zoom());self.cur_rect_validate();}
 pub fn region_to_view(&self,x:f32,y:f32)->(f32,f32){
  (self.cur.xmin+(x-self.mask.xmin as f32)/self.scale_x().max(f32::EPSILON),
   self.cur.ymin+(y-self.mask.ymin as f32)/self.scale_y().max(f32::EPSILON))}
 pub fn view_to_region(&self,x:f32,y:f32)->(f32,f32){
  (self.mask.xmin as f32+(x-self.cur.xmin)*self.scale_x(),
   self.mask.ymin as f32+(y-self.cur.ymin)*self.scale_y())}
 pub fn region_to_view_x(&self,x:f32)->f32{self.region_to_view(x,0.0).0}
 pub fn region_to_view_y(&self,y:f32)->f32{self.region_to_view(0.0,y).1}
 pub fn view_to_region_x(&self,x:f32)->f32{self.view_to_region(x,0.0).0}
 pub fn view_to_region_y(&self,y:f32)->f32{self.view_to_region(0.0,y).1}
 pub fn listview_view_to_cell(&self,x:f32,y:f32,cell_w:f32,cell_h:f32)->(i32,i32){
  (((x-self.tot.xmin)/cell_w.max(1.0)).floor() as i32,((y-self.tot.ymin)/cell_h.max(1.0)).floor() as i32)}
}
pub fn view2d_area_supports_sync(space_type:&str)->bool{matches!(space_type,"IMAGE_EDITOR"|"CLIP_EDITOR"|"SEQUENCE_EDITOR"|"NODE_EDITOR")}
pub fn view2d_sync(src:&View2D,dst:&mut View2D){
 if dst.sync_locked{return;}
 let (cx,cy)=src.cur.center();let w=dst.cur.width();let h=dst.cur.height();
 dst.cur=Rctf::new(cx-w/2.0,cx+w/2.0,cy-h/2.0,cy+h/2.0);dst.cur_rect_validate();}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum OrthoMode{Normal,Special}
pub fn view2d_view_ortho(v:&View2D)->(f32,f32,f32,f32){(v.cur.xmin,v.cur.xmax,v.cur.ymin,v.cur.ymax)}
pub fn view2d_view_restore(v:&mut View2D,saved:Rctf){v.cur=saved;v.cur_rect_validate();}
/// Grid line positions for a step, clipped to cur (draw stand-in).
pub fn grid_axis_start_and_count(min:f32,max:f32,step:f32)->(f32,usize){
 if step<=0.0||max<min{return (min,0);}
 let start=(min/step).ceil()*step; if start>max{return (start,0);}
 (start,((max-start)/step).floor() as usize+1)}
pub fn view2d_dot_grid_points(v:&View2D,step:f32)->Vec<(f32,f32)>{
 let (sx,nx)=grid_axis_start_and_count(v.cur.xmin,v.cur.xmax,step);
 let (sy,ny)=grid_axis_start_and_count(v.cur.ymin,v.cur.ymax,step);
 let mut out=Vec::new();for i in 0..nx{for j in 0..ny{out.push((sx+i as f32*step,sy+j as f32*step));}}out}
#[derive(Clone,Copy,Debug,Default)] pub struct Scrollers{pub vert_min:i32,pub vert_max:i32,pub hor_min:i32,pub hor_max:i32,pub hor:Rcti,pub vert:Rcti}
pub fn view2d_scrollers_calc(v:&View2D)->Scrollers{
 let frac=|cur_min:f32,cur_max:f32,tot_min:f32,tot_max:f32,lo:i32,hi:i32|{
  let span=(tot_max-tot_min).max(f32::EPSILON);let a=((cur_min-tot_min)/span).clamp(0.0,1.0);
  let b=((cur_max-tot_min)/span).clamp(0.0,1.0);
  (lo+((hi-lo) as f32*a) as i32,lo+((hi-lo) as f32*b) as i32)};
 let (hor_min,hor_max)=frac(v.cur.xmin,v.cur.xmax,v.tot.xmin,v.tot.xmax,v.hor.xmin,v.hor.xmax);
 let (vert_min,vert_max)=frac(v.cur.ymin,v.cur.ymax,v.tot.ymin,v.tot.ymax,v.vert.ymin,v.vert.ymax);
 Scrollers{vert_min,vert_max,hor_min,hor_max,hor:v.hor,vert:v.vert}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn map_roundtrip(){let mut v=View2D::default();v.region_reinit(800,600,CommonView::Standard);
  let p=v.view_to_region(100.0,50.0);let q=v.region_to_view(p.0,p.1);
  assert!((q.0-100.0).abs()<0.01&&(q.1-50.0).abs()<0.01);}
 #[test] fn scroll_mapped_hides_full(){assert_eq!(view2d_scroll_mapped(scroll::HORIZONTAL|scroll::HORIZONTAL_FULLR)&scroll::HORIZONTAL,0);}
 #[test] fn grid_count(){assert_eq!(grid_axis_start_and_count(0.0,10.0,2.0),(0.0,6));}
 #[test] fn page_size_default(){let mut v=View2D::default();v.mask=Rcti{xmin:0,xmax:10,ymin:0,ymax:42};
  assert_eq!(view2d_page_size_y(&v),42.0);}}
