//! Rust conversion of `source/blender/editors/grease_pencil/intern/grease_pencil_vertex_paint.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_vertex_paint.cc";
pub const ORIGINAL_LINES: u32 = 555;
pub const STATUS: &str = "written-partial: brush color lookup and RNA registration recorded as actions; color ops over stand-in stroke/fill color arrays";

#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum VertexColorMode{Stroke=0,Fill=1,Both=2}
pub const VERTEX_MODE_ITEMS:&[(i32,&str,&str)]=&[(0,"STROKE","Stroke"),(1,"FILL","Fill"),(2,"BOTH","Stroke & Fill")];
#[derive(Clone,Debug,Default)]
pub struct DrawingColors{pub stroke_colors:Vec<[f32;4]>,pub fill_colors:Vec<[f32;4]>,pub stroke_selected:Vec<bool>,pub fill_selected:Vec<bool>}
#[derive(Clone,Debug,PartialEq)]pub enum Action{TagGeometry,Notifier(&'static str),UndoPush,BrushColorLookup}
pub fn apply_color_operation_for_mode<F:Fn([f32;4])->[f32;4]>(mode:VertexColorMode,d:&mut DrawingColors,use_selection_mask:bool,fn_op:F)->bool{
 let mut changed=false;
 let mut apply=|colors:&mut Vec<[f32;4]>,sel:&[bool]|{for (i,c) in colors.iter_mut().enumerate(){
   if use_selection_mask&&!sel.get(i).copied().unwrap_or(false){continue;}
   let n=fn_op(*c);if n!=*c{*c=n;changed=true;}}};
 if matches!(mode,VertexColorMode::Stroke|VertexColorMode::Both){apply(&mut d.stroke_colors,&d.stroke_selected.clone());}
 if matches!(mode,VertexColorMode::Fill|VertexColorMode::Both){apply(&mut d.fill_colors,&d.fill_selected.clone());}
 changed}
fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn brightness_contrast_color(c:[f32;4],brightness:f32,contrast:f32)->[f32;4]{
 // Gain/offset form matching upstream operator semantics.
 let delta=contrast/2.0;let gain=if contrast>=0.0{1.0/(1.0-delta.max(0.0).min(0.999))}else{1.0+contrast};
 let offset=brightness-delta*gain+delta;
 [clamp01(c[0]*gain+offset),clamp01(c[1]*gain+offset),clamp01(c[2]*gain+offset),c[3]]}
pub fn grease_pencil_vertex_paint_brightness_contrast_exec(d:&mut DrawingColors,mode:VertexColorMode,brightness:f32,contrast:f32)->(&'static str,Vec<Action>){
 if apply_color_operation_for_mode(mode,d,true,|c|brightness_contrast_color(c,brightness,contrast)){("FINISHED",vec![Action::TagGeometry,Action::UndoPush])}else{("CANCELLED",vec![])}}
pub fn rgb_to_hsv(c:[f32;4])->[f32;3]{
 let max=c[0].max(c[1]).max(c[2]);let min=c[0].min(c[1]).min(c[2]);let d=max-min;
 let h=if d<1e-9{0.0}else if max==c[0]{((c[1]-c[2])/d).rem_euclid(6.0)/6.0}
  else if max==c[1]{((c[2]-c[0])/d+2.0)/6.0}else{((c[0]-c[1])/d+4.0)/6.0};
 let s=if max<1e-9{0.0}else{d/max};[h,s,max]}
pub fn hsv_to_rgb(hsv:[f32;3],alpha:f32)->[f32;4]{
 let h=hsv[0].rem_euclid(1.0)*6.0;let s=hsv[1].clamp(0.0,1.0);let v=hsv[2].clamp(0.0,1.0);
 let i=h.floor()as i32;let f=h-i as f32;let p=v*(1.0-s);let q=v*(1.0-s*f);let t=v*(1.0-s*(1.0-f));
 let rgb=match i.rem_euclid(6){0=>[v,t,p],1=>[q,v,p],2=>[p,v,t],3=>[p,q,v],4=>[t,p,v],_=>[v,p,q]};
 [rgb[0],rgb[1],rgb[2],alpha]}
pub fn hsv_adjust_color(c:[f32;4],h:f32,s:f32,v:f32)->[f32;4]{
 // h property is 0..1 with 0.5 = no shift (upstream default).
 let hsv=rgb_to_hsv(c);hsv_to_rgb([hsv[0]+(h-0.5),hsv[1]*s,hsv[2]*v],c[3])}
