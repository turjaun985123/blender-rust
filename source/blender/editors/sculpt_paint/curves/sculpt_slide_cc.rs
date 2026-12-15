//! Slide brush: move curve roots along the surface, shape preserved.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_slide.cc";
pub const ORIGINAL_LINES:u32=510;
pub const STATUS:&str="written-partial: surface BVH root re-attachment/UV update, screen falloff, threading omitted";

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
pub struct SlideCurveInfo{pub curve:usize,pub weight:f32,pub root:Vec3}
#[derive(Clone,Debug,Default)]
pub struct SlideInfo{pub curves:Vec<SlideCurveInfo>}
/// Collect curves whose root is inside the brush, with falloff weights
/// (captured at stroke start so weights do not drift while sliding).
pub fn collect_slide_info(curves:&[Curve],centre:Vec3,brush:&Brush)->SlideInfo{
    let mut info=SlideInfo::default();
    for (i,c) in curves.iter().enumerate(){
        let Some(root)=c.root()else{continue;};
        let sel=c.selection_at(0);
        let w=brush.strength*brush.radial_falloff(vdist(root,centre))*sel;
        if w>0.0{info.curves.push(SlideCurveInfo{curve:i,weight:w,root});}}
    info}
/// Project a delta onto the surface tangent plane.
pub fn tangent_delta(delta:Vec3,surface_normal:Vec3)->Vec3{
    let n=vnorm(surface_normal);vsub(delta,vscale(n,vdot(delta,n)))}
/// Translate whole curves by the weighted tangent delta: roots slide on
/// the surface and every point follows, preserving shape and length.
pub fn slide(curves:&mut[Curve],info:&SlideInfo,delta:Vec3,surface_normal:Vec3)->usize{
    let td=tangent_delta(delta,surface_normal);let mut moved=0;
    for entry in &info.curves{
        let Some(curve)=curves.get_mut(entry.curve)else{continue;};
        let shift=vscale(td,entry.weight.clamp(0.0,1.0));
        for p in curve.positions.iter_mut(){*p=vadd(*p,shift);}
        moved+=1;}
    moved}
#[cfg(test)]mod tests{use super::*;
 #[test]fn slides_root_keeps_shape(){let mut cs=vec![Curve::new(vec![[0.0;3],[0.0,0.0,1.0]])];
  let b=Brush{radius:10.0,strength:1.0,..Default::default()};
  let info=collect_slide_info(&cs,[0.0;3],&b);
  slide(&mut cs,&info,[1.0,0.0,5.0],[0.0,0.0,1.0]);
  assert!(cs[0].positions[0][0]>0.0);assert_eq!(cs[0].positions[0][2],0.0);
  assert!((cs[0].length()-1.0).abs()<1e-5);}}
