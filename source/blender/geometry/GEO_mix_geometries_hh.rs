//! Mix (lerp) two geometry sets / socket values by factor.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mix_geometries.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written-partial: attribute/socket mixing reduced to positions and scalar values";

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

#[derive(Clone,Debug,Default,PartialEq)]
pub struct PointCloud { pub positions:Vec<Vec3> }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GeometrySet { pub mesh:Option<Mesh>, pub curves:Option<Curves>, pub pointcloud:Option<PointCloud> }
#[derive(Clone,Debug,PartialEq)]
pub enum SocketValue { Float(f32), Int(i32), Bool(bool), Vector(Vec3), Color([f32;4]) }
pub fn mix_socket_values(a:&mut SocketValue, b:&SocketValue, factor:f32) {
    let t=factor.clamp(0.0,1.0);
    match (a,b) { (SocketValue::Float(x),SocketValue::Float(y))=>*x+=(*y-*x)*t,
        (SocketValue::Int(x),SocketValue::Int(y))=>*x=(*x as f32+(*y-*x) as f32*t).round() as i32,
        (SocketValue::Bool(x),SocketValue::Bool(y))=>if t>=0.5 { *x=*y; },
        (SocketValue::Vector(x),SocketValue::Vector(y))=>*x=lerp(*x,*y,t),
        (SocketValue::Color(x),SocketValue::Color(y))=>for k in 0..4 { x[k]+=(y[k]-x[k])*t; },
        _=>{} }
}
fn mix_positions(a:&mut [Vec3], b:&[Vec3], t:f32) {
    for (x,y) in a.iter_mut().zip(b) { *x=lerp(*x,*y,t); } }
/// Mix in place: components present in both with equal counts are lerped;
/// a component only in `b` appears when factor > 0.5 (discrete switch).
pub fn mix_geometries(a:&mut GeometrySet, b:&GeometrySet, factor:f32) {
    let t=factor.clamp(0.0,1.0);
    match (&mut a.mesh,&b.mesh) { (Some(ma),Some(mb)) if ma.positions.len()==mb.positions.len()=>
            mix_positions(&mut ma.positions,&mb.positions,t),
        (None,Some(mb)) if t>0.5=>a.mesh=Some(mb.clone()), _=>{} }
    match (&mut a.curves,&b.curves) { (Some(ca),Some(cb)) if ca.positions.len()==cb.positions.len()=>
            mix_positions(&mut ca.positions,&cb.positions,t),
        (None,Some(cb)) if t>0.5=>a.curves=Some(cb.clone()), _=>{} }
    match (&mut a.pointcloud,&b.pointcloud) { (Some(pa),Some(pb)) if pa.positions.len()==pb.positions.len()=>
            mix_positions(&mut pa.positions,&pb.positions,t),
        (None,Some(pb)) if t>0.5=>a.pointcloud=Some(pb.clone()), _=>{} }
}
pub fn mix_bundles(a:&mut std::collections::BTreeMap<String,SocketValue>,
    b:&std::collections::BTreeMap<String,SocketValue>, factor:f32) {
    for (k,v) in b { match a.get_mut(k) { Some(av)=>mix_socket_values(av,v,factor),
        None=>if factor>0.5 { a.insert(k.clone(),v.clone()); } } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn mixes() { let mut a=GeometrySet{pointcloud:Some(PointCloud{positions:vec![[0.;3]]}),..Default::default()};
        let b=GeometrySet{pointcloud:Some(PointCloud{positions:vec![[2.,0.,0.]]}),..Default::default()};
        mix_geometries(&mut a,&b,0.5); assert!((a.pointcloud.unwrap().positions[0][0]-1.).abs()<1e-6); }
}
