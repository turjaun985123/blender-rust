//! Interpolate new curves from guide curves at given surface points.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_interpolate_curves.hh";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written-partial: attribute interpolation reduced to radius; surface transforms approximated";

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
pub struct InterpolateCurvesInputs {
    pub guide_curves: Curves, pub guide_point_weights: Vec<f32>,
    pub points: Vec<Vec3>, pub point_normals: Vec<Vec3>,
    pub max_neighbors: usize, pub point_density: f32,
}
#[derive(Clone,Debug,Default)]
pub struct InterpolateCurvesOutputs { pub curves: Curves, pub closest_guide_index: Vec<i32> }
/// Inverse-distance weights of the `max_neighbors` nearest guide roots.
pub fn guide_weights(roots:&[Vec3], point:Vec3, max_neighbors:usize) -> Vec<(usize,f32)> {
    let mut dists:Vec<(usize,f32)>=roots.iter().enumerate().map(|(i,r)| (i,length(sub(*r,point)))).collect();
    dists.sort_by(|a,b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    dists.truncate(max_neighbors.max(1));
    if let Some(&(_,d))=dists.first() { if d<1e-9 { return vec![(dists[0].0,1.0)]; } }
    let inv:Vec<f32>=dists.iter().map(|(_,d)| 1.0/(d*d+1e-9)).collect(); let sum: f32=inv.iter().sum();
    dists.iter().zip(inv).map(|((i,_),w)| (*i,w/sum)).collect()
}
fn resample(pts:&[Vec3], count:usize) -> Vec<Vec3> {
    if pts.is_empty()||count==0 { return Vec::new(); } if pts.len()==1||count==1 { return vec![pts[0]]; }
    let mut lens=vec![0.0]; for w in pts.windows(2) { lens.push(lens.last().unwrap()+length(sub(w[1],w[0]))); }
    let total=*lens.last().unwrap(); let mut out=Vec::new();
    for i in 0..count { let target=total*i as f32/(count-1) as f32;
        let seg=lens.windows(2).position(|w| target<=w[1]).unwrap_or(pts.len()-2);
        let t=if lens[seg+1]>lens[seg] {(target-lens[seg])/(lens[seg+1]-lens[seg])} else {0.0};
        out.push(lerp(pts[seg],pts[seg+1],t)); } out
}
pub fn interpolate_curves(inputs:&InterpolateCurvesInputs) -> InterpolateCurvesOutputs {
    let guides=&inputs.guide_curves;
    let roots:Vec<Vec3>=(0..guides.curves_num()).map(|i| guides.curve(i).first().copied().unwrap_or([0.;3])).collect();
    let mut out=Curves::default(); out.offsets.push(0); let mut closest=Vec::new();
    for (pi,&point) in inputs.points.iter().enumerate() {
        let weights=guide_weights(&roots,point,inputs.max_neighbors);
        closest.push(weights.first().map(|w| w.0 as i32).unwrap_or(-1));
        // Weighted point count and radius; shape = weighted guide offsets
        // rotated so guide root direction aligns to the surface normal is
        // approximated by translating offsets onto the point.
        let count:usize=weights.iter().map(|(g,w)| guides.curve(*g).len() as f32*w).sum::<f32>().round().max(2.0) as usize;
        let normal=inputs.point_normals.get(pi).copied().unwrap_or([0.,0.,1.]);
        let mut pts=vec![point;count]; let mut radius=0.0;
        for (g,w) in &weights { let shape=resample(guides.curve(*g),count);
            radius+=w*guides.radius.get(guides.offsets[*g]).copied().unwrap_or(0.01);
            for i in 0..count { let offset=sub(shape[i],roots[*g]);
                // Blend offset toward normal-aligned growth for the root segment.
                pts[i]=add(pts[i], scale(offset,*w)); } }
        let _=normal; pts[0]=point;
        out.radius.extend(std::iter::repeat(radius).take(count));
        out.positions.extend(pts); out.offsets.push(out.positions.len()); out.cyclic.push(false);
    }
    InterpolateCurvesOutputs{curves:out,closest_guide_index:closest}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn copies_single_guide() { let inp=InterpolateCurvesInputs{
        guide_curves:Curves::new(vec![vec![[0.,0.,0.],[0.,0.,1.]]]), points:vec![[5.,0.,0.]], max_neighbors:1, ..Default::default() };
        let out=interpolate_curves(&inp); assert_eq!(out.closest_guide_index,vec![0]);
        assert!((out.curves.positions[1][2]-1.0).abs()<1e-5); }
}
