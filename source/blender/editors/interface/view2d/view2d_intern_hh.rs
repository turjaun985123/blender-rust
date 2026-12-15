//! Shared View2D intern declarations.
//! Stand-ins replace DNA/WM/GPU types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/view2d/view2d_intern.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Rcti{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl Rcti{pub fn width(&self)->i32{self.xmax-self.xmin}pub fn height(&self)->i32{self.ymax-self.ymin}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Rctf{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
/// Focus-bubble scroller geometry shared between view2d_*.cc files.
#[derive(Clone,Copy,Debug,Default)]
pub struct View2DScrollers{
 pub vert_min:i32,pub vert_max:i32,pub hor_min:i32,pub hor_max:i32,
 pub hor:Rcti,pub vert:Rcti}
#[derive(Clone,Copy,Debug,Default)]
pub struct View2D{pub tot:Rctf,pub cur:Rctf,pub mask:Rcti,pub hor:Rcti,pub vert:Rcti,pub page_size_y:f32}
pub fn view2d_page_size_y(v:&View2D)->f32{
 if v.page_size_y!=0.0{v.page_size_y}else{v.mask.height() as f32}}
pub fn view2d_tot_rect_set_resize(v:&mut View2D,width:i32,height:i32,resize:bool){
 v.tot.xmax=v.tot.xmin+width as f32;v.tot.ymax=v.tot.ymin+height as f32;
 if resize{v.cur=v.tot;}}
pub fn view2d_scrollers_calc(v:&View2D,mask_custom:Option<Rcti>)->View2DScrollers{
 let _=mask_custom;
 let frac=|a:f32,b:f32,lo:f32,hi:f32,rlo:i32,rhi:i32|{
  let span=(hi-lo).max(f32::EPSILON);
  let f=|x:f32|rlo+((rhi-rlo) as f32*((x-lo)/span).clamp(0.0,1.0)) as i32;
  (f(a),f(b))};
 let (hor_min,hor_max)=frac(v.cur.xmin,v.cur.xmax,v.tot.xmin,v.tot.xmax,v.hor.xmin,v.hor.xmax);
 let (vert_min,vert_max)=frac(v.cur.ymin,v.cur.ymax,v.tot.ymin,v.tot.ymax,v.vert.ymin,v.vert.ymax);
 View2DScrollers{vert_min,vert_max,hor_min,hor_max,hor:v.hor,vert:v.vert}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn page_and_resize(){let mut v=View2D::default();
  v.mask=Rcti{xmin:0,xmax:10,ymin:0,ymax:30};assert_eq!(view2d_page_size_y(&v),30.0);
  view2d_tot_rect_set_resize(&mut v,100,50,true);assert_eq!(v.cur.xmax,100.0);}
 #[test] fn scroller_fraction(){let mut v=View2D::default();
  v.tot=Rctf{xmin:0.0,xmax:100.0,ymin:0.0,ymax:100.0};
  v.cur=Rctf{xmin:25.0,xmax:75.0,ymin:0.0,ymax:50.0};
  v.hor=Rcti{xmin:0,xmax:200,ymin:0,ymax:10};v.vert=Rcti{xmin:0,xmax:10,ymin:0,ymax:200};
  let s=view2d_scrollers_calc(&v,None);assert_eq!((s.hor_min,s.hor_max),(50,150));}}
