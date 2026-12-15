//! Implementation: extract elements into separate geometries.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/extract_elements.cc";
pub const ORIGINAL_LINES: u32 = 558;
pub const STATUS: &str = "written-partial: attribute/domain copying reduced to positions/topology";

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
pub struct Instance { pub position:Vec3, pub reference:usize, pub scale:Vec3 }
fn selected(selection:&[bool],i:usize)->bool{ selection.get(i).copied().unwrap_or(true) }
pub fn extract_mesh_vertices(mesh:&Mesh,selection:&[bool])->Vec<Mesh>{
    mesh.positions.iter().enumerate().filter(|(i,_)| selected(selection,*i))
        .map(|(_,p)| Mesh{positions:vec![*p],..Default::default()}).collect() }
pub fn extract_mesh_edges(mesh:&Mesh,selection:&[bool])->Vec<Mesh>{
    mesh.edges.iter().enumerate().filter(|(i,_)| selected(selection,*i))
        .map(|(_,e)| Mesh{positions:vec![mesh.positions[e[0]],mesh.positions[e[1]]],
            edges:vec![[0,1]],..Default::default()}).collect() }
pub fn extract_mesh_faces(mesh:&Mesh,selection:&[bool])->Vec<Mesh>{
    mesh.faces.iter().enumerate().filter(|(i,_)| selected(selection,*i)).map(|(_,f)| {
        Mesh{positions:f.iter().map(|v| mesh.positions[*v]).collect(),
            edges:(0..f.len()).map(|k| [k,(k+1)%f.len()]).collect(),
            faces:vec![(0..f.len()).collect()]} }).collect() }
pub fn extract_pointcloud_points(pc:&PointCloud,selection:&[bool])->Vec<PointCloud>{
    pc.positions.iter().enumerate().filter(|(i,_)| selected(selection,*i))
        .map(|(_,p)| PointCloud{positions:vec![*p]}).collect() }
pub fn extract_curves_points(curves:&Curves,selection:&[bool])->Vec<Curves>{
    curves.positions.iter().enumerate().filter(|(i,_)| selected(selection,*i))
        .map(|(_,p)| Curves::new(vec![vec![*p]])).collect() }
pub fn extract_curves(curves:&Curves,selection:&[bool])->Vec<Curves>{
    (0..curves.curves_num()).filter(|i| selected(selection,*i)).map(|i| {
        let mut c=Curves::new(vec![curves.curve(i).to_vec()]);
        c.cyclic[0]=curves.cyclic[i];
        c.radius=curves.radius[curves.range(i)].to_vec(); c }).collect() }
pub fn extract_instances(instances:&[Instance],selection:&[bool])->Vec<Vec<Instance>>{
    instances.iter().enumerate().filter(|(i,_)| selected(selection,*i))
        .map(|(_,inst)| vec![inst.clone()]).collect() }
pub fn extract_greasepencil_layers(layers:&[Curves],selection:&[bool])->Vec<Vec<Curves>>{
    layers.iter().enumerate().filter(|(i,_)| selected(selection,*i))
        .map(|(_,l)| vec![l.clone()]).collect() }
pub fn extract_greasepencil_layer_points(layers:&[Curves])->Vec<Vec<Curves>>{
    layers.iter().map(|l| extract_curves_points(l,&[])).collect() }
pub fn extract_greasepencil_layer_curves(layers:&[Curves])->Vec<Vec<Curves>>{
    layers.iter().map(|l| extract_curves(l,&[])).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn extract_counts() {
        let m=Mesh{positions:vec![[0.;3],[1.,0.,0.],[1.,1.,0.]],
            edges:vec![[0,1],[1,2]],faces:vec![vec![0,1,2]]};
        assert_eq!(extract_mesh_edges(&m,&[true,false]).len(),1);
        assert_eq!(extract_mesh_vertices(&m,&[]).len(),3); }
}
