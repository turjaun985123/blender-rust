//! Comb brush: drag curve points along the stroke, tube or sphere falloff.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_comb.cc";
pub const ORIGINAL_LINES:u32=419;
pub const STATUS:&str="written-partial: view3d tube projection, depsgraph, constraint-solver surface BVH, threading omitted";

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

#[derive(Clone,Copy,Debug)]
pub struct CombExecutor{pub brush:Brush,pub brush_radius_screen:f32}
/// Tube falloff: distance measured to the stroke segment in screen space
/// (projected points supplied); displacement is the 3D stroke delta.
pub fn comb_tube(curves:&mut[Curve],projected:&[Vec<[f32;2]>],stroke_screen:([f32;2],[f32;2]),
    delta:Vec3,brush:&Brush)->usize{
    let mut moved=0;
    for (curve,proj) in curves.iter_mut().zip(projected){
        let params:Vec<f32>=(0..curve.points()).map(|i|curve.parameter(i)).collect();
        for i in 0..curve.points(){
            let p=proj.get(i).copied().unwrap_or([0.0;2]);
            let d=dist_to_segment([p[0],p[1],0.0],
                [stroke_screen.0[0],stroke_screen.0[1],0.0],
                [stroke_screen.1[0],stroke_screen.1[1],0.0]);
            let w=brush.weight(d,params[i],curve.selection_at(i));
            if w>0.0{curve.positions[i]=vadd(curve.positions[i],vscale(delta,w));moved+=1;}}}
    moved}
/// Sphere falloff: distance to the 3D stroke segment in curve space.
pub fn comb_sphere(curves:&mut[Curve],stroke:(Vec3,Vec3),delta:Vec3,brush:&Brush)->usize{
    let mut moved=0;
    for curve in curves.iter_mut(){
        let params:Vec<f32>=(0..curve.points()).map(|i|curve.parameter(i)).collect();
        for i in 0..curve.points(){
            let d=dist_to_segment(curve.positions[i],stroke.0,stroke.1);
            let w=brush.weight(d,params[i],curve.selection_at(i));
            if w>0.0{curve.positions[i]=vadd(curve.positions[i],vscale(delta,w));moved+=1;}}}
    moved}
pub fn comb(curves:&mut[Curve],projected:&[Vec<[f32;2]>],stroke_screen:([f32;2],[f32;2]),
    stroke_3d:(Vec3,Vec3),delta:Vec3,brush:&Brush)->usize{
    match brush.falloff_shape{
        FalloffShape::Tube=>comb_tube(curves,projected,stroke_screen,delta,brush),
        FalloffShape::Sphere=>comb_sphere(curves,stroke_3d,delta,brush)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn tip_moves_more_than_root(){let mut cs=vec![Curve::new(vec![[0.0;3],[0.0,0.0,1.0]])];
  let b=Brush{radius:10.0,strength:1.0,..Default::default()};
  comb_sphere(&mut cs,([0.0;3],[0.0,0.0,1.0]),[1.0,0.0,0.0],&b);
  assert!(cs[0].positions[1][0]>cs[0].positions[0][0]);}
 #[test]fn outside_radius_untouched(){let mut cs=vec![Curve::new(vec![[100.0,0.0,0.0],[100.0,0.0,1.0]])];
  let b=Brush{radius:1.0,strength:1.0,..Default::default()};
  assert_eq!(comb_sphere(&mut cs,([0.0;3],[0.0,0.0,1.0]),[1.0,0.0,0.0],&b),0);}}
