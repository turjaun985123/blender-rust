//! Internal interface: stroke extension, operation trait, brush sampling and solver declarations.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_intern.hh";
pub const ORIGINAL_LINES:u32=202;
pub const STATUS:&str="written";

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
pub enum BrushStrokeMode{Normal,Invert}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BrushSwitchMode{Release,Toggle}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CurvesSculptBrushType{Comb,Delete,SnakeHook,Add,GrowShrink,SelectionPaint,
    Pinch,Smooth,Puff,Density,Slide,Cut}
impl CurvesSculptBrushType{
    pub fn all()->[Self;12]{[Self::Comb,Self::Delete,Self::SnakeHook,Self::Add,
        Self::GrowShrink,Self::SelectionPaint,Self::Pinch,Self::Smooth,Self::Puff,
        Self::Density,Self::Slide,Self::Cut]}}
/// Pressure/size factors: radius and strength scale with pen pressure when
/// the brush enables pressure sensitivity (flag stand-ins).
#[derive(Clone,Copy,Debug)]
pub struct PaintSettings{pub radius:f32,pub strength:f32,
    pub pressure_radius:bool,pub pressure_strength:bool}
pub fn brush_radius_factor(brush:&PaintSettings,ext:&StrokeExtension)->f32{
    if brush.pressure_radius{ext.pressure.clamp(0.0,1.0)}else{1.0}}
pub fn brush_radius_get(brush:&PaintSettings,ext:&StrokeExtension)->f32{
    brush.radius*brush_radius_factor(brush,ext)}
pub fn brush_strength_factor(brush:&PaintSettings,ext:&StrokeExtension)->f32{
    if brush.pressure_strength{ext.pressure.clamp(0.0,1.0)}else{1.0}}
pub fn brush_strength_get(brush:&PaintSettings,ext:&StrokeExtension)->f32{
    brush.strength*brush_strength_factor(brush,ext)}
/// Base trait of every curves sculpt stroke operation.
pub trait CurvesSculptStrokeOperation{
    fn on_stroke_extended(&mut self,curves:&mut Vec<Curve>,ext:&StrokeExtension);}
/// Factory dispatch mirroring the new_*_operation declarations.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OperationKind{Add,Comb,Delete,SnakeHook,GrowShrink,SelectionPaint,Pinch,
    Smooth,Puff,Density,Slide,Cut}
pub fn operation_for_brush(t:CurvesSculptBrushType)->OperationKind{match t{
    CurvesSculptBrushType::Comb=>OperationKind::Comb,
    CurvesSculptBrushType::Delete=>OperationKind::Delete,
    CurvesSculptBrushType::SnakeHook=>OperationKind::SnakeHook,
    CurvesSculptBrushType::Add=>OperationKind::Add,
    CurvesSculptBrushType::GrowShrink=>OperationKind::GrowShrink,
    CurvesSculptBrushType::SelectionPaint=>OperationKind::SelectionPaint,
    CurvesSculptBrushType::Pinch=>OperationKind::Pinch,
    CurvesSculptBrushType::Smooth=>OperationKind::Smooth,
    CurvesSculptBrushType::Puff=>OperationKind::Puff,
    CurvesSculptBrushType::Density=>OperationKind::Density,
    CurvesSculptBrushType::Slide=>OperationKind::Slide,
    CurvesSculptBrushType::Cut=>OperationKind::Cut}}
#[derive(Default,Debug)]
pub struct MoveAndResampleBuffers{pub orig_lengths:Vec<f32>,pub new_lengths:Vec<f32>,
    pub sample_indices:Vec<usize>,pub sample_factors:Vec<f32>,pub new_positions:Vec<Vec3>}
#[derive(Clone,Copy,Debug,Default)]
pub struct CurvesSculptCommonContext{pub has_object:bool,pub has_depsgraph:bool,
    pub has_scene:bool,pub has_region:bool,pub has_view3d:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SurfaceReport{EmptyOriginal,EmptyEvaluated,Missing,MissingUvOriginal,
    MissingUvEvaluated,InvalidUv,CyclicUnsupported}
/// Constraint solver interface (implementation in sculpt_brush).
#[derive(Default,Debug)]
pub struct CurvesConstraintSolver{pub use_surface_collision:bool,
    pub surface_collision_distance:f32,pub segment_lengths:Vec<f32>}
impl CurvesConstraintSolver{
    pub fn initialize(&mut self,curves:&[Curve],selected:&[bool],collision:bool,distance:f32){
        self.use_surface_collision=collision;self.surface_collision_distance=distance;
        self.segment_lengths.clear();
        for (c,sel) in curves.iter().zip(selected){if *sel{
            self.segment_lengths.extend(c.positions.windows(2).map(|w|vdist(w[0],w[1])));}}}
    pub fn segment_lengths(&self)->&[f32]{&self.segment_lengths}}
/// Poll inputs as plain flags (context stand-in).
#[derive(Clone,Copy,Debug,Default)]
pub struct PollContext{pub has_active_object:bool,pub object_is_curves:bool,
    pub in_sculpt_curves_mode:bool,pub has_view3d:bool,pub has_region:bool}
pub fn curves_sculpt_poll(ctx:&PollContext)->bool{
    ctx.has_active_object&&ctx.object_is_curves&&ctx.in_sculpt_curves_mode}
pub fn curves_sculpt_poll_view3d(ctx:&PollContext)->bool{
    curves_sculpt_poll(ctx)&&ctx.has_view3d&&ctx.has_region}
#[cfg(test)]mod tests{use super::*;
 #[test]fn pressure_scales(){let p=PaintSettings{radius:100.0,strength:1.0,
   pressure_radius:true,pressure_strength:false};
  let e=StrokeExtension{is_first:true,mouse:[0.0;2],pressure:0.5};
  assert_eq!(brush_radius_get(&p,&e),50.0);assert_eq!(brush_strength_get(&p,&e),1.0);}
 #[test]fn poll_needs_mode(){let mut c=PollContext{has_active_object:true,
   object_is_curves:true,..Default::default()};
  assert!(!curves_sculpt_poll(&c));c.in_sculpt_curves_mode=true;
  assert!(curves_sculpt_poll(&c));}}
