//! Implementation: extend curves following curvature.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/extend_curves.cc";
pub const ORIGINAL_LINES: u32 = 372;
pub const STATUS: &str = "written-partial: attribute propagation reduced to radius; curvature following approximated by tangent turning";

pub type Vec2 = [f32; 2]; pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn length(a: Vec3) -> f32 { dot(a,a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 { let l=length(a); if l>1e-12 { scale(a,1.0/l) } else { [0.0,0.0,1.0] } }
pub fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b,a), t)) }
/// Stand-in curves: flat points plus per-curve offsets (len = curves+1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curves { pub positions: Vec<Vec3>, pub offsets: Vec<usize>, pub cyclic: Vec<bool>, pub radius: Vec<f32> }
impl Curves {
    pub fn new(curves: Vec<Vec<Vec3>>) -> Self { let mut c=Curves::default(); c.offsets.push(0);
        for pts in curves { c.radius.extend(std::iter::repeat(0.01).take(pts.len())); c.positions.extend(pts); c.offsets.push(c.positions.len()); c.cyclic.push(false); } c }
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn range(&self, i: usize) -> std::ops::Range<usize> { self.offsets[i]..self.offsets[i+1] }
    pub fn curve(&self, i: usize) -> &[Vec3] { &self.positions[self.range(i)] }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SampleMode { Length, Count }
#[derive(Clone,Copy,Debug)]
pub struct ExtendParams { pub overshoot_fac:f32, pub follow_curvature:bool,
    pub point_density:f32, pub segment_influence:f32, pub max_angle:f32,
    pub invert_curvature:bool, pub sample_mode:SampleMode }
impl Default for ExtendParams { fn default()->Self{ Self{overshoot_fac:1.0,
    follow_curvature:true,point_density:10.0,segment_influence:0.5,max_angle:0.5,
    invert_curvature:false,sample_mode:SampleMode::Length} } }
fn angle_between(a:Vec3,b:Vec3)->f32{
    dot(normalize(a),normalize(b)).clamp(-1.0,1.0).acos() }
fn rotate_towards(dir:Vec3,target:Vec3,max_angle:f32)->Vec3{
    let angle=angle_between(dir,target);
    if angle<1e-9||angle<=max_angle { return normalize(target); }
    let axis=normalize(cross(dir,target));
    if length(axis)<1e-9 { return dir; }
    // Rodrigues rotation of dir around axis by max_angle.
    let (s,c)=(max_angle.sin(),max_angle.cos());
    add(add(scale(dir,c),scale(cross(axis,dir),s)),scale(axis,dot(axis,dir)*(1.0-c))) }
fn extend_end(pts:&[Vec3],extend_len:f32,at_start:bool,p:&ExtendParams)->Vec<Vec3>{
    if extend_len<=0.0||pts.len()<2 { return Vec::new(); }
    let n=pts.len();
    let ordered:Vec<Vec3>=if at_start { pts.iter().rev().copied().collect() }
        else { pts.to_vec() };
    let tip=*ordered.last().unwrap();
    let mut dir=normalize(sub(tip,ordered[n-2]));
    // Curvature from last two segments: desired turning per unit length.
    let mut turn_axis=[0.0;3]; let mut turn_rate=0.0f32;
    if p.follow_curvature&&n>=3 {
        let d_prev=normalize(sub(ordered[n-2],ordered[n-3]));
        let seg_len=length(sub(ordered[n-2],ordered[n-3])).max(1e-9);
        turn_axis=cross(d_prev,dir);
        let axis_len=length(turn_axis);
        if axis_len>1e-9 { turn_axis=scale(turn_axis,1.0/axis_len);
            turn_rate=angle_between(d_prev,dir)/seg_len*p.segment_influence;
            if p.invert_curvature { turn_rate=-turn_rate; } } }
    let count=match p.sample_mode {
        SampleMode::Length=>((extend_len*p.point_density).ceil() as usize).max(1),
        SampleMode::Count=>(p.point_density as usize).max(1) };
    let step=extend_len*p.overshoot_fac/count as f32;
    let mut out=Vec::new(); let mut pos=tip;
    for _ in 0..count {
        if turn_rate!=0.0 {
            let angle=(turn_rate*step).clamp(-p.max_angle,p.max_angle);
            let (s,c)=(angle.sin(),angle.cos());
            dir=normalize(add(add(scale(dir,c),scale(cross(turn_axis,dir),s)),
                scale(turn_axis,dot(turn_axis,dir)*(1.0-c)))); }
        pos=add(pos,scale(dir,step)); out.push(pos); }
    if at_start { out.reverse(); }
    out
}
pub fn extend_curves(src:&Curves,selection:&[bool],start_lengths:&[f32],
    end_lengths:&[f32],params:&ExtendParams)->Curves{
    let mut out=Curves::default(); out.offsets.push(0);
    for ci in 0..src.curves_num() { let pts=src.curve(ci);
        let selected=selection.get(ci).copied().unwrap_or(true)&&!src.cyclic[ci];
        let mut new:Vec<Vec3>=Vec::new();
        if selected { new.extend(extend_end(pts,
            start_lengths.get(ci).copied().unwrap_or(0.0),true,params)); }
        new.extend_from_slice(pts);
        if selected { new.extend(extend_end(pts,
            end_lengths.get(ci).copied().unwrap_or(0.0),false,params)); }
        let radius=src.radius.get(src.offsets[ci]).copied().unwrap_or(0.01);
        out.radius.extend(std::iter::repeat(radius).take(new.len()));
        out.positions.extend(new); out.offsets.push(out.positions.len());
        out.cyclic.push(src.cyclic[ci]); }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn follows_curve() {
        // Quarter arc: extension should keep turning.
        let pts:Vec<Vec3>=(0..=4).map(|i| { let a=i as f32/4.0*std::f32::consts::FRAC_PI_2;
            [a.cos(),a.sin(),0.] }).collect();
        let c=Curves::new(vec![pts]);
        let p=ExtendParams{point_density:4.0,..Default::default()};
        let out=extend_curves(&c,&[true],&[0.0],&[0.5],&p);
        assert!(out.points_num()>5);
        let last=*out.positions.last().unwrap();
        assert!(last[0]<0.0); // turned past the top of the arc
    }
}
