//! Cut brush: shorten curves where they cross the brush.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_cut.cc";
pub const ORIGINAL_LINES:u32=516;
pub const STATUS:&str="written-partial: screen-space brush projection, attribute interpolation beyond radius/selection, threading omitted";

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
pub struct BrushProjectionInfo{pub distance:f32,pub segment:usize,pub factor:f32}
impl Default for BrushProjectionInfo{fn default()->Self{
    Self{distance:f32::MAX,segment:0,factor:0.0}}}
/// Closest approach of a curve to the brush centre, as segment + factor.
pub fn closest_projection(curve:&Curve,centre:Vec3)->BrushProjectionInfo{
    let mut best=BrushProjectionInfo::default();
    for (i,w) in curve.positions.windows(2).enumerate(){
        let (t,p)=closest_on_segment(centre,w[0],w[1]);let d=vdist(centre,p);
        if d<best.distance{best=BrushProjectionInfo{distance:d,segment:i,factor:t};}}
    best}
/// First point (from the root) entering the brush sphere; returns
/// (segment, factor) of the crossing, if any.
pub fn first_brush_crossing(curve:&Curve,centre:Vec3,radius:f32)->Option<(usize,f32)>{
    if curve.positions.first().map(|p|vdist(*p,centre)<=radius).unwrap_or(false){
        return Some((0,0.0));}
    for (i,w) in curve.positions.windows(2).enumerate(){
        // Sample the segment finely; crossing refined by bisection.
        let mut prev=0.0f32;
        for step in 1..=16{let t=step as f32/16.0;
            if vdist(vlerp(w[0],w[1],t),centre)<=radius{
                let (mut lo,mut hi)=(prev,t);
                for _ in 0..24{let mid=(lo+hi)/2.0;
                    if vdist(vlerp(w[0],w[1],mid),centre)<=radius{hi=mid;}else{lo=mid;}}
                return Some((i,hi));}
            prev=t;}}
    None}
/// Cut one curve at the brush: keep the root side, interpolate the new tip.
/// Returns false when untouched; a curve cut at its root is emptied.
pub fn cut_curve(curve:&mut Curve,centre:Vec3,brush:&Brush)->bool{
    let Some((seg,factor))=first_brush_crossing(curve,centre,brush.radius)else{return false;};
    if seg==0&&factor<=0.0{curve.positions.clear();curve.selection.clear();curve.radii.clear();
        return true;}
    let a=curve.positions[seg];let b=curve.positions[seg+1];
    let tip=vlerp(a,b,factor);
    let sel=vlerp([curve.selection_at(seg),0.0,0.0],[curve.selection_at(seg+1),0.0,0.0],factor)[0];
    let rad=curve.radii.get(seg).copied().unwrap_or(0.01)*(1.0-factor)
        +curve.radii.get(seg+1).copied().unwrap_or(0.01)*factor;
    curve.positions.truncate(seg+1);curve.selection.truncate(seg+1);curve.radii.truncate(seg+1);
    if factor>1e-4{curve.positions.push(tip);curve.selection.push(sel);curve.radii.push(rad);}
    true}
/// Cut all selected curves; drop curves left with fewer than two points.
/// Returns number of curves cut.
pub fn cut_curves(curves:&mut Vec<Curve>,centre:Vec3,brush:&Brush)->usize{
    let mut cut=0;
    for c in curves.iter_mut(){
        if c.selection.iter().all(|s|*s<=0.0){continue;}
        if cut_curve(c,centre,brush){cut+=1;}}
    curves.retain(|c|c.points()>=2);cut}
#[cfg(test)]mod tests{use super::*;
 #[test]fn shortens_at_brush(){let mut cs=vec![Curve::new(vec![[0.0;3],[0.0,0.0,2.0],[0.0,0.0,4.0]])];
  let b=Brush{radius:0.5,..Default::default()};
  assert_eq!(cut_curves(&mut cs,[0.0,0.0,3.0],&b),1);
  assert!(cs[0].length()<3.0&&cs[0].length()>2.0);}
 #[test]fn root_cut_removes(){let mut cs=vec![Curve::new(vec![[0.0;3],[0.0,0.0,2.0]])];
  let b=Brush{radius:0.5,..Default::default()};
  cut_curves(&mut cs,[0.0;3],&b);assert!(cs.is_empty());}}
