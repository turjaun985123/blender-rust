//! Curves sculpt operators: brush stroke dispatch, mode toggle, select random/grow, min-distance edit.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_ops.cc";
pub const ORIGINAL_LINES:u32=1181;
pub const STATUS:&str="written-partial: RNA property registration, modal event handling, undo push, depsgraph/notifiers, cursor drawing omitted";

pub type Vec3=[f32;3];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t.clamp(0.0,1.0)))}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-9{vscale(a,1.0/l)}else{[0.0;3]}}
/// Closest parameter in [0,1] of `p` on segment a-b, and the closest point.
pub fn closest_on_segment(p:Vec3,a:Vec3,b:Vec3)->(f32,Vec3){
    let ab=vsub(b,a);let d=vdot(ab,ab);
    let t=if d>1e-12{(vdot(vsub(p,a),ab)/d).clamp(0.0,1.0)}else{0.0};
    (t,vadd(a,vscale(ab,t)))}
pub fn dist_to_segment(p:Vec3,a:Vec3,b:Vec3)->f32{vdist(p,closest_on_segment(p,a,b).1)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FalloffShape{Tube,Sphere}
#[derive(Clone,Copy,Debug)]
pub struct Brush{
    pub radius:f32,pub strength:f32,pub falloff_shape:FalloffShape,
    /// Exponent of the curve-parameter falloff: weight grows root->tip.
    pub parameter_exponent:f32,pub invert:bool,
}
impl Default for Brush{fn default()->Self{Self{radius:50.0,strength:0.5,
    falloff_shape:FalloffShape::Tube,parameter_exponent:1.0,invert:false}}}
impl Brush{
    /// Smooth radial falloff, 1 at centre, 0 at/after radius (curve-mapping stand-in).
    pub fn radial_falloff(&self,distance:f32)->f32{
        if self.radius<=0.0||distance>=self.radius{return 0.0;}
        let x=1.0-(distance/self.radius).powi(2);x*x}
    pub fn parameter_falloff(&self,parameter:f32)->f32{
        parameter.clamp(0.0,1.0).powf(self.parameter_exponent.max(0.0))}
    /// Combined weight: strength * radial * curve-parameter * selection.
    pub fn weight(&self,distance:f32,parameter:f32,selection:f32)->f32{
        self.strength.clamp(0.0,1.0)*self.radial_falloff(distance)
            *self.parameter_falloff(parameter)*selection.clamp(0.0,1.0)}
}
#[derive(Clone,Debug,Default)]
pub struct Curve{
    pub positions:Vec<Vec3>,pub selection:Vec<f32>,pub radii:Vec<f32>,pub cyclic:bool,
}
impl Curve{
    pub fn new(positions:Vec<Vec3>)->Self{let n=positions.len();
        Self{positions,selection:vec![1.0;n],radii:vec![0.01;n],cyclic:false}}
    pub fn points(&self)->usize{self.positions.len()}
    pub fn length(&self)->f32{self.positions.windows(2).map(|w|vdist(w[0],w[1])).sum()}
    /// Normalised arc-length parameter of point `i` (0 root, 1 tip).
    pub fn parameter(&self,i:usize)->f32{
        let total=self.length();if total<=1e-9||i==0{return 0.0;}
        let upto:f32=self.positions.windows(2).take(i).map(|w|vdist(w[0],w[1])).sum();
        (upto/total).clamp(0.0,1.0)}
    pub fn selection_at(&self,i:usize)->f32{self.selection.get(i).copied().unwrap_or(1.0)}
    pub fn root(&self)->Option<Vec3>{self.positions.first().copied()}
    pub fn tip(&self)->Option<Vec3>{self.positions.last().copied()}
}
#[derive(Clone,Copy,Debug)]
pub struct StrokeExtension{pub is_first:bool,pub mouse:[f32;2],pub pressure:f32}
#[derive(Clone,Copy,Debug)]
pub struct CurvesBrush3d{pub position:Vec3,pub radius:f32}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
    pub description:&'static str,pub flags:u32}
pub const OPTYPE_REGISTER:u32=1;pub const OPTYPE_UNDO:u32=2;
pub const OPTYPE_DEPENDS_ON_CURSOR:u32=4;
/// Deterministic xorshift RNG (stand-in for the upstream RNG).
#[derive(Clone,Debug)]pub struct Rng(pub u32);
impl Rng{pub fn next_f32(&mut self)->f32{let mut x=self.0.max(1);
    x^=x<<13;x^=x>>17;x^=x<<5;self.0=x;(x>>8)as f32/16_777_216.0}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CurvesSculptBrushType{Comb,Delete,SnakeHook,Add,GrowShrink,SelectionPaint,
    Pinch,Smooth,Puff,Density,Slide,Cut}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BrushStrokeMode{Normal,Invert}
#[derive(Clone,Copy,Debug,Default)]
pub struct PollContext{pub has_active_object:bool,pub object_is_curves:bool,
    pub in_sculpt_curves_mode:bool,pub has_view3d:bool,pub has_region:bool,
    pub editable:bool}
pub fn curves_sculpt_poll(c:&PollContext)->bool{
    c.has_active_object&&c.object_is_curves&&c.in_sculpt_curves_mode}
pub fn curves_sculpt_poll_view3d(c:&PollContext)->bool{
    curves_sculpt_poll(c)&&c.has_view3d&&c.has_region}
#[derive(Clone,Copy,Debug)]
pub struct PaintSettings{pub radius:f32,pub strength:f32,
    pub pressure_radius:bool,pub pressure_strength:bool}
pub fn brush_radius_factor(p:&PaintSettings,e:&StrokeExtension)->f32{
    if p.pressure_radius{e.pressure.clamp(0.0,1.0)}else{1.0}}
pub fn brush_radius_get(p:&PaintSettings,e:&StrokeExtension)->f32{
    p.radius*brush_radius_factor(p,e)}
pub fn brush_strength_factor(p:&PaintSettings,e:&StrokeExtension)->f32{
    if p.pressure_strength{e.pressure.clamp(0.0,1.0)}else{1.0}}
pub fn brush_strength_get(p:&PaintSettings,e:&StrokeExtension)->f32{
    p.strength*brush_strength_factor(p,e)}
/// Which operation a brush type + stroke mode starts.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StartedOperation{Comb,Delete,SnakeHook,Add,Grow,Shrink,Select,Deselect,
    Pinch,Unpinch,Smooth,Puff,DensityAdd,DensitySubtract,Slide,Cut}
pub fn start_brush_operation(t:CurvesSculptBrushType,mode:BrushStrokeMode)->StartedOperation{
    let inv=mode==BrushStrokeMode::Invert;
    match t{
        CurvesSculptBrushType::Comb=>StartedOperation::Comb,
        CurvesSculptBrushType::Delete=>StartedOperation::Delete,
        CurvesSculptBrushType::SnakeHook=>StartedOperation::SnakeHook,
        CurvesSculptBrushType::Add=>StartedOperation::Add,
        CurvesSculptBrushType::GrowShrink=>if inv{StartedOperation::Shrink}else{StartedOperation::Grow},
        CurvesSculptBrushType::SelectionPaint=>if inv{StartedOperation::Deselect}else{StartedOperation::Select},
        CurvesSculptBrushType::Pinch=>if inv{StartedOperation::Unpinch}else{StartedOperation::Pinch},
        CurvesSculptBrushType::Smooth=>StartedOperation::Smooth,
        CurvesSculptBrushType::Puff=>StartedOperation::Puff,
        CurvesSculptBrushType::Density=>if inv{StartedOperation::DensitySubtract}else{StartedOperation::DensityAdd},
        CurvesSculptBrushType::Slide=>StartedOperation::Slide,
        CurvesSculptBrushType::Cut=>StartedOperation::Cut}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OperatorStatus{RunningModal,Finished,Cancelled,PassThrough}
/// Stroke modal state machine (invoke -> modal steps -> done/cancel).
#[derive(Debug)]
pub struct SculptCurvesBrushStroke{pub operation:StartedOperation,pub started:bool,
    pub steps:usize,pub last_mouse:[f32;2],pub cancelled:bool}
impl SculptCurvesBrushStroke{
    pub fn invoke(t:CurvesSculptBrushType,mode:BrushStrokeMode,mouse:[f32;2])->Self{
        Self{operation:start_brush_operation(t,mode),started:false,steps:0,
            last_mouse:mouse,cancelled:false}}
    pub fn test_start(&self)->bool{true}
    pub fn update_step(&mut self,mouse:[f32;2])->OperatorStatus{
        self.started=true;self.steps+=1;self.last_mouse=mouse;
        OperatorStatus::RunningModal}
    pub fn test_cancel(&self,escape_pressed:bool)->bool{escape_pressed}
    pub fn cancel(&mut self){self.cancelled=true;}
    pub fn done(&self)->OperatorStatus{
        if self.cancelled{OperatorStatus::Cancelled}else{OperatorStatus::Finished}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ObjectMode{Object,SculptCurves,Edit}
/// Mode toggle: enter ensures paint/brushes and starts the cursor;
/// exit restores object mode. Returns the new mode and side-effect flags.
#[derive(Clone,Copy,Debug,Default)]
pub struct ModeToggleEffects{pub ensure_paint:bool,pub ensure_brushes:bool,
    pub start_cursor:bool,pub stop_cursor:bool,pub tag_sync_to_eval:bool,
    pub notify_mode:bool,pub update_toolsystem:bool}
pub fn curves_sculptmode_toggle(current:ObjectMode)->(ObjectMode,ModeToggleEffects){
    if current==ObjectMode::SculptCurves{
        (ObjectMode::Object,ModeToggleEffects{stop_cursor:true,tag_sync_to_eval:true,
            notify_mode:true,update_toolsystem:true,..Default::default()})}
    else{(ObjectMode::SculptCurves,ModeToggleEffects{ensure_paint:true,
        ensure_brushes:true,start_cursor:true,tag_sync_to_eval:true,
        notify_mode:true,update_toolsystem:true,..Default::default()})}}
#[derive(Clone,Copy,Debug)]
pub struct SelectRandomProps{pub seed:i32,pub partial:bool,pub probability:f32,
    pub min:f32,pub constant_per_curve:bool}
impl Default for SelectRandomProps{fn default()->Self{Self{seed:0,partial:false,
    probability:0.5,min:0.0,constant_per_curve:false}}}
/// Random selection: per point or constant per curve; partial keeps the
/// random value, otherwise thresholded by probability; values in [min,1].
pub fn select_random(curves:&mut[Curve],props:&SelectRandomProps){
    let mut rng=Rng(props.seed as u32);
    for curve in curves.iter_mut(){
        let curve_value=rng.next_f32();
        for i in 0..curve.points(){
            let r=if props.constant_per_curve{curve_value}else{rng.next_f32()};
            let v=if props.partial{
                if r<props.probability{props.min+(1.0-props.min)*rng.next_f32()}else{0.0}}
                else if r<props.probability{1.0}else{0.0};
            if i<curve.selection.len(){curve.selection[i]=v;}}}}
/// Grow selection to curves whose root lies within `distance` of a
/// selected curve's root; selection value fades with distance.
pub fn select_grow(curves:&mut[Curve],distance:f32)->usize{
    let seeds:Vec<Vec3>=curves.iter()
        .filter(|c|c.selection.iter().any(|s|*s>0.0))
        .filter_map(|c|c.root()).collect();
    if seeds.is_empty()||distance<=0.0{return 0;}
    let mut grown=0;
    for curve in curves.iter_mut(){
        if curve.selection.iter().any(|s|*s>0.0){continue;}
        let Some(root)=curve.root()else{continue;};
        let d=seeds.iter().map(|s|vdist(root,*s)).fold(f32::MAX,f32::min);
        if d<=distance{let v=1.0-d/distance;
            for s in curve.selection.iter_mut(){*s=v.max(*s);}grown+=1;}}
    grown}
/// Modal min-distance edit: horizontal mouse movement scales the value.
#[derive(Clone,Copy,Debug)]
pub struct MinDistanceEdit{pub initial:f32,pub current:f32,pub start_mouse_x:f32}
impl MinDistanceEdit{
    pub fn update(&mut self,mouse_x:f32)->f32{
        let diff=mouse_x-self.start_mouse_x;
        self.current=(self.initial*(1.0+diff/200.0)).max(0.0);self.current}
    pub fn confirm(&self)->f32{self.current}
    pub fn cancel(&self)->f32{self.initial}}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"SCULPT_CURVES_OT_brush_stroke",name:"Stroke Curves Sculpt",
   description:"Sculpt curves using a brush",flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"CURVES_OT_sculptmode_toggle",name:"Curve Sculpt Mode Toggle",
   description:"Enter/Exit sculpt mode for curves",flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"SCULPT_CURVES_OT_select_random",name:"Select Random",
   description:"Randomizes existing selection or create new random selection",
   flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"SCULPT_CURVES_OT_select_grow",name:"Select Grow",
   description:"Select curves which are close to curves that are selected already",
   flags:OPTYPE_REGISTER|OPTYPE_UNDO},
 OperatorDef{idname:"SCULPT_CURVES_OT_min_distance_edit",name:"Edit Minimum Distance",
   description:"Change the minimum distance used by the density brush",
   flags:OPTYPE_REGISTER|OPTYPE_UNDO|OPTYPE_DEPENDS_ON_CURSOR}];
pub const SELECT_RANDOM_PROPS:&[&str]=&["seed","partial","probability","min","constant_per_curve"];
pub const SELECT_GROW_PROPS:&[&str]=&["distance"];
#[cfg(test)]mod tests{use super::*;
 #[test]fn invert_dispatch(){assert_eq!(
   start_brush_operation(CurvesSculptBrushType::Density,BrushStrokeMode::Invert),
   StartedOperation::DensitySubtract);}
 #[test]fn random_deterministic(){let mk=||vec![Curve::new(vec![[0.0;3],[0.0,0.0,1.0]])];
  let (mut a,mut b)=(mk(),mk());let p=SelectRandomProps{seed:3,..Default::default()};
  select_random(&mut a,&p);select_random(&mut b,&p);
  assert_eq!(a[0].selection,b[0].selection);}
 #[test]fn grow_reaches_neighbour(){let mut cs=vec![
   Curve::new(vec![[0.0;3],[0.0,0.0,1.0]]),
   Curve::new(vec![[0.5,0.0,0.0],[0.5,0.0,1.0]])];
  cs[1].selection=vec![0.0,0.0];
  assert_eq!(select_grow(&mut cs,1.0),1);assert!(cs[1].selection[0]>0.0);}}
