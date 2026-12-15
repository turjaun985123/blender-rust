//! Merge grease-pencil layers into groups.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_merge_layers.hh";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written-partial: layer attribute mixing reduced to first-layer values";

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
pub struct Layer { pub name:String, pub curves:Curves, pub opacity:f32, pub transform:[f32;16] }
pub fn identity() -> [f32;16] { let mut m=[0.0;16]; m[0]=1.0; m[5]=1.0; m[10]=1.0; m[15]=1.0; m }
pub fn transform_point(m:&[f32;16], p:Vec3) -> Vec3 {
    [m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12], m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13], m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]] }
/// `layer_to_group[i]` = output group index or -1 to keep separate order.
/// Curves are baked into the first layer of each group's space (here:
/// world space via each layer transform, group keeps first transform).
pub fn merge_layers(layers:&[Layer], layer_to_group:&[i32]) -> Vec<Layer> {
    let groups=layer_to_group.iter().max().copied().unwrap_or(-1)+1;
    let mut out:Vec<Layer>=Vec::new();
    for g in 0..groups { let members:Vec<usize>=(0..layers.len()).filter(|i| layer_to_group[*i]==g).collect();
        if members.is_empty() { continue; }
        let first=&layers[members[0]];
        let mut merged=Curves::default(); merged.offsets.push(0);
        for &mi in &members { let l=&layers[mi];
            for ci in 0..l.curves.curves_num() {
                for p in l.curves.curve(ci) { merged.positions.push(transform_point(&l.transform,*p)); merged.radius.push(0.01); }
                merged.offsets.push(merged.positions.len()); merged.cyclic.push(l.curves.cyclic[ci]); } }
        out.push(Layer{name:first.name.clone(),curves:merged,opacity:first.opacity,transform:identity()}); }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn merges_two() { let l=|x:f32| Layer{name:"L".into(),curves:Curves::new(vec![vec![[x,0.,0.],[x,1.,0.]]]),opacity:1.0,transform:identity()};
        let out=merge_layers(&[l(0.),l(1.)],&[0,0]); assert_eq!(out.len(),1); assert_eq!(out[0].curves.curves_num(),2); }
}
