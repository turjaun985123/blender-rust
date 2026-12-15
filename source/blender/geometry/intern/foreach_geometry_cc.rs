//! Implementation: visit real geometry, recursing into instances.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/foreach_geometry.cc";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written";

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
#[derive(Clone,Debug,PartialEq)]
pub struct InstanceRef { pub reference:Box<GeometrySet>, pub transform:[f32;16] }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GeometrySet { pub mesh:Option<Mesh>, pub curves:Option<Curves>,
    pub pointcloud:Option<PointCloud>, pub instances:Vec<InstanceRef> }
impl GeometrySet {
    pub fn has_real_geometry(&self)->bool{
        self.mesh.is_some()||self.curves.is_some()||self.pointcloud.is_some() }
    pub fn is_empty(&self)->bool{ !self.has_real_geometry()&&self.instances.is_empty() }
}
/// Depth-first: callback on sets with real geometry, then recurse into
/// instance references in order (shared references visited per occurrence).
pub fn foreach_real_geometry<F:FnMut(&mut GeometrySet)>(geometry:&mut GeometrySet,f:&mut F){
    if geometry.has_real_geometry() { f(geometry); }
    for inst in &mut geometry.instances { foreach_real_geometry(&mut inst.reference,f); }
}
pub fn foreach_real_geometry_const<F:FnMut(&GeometrySet)>(geometry:&GeometrySet,f:&mut F){
    if geometry.has_real_geometry() { f(geometry); }
    for inst in &geometry.instances { foreach_real_geometry_const(&inst.reference,f); }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn order_and_count() {
        let leaf=GeometrySet{mesh:Some(Mesh::default()),..Default::default()};
        let mid=GeometrySet{curves:Some(Curves::default()),
            instances:vec![InstanceRef{reference:Box::new(leaf.clone()),transform:[0.;16]}],
            ..Default::default()};
        let mut root=GeometrySet{pointcloud:Some(PointCloud::default()),
            instances:vec![InstanceRef{reference:Box::new(mid),transform:[0.;16]},
                           InstanceRef{reference:Box::new(leaf),transform:[0.;16]}],
            ..Default::default()};
        let mut kinds=Vec::new();
        foreach_real_geometry(&mut root,&mut |g| {
            kinds.push(if g.pointcloud.is_some() {"pc"}
                else if g.curves.is_some() {"curves"} else {"mesh"}); });
        assert_eq!(kinds,vec!["pc","curves","mesh","mesh"]); }
}
