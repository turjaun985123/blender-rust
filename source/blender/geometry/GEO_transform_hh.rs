//! Apply 4x4 transforms to geometry.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_transform.hh";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: attribute transform rules reduced to positions/normals";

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

#[derive(Clone,Debug,Default,PartialEq)] pub struct PointCloud { pub positions:Vec<Vec3> }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GeometrySet { pub mesh:Option<Mesh>, pub curves:Option<Curves>, pub pointcloud:Option<PointCloud> }
pub fn identity() -> [f32;16] { let mut m=[0.0;16]; m[0]=1.;m[5]=1.;m[10]=1.;m[15]=1.; m }
pub fn transform_point(m:&[f32;16],p:Vec3)->Vec3{
    [m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12],m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13],
     m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]] }
pub fn transform_direction(m:&[f32;16],d:Vec3)->Vec3{
    [m[0]*d[0]+m[4]*d[1]+m[8]*d[2],m[1]*d[0]+m[5]*d[1]+m[9]*d[2],m[2]*d[0]+m[6]*d[1]+m[10]*d[2]] }
pub fn determinant3(m:&[f32;16])->f32{
    m[0]*(m[5]*m[10]-m[9]*m[6])-m[4]*(m[1]*m[10]-m[9]*m[2])+m[8]*(m[1]*m[6]-m[5]*m[2]) }
/// Normal matrix = inverse-transpose of upper 3x3 (cofactor / det).
pub fn transform_normal(m:&[f32;16],n:Vec3)->Vec3{
    let det=determinant3(m); if det.abs()<1e-12 { return n; }
    let cof=[[m[5]*m[10]-m[9]*m[6],m[8]*m[6]-m[4]*m[10],m[4]*m[9]-m[8]*m[5]],
             [m[9]*m[2]-m[1]*m[10],m[0]*m[10]-m[8]*m[2],m[8]*m[1]-m[0]*m[9]],
             [m[1]*m[6]-m[5]*m[2],m[4]*m[2]-m[0]*m[6],m[0]*m[5]-m[4]*m[1]]];
    normalize([ (cof[0][0]*n[0]+cof[0][1]*n[1]+cof[0][2]*n[2])/det,
                (cof[1][0]*n[0]+cof[1][1]*n[1]+cof[1][2]*n[2])/det,
                (cof[2][0]*n[0]+cof[2][1]*n[1]+cof[2][2]*n[2])/det ]) }
pub fn transform_geometry(geometry:&mut GeometrySet, transform:&[f32;16]) {
    if let Some(mesh)=&mut geometry.mesh {
        for p in &mut mesh.positions { *p=transform_point(transform,*p); }
        if determinant3(transform)<0.0 { for f in &mut mesh.faces { f.reverse(); } } }
    if let Some(curves)=&mut geometry.curves {
        for p in &mut curves.positions { *p=transform_point(transform,*p); } }
    if let Some(pc)=&mut geometry.pointcloud {
        for p in &mut pc.positions { *p=transform_point(transform,*p); } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn translates() { let mut m=identity(); m[12]=3.0;
        assert_eq!(transform_point(&m,[1.,2.,3.]),[4.,2.,3.]); }
}
