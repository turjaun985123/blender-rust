//! Triangulate mesh faces (ear clipping + quad diagonal modes).
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_triangulate.hh";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: beauty pass approximated by diagonal-length/angle heuristic";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum TriangulateNGonMode { Beauty=0, EarClip=1 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum TriangulateQuadMode {
    Beauty=0, Fixed=1, Alternate=2, ShortEdge=3, LongEdge=4 }
fn face_normal(positions:&[Vec3], f:&[usize]) -> Vec3 { let mut n=[0.0;3];
    for i in 0..f.len() { let a=positions[f[i]]; let b=positions[f[(i+1)%f.len()]];
        n[0]+=(a[1]-b[1])*(a[2]+b[2]); n[1]+=(a[2]-b[2])*(a[0]+b[0]); n[2]+=(a[0]-b[0])*(a[1]+b[1]); }
    normalize(n) }
fn project(positions:&[Vec3], f:&[usize]) -> Vec<Vec2> {
    let n=face_normal(positions,f);
    let axis=if n[0].abs()<0.9 {[1.,0.,0.]} else {[0.,1.,0.]};
    let u=normalize(cross(axis,n)); let v=cross(n,u);
    f.iter().map(|&i| [dot(positions[i],u),dot(positions[i],v)]).collect() }
fn tri_area2(a:Vec2,b:Vec2,c:Vec2)->f32{ (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]) }
fn in_tri(p:Vec2,a:Vec2,b:Vec2,c:Vec2)->bool{
    let (d1,d2,d3)=(tri_area2(a,b,p),tri_area2(b,c,p),tri_area2(c,a,p));
    (d1>=0.0&&d2>=0.0&&d3>=0.0)||(d1<=0.0&&d2<=0.0&&d3<=0.0) }
pub fn triangulate_face(positions:&[Vec3], face:&[usize], ngon_mode:TriangulateNGonMode,
    quad_mode:TriangulateQuadMode) -> Vec<[usize;3]> {
    if face.len()<3 { return Vec::new(); }
    if face.len()==3 { return vec![[face[0],face[1],face[2]]]; }
    if face.len()==4 {
        let d02=length(sub(positions[face[2]],positions[face[0]]));
        let d13=length(sub(positions[face[3]],positions[face[1]]));
        let use02=match quad_mode { TriangulateQuadMode::Fixed=>true, TriangulateQuadMode::Alternate=>false,
            TriangulateQuadMode::ShortEdge=>d02<=d13, TriangulateQuadMode::LongEdge=>d02>=d13,
            TriangulateQuadMode::Beauty=>d02<=d13 };
        return if use02 { vec![[face[0],face[1],face[2]],[face[0],face[2],face[3]]] }
               else { vec![[face[1],face[2],face[3]],[face[1],face[3],face[0]]] }; }
    // Ear clipping in projected 2D.
    let pts=project(positions,face);
    let signed_area: f32=(0..face.len()).map(|i| { let a=pts[i]; let b=pts[(i+1)%face.len()];
        a[0]*b[1]-b[0]*a[1] }).sum();
    let mut idx:Vec<usize>=(0..face.len()).collect();
    if signed_area<0.0 { idx.reverse(); }
    let mut tris=Vec::new(); let mut guard=0;
    while idx.len()>3 && guard<10000 { guard+=1; let mut clipped=false;
        // Beauty: try ears with largest minimum angle first.
        let mut order:Vec<usize>=(0..idx.len()).collect();
        if ngon_mode==TriangulateNGonMode::Beauty {
            order.sort_by(|&a,&b| { let area=|k:usize| { let n=idx.len();
                    tri_area2(pts[idx[(k+n-1)%n]],pts[idx[k]],pts[idx[(k+1)%n]]).abs() };
                area(b).partial_cmp(&area(a)).unwrap_or(std::cmp::Ordering::Equal) }); }
        for k in order { let n=idx.len();
            let (a,b,c)=(idx[(k+n-1)%n],idx[k],idx[(k+1)%n]);
            if tri_area2(pts[a],pts[b],pts[c])<=1e-12 { continue; }
            if idx.iter().any(|&i| i!=a&&i!=b&&i!=c&&in_tri(pts[i],pts[a],pts[b],pts[c])) { continue; }
            tris.push([face[a],face[b],face[c]]); idx.remove(k); clipped=true; break; }
        if !clipped { break; } }
    if idx.len()==3 { tris.push([face[idx[0]],face[idx[1]],face[idx[2]]]); }
    tris
}
pub fn mesh_triangulate(mesh:&Mesh, ngon_mode:TriangulateNGonMode, quad_mode:TriangulateQuadMode,
    selection:&[bool]) -> Mesh {
    let mut faces=Vec::new();
    for (i,f) in mesh.faces.iter().enumerate() {
        if selection.get(i).copied().unwrap_or(true) && f.len()>3 {
            faces.extend(triangulate_face(&mesh.positions,f,ngon_mode,quad_mode).into_iter().map(|t| t.to_vec()));
        } else { faces.push(f.clone()); } }
    Mesh{positions:mesh.positions.clone(),edges:mesh.edges.clone(),faces}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn pentagon() { let pos:Vec<Vec3>=(0..5).map(|i| { let a=i as f32/5.0*std::f32::consts::TAU;
            [a.cos(),a.sin(),0.] }).collect();
        let tris=triangulate_face(&pos,&[0,1,2,3,4],TriangulateNGonMode::EarClip,TriangulateQuadMode::Beauty);
        assert_eq!(tris.len(),3); }
}
