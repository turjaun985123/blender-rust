//! Bevel mesh edges/vertices with a profile strip.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_bevel.hh";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written-partial: BMesh bevel replaced by edge-strip chamfer approximation; miters/custom profile simplified";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum BevelAffect { Vertices=0, Edges=1 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum BevelMiterType { Sharp=0, Patch=1, Arc=2 }
#[derive(Clone,Debug,Default)] pub struct BevelAttributeOutputs {
    pub vertex_face_id:Option<String>, pub edge_face_id:Option<String>,
    pub outer_edge_id:Option<String>, pub mid_edge_id:Option<String> }
#[derive(Clone,Debug)] pub struct BevelParameters {
    pub segments:i32, pub shape:f32, pub affect_type:BevelAffect,
    pub custom_profile_samples:Vec<Vec2>, pub offsets:[Vec<f32>;4],
    pub miter:Vec<bool>, pub spread:Vec<f32>, pub attribute_outputs:BevelAttributeOutputs }
impl Default for BevelParameters { fn default()->Self{ Self{segments:1,shape:0.5,affect_type:BevelAffect::Edges,
    custom_profile_samples:Vec::new(),offsets:[Vec::new(),Vec::new(),Vec::new(),Vec::new()],
    miter:Vec::new(),spread:Vec::new(),attribute_outputs:BevelAttributeOutputs::default()} } }
/// Profile points in unit square from (1,0) to (0,1); shape 0.5 = circular,
/// <0.5 concave, >0.5 convex (superellipse approximation).
pub fn profile_points(segments:usize, shape:f32, custom:&[Vec2]) -> Vec<Vec2> {
    if custom.len()==segments+1 && segments>0 { return custom.to_vec(); }
    let exp=0.5+shape.max(0.0); // shape .5 -> exponent 1 (quarter circle-ish via trig below)
    (0..=segments).map(|i| { let t=i as f32/segments.max(1) as f32;
        let a=t*std::f32::consts::FRAC_PI_2;
        [a.cos().powf(exp), a.sin().powf(exp)] }).collect()
}
/// Chamfer selected edges: each selected edge gets a profile strip offset
/// perpendicular in the average face-normal plane; original faces are kept
/// with edge verts pushed inward is approximated by adding strip geometry
/// and keeping source topology (named approximation of full BMesh bevel).
pub fn mesh_bevel(src:&Mesh, selection:&[bool], params:&BevelParameters, width:f32) -> Option<Mesh> {
    if width<=0.0 { return None; }
    let mut out=src.clone(); let profile=profile_points(params.segments.max(1) as usize, params.shape, &params.custom_profile_samples);
    // Vertex normals from faces.
    let mut normals=vec![[0.0f32;3];src.positions.len()];
    for f in &src.faces { if f.len()>=3 { let n=cross(sub(src.positions[f[1]],src.positions[f[0]]),sub(src.positions[f[2]],src.positions[f[0]]));
        for &v in f { normals[v]=add(normals[v],n); } } }
    for n in &mut normals { *n=normalize(*n); }
    for (ei,e) in src.edges.iter().enumerate() {
        if !selection.get(ei).copied().unwrap_or(false) { continue; }
        let dir=normalize(sub(src.positions[e[1]],src.positions[e[0]]));
        let side=normalize(cross(dir, add(normals[e[0]],normals[e[1]])));
        let up=normalize(cross(side,dir));
        let base=out.positions.len();
        for &end in e.iter() { for p in &profile {
            out.positions.push(add(src.positions[end], add(scale(side,(p[0]-0.5)*width), scale(up,p[1]*width*0.5)))); } }
        let cols=profile.len();
        for i in 0..cols-1 { out.faces.push(vec![base+i,base+cols+i,base+cols+i+1,base+i+1]); }
    }
    Some(out)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn profile_endpoints() { let p=profile_points(4,0.5,&[]); assert_eq!(p.len(),5);
        assert!((p[0][0]-1.0).abs()<1e-5); assert!((p[4][1]-1.0).abs()<1e-5); }
    #[test] fn bevel_adds_strip() { let m=Mesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],
        edges:vec![[0,1]],faces:vec![vec![0,1,2,3]]};
        let out=mesh_bevel(&m,&[true],&BevelParameters::default(),0.1).unwrap(); assert!(out.faces.len()>1); }
}
