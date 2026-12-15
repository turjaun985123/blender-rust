//! View2D grid/scale drawing calculations.
//! Stand-ins replace DNA/WM/GPU types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/view2d/view2d_draw.cc";
pub const ORIGINAL_LINES: u32 = 628;
pub const STATUS: &str = "written-partial: GPU line/text drawing, theme colours, font measurement";

#[derive(Clone,Copy,Debug,Default)] pub struct Rctf{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
impl Rctf{pub fn width(&self)->f32{self.xmax-self.xmin}pub fn height(&self)->f32{self.ymax-self.ymin}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GridUnit{Frames,Seconds,Generic}
pub fn get_divisor(step:f32)->f32{
 // Largest 1/2/5 decade divisor not exceeding step (grid subdivision).
 if step<=0.0{return 1.0;}
 let exp=step.log10().floor();let base=10f32.powf(exp);let m=step/base;
 if m>=5.0{5.0*base}else if m>=2.0{2.0*base}else{base}}
pub fn calculate_grid_step(range:f32,pixels:f32,min_px:f32)->f32{grid_step(range,pixels,min_px)}
pub fn grid_step(range:f32,pixels:f32,min_px:f32)->f32{
 if range<=0.0||pixels<=0.0{return 1.0;}
 let raw=(range/pixels)*min_px.max(1.0);
 let exp=raw.log10().floor();let base=10f32.powf(exp);let m=raw/base;
 let mult=if m<=1.0{1.0}else if m<=2.0{2.0}else if m<=5.0{5.0}else{10.0};
 mult*base}
pub fn calculate_grid_step_fractions(step:f32)->(f32,usize){
 // Subdivide a major step into 2, 5 or 10 minor steps.
 let exp=step.abs().log10().floor();let m=step/10f32.powf(exp);
 if (m-1.0).abs()<0.01{(step/5.0,5)}else if (m-2.0).abs()<0.01{(step/2.0,2)}
 else if (m-5.0).abs()<0.01{(step/5.0,5)}else{(step/10.0,10)}}
#[derive(Clone,Debug,PartialEq)] pub struct GridLine{pub pos:f32,pub major:bool,pub label:Option<String>}
pub fn get_parallel_lines_draw_steps(min:f32,max:f32,step:f32)->Vec<f32>{
 if step<=0.0||max<min{return Vec::new();}
 let start=(min/step).ceil()*step;let mut out=Vec::new();let mut x=start;
 while x<=max+step*1e-4&&out.len()<100000{out.push(x);x+=step;}out}
pub fn draw_parallel_lines(min:f32,max:f32,step:f32,subdiv:usize)->Vec<GridLine>{
 let minor=if subdiv>0{step/subdiv as f32}else{step};
 get_parallel_lines_draw_steps(min,max,minor).into_iter().map(|pos|{
  let major=((pos/step).round()*step-pos).abs()<minor*0.01;
  GridLine{pos,major,label:if major{Some(format_label(pos,step))}else{None}}}).collect()}
pub fn format_label(v:f32,step:f32)->String{
 let decimals=if step>=1.0{0}else{(-step.log10().ceil()) as usize};
 let s=format!("{:.*}",decimals.min(6),v);
 if s=="-0"||s.starts_with("-0.")&&v==0.0{"0".to_string()}else{s}}
pub fn frame_to_string(frame:i32)->String{frame.to_string()}
pub fn frame_to_time_string(frame:i32,fps:f32)->String{
 if fps<=0.0{return frame_to_string(frame);}
 let neg=frame<0;let f=frame.unsigned_abs() as f32;let total=f/fps;
 let mins=(total/60.0).floor() as u32;let secs=(total%60.0).floor() as u32;
 let sub=((total.fract())*fps).round() as u32;
 format!("{}{}:{:02}+{:02}",if neg{"-"}else{""},mins,secs,sub)}
pub fn get_label_width(label:&str,char_px:f32)->f32{label.chars().count() as f32*char_px.max(1.0)}
pub fn get_min_line_distance_x(label:&str,char_px:f32,pad:f32)->f32{get_label_width(label,char_px)+pad*2.0}
pub fn view2d_grid_resolution_x(cur:&Rctf,mask_w:f32,min_gridsize:f32)->f32{
 grid_step(cur.width(),mask_w,min_gridsize)}
pub fn view2d_grid_resolution_y(cur:&Rctf,mask_h:f32,min_gridsize:f32)->f32{
 grid_step(cur.height(),mask_h,min_gridsize)}
#[derive(Clone,Debug)] pub struct ScaleIndicators{pub lines:Vec<GridLine>,pub step:f32,pub minor_step:f32}
pub fn view2d_draw_lines_x(cur:&Rctf,mask_w:f32,min_gridsize:f32)->ScaleIndicators{
 let step=view2d_grid_resolution_x(cur,mask_w,min_gridsize);
 let (minor,sub)=calculate_grid_step_fractions(step);
 ScaleIndicators{lines:draw_parallel_lines(cur.xmin,cur.xmax,step,sub),step,minor_step:minor}}
pub fn view2d_draw_lines_y(cur:&Rctf,mask_h:f32,min_gridsize:f32)->ScaleIndicators{
 let step=view2d_grid_resolution_y(cur,mask_h,min_gridsize);
 let (minor,sub)=calculate_grid_step_fractions(step);
 ScaleIndicators{lines:draw_parallel_lines(cur.ymin,cur.ymax,step,sub),step,minor_step:minor}}
pub fn view2d_draw_lines_x_frames(cur:&Rctf,mask_w:f32,fps:f32)->ScaleIndicators{
 let mut s=view2d_draw_lines_x(cur,mask_w,40.0);
 for l in &mut s.lines{if l.major{l.label=Some(frame_to_time_string(l.pos.round() as i32,fps));}}s}
pub fn draw_horizontal_scale_indicators(cur:&Rctf,mask_w:f32)->Vec<(f32,String)>{
 view2d_draw_lines_x(cur,mask_w,40.0).lines.into_iter()
  .filter_map(|l|l.label.map(|t|(l.pos,t))).collect()}
pub fn draw_vertical_scale_indicators(cur:&Rctf,mask_h:f32)->Vec<(f32,String)>{
 view2d_draw_lines_y(cur,mask_h,40.0).lines.into_iter()
  .filter_map(|l|l.label.map(|t|(l.pos,t))).collect()}
pub fn view2d_draw_scale_x(cur:&Rctf,mask_w:f32)->ScaleIndicators{view2d_draw_lines_x(cur,mask_w,40.0)}
pub fn view2d_draw_scale_y(cur:&Rctf,mask_h:f32)->ScaleIndicators{view2d_draw_lines_y(cur,mask_h,40.0)}
/// Alpha fade for minor lines as they approach the minimum spacing.
pub fn minor_line_alpha(spacing_px:f32,min_px:f32)->f32{
 if min_px<=0.0{return 1.0;} ((spacing_px/min_px)-0.5).clamp(0.0,1.0)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn steps_are_125(){for r in [0.03,0.7,13.0,900.0]{let s=grid_step(r,800.0,40.0);
   let m=s/10f32.powf(s.log10().floor());assert!([1.0,2.0,5.0,10.0].iter().any(|v|(m-v).abs()<0.01));}}
 #[test] fn labels(){assert_eq!(format_label(2.0,1.0),"2");assert_eq!(frame_to_time_string(90,30.0),"0:03+00");}
 #[test] fn lines_cover_range(){let l=get_parallel_lines_draw_steps(-1.0,1.0,0.5);assert_eq!(l.len(),5);}}
