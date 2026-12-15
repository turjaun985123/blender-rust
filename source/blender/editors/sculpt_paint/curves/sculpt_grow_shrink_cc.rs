//! Grow/shrink brush: shrink, extrapolate and scale curve effects.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_grow_shrink.cc";
pub const ORIGINAL_LINES:u32=534;
pub const STATUS:&str="written-partial: surface collision/constraint solver wiring, screen falloff, threading omitted";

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
pub enum GrowShrinkEffect{Shrink,Extrapolate,ScaleUp,ScaleDown}
#[derive(Clone,Copy,Debug)]
pub struct GrowShrinkSettings{pub effect:GrowShrinkEffect,pub use_uniform_scale:bool,
    pub grow_shrink_factor:f32}
impl Default for GrowShrinkSettings{fn default()->Self{Self{
    effect:GrowShrinkEffect::Extrapolate,use_uniform_scale:false,grow_shrink_factor:1.0}}}
/// Per-curve weight from the closest point to the brush centre.
pub fn curve_weight(curve:&Curve,centre:Vec3,brush:&Brush)->f32{
    let d=curve.positions.iter().map(|p|vdist(*p,centre)).fold(f32::MAX,f32::min);
    brush.strength*brush.radial_falloff(d)}
fn shrink_curve(curve:&mut Curve,amount:f32){
    // Move every point toward the root, more near the tip: shortens length.
    let root=curve.root().unwrap_or([0.0;3]);
    let params:Vec<f32>=(0..curve.points()).map(|i|curve.parameter(i)).collect();
    for i in 1..curve.points(){
        let t=(amount*params[i]).clamp(0.0,0.95);
        curve.positions[i]=vlerp(curve.positions[i],root,t);}}
fn extrapolate_curve(curve:&mut Curve,amount:f32){
    // Extend along each segment direction, accumulating toward the tip.
    if curve.points()<2{return;}
    let orig=curve.positions.clone();
    for i in 1..curve.points(){
        let dir=vsub(orig[i],orig[i-1]);
        curve.positions[i]=vadd(curve.positions[i-1],vscale(dir,1.0+amount));}}
fn scale_curve(curve:&mut Curve,factor:f32){
    let root=curve.root().unwrap_or([0.0;3]);
    for p in curve.positions.iter_mut().skip(1){
        *p=vadd(root,vscale(vsub(*p,root),factor));}}
pub fn apply_effect(curves:&mut[Curve],centre:Vec3,brush:&Brush,settings:&GrowShrinkSettings)->usize{
    let mut changed=0;
    for curve in curves.iter_mut(){
        if curve.selection.iter().all(|s|*s<=0.0){continue;}
        let w=curve_weight(curve,centre,brush)*settings.grow_shrink_factor;
        if w<=0.0{continue;}
        match settings.effect{
            GrowShrinkEffect::Shrink=>shrink_curve(curve,w*0.1),
            GrowShrinkEffect::Extrapolate=>extrapolate_curve(curve,w*0.1),
            GrowShrinkEffect::ScaleUp=>scale_curve(curve,1.0+w*0.1),
            GrowShrinkEffect::ScaleDown=>scale_curve(curve,(1.0-w*0.1).max(0.05)),}
        changed+=1;}
    changed}
/// Invert mode swaps grow<->shrink style effects.
pub fn effect_for_mode(grow:bool,invert:bool,uniform_scale:bool)->GrowShrinkEffect{
    let grow=grow!=invert;
    match (grow,uniform_scale){
        (true,false)=>GrowShrinkEffect::Extrapolate,
        (true,true)=>GrowShrinkEffect::ScaleUp,
        (false,false)=>GrowShrinkEffect::Shrink,
        (false,true)=>GrowShrinkEffect::ScaleDown}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn grow_lengthens_shrink_shortens(){
  let mk=||vec![Curve::new(vec![[0.0;3],[0.0,0.0,1.0]])];
  let b=Brush{radius:10.0,strength:1.0,..Default::default()};
  let mut a=mk();apply_effect(&mut a,[0.0;3],&b,&GrowShrinkSettings::default());
  assert!(a[0].length()>1.0);
  let mut c=mk();apply_effect(&mut c,[0.0;3],&b,
    &GrowShrinkSettings{effect:GrowShrinkEffect::Shrink,..Default::default()});
  assert!(c[0].length()<1.0);}}
