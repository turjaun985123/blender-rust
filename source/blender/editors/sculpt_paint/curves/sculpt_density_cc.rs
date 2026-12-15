//! Density brush: add curves at a minimum distance, or subtract nearby curves.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_density.cc";
pub const ORIGINAL_LINES:u32=889;
pub const STATUS:&str="written-partial: surface BVH/UV interpolation of new roots, evaluated mesh, threading, attribute copying omitted";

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
/// Invert flips add/subtract; the brush's own invert flag flips again.
pub fn use_add_density_mode(mode:BrushStrokeMode,brush_invert:bool)->bool{
    (mode==BrushStrokeMode::Normal)!=brush_invert}
#[derive(Clone,Copy,Debug)]
pub struct DensitySettings{pub minimum_distance:f32,pub density_maximum:f32,
    pub density_add:f32,pub density_subtract:f32}
impl Default for DensitySettings{fn default()->Self{Self{minimum_distance:0.05,
    density_maximum:100.0,density_add:1.0,density_subtract:1.0}}}
/// Candidate roots inside the brush disc (on the surface plane through
/// `centre` with `normal`), honouring minimum distance to existing roots
/// and to each other. Deterministic given the seed.
pub fn density_add_candidates(existing_roots:&[Vec3],centre:Vec3,normal:Vec3,
    brush:&Brush,settings:&DensitySettings,seed:u32,max_new:usize)->Vec<Vec3>{
    let n=vnorm(normal);
    let tangent=vnorm(if n[2].abs()<0.9{vsub([0.0,0.0,1.0],vscale(n,n[2]))}
        else{vsub([1.0,0.0,0.0],vscale(n,n[0]))});
    let bitangent=[n[1]*tangent[2]-n[2]*tangent[1],n[2]*tangent[0]-n[0]*tangent[2],
        n[0]*tangent[1]-n[1]*tangent[0]];
    let mut rng=Rng(seed);let mut out:Vec<Vec3>=Vec::new();
    let attempts=max_new.saturating_mul(32).max(64);
    for _ in 0..attempts{
        if out.len()>=max_new{break;}
        let r=brush.radius*(rng.next_f32()).sqrt();
        let a=rng.next_f32()*std::f32::consts::TAU;
        // Acceptance weighted by falloff and add strength.
        if rng.next_f32()>brush.strength*brush.radial_falloff(r)*settings.density_add{continue;}
        let p=vadd(centre,vadd(vscale(tangent,r*a.cos()),vscale(bitangent,r*a.sin())));
        let min_d=settings.minimum_distance;
        if existing_roots.iter().chain(out.iter()).any(|q|vdist(p,*q)<min_d){continue;}
        out.push(p);}
    out}
/// Grow a new curve from a root by copying a template's shape, re-rooted.
pub fn instantiate_curve(root:Vec3,template:&Curve)->Curve{
    let base=template.root().unwrap_or([0.0;3]);
    let positions=template.positions.iter().map(|p|vadd(root,vsub(*p,base))).collect();
    let mut c=Curve::new(positions);c.radii=template.radii.clone();c}
pub fn density_add(curves:&mut Vec<Curve>,centre:Vec3,normal:Vec3,brush:&Brush,
    settings:&DensitySettings,seed:u32)->usize{
    if curves.is_empty(){return 0;}
    // Template: curve whose root is closest to the brush centre.
    let template=curves.iter().min_by(|a,b|{
        let da=vdist(a.root().unwrap_or([0.0;3]),centre);
        let db=vdist(b.root().unwrap_or([0.0;3]),centre);
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)}).unwrap().clone();
    let roots:Vec<Vec3>=curves.iter().filter_map(|c|c.root()).collect();
    let area=std::f32::consts::PI*brush.radius*brush.radius;
    let max_new=((area*settings.density_maximum)as usize).clamp(1,10_000);
    let cands=density_add_candidates(&roots,centre,normal,brush,settings,seed,max_new);
    let n=cands.len();
    for root in cands{curves.push(instantiate_curve(root,&template));}
    n}
/// Subtract: remove curves inside the brush, nearest first, until the
/// local density implied by minimum distance is reached; probability
/// scaled by strength and falloff.
pub fn density_subtract(curves:&mut Vec<Curve>,centre:Vec3,brush:&Brush,
    settings:&DensitySettings,seed:u32)->usize{
    let mut order:Vec<(f32,usize)>=curves.iter().enumerate().map(|(i,c)|{
        let d=c.root().map(|r|vdist(r,centre)).unwrap_or(f32::MAX);(d,i)}).collect();
    order.sort_by(|a,b|a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut rng=Rng(seed);let mut remove=vec![false;curves.len()];
    let mut kept_roots:Vec<Vec3>=Vec::new();let mut removed=0;
    for (d,i) in order{
        if d>brush.radius{continue;}
        let root=curves[i].root().unwrap_or([0.0;3]);
        let too_close=kept_roots.iter().any(|q|vdist(root,*q)<settings.minimum_distance);
        let p=brush.strength*brush.radial_falloff(d)*settings.density_subtract;
        if too_close&&rng.next_f32()<p{remove[i]=true;removed+=1;}
        else{kept_roots.push(root);}}
    let mut idx=0;curves.retain(|_|{let keep=!remove[idx];idx+=1;keep});
    removed}
#[cfg(test)]mod tests{use super::*;
 #[test]fn invert_flips(){assert!(use_add_density_mode(BrushStrokeMode::Normal,false));
  assert!(!use_add_density_mode(BrushStrokeMode::Invert,false));
  assert!(use_add_density_mode(BrushStrokeMode::Invert,true));}
 #[test]fn candidates_respect_min_distance(){
  let b=Brush{radius:1.0,strength:1.0,..Default::default()};
  let s=DensitySettings{minimum_distance:0.4,..Default::default()};
  let c=density_add_candidates(&[],[0.0;3],[0.0,0.0,1.0],&b,&s,7,20);
  for i in 0..c.len(){for j in i+1..c.len(){assert!(vdist(c[i],c[j])>=0.4-1e-6);}}}}
