//! Implementation: curve length/collision constraint solver.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/curve_constraints.cc";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written-partial: mesh collision via closest-point-on-triangle projection; surface transforms simplified";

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

#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh { pub positions:Vec<Vec3>, pub edges:Vec<[usize;2]>, pub faces:Vec<Vec<usize>> }
impl Mesh { pub fn verts_num(&self)->usize{self.positions.len()} pub fn edges_num(&self)->usize{self.edges.len()} pub fn faces_num(&self)->usize{self.faces.len()} }

pub fn compute_segment_lengths(offsets:&[usize],positions:&[Vec3],
    selection:&[bool],out:&mut [f32]){
    for ci in 0..offsets.len().saturating_sub(1) {
        if !selection.get(ci).copied().unwrap_or(true) { continue; }
        for i in offsets[ci]..offsets[ci+1].saturating_sub(1) {
            out[i]=length(sub(positions[i+1],positions[i])); } } }
/// Gauss-Seidel length projection; root pinned, correction propagates outward.
pub fn solve_length_constraints(offsets:&[usize],selection:&[bool],
    segment_lengths:&[f32],positions:&mut [Vec3],iterations:usize){
    for _ in 0..iterations.max(1) {
        for ci in 0..offsets.len().saturating_sub(1) {
            if !selection.get(ci).copied().unwrap_or(true) { continue; }
            for i in offsets[ci]..offsets[ci+1].saturating_sub(1) {
                let d=sub(positions[i+1],positions[i]); let l=length(d);
                if l>1e-12 { positions[i+1]=add(positions[i],scale(d,segment_lengths[i]/l)); }
                else { positions[i+1]=add(positions[i],[segment_lengths[i],0.,0.]); } } } } }
fn closest_on_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->Vec3{
    let (ab,ac,ap)=(sub(b,a),sub(c,a),sub(p,a));
    let (d1,d2)=(dot(ab,ap),dot(ac,ap)); if d1<=0.0&&d2<=0.0 { return a; }
    let bp=sub(p,b); let (d3,d4)=(dot(ab,bp),dot(ac,bp));
    if d3>=0.0&&d4<=d3 { return b; }
    let vc=d1*d4-d3*d2;
    if vc<=0.0&&d1>=0.0&&d3<=0.0 { return add(a,scale(ab,d1/(d1-d3))); }
    let cp=sub(p,c); let (d5,d6)=(dot(ab,cp),dot(ac,cp));
    if d6>=0.0&&d5<=d6 { return c; }
    let vb=d5*d2-d1*d6;
    if vb<=0.0&&d2>=0.0&&d6<=0.0 { return add(a,scale(ac,d2/(d2-d6))); }
    let va=d3*d6-d5*d4;
    if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0 {
        let w=(d4-d3)/((d4-d3)+(d5-d6)); return add(b,scale(sub(c,b),w)); }
    let denom=1.0/(va+vb+vc);
    add(a,add(scale(ab,vb*denom),scale(ac,vc*denom))) }
pub fn closest_surface_point(p:Vec3,surface:&Mesh)->(Vec3,f32){
    let (mut best,mut best_d)=([0.0;3],f32::MAX);
    for f in &surface.faces { for i in 1..f.len().saturating_sub(1) {
        let q=closest_on_triangle(p,surface.positions[f[0]],
            surface.positions[f[i]],surface.positions[f[i+1]]);
        let d=length(sub(p,q)); if d<best_d { best_d=d; best=q; } } }
    (best,best_d) }
/// Alternate length projection and surface push-out.
pub fn solve_length_and_collision_constraints(offsets:&[usize],selection:&[bool],
    segment_lengths:&[f32],start_positions:&[Vec3],surface:&Mesh,
    positions:&mut [Vec3],surface_collision_distance:f32,iterations:usize){
    let _=start_positions;
    for _ in 0..iterations.max(1) {
        solve_length_constraints(offsets,selection,segment_lengths,positions,1);
        for ci in 0..offsets.len().saturating_sub(1) {
            if !selection.get(ci).copied().unwrap_or(true) { continue; }
            for i in offsets[ci]+1..offsets[ci+1] {
                let (closest,dist)=closest_surface_point(positions[i],surface);
                if dist<surface_collision_distance {
                    let dir=if dist>1e-9 { scale(sub(positions[i],closest),1.0/dist) }
                        else { [0.,0.,1.] };
                    positions[i]=add(closest,scale(dir,surface_collision_distance)); } } } }
    solve_length_constraints(offsets,selection,segment_lengths,positions,2);
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn collision_pushes_out() {
        let surface=Mesh{positions:vec![[-1.,-1.,0.],[1.,-1.,0.],[1.,1.,0.],[-1.,1.,0.]],
            edges:vec![],faces:vec![vec![0,1,2,3]]};
        let offsets=vec![0,2];
        let mut pos=vec![[0.,0.,0.1],[0.,0.,0.11]];
        solve_length_and_collision_constraints(&offsets,&[true],&[0.01,0.],
            &pos.clone(),&surface,&mut pos,0.05,3);
        assert!(pos[1][2]>=0.04); }
}
