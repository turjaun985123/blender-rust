//! Implementation: interpolate curves from guides.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/interpolate_curves.cc";
pub const ORIGINAL_LINES: u32 = 1377;
pub const STATUS: &str = "written-partial: attribute interpolation reduced to radius; guide surface transforms approximated by normal alignment; KD-tree replaced by sorted search";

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

#[derive(Clone,Debug,Default)]
pub struct Inputs { pub guide_curves:Curves, pub points:Vec<Vec3>,
    pub point_normals:Vec<Vec3>, pub max_neighbors:usize }
#[derive(Clone,Debug,Default)]
pub struct Outputs { pub curves:Curves, pub closest_guide_index:Vec<i32>,
    pub guide_weights:Vec<Vec<(usize,f32)>> }
pub fn guide_weights(roots:&[Vec3],point:Vec3,max_neighbors:usize)->Vec<(usize,f32)>{
    let mut dists:Vec<(usize,f32)>=roots.iter().enumerate()
        .map(|(i,r)| (i,length(sub(*r,point)))).collect();
    dists.sort_by(|a,b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    dists.truncate(max_neighbors.max(1));
    if dists.first().map(|d| d.1<1e-9).unwrap_or(false) {
        return vec![(dists[0].0,1.0)]; }
    let inv:Vec<f32>=dists.iter().map(|(_,d)| 1.0/(d*d+1e-9)).collect();
    let sum:f32=inv.iter().sum();
    dists.iter().zip(inv).map(|((i,_),w)| (*i,w/sum)).collect() }
fn resample(pts:&[Vec3],count:usize)->Vec<Vec3>{
    if pts.is_empty()||count==0 { return Vec::new(); }
    if pts.len()==1||count==1 { return vec![pts[0];count.max(1)]; }
    let mut lens=vec![0.0];
    for w in pts.windows(2) { lens.push(lens.last().unwrap()+length(sub(w[1],w[0]))); }
    let total=*lens.last().unwrap();
    (0..count).map(|i| { let target=total*i as f32/(count-1) as f32;
        let seg=lens.windows(2).position(|w| target<=w[1]).unwrap_or(pts.len()-2);
        let t=if lens[seg+1]>lens[seg] {(target-lens[seg])/(lens[seg+1]-lens[seg])} else {0.0};
        lerp(pts[seg],pts[seg+1],t) }).collect() }
/// Rotation aligning `from` to `to` (Rodrigues), applied to a vector.
fn rotate_align(v:Vec3,from:Vec3,to:Vec3)->Vec3{
    let (from,to)=(normalize(from),normalize(to));
    let axis=cross(from,to); let s=length(axis); let c=dot(from,to);
    if s<1e-9 { return if c>0.0 { v } else { scale(v,-1.0) }; }
    let axis=scale(axis,1.0/s);
    add(add(scale(v,c),scale(cross(axis,v),s)),scale(axis,dot(axis,v)*(1.0-c))) }
pub fn interpolate_curves(inputs:&Inputs)->Outputs{
    let guides=&inputs.guide_curves;
    let roots:Vec<Vec3>=(0..guides.curves_num())
        .map(|i| guides.curve(i).first().copied().unwrap_or([0.;3])).collect();
    let guide_normals:Vec<Vec3>=(0..guides.curves_num()).map(|i| {
        let pts=guides.curve(i);
        if pts.len()>=2 { normalize(sub(pts[1],pts[0])) } else { [0.,0.,1.] } }).collect();
    let mut out=Curves::default(); out.offsets.push(0);
    let mut closest=Vec::new(); let mut all_weights=Vec::new();
    for (pi,&point) in inputs.points.iter().enumerate() {
        let weights=guide_weights(&roots,point,inputs.max_neighbors);
        closest.push(weights.first().map(|w| w.0 as i32).unwrap_or(-1));
        all_weights.push(weights.clone());
        let count:usize=weights.iter()
            .map(|(g,w)| guides.curve(*g).len() as f32*w)
            .sum::<f32>().round().max(2.0) as usize;
        let normal=inputs.point_normals.get(pi).copied().unwrap_or([0.,0.,1.]);
        let mut pts=vec![point;count]; let mut radius=0.0;
        for (g,w) in &weights {
            let shape=resample(guides.curve(*g),count);
            radius+=w*guides.radius.get(guides.offsets[*g]).copied().unwrap_or(0.01);
            for i in 0..count {
                let offset=sub(shape[i],roots[*g]);
                let aligned=rotate_align(offset,guide_normals[*g],normal);
                pts[i]=add(pts[i],scale(aligned,*w)); } }
        pts[0]=point;
        out.radius.extend(std::iter::repeat(radius).take(count));
        out.positions.extend(pts); out.offsets.push(out.positions.len());
        out.cyclic.push(false);
    }
    Outputs{curves:out,closest_guide_index:closest,guide_weights:all_weights}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn interpolates_between_guides() {
        let inputs=Inputs{guide_curves:Curves::new(vec![
                vec![[0.,0.,0.],[0.,0.,1.]],vec![[2.,0.,0.],[2.,0.,3.]]]),
            points:vec![[1.,0.,0.]],point_normals:vec![[0.,0.,1.]],max_neighbors:2};
        let out=interpolate_curves(&inputs);
        // Equal weights: tip height = (1+3)/2 = 2.
        assert!((out.curves.positions[1][2]-2.0).abs()<1e-5); }
}
