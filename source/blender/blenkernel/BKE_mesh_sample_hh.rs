//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_sample.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: field/multi-function machinery and BVH nearest search; barycentric sampling math modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_sample.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 184;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
/// Minimal mesh topology model shared by this header's operations.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh { pub positions:Vec<[f32;3]>, pub edges:Vec<[u32;2]>,
    pub corner_verts:Vec<u32>, pub face_offsets:Vec<u32> }
impl Mesh {
    pub fn verts_num(&self)->usize{ self.positions.len() }
    pub fn edges_num(&self)->usize{ self.edges.len() }
    pub fn corners_num(&self)->usize{ self.corner_verts.len() }
    pub fn faces_num(&self)->usize{ self.face_offsets.len().saturating_sub(1) }
    pub fn face_corners(&self,face:usize)->std::ops::Range<usize>{
        self.face_offsets[face] as usize..self.face_offsets[face+1] as usize }
    pub fn face_verts(&self,face:usize)->Vec<u32>{
        self.face_corners(face).map(|c|self.corner_verts[c]).collect() }
}

/// Barycentric coordinates of `p` projected on triangle (a,b,c).
pub fn barycentric(p:[f32;3],a:[f32;3],b:[f32;3],c:[f32;3])->[f32;3]{
    let v0=sub(b,a); let v1=sub(c,a); let v2=sub(p,a);
    let (d00,d01,d11)=(dot(v0,v0),dot(v0,v1),dot(v1,v1));
    let (d20,d21)=(dot(v2,v0),dot(v2,v1));
    let denom=d00*d11-d01*d01;
    if denom.abs()<f32::EPSILON{ return [1.0,0.0,0.0]; }
    let v=(d11*d20-d01*d21)/denom; let w=(d00*d21-d01*d20)/denom;
    [1.0-v-w,v,w] }
pub fn closest_point_on_triangle(p:[f32;3],a:[f32;3],b:[f32;3],c:[f32;3])->[f32;3]{
    let w=barycentric(p,a,b,c);
    let w=[w[0].clamp(0.0,1.0),w[1].clamp(0.0,1.0),w[2].clamp(0.0,1.0)];
    let sum=w[0]+w[1]+w[2]; let w=if sum>0.0{ std::array::from_fn(|i|w[i]/sum) } else { [1.0,0.0,0.0] };
    std::array::from_fn(|i|a[i]*w[0]+b[i]*w[1]+c[i]*w[2]) }
/// `NearestCornerFromPositionFn` model: nearest corner triangle and
/// its barycentric weights for a query position.
#[derive(Clone,Debug,Default)]
pub struct NearestCornerFromPosition { pub mesh:Mesh }
impl NearestCornerFromPosition {
    pub fn call(&self,position:[f32;3])->Option<(usize,[f32;3])>{
        let mut best:Option<(f32,usize,[f32;3])>=None;
        for f in 0..self.mesh.faces_num(){ let v=self.mesh.face_verts(f);
            for i in 1..v.len().saturating_sub(1){
                let (a,b,c)=(self.mesh.positions[v[0] as usize],
                    self.mesh.positions[v[i] as usize],self.mesh.positions[v[i+1] as usize]);
                let closest=closest_point_on_triangle(position,a,b,c);
                let d=dot(sub(position,closest),sub(position,closest));
                if best.is_none_or(|(bd,_,_)|d<bd){
                    best=Some((d,self.mesh.face_offsets[f] as usize,
                        barycentric(closest,a,b,c))); } } }
        best.map(|(_,corner,w)|(corner,w)) }
}
/// `BaryWeightSampleFn` model: sample a per-vertex scalar field with
/// barycentric weights from the nearest surface point.
#[derive(Clone,Debug,Default)]
pub struct BaryWeightSample { pub mesh:Mesh, pub values:Vec<f32> }
impl BaryWeightSample {
    pub fn call(&self,position:[f32;3])->Option<f32>{
        let finder=NearestCornerFromPosition{ mesh:self.mesh.clone() };
        let (corner,w)=finder.call(position)?;
        let face=(0..self.mesh.faces_num())
            .find(|&f|self.mesh.face_corners(f).contains(&corner))?;
        let v=self.mesh.face_verts(face);
        if v.len()<3{ return None; }
        Some(w[0]*self.values.get(v[0] as usize).copied().unwrap_or(0.0)
            +w[1]*self.values.get(v[1] as usize).copied().unwrap_or(0.0)
            +w[2]*self.values.get(v[2] as usize).copied().unwrap_or(0.0)) }
}
pub fn sub(a:[f32;3],b:[f32;3])->[f32;3]{ std::array::from_fn(|i|a[i]-b[i]) }
pub fn dot(a:[f32;3],b:[f32;3])->f32{ a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn barycentric_sample(){ let m=Mesh{ positions:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],
        corner_verts:vec![0,1,2], face_offsets:vec![0,3], ..Default::default() };
        let s=BaryWeightSample{ mesh:m, values:vec![0.0,1.0,0.0] };
        let v=s.call([0.25,0.25,1.0]).unwrap(); assert!((v-0.25).abs()<1e-5); } }
