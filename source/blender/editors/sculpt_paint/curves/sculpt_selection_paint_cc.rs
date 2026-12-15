//! Selection paint brush: paint float selection toward 1 or 0.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_selection_paint.cc";
pub const ORIGINAL_LINES:u32=405;
pub const STATUS:&str="written-partial: screen-space falloff, selection domain attribute plumbing, threading omitted";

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
pub enum SelectionDomain{Point,Curve}
#[derive(Clone,Copy,Debug)]
pub struct SelectionPaintSettings{pub use_select:bool,pub clear_selection:bool,
    pub domain:SelectionDomain}
/// Clear-on-first-touch applies once per stroke (tracked by caller flag).
pub fn selection_paint(curves:&mut[Curve],centre:Vec3,brush:&Brush,
    settings:&SelectionPaintSettings,already_cleared:&mut bool)->usize{
    if settings.clear_selection&&!*already_cleared{
        for c in curves.iter_mut(){for s in c.selection.iter_mut(){*s=0.0;}}
        *already_cleared=true;}
    let target=if settings.use_select{1.0}else{0.0};let mut painted=0;
    for curve in curves.iter_mut(){
        match settings.domain{
            SelectionDomain::Point=>{
                for i in 0..curve.points(){
                    let d=vdist(curve.positions[i],centre);
                    // No parameter falloff for selection paint.
                    let w=brush.strength*brush.radial_falloff(d);
                    if w<=0.0||i>=curve.selection.len(){continue;}
                    curve.selection[i]+=(target-curve.selection[i])*w.clamp(0.0,1.0);
                    painted+=1;}}
            SelectionDomain::Curve=>{
                let d=curve.positions.iter().map(|p|vdist(*p,centre))
                    .fold(f32::MAX,f32::min);
                let w=(brush.strength*brush.radial_falloff(d)).clamp(0.0,1.0);
                if w>0.0{for s in curve.selection.iter_mut(){
                    *s+=(target-*s)*w;}painted+=1;}}}}
    painted}
/// Switch mode decides select vs deselect from stroke mode + invert flag.
pub fn use_select(invert_mode:bool,brush_invert:bool)->bool{invert_mode==brush_invert}
#[cfg(test)]mod tests{use super::*;
 #[test]fn paints_and_clears(){let mut cs=vec![
   Curve::new(vec![[0.0;3],[0.0,0.0,1.0]]),
   Curve::new(vec![[10.0,0.0,0.0],[10.0,0.0,1.0]])];
  let b=Brush{radius:2.0,strength:1.0,..Default::default()};
  let s=SelectionPaintSettings{use_select:true,clear_selection:true,
    domain:SelectionDomain::Point};let mut cleared=false;
  selection_paint(&mut cs,[0.0;3],&b,&s,&mut cleared);
  assert!(cs[0].selection[0]>0.9);assert_eq!(cs[1].selection[0],0.0);}}
