//! Grease pencil draw/sculpt/weight/vertex/fill/erase-region operators and stroke dispatch.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/grease_pencil/draw_ops.cc";
pub const ORIGINAL_LINES:u32=2475;
pub const STATUS:&str="written-partial: RNA/modal event handling, fill flood-fill, lasso/box gesture geometry, undo, depsgraph/notifiers, brush asset lookup omitted";

pub type Vec3=[f32;3];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t.clamp(0.0,1.0)))}
pub fn closest_on_segment(p:Vec3,a:Vec3,b:Vec3)->(f32,Vec3){
    let ab=vsub(b,a);let d=vdot(ab,ab);
    let t=if d>1e-12{(vdot(vsub(p,a),ab)/d).clamp(0.0,1.0)}else{0.0};
    (t,vadd(a,vscale(ab,t)))}
#[derive(Clone,Debug,Default)]
pub struct GpStroke{pub positions:Vec<Vec3>,pub radii:Vec<f32>,pub opacities:Vec<f32>,
    pub cyclic:bool,pub material:i32}
impl GpStroke{pub fn points(&self)->usize{self.positions.len()}
    pub fn length(&self)->f32{self.positions.windows(2).map(|w|vdist(w[0],w[1])).sum()}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
    pub description:&'static str,pub flags:u32}
pub const OPTYPE_REGISTER:u32=1;pub const OPTYPE_UNDO:u32=2;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PaintMode{Gpencil,SculptGpencil,WeightGpencil,VertexGpencil}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GpBrushType{Draw,Erase,Fill,Sculpt,Weight,Vertex}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StrokeOperation{Draw,Erase,Fill,Sculpt,Weight,Vertex}
/// Operation chosen from paint mode + active brush type; eraser brush in
/// draw mode still erases, fill is its own operator path.
pub fn get_stroke_operation(mode:PaintMode,brush:GpBrushType)->StrokeOperation{
    match mode{
        PaintMode::SculptGpencil=>StrokeOperation::Sculpt,
        PaintMode::WeightGpencil=>StrokeOperation::Weight,
        PaintMode::VertexGpencil=>StrokeOperation::Vertex,
        PaintMode::Gpencil=>match brush{
            GpBrushType::Erase=>StrokeOperation::Erase,
            GpBrushType::Fill=>StrokeOperation::Fill,
            _=>StrokeOperation::Draw}}}
#[derive(Clone,Copy,Debug,Default)]
pub struct PollContext{pub has_active_object:bool,pub object_is_grease_pencil:bool,
    pub painting:bool,pub sculpting:bool,pub weight_painting:bool,
    pub vertex_painting:bool,pub has_active_layer:bool,pub layer_editable:bool}
pub fn grease_pencil_brush_stroke_poll(c:&PollContext)->bool{
    c.has_active_object&&c.object_is_grease_pencil&&c.painting&&c.has_active_layer}
pub fn grease_pencil_sculpt_paint_poll(c:&PollContext)->bool{
    c.has_active_object&&c.object_is_grease_pencil&&c.sculpting}
pub fn grease_pencil_weight_brush_stroke_poll(c:&PollContext)->bool{
    c.has_active_object&&c.object_is_grease_pencil&&c.weight_painting}
pub fn grease_pencil_vertex_brush_stroke_poll(c:&PollContext)->bool{
    c.has_active_object&&c.object_is_grease_pencil&&c.vertex_painting}
/// Drawing on a frame that is not at the current time may duplicate the
/// previous keyframe first (autokey / duplicate-previous-key setting).
#[derive(Clone,Copy,Debug)]
pub struct KeyframeState{pub current_frame:i32,pub active_key_frame:Option<i32>,
    pub duplicate_previous_key:bool,pub autokey:bool}
pub fn use_duplicate_previous_key(s:&KeyframeState)->bool{
    match s.active_key_frame{
        None=>false,
        Some(k)=>k!=s.current_frame&&(s.duplicate_previous_key||s.autokey)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OperatorStatus{RunningModal,Finished,Cancelled,PassThrough}
#[derive(Clone,Copy,Debug)]
pub struct InputSample{pub mouse:[f32;2],pub pressure:f32,pub position:Vec3}
/// Paint-stroke modal state shared by the four brush-stroke operators.
#[derive(Debug)]
pub struct GreasePencilPaintStroke{pub mode:PaintMode,pub operation:StrokeOperation,
    pub started:bool,pub samples:Vec<InputSample>,pub cancelled:bool,
    pub duplicate_previous_key:bool}
impl GreasePencilPaintStroke{
    pub fn invoke(mode:PaintMode,brush:GpBrushType,keys:&KeyframeState)->Self{
        Self{mode,operation:get_stroke_operation(mode,brush),started:false,
            samples:Vec::new(),cancelled:false,
            duplicate_previous_key:use_duplicate_previous_key(keys)}}
    pub fn test_start(&self)->bool{true}
    pub fn update_step(&mut self,sample:InputSample)->OperatorStatus{
        self.started=true;self.samples.push(sample);OperatorStatus::RunningModal}
    pub fn test_cancel(&self,escape_pressed:bool)->bool{escape_pressed}
    pub fn cancel(&mut self){self.cancelled=true;}
    pub fn done(&self)->OperatorStatus{
        if self.cancelled{OperatorStatus::Cancelled}
        else if self.started{OperatorStatus::Finished}
        else{OperatorStatus::PassThrough}}
    /// Stroke points with pressure-scaled radius/opacity, stabilised by
    /// exponential smoothing toward each new sample.
    pub fn build_stroke(&self,base_radius:f32,base_opacity:f32,
        pressure_radius:bool,pressure_strength:bool,stabilizer:f32)->GpStroke{
        let mut stroke=GpStroke::default();let mut smoothed:Option<Vec3>=None;
        for s in &self.samples{
            let p=match smoothed{None=>s.position,
                Some(prev)=>vlerp(prev,s.position,(1.0-stabilizer).clamp(0.05,1.0))};
            smoothed=Some(p);stroke.positions.push(p);
            stroke.radii.push(base_radius*
                if pressure_radius{s.pressure.clamp(0.0,1.0)}else{1.0});
            stroke.opacities.push((base_opacity*
                if pressure_strength{s.pressure.clamp(0.0,1.0)}else{1.0}).clamp(0.0,1.0));}
        stroke}}
#[derive(Clone,Copy,Debug)]
pub struct FillProps{pub invert:bool,pub precision:bool}
impl Default for FillProps{fn default()->Self{Self{invert:false,precision:false}}}
/// Point-in-polygon test used by lasso erase / fill boundary checks.
pub fn point_in_polygon(p:[f32;2],polygon:&[[f32;2]])->bool{
    let mut inside=false;let n=polygon.len();if n<3{return false;}
    let mut j=n-1;
    for i in 0..n{let (xi,yi)=polygon[i];let (xj,yj)=polygon[j];
        if (yi>p[1])!=(yj>p[1]){
            let x=xi+(p[1]-yi)/(yj-yi)*(xj-xi);
            if p[0]<x{inside=!inside;}}
        j=i;}
    inside}
pub fn point_in_box(p:[f32;2],min:[f32;2],max:[f32;2])->bool{
    p[0]>=min[0]&&p[0]<=max[0]&&p[1]>=min[1]&&p[1]<=max[1]}
/// Erase points inside a screen region; strokes split into kept runs
/// (screen positions supplied per point).
pub fn erase_in_region(strokes:&[GpStroke],screen:&[Vec<[f32;2]>],
    inside:&dyn Fn([f32;2])->bool)->Vec<GpStroke>{
    let mut out=Vec::new();
    for (stroke,proj) in strokes.iter().zip(screen){
        let mut run=GpStroke{material:stroke.material,..Default::default()};
        for i in 0..stroke.points(){
            let p=proj.get(i).copied().unwrap_or([0.0;2]);
            if inside(p){
                if run.points()>=2{out.push(std::mem::take(&mut run));}
                else{run=GpStroke::default();}}
            else{run.positions.push(stroke.positions[i]);
                run.radii.push(stroke.radii.get(i).copied().unwrap_or(0.01));
                run.opacities.push(stroke.opacities.get(i).copied().unwrap_or(1.0));}}
        if run.points()>=2{out.push(run);}}
    out}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"GREASE_PENCIL_OT_brush_stroke",name:"Grease Pencil Draw",
   description:"Draw a new stroke in the active Grease Pencil object",flags:OPTYPE_UNDO},
 OperatorDef{idname:"GREASE_PENCIL_OT_sculpt_paint",name:"Grease Pencil Sculpt",
   description:"Sculpt strokes in the active Grease Pencil object",
   flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"GREASE_PENCIL_OT_weight_brush_stroke",name:"Grease Pencil Paint Weight",
   description:"Draw weight on stroke points in the active Grease Pencil object",
   flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertex_brush_stroke",name:"Grease Pencil Paint Vertex",
   description:"Draw on vertex colors in the active Grease Pencil object",
   flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"GREASE_PENCIL_OT_fill",name:"Grease Pencil Fill",
   description:"Fill with color the shape formed by strokes",
   flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"GREASE_PENCIL_OT_erase_lasso",name:"Grease Pencil Erase Lasso",
   description:"Erase points in the lasso region",flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"GREASE_PENCIL_OT_erase_box",name:"Grease Pencil Box Erase",
   description:"Erase points in the box region",flags:OPTYPE_REGISTER|OPTYPE_UNDO}];
pub const FILL_PROPS:&[&str]=&["invert","precision"];
#[cfg(test)]mod tests{use super::*;
 #[test]fn dispatch(){assert_eq!(get_stroke_operation(PaintMode::Gpencil,GpBrushType::Erase),
   StrokeOperation::Erase);
  assert_eq!(get_stroke_operation(PaintMode::WeightGpencil,GpBrushType::Draw),
   StrokeOperation::Weight);}
 #[test]fn duplicate_key_logic(){let s=KeyframeState{current_frame:10,
   active_key_frame:Some(1),duplicate_previous_key:true,autokey:false};
  assert!(use_duplicate_previous_key(&s));}
 #[test]fn lasso_erase_splits(){let st=GpStroke{positions:vec![
   [0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0],[3.0,0.0,0.0]],
   radii:vec![0.1;4],opacities:vec![1.0;4],..Default::default()};
  let screen=vec![vec![[0.0,0.0],[1.0,0.0],[2.0,0.0],[3.0,0.0]]];
  let out=erase_in_region(&[st],&screen,&|p|p[0]>0.5&&p[0]<2.5);
  assert!(out.is_empty());}}
