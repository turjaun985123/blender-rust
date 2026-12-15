//! Rust equivalent of upstream `source/blender/editors/util/ed_draw.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/ed_draw.cc";
pub const ORIGINAL_LINES: u32 = 1244;
pub const STATUS: &str = "written-partial: GPU/font drawing returned as geometry/text data; region callbacks via stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] #[repr(i32)]
pub enum SliderMode{#[default]Percent=0,Float=1}
pub const SLIDER_UNIT_STRING_SIZE:usize=16;
pub const MAX_METADATA_STR:usize=1024;
#[derive(Clone,Debug)] pub struct Slider{pub raw_factor:f32,pub factor:f32,pub last_cursor:[f32;2],
 pub factor_bounds:[f32;2],pub increment_step:f32,pub slider_mode:SliderMode,pub property_label:String,
 pub unit_string:String,pub allow_overshoot_lower:bool,pub allow_overshoot_upper:bool,pub overshoot:bool,
 pub allow_increments:bool,pub increments:bool,pub precision:bool,pub draw_active:bool}
impl Default for Slider{fn default()->Self{Self{raw_factor:0.0,factor:0.0,last_cursor:[0.0;2],
 factor_bounds:[0.0,1.0],increment_step:0.1,slider_mode:SliderMode::Percent,property_label:String::new(),
 unit_string:String::new(),allow_overshoot_lower:false,allow_overshoot_upper:false,overshoot:false,
 allow_increments:true,increments:false,precision:false,draw_active:false}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum EventKind{MouseMove,KeyE,Shift,Ctrl,Other}
#[derive(Clone,Copy,Debug)] pub struct Event{pub kind:EventKind,pub pressed:bool,pub mouse:[f32;2]}
pub fn ed_slider_create()->Slider{Slider::default()}
pub fn ed_slider_init(slider:&mut Slider,event:&Event){slider.last_cursor=event.mouse;slider.draw_active=true;}
pub fn ed_slider_destroy(slider:Slider){drop(slider);}
fn slider_clamp(slider:&Slider,value:f32)->f32{let [lo,hi]=slider.factor_bounds;
 let mut v=value;
 if !(slider.overshoot&&slider.allow_overshoot_lower){v=v.max(lo);}
 if !(slider.overshoot&&slider.allow_overshoot_upper){v=v.min(hi);}v}
pub fn slider_update_factor(slider:&mut Slider,event:&Event){
 let dx=event.mouse[0]-slider.last_cursor[0];slider.last_cursor=event.mouse;
 let range=(slider.factor_bounds[1]-slider.factor_bounds[0]).abs().max(1e-6);
 let scale=if slider.precision{0.001}else{0.01};
 slider.raw_factor+=dx*scale*range;
 let mut value=slider.raw_factor;
 if slider.increments&&slider.increment_step>0.0{
  value=(value/slider.increment_step).round()*slider.increment_step;}
 slider.factor=slider_clamp(slider,value);}
pub fn ed_slider_modal(slider:&mut Slider,event:&Event)->bool{match event.kind{
 EventKind::MouseMove=>{slider_update_factor(slider,event);true}
 EventKind::KeyE=>{if (slider.allow_overshoot_lower||slider.allow_overshoot_upper)&&event.pressed{
   slider.overshoot=!slider.overshoot;slider.factor=slider_clamp(slider,slider.raw_factor);}true}
 EventKind::Shift=>{slider.precision=event.pressed;true}
 EventKind::Ctrl=>{slider.increments=slider.allow_increments&&event.pressed;
  if slider.increments&&slider.increment_step>0.0{
   slider.factor=slider_clamp(slider,(slider.raw_factor/slider.increment_step).round()*slider.increment_step);}
  true}
 EventKind::Other=>false}}
pub fn ed_slider_status_string_get(slider:&Slider)->String{
 let overshoot=if slider.allow_overshoot_lower||slider.allow_overshoot_upper{
  if slider.overshoot{"[E] - Disable overshoot"}else{"[E] - Enable overshoot"}}else{"Overshoot disabled"};
 let precision=if slider.precision{"[Shift] - Precision active"}else{"Shift - Hold for precision"};
 let increments=if slider.allow_increments{
  if slider.increments{" | [Ctrl] - Increments active"}else{" | Ctrl - Hold for increments"}}else{""};
 format!("{overshoot} | {precision}{increments}")}
#[derive(Clone,Debug,Default)] pub struct WorkspaceStatus{pub items:Vec<(String,bool)>}
pub fn ed_slider_status_get(slider:&Slider)->WorkspaceStatus{let mut s=WorkspaceStatus::default();
 if slider.allow_overshoot_lower||slider.allow_overshoot_upper{s.items.push(("Overshoot".into(),slider.overshoot));}
 s.items.push(("Precision".into(),slider.precision));
 if slider.allow_increments{s.items.push(("Snap".into(),slider.increments));}s}
pub fn ed_slider_factor_get(slider:&Slider)->f32{slider.factor}
pub fn ed_slider_factor_set(slider:&mut Slider,factor:f32){slider.raw_factor=factor;slider.factor=slider_clamp(slider,factor);}
pub fn ed_slider_increment_step_set(slider:&mut Slider,step:f32){slider.increment_step=step;}
pub fn ed_slider_allow_overshoot_set(slider:&mut Slider,lower:bool,upper:bool){
 slider.allow_overshoot_lower=lower;slider.allow_overshoot_upper=upper;}
pub fn ed_slider_allow_increments_get(slider:&Slider)->bool{slider.allow_increments}
pub fn ed_slider_allow_increments_set(slider:&mut Slider,value:bool){slider.allow_increments=value;
 if !value{slider.increments=false;}}
pub fn ed_slider_factor_bounds_set(slider:&mut Slider,lower:f32,upper:f32){
 slider.factor_bounds=[lower.min(upper),lower.max(upper)];slider.factor=slider_clamp(slider,slider.factor);}
pub fn ed_slider_mode_set(slider:&mut Slider,mode:SliderMode){slider.slider_mode=mode;}
pub fn ed_slider_mode_get(slider:&Slider)->SliderMode{slider.slider_mode}
pub fn ed_slider_unit_set(slider:&mut Slider,unit:&str){
 slider.unit_string=unit.chars().take(SLIDER_UNIT_STRING_SIZE-1).collect();}
pub fn ed_slider_property_label_set(slider:&mut Slider,label:&str){slider.property_label=label.to_string();}
pub fn slider_display_value(slider:&Slider)->String{match slider.slider_mode{
 SliderMode::Percent=>format!("{:.1}%{}",slider.factor*100.0,slider.unit_string),
 SliderMode::Float=>format!("{:.3}{}",slider.factor,slider.unit_string)}}
/// Geometry a renderer would draw for the slider bar.
#[derive(Clone,Debug,Default)] pub struct SliderDraw{pub backdrop:[f32;4],pub main_line:[f32;4],
 pub ticks:Vec<f32>,pub overshoot_triangles:Vec<([f32;2],bool)>,pub label:String}
pub fn draw_ticks(start_factor:f32,end_factor:f32,step:f32)->Vec<f32>{let mut out=Vec::new();
 if step<=0.0{return out;}let mut v=(start_factor/step).ceil()*step;
 while v<=end_factor+1e-6{out.push(v);v+=step;}out}
pub fn draw_overshoot_triangle(x:f32,y:f32,facing_right:bool)->([f32;2],bool){([x,y],facing_right)}
pub fn slider_draw(slider:&Slider,rect:[f32;4])->SliderDraw{
 let [x0,y0,x1,y1]=rect;let [lo,hi]=slider.factor_bounds;
 let frac=if hi>lo{(slider.factor-lo)/(hi-lo)}else{0.0};
 let mut tris=Vec::new();
 if slider.factor<lo{tris.push(draw_overshoot_triangle(x0,(y0+y1)*0.5,false));}
 if slider.factor>hi{tris.push(draw_overshoot_triangle(x1,(y0+y1)*0.5,true));}
 SliderDraw{backdrop:rect,main_line:[x0,(y0+y1)*0.5,x0+(x1-x0)*frac.clamp(0.0,1.0),(y0+y1)*0.5],
  ticks:draw_ticks(lo,hi,slider.increment_step),overshoot_triangles:tris,
  label:if slider.property_label.is_empty(){slider_display_value(slider)}
        else{format!("{}: {}",slider.property_label,slider_display_value(slider))}}}
pub fn ed_region_draw_mouse_line_cb(mouse:[f32;2],rect:[f32;4])->[[f32;2];2]{
 [[mouse[0],rect[1]],[mouse[0],rect[3]]]}

pub const METADATA_FIELDS:&[&str]=&["Strip","Date","Time","Frame","Camera","Scene"];
#[derive(Clone,Debug,Default)] pub struct ImageBuf{pub metadata:Vec<(String,String)>,pub width:i32,pub height:i32}
pub fn metadata_is_valid(ibuf:&ImageBuf,field:&str)->Option<String>{
 ibuf.metadata.iter().find(|(k,v)|k==field&&!v.is_empty()).map(|(_,v)|v.chars().take(MAX_METADATA_STR).collect())}
pub fn metadata_is_custom_drawable(field:&str)->bool{!METADATA_FIELDS.contains(&field)}
#[derive(Clone,Debug,Default)] pub struct MetadataCustomDrawContext{pub lines:Vec<String>}
#[derive(Clone,Debug,Default)] pub struct MetadataCustomCountContext{pub count:usize}
pub fn metadata_custom_draw_fields(field:&str,value:&str,ctx:&mut MetadataCustomDrawContext){
 if metadata_is_custom_drawable(field){ctx.lines.push(format!("{field}: {value}"));}}
pub fn metadata_custom_count_fields(field:&str,_value:&str,ctx:&mut MetadataCustomCountContext){
 if metadata_is_custom_drawable(field){ctx.count+=1;}}
pub fn metadata_draw_lines(ibuf:&ImageBuf)->Vec<String>{let mut lines=Vec::new();
 for field in METADATA_FIELDS{if let Some(v)=metadata_is_valid(ibuf,field){lines.push(format!("{field}: {v}"));}}
 let mut ctx=MetadataCustomDrawContext::default();
 for (k,v) in &ibuf.metadata{metadata_custom_draw_fields(k,v,&mut ctx);}
 lines.extend(ctx.lines);lines}
pub fn metadata_box_height_get(ibuf:&ImageBuf,line_height:f32)->f32{
 metadata_draw_lines(ibuf).len() as f32*line_height}
pub fn ed_region_image_metadata_draw(ibuf:&ImageBuf,rect:[f32;4],line_height:f32)->Vec<(String,[f32;2])>{
 metadata_draw_lines(ibuf).into_iter().enumerate()
  .map(|(i,l)|(l,[rect[0],rect[3]-(i as f32+1.0)*line_height])).collect()}
pub fn ed_region_overlay_info_text_draw(render_size:[i32;2],text:&str)->(String,[f32;2]){
 (text.to_string(),[render_size[0] as f32*0.5,render_size[1] as f32*0.5])}
pub fn ed_region_render_region_draw(rect:[f32;4])->[[f32;2];4]{
 [[rect[0],rect[1]],[rect[2],rect[1]],[rect[2],rect[3]],[rect[0],rect[3]]]}

pub mod composition_guides{pub const CENTER:u16=1<<0;pub const CENTER_DIAG:u16=1<<1;pub const THIRDS:u16=1<<2;
 pub const GOLDEN:u16=1<<3;pub const GOLDEN_TRI_A:u16=1<<4;pub const GOLDEN_TRI_B:u16=1<<5;
 pub const HARMONY_TRI_A:u16=1<<6;pub const HARMONY_TRI_B:u16=1<<7;}
pub const GOLDEN_RATIO_CONJUGATE:f32=0.618_034;
fn grid3(rect:[f32;4],frac:f32)->Vec<[[f32;2];2]>{let [x0,y0,x1,y1]=rect;let w=x1-x0;let h=y1-y0;
 vec![[[x0+w*frac,y0],[x0+w*frac,y1]],[[x0+w*(1.0-frac),y0],[x0+w*(1.0-frac),y1]],
     [[x0,y0+h*frac],[x1,y0+h*frac]],[[x0,y0+h*(1.0-frac)],[x1,y0+h*(1.0-frac)]]]}
fn guide_triangle(rect:[f32;4],harmony:bool,variant_b:bool)->Vec<[[f32;2];2]>{let [x0,y0,x1,y1]=rect;
 let diag=if variant_b{[[x0,y1],[x1,y0]]}else{[[x0,y0],[x1,y1]]};
 let frac=if harmony{0.5}else{GOLDEN_RATIO_CONJUGATE};
 let px=x0+(x1-x0)*frac;let py=y0+(y1-y0)*frac;
 vec![diag,[[px,y0],[x0,py]],[[px,y1],[x1,py]]]}
pub fn ed_draw_composition_guides(flag:u16,rect:[f32;4],_color:[f32;4])->Vec<[[f32;2];2]>{
 let [x0,y0,x1,y1]=rect;let mut out=Vec::new();
 if flag&composition_guides::CENTER!=0{let xm=(x0+x1)*0.5;let ym=(y0+y1)*0.5;
  out.extend([[[x0,ym],[x1,ym]],[[xm,y0],[xm,y1]]]);}
 if flag&composition_guides::CENTER_DIAG!=0{out.extend([[[x0,y0],[x1,y1]],[[x0,y1],[x1,y0]]]);}
 if flag&composition_guides::THIRDS!=0{out.extend(grid3(rect,1.0/3.0));}
 if flag&composition_guides::GOLDEN!=0{out.extend(grid3(rect,1.0-GOLDEN_RATIO_CONJUGATE));}
 if flag&composition_guides::GOLDEN_TRI_A!=0{out.extend(guide_triangle(rect,false,false));}
 if flag&composition_guides::GOLDEN_TRI_B!=0{out.extend(guide_triangle(rect,false,true));}
 if flag&composition_guides::HARMONY_TRI_A!=0{out.extend(guide_triangle(rect,true,false));}
 if flag&composition_guides::HARMONY_TRI_B!=0{out.extend(guide_triangle(rect,true,true));}
 out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn slider_clamps_and_overshoots(){let mut s=ed_slider_create();ed_slider_factor_set(&mut s,2.0);
  assert_eq!(ed_slider_factor_get(&s),1.0);ed_slider_allow_overshoot_set(&mut s,false,true);
  let ev=Event{kind:EventKind::KeyE,pressed:true,mouse:[0.0;2]};assert!(ed_slider_modal(&mut s,&ev));
  ed_slider_factor_set(&mut s,2.0);assert_eq!(ed_slider_factor_get(&s),2.0);}
 #[test] fn increments_snap(){let mut s=ed_slider_create();s.raw_factor=0.24;
  let ev=Event{kind:EventKind::Ctrl,pressed:true,mouse:[0.0;2]};ed_slider_modal(&mut s,&ev);
  assert!((s.factor-0.2).abs()<1e-6);}
 #[test] fn metadata_lines(){let ibuf=ImageBuf{metadata:vec![("Frame".into(),"12".into()),("Custom".into(),"x".into())],..Default::default()};
  assert_eq!(metadata_draw_lines(&ibuf),vec!["Frame: 12".to_string(),"Custom: x".to_string()]);}
 #[test] fn guides_center(){let lines=ed_draw_composition_guides(composition_guides::CENTER,[0.0,0.0,100.0,50.0],[1.0;4]);
  assert_eq!(lines.len(),2);assert_eq!(lines[0],[[0.0,25.0],[100.0,25.0]]);}}