pub fn grease_pencil_vertex_paint_hsv_exec(d:&mut DrawingColors,mode:VertexColorMode,h:f32,s:f32,v:f32)->(&'static str,Vec<Action>){
 if apply_color_operation_for_mode(mode,d,true,|c|hsv_adjust_color(c,h,s,v)){("FINISHED",vec![Action::TagGeometry])}else{("CANCELLED",vec![])}}
pub fn grease_pencil_vertex_paint_invert_exec(d:&mut DrawingColors,mode:VertexColorMode)->(&'static str,Vec<Action>){
 if apply_color_operation_for_mode(mode,d,true,|c|[1.0-c[0],1.0-c[1],1.0-c[2],c[3]]){("FINISHED",vec![Action::TagGeometry])}else{("CANCELLED",vec![])}}
pub fn levels_color(c:[f32;4],offset:f32,gamma:f32,gain:f32)->[f32;4]{
 let g=gamma.max(1e-6);let f=|v:f32|clamp01(((v+offset).clamp(0.0,1.0)).powf(1.0/g)*gain);
 [f(c[0]),f(c[1]),f(c[2]),c[3]]}
pub fn grease_pencil_vertex_paint_levels_exec(d:&mut DrawingColors,mode:VertexColorMode,offset:f32,gamma:f32,gain:f32)->(&'static str,Vec<Action>){
 if apply_color_operation_for_mode(mode,d,true,|c|levels_color(c,offset,gamma,gain)){("FINISHED",vec![Action::TagGeometry])}else{("CANCELLED",vec![])}}
pub fn grease_pencil_vertex_paint_set_exec(d:&mut DrawingColors,mode:VertexColorMode,color:[f32;4],alpha:f32)->(&'static str,Vec<Action>){
 let mut col=color;col[3]=alpha.clamp(0.0,1.0);
 if apply_color_operation_for_mode(mode,d,true,|_|col){("FINISHED",vec![Action::TagGeometry,Action::BrushColorLookup])}else{("CANCELLED",vec![])}}
pub fn grease_pencil_vertex_paint_reset_exec(d:&mut DrawingColors,mode:VertexColorMode)->(&'static str,Vec<Action>){
 // Reset to transparent black = no vertex color override.
 if apply_color_operation_for_mode(mode,d,true,|_|[0.0,0.0,0.0,0.0]){("FINISHED",vec![Action::TagGeometry])}else{("CANCELLED",vec![])}}
#[derive(Clone,Debug)]pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str,pub flag:&'static str,pub properties:&'static[(&'static str,&'static str)]}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_color_brightness_contrast",name:"Vertex Paint Brightness/Contrast",description:"Adjust vertex color brightness/contrast",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&[("mode","enum BOTH"),("brightness","float -1..1"),("contrast","float -1..1")]},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_color_hsv",name:"Vertex Paint Hue/Saturation/Value",description:"Adjust vertex color HSV values",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&[("mode","enum BOTH"),("h","float 0..1 default 0.5 skip_save"),("s","float 0..2 default 1"),("v","float 0..2 default 1")]},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_color_invert",name:"Vertex Paint Invert",description:"Invert RGB values",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&[("mode","enum BOTH")]},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_color_levels",name:"Vertex Paint Levels",description:"Adjust levels of vertex colors",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&[("mode","enum BOTH"),("offset","float -1..1"),("gamma","float default 1"),("gain","float 0..inf default 1")]},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_color_set",name:"Vertex Paint Set Color",description:"Set active color to all selected vertices",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&[("mode","enum BOTH"),("alpha","float 0..1 default 1")]},
 OperatorDef{idname:"GREASE_PENCIL_OT_stroke_reset_vertex_color",name:"Reset Vertex Color",description:"Reset vertex color for all or selected strokes",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",properties:&[("mode","enum BOTH")]},
];
pub fn ed_operatortypes_grease_pencil_vertex_paint()->&'static[OperatorDef]{OPERATORS}
#[cfg(test)]mod tests{use super::*;
 #[test]fn hsv_roundtrip(){let c=[0.2,0.5,0.8,1.0];let back=hsv_adjust_color(c,0.5,1.0,1.0);
  for i in 0..3{assert!((back[i]-c[i]).abs()<1e-5);}}
 #[test]fn invert_selected_only(){let mut d=DrawingColors{stroke_colors:vec![[0.0,0.0,0.0,1.0],[0.0,0.0,0.0,1.0]],fill_colors:vec![],stroke_selected:vec![true,false],fill_selected:vec![]};
  grease_pencil_vertex_paint_invert_exec(&mut d,VertexColorMode::Stroke);assert_eq!(d.stroke_colors[0][0],1.0);assert_eq!(d.stroke_colors[1][0],0.0);}}
