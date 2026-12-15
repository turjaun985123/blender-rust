//! Implementation: merge grease-pencil layers.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/merge_layers.cc";
pub const ORIGINAL_LINES: u32 = 163;
pub const STATUS: &str = "written-partial: layer attribute mixing reduced to first-layer values; transforms baked to world";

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
pub struct Layer { pub name:String, pub curves:Curves, pub opacity:f32,
    pub transform:[f32;16] }
pub fn identity()->[f32;16]{ let mut m=[0.0;16];
    m[0]=1.;m[5]=1.;m[10]=1.;m[15]=1.; m }
pub fn transform_point(m:&[f32;16],p:Vec3)->Vec3{
    [m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12],
     m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13],
     m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]] }
pub fn invert_affine(m:&[f32;16])->[f32;16]{
    // Inverse of [R|t] via adjugate of R.
    let det=m[0]*(m[5]*m[10]-m[9]*m[6])-m[4]*(m[1]*m[10]-m[9]*m[2])
        +m[8]*(m[1]*m[6]-m[5]*m[2]);
    if det.abs()<1e-12 { return identity(); }
    let inv_det=1.0/det;
    let r=[[ (m[5]*m[10]-m[9]*m[6])*inv_det,(m[8]*m[6]-m[4]*m[10])*inv_det,
             (m[4]*m[9]-m[8]*m[5])*inv_det],
           [ (m[9]*m[2]-m[1]*m[10])*inv_det,(m[0]*m[10]-m[8]*m[2])*inv_det,
             (m[8]*m[1]-m[0]*m[9])*inv_det],
           [ (m[1]*m[6]-m[5]*m[2])*inv_det,(m[4]*m[2]-m[0]*m[6])*inv_det,
             (m[0]*m[5]-m[4]*m[1])*inv_det]];
    let t=[m[12],m[13],m[14]];
    let mut out=identity();
    for row in 0..3 { for col in 0..3 { out[col*4+row]=r[row][col]; } }
    for row in 0..3 { out[12+row]=-(r[row][0]*t[0]+r[row][1]*t[1]+r[row][2]*t[2]); }
    out }
/// Group layers by `layer_to_group`; curves of merged layers are expressed
/// in the first layer's local space (inverse-transformed), matching upstream.
pub fn merge_layers(layers:&[Layer],layer_to_group:&[i32])->Vec<Layer>{
    let groups=layer_to_group.iter().max().copied().unwrap_or(-1)+1;
    let mut out=Vec::new();
    for g in 0..groups {
        let members:Vec<usize>=(0..layers.len())
            .filter(|i| layer_to_group.get(*i).copied().unwrap_or(-1)==g).collect();
        if members.is_empty() { continue; }
        let first=&layers[members[0]];
        let inv_first=invert_affine(&first.transform);
        let mut merged=Curves::default(); merged.offsets.push(0);
        for &mi in &members { let layer=&layers[mi];
            for ci in 0..layer.curves.curves_num() {
                for p in layer.curves.curve(ci) {
                    let world=transform_point(&layer.transform,*p);
                    merged.positions.push(transform_point(&inv_first,world));
                    merged.radius.push(0.01); }
                merged.offsets.push(merged.positions.len());
                merged.cyclic.push(layer.curves.cyclic[ci]); } }
        out.push(Layer{name:first.name.clone(),curves:merged,
            opacity:first.opacity,transform:first.transform}); }
    out
}
/// Convenience: merge all layers into one.
pub fn merge_all_layers(layers:&[Layer])->Vec<Layer>{
    merge_layers(layers,&vec![0;layers.len()]) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn merges_in_first_space() {
        let mut t=identity(); t[12]=10.0;
        let a=Layer{name:"A".into(),curves:Curves::new(vec![vec![[0.,0.,0.],[0.,1.,0.]]]),
            opacity:1.0,transform:t};
        let b=Layer{name:"B".into(),curves:Curves::new(vec![vec![[10.,0.,0.],[10.,1.,0.]]]),
            opacity:0.5,transform:identity()};
        let out=merge_all_layers(&[a,b]);
        assert_eq!(out.len(),1); assert_eq!(out[0].curves.curves_num(),2);
        // B's point (10,0,0) in A's space (offset +10) is (0,0,0).
        assert!((out[0].curves.positions[2][0]).abs()<1e-5); }
}
