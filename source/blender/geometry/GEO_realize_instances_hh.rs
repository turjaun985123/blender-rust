//! Realize instances into real geometry, recursively.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_realize_instances.hh";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written-partial: instance attribute propagation reduced to ids/counts; negative-determinant winding handled";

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
#[derive(Clone,Debug,PartialEq)]
pub struct InstanceRef { pub reference:Box<GeometrySet>, pub transform:[f32;16], pub id:i32 }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GeometrySet { pub mesh:Option<Mesh>, pub curves:Option<Curves>,
    pub pointcloud:Option<PointCloud>, pub instances:Vec<InstanceRef> }
#[derive(Clone,Copy,Debug)]
pub struct RealizeInstancesOptions { pub keep_original_ids:bool,
    pub realize_instance_attributes:bool, pub realize_to_point_domain:bool, pub preserve_normals:bool }
impl Default for RealizeInstancesOptions { fn default()->Self{ Self{keep_original_ids:false,
    realize_instance_attributes:true,realize_to_point_domain:true,preserve_normals:false} } }
pub const MAX_DEPTH:i32=-1;
#[derive(Clone,Debug,Default)]
pub struct RealizeInstancesResult { pub geometry:GeometrySet, pub errors:Vec<String>, pub realized_ids:Vec<i32> }
pub fn transform_point(m:&[f32;16],p:Vec3)->Vec3{
    [m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12],m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13],
     m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]] }
pub fn determinant3(m:&[f32;16])->f32{
    m[0]*(m[5]*m[10]-m[9]*m[6])-m[4]*(m[1]*m[10]-m[9]*m[2])+m[8]*(m[1]*m[6]-m[5]*m[2]) }
pub fn multiply(a:&[f32;16],b:&[f32;16])->[f32;16]{ let mut out=[0.0;16];
    for c in 0..4 { for r in 0..4 { out[c*4+r]=(0..4).map(|k| a[k*4+r]*b[c*4+k]).sum(); } } out }
fn realize_into(src:&GeometrySet, transform:&[f32;16], depth:i32,
    options:&RealizeInstancesOptions, out:&mut GeometrySet, ids:&mut Vec<i32>, next_id:&mut i32) {
    if let Some(m)=&src.mesh { let dst=out.mesh.get_or_insert_with(Mesh::default);
        let base=dst.positions.len();
        dst.positions.extend(m.positions.iter().map(|p| transform_point(transform,*p)));
        dst.edges.extend(m.edges.iter().map(|e| [e[0]+base,e[1]+base]));
        let flip=options.preserve_normals && determinant3(transform)<0.0;
        for f in &m.faces { let mut nf:Vec<usize>=f.iter().map(|v| v+base).collect();
            if flip { nf.reverse(); } dst.faces.push(nf); }
        for _ in &m.positions { ids.push(if options.keep_original_ids {0} else { let id=*next_id; *next_id+=1; id }); } }
    if let Some(c)=&src.curves { let dst=out.curves.get_or_insert_with(|| { let mut c=Curves::default(); c.offsets.push(0); c });
        for ci in 0..c.curves_num() {
            dst.positions.extend(c.curve(ci).iter().map(|p| transform_point(transform,*p)));
            dst.radius.extend_from_slice(&c.radius[c.range(ci)]);
            dst.offsets.push(dst.positions.len()); dst.cyclic.push(c.cyclic[ci]); } }
    if let Some(pc)=&src.pointcloud { let dst=out.pointcloud.get_or_insert_with(PointCloud::default);
        dst.positions.extend(pc.positions.iter().map(|p| transform_point(transform,*p))); }
    if depth==0 { out.instances.extend(src.instances.iter().cloned()); return; }
    for inst in &src.instances {
        let combined=multiply(transform,&inst.transform);
        realize_into(&inst.reference,&combined,if depth<0 {-1} else {depth-1},options,out,ids,next_id); }
}
pub fn realize_instances(geometry:&GeometrySet, options:&RealizeInstancesOptions) -> RealizeInstancesResult {
    realize_instances_varied(geometry,options,&[])
}
/// `depths[i]` per top-level instance; MAX_DEPTH (-1) = fully realize.
pub fn realize_instances_varied(geometry:&GeometrySet, options:&RealizeInstancesOptions,
    depths:&[i32]) -> RealizeInstancesResult {
    let mut out=GeometrySet::default(); let mut ids=Vec::new(); let mut next_id=0;
    let mut identity=[0.0;16]; identity[0]=1.;identity[5]=1.;identity[10]=1.;identity[15]=1.;
    let base=GeometrySet{mesh:geometry.mesh.clone(),curves:geometry.curves.clone(),
        pointcloud:geometry.pointcloud.clone(),instances:Vec::new()};
    realize_into(&base,&identity,0,options,&mut out,&mut ids,&mut next_id);
    for (i,inst) in geometry.instances.iter().enumerate() {
        let depth=depths.get(i).copied().unwrap_or(MAX_DEPTH);
        if depth==0 { out.instances.push(inst.clone()); continue; }
        realize_into(&inst.reference,&inst.transform,if depth<0 {-1} else {depth-1},
            options,&mut out,&mut ids,&mut next_id); }
    RealizeInstancesResult{geometry:out,errors:Vec::new(),realized_ids:ids}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn realizes_two_copies() { let inner=GeometrySet{pointcloud:Some(PointCloud{positions:vec![[0.;3]]}),..Default::default()};
        let mut t=[0.0;16]; t[0]=1.;t[5]=1.;t[10]=1.;t[15]=1.; t[12]=5.0;
        let g=GeometrySet{instances:vec![InstanceRef{reference:Box::new(inner.clone()),transform:t,id:0},
            InstanceRef{reference:Box::new(inner),transform:t,id:1}],..Default::default()};
        let out=realize_instances(&g,&RealizeInstancesOptions::default());
        assert_eq!(out.geometry.pointcloud.unwrap().positions.len(),2); }
}
