//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: attribute storage, custom-normal spaces and field contexts; normals, selection/hide flushing and validation modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 566;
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
    pub fn clear_geometry(&mut self){ *self=Self::default(); }
}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct CornerNormalSpace { pub vec_lnor:[f32;3], pub vec_ref:[f32;3],
    pub vec_ortho:[f32;3], pub ref_alpha:f32, pub ref_beta:f32 }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct CornerNormalSpaceArray { pub spaces:Vec<CornerNormalSpace>,
    pub corner_space_indices:Vec<i32>, pub corners_by_space:Vec<Vec<i32>> }
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum NormalJoinOutput { None, CornerFan, Free }
pub fn face_normal_calc(positions:&[[f32;3]],face_verts:&[u32])->[f32;3]{
    if face_verts.len()<3{ return [0.0,0.0,1.0]; }
    // Newell's method.
    let mut n=[0.0;3];
    for i in 0..face_verts.len(){ let a=positions[face_verts[i] as usize];
        let b=positions[face_verts[(i+1)%face_verts.len()] as usize];
        n[0]+=(a[1]-b[1])*(a[2]+b[2]); n[1]+=(a[2]-b[2])*(a[0]+b[0]);
        n[2]+=(a[0]-b[0])*(a[1]+b[1]); }
    normalize(n) }
pub fn face_center_calc(positions:&[[f32;3]],face_verts:&[u32])->[f32;3]{
    if face_verts.is_empty(){ return [0.0;3]; }
    let mut c=[0.0;3]; for &v in face_verts{ for i in 0..3{ c[i]+=positions[v as usize][i]; } }
    std::array::from_fn(|i|c[i]/face_verts.len() as f32) }
pub fn face_area_calc(positions:&[[f32;3]],face_verts:&[u32])->f32{
    let mut area=0.0;
    for i in 1..face_verts.len().saturating_sub(1){
        let a=positions[face_verts[0] as usize]; let b=positions[face_verts[i] as usize];
        let c=positions[face_verts[i+1] as usize];
        let u=sub(b,a); let v=sub(c,a); let cr=cross(u,v);
        area+=0.5*dot(cr,cr).sqrt(); }
    area }
impl Mesh {
    pub fn vert_normals(&self)->Vec<[f32;3]>{ let mut n=vec![[0.0;3];self.positions.len()];
        for f in 0..self.faces_num(){ let v=self.face_verts(f);
            let fn_=face_normal_calc(&self.positions,&v);
            for vert in v{ for i in 0..3{ n[vert as usize][i]+=fn_[i]; } } }
        n.iter().map(|v|normalize(*v)).collect() }
    pub fn face_normals(&self)->Vec<[f32;3]>{ (0..self.faces_num())
        .map(|f|face_normal_calc(&self.positions,&self.face_verts(f))).collect() }
    /// Corner triangle fan indices (`corner_tris_calc_face_indices`).
    pub fn corner_tris(&self)->Vec<[u32;3]>{ let mut out=Vec::new();
        for f in 0..self.faces_num(){ let r=self.face_corners(f);
            for i in 1..r.len().saturating_sub(1){
                out.push([r.start as u32,(r.start+i) as u32,(r.start+i+1) as u32]); } }
        out }
    pub fn translate(&mut self,delta:[f32;3]){ for p in &mut self.positions{
        for i in 0..3{ p[i]+=delta[i]; } } }
    pub fn transform(&mut self,matrix:&[[f32;4];4]){ for p in &mut self.positions{
        let co=*p; for i in 0..3{ p[i]=matrix[i][0]*co[0]+matrix[i][1]*co[1]
            +matrix[i][2]*co[2]+matrix[i][3]; } } }
    pub fn flip_faces(&mut self){ for f in 0..self.faces_num(){ let r=self.face_corners(f);
        self.corner_verts[r].reverse(); } }
    /// Derive edges from faces (`mesh_calc_edges`).
    pub fn calc_edges(&mut self){ let mut edges=Vec::new();
        for f in 0..self.faces_num(){ let v=self.face_verts(f);
            for i in 0..v.len(){ let e=[v[i],v[(i+1)%v.len()]];
                let key=[e[0].min(e[1]),e[0].max(e[1])];
                if !edges.contains(&key){ edges.push(key); } } }
        self.edges=edges; }
    pub fn validate(&self)->bool{
        self.face_offsets.first()==Some(&0)
        && self.face_offsets.windows(2).all(|w|w[0]<=w[1])
        && self.face_offsets.last().copied().unwrap_or(0) as usize==self.corner_verts.len()
        && self.corner_verts.iter().all(|v|(*v as usize)<self.positions.len())
        && self.edges.iter().all(|e|e.iter().all(|v|(*v as usize)<self.positions.len())) }
    pub fn validate_material_indices(&self,indices:&[i32],materials_num:i32)->bool{
        indices.len()==self.faces_num() && indices.iter().all(|i|*i>=0&&*i<materials_num.max(1)) }
    pub fn find_faces_duplicate_verts(&self)->Vec<usize>{ (0..self.faces_num()).filter(|&f|{
        let v=self.face_verts(f); let mut s=v.clone(); s.sort_unstable(); s.dedup();
        s.len()!=v.len() }).collect() }
}
/// Selection/hide flushing between domains.
pub fn select_vert_flush(mesh:&Mesh,face_select:&[bool])->Vec<bool>{
    let mut out=vec![false;mesh.positions.len()];
    for f in 0..mesh.faces_num(){ if face_select.get(f).copied().unwrap_or(false){
        for v in mesh.face_verts(f){ out[v as usize]=true; } } }
    out }
pub fn select_face_flush(mesh:&Mesh,vert_select:&[bool])->Vec<bool>{
    (0..mesh.faces_num()).map(|f|mesh.face_verts(f).iter()
        .all(|v|vert_select.get(*v as usize).copied().unwrap_or(false))).collect() }
pub fn select_all(select:&mut [bool]){ select.fill(true); }
pub fn deselect_all(select:&mut [bool]){ select.fill(false); }
pub fn select_invert(select:&mut [bool]){ for s in select{ *s=!*s; } }
pub fn is_uv_map(name:&str)->bool{ !name.is_empty() }
pub fn normalize(v:[f32;3])->[f32;3]{ let l=dot(v,v).sqrt();
    if l<=f32::EPSILON{ [0.0,0.0,1.0] } else { std::array::from_fn(|i|v[i]/l) } }
pub fn sub(a:[f32;3],b:[f32;3])->[f32;3]{ std::array::from_fn(|i|a[i]-b[i]) }
pub fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]] }
pub fn dot(a:[f32;3],b:[f32;3])->f32{ a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn normals_and_edges(){ let mut m=Mesh{ positions:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],
        corner_verts:vec![0,1,2], face_offsets:vec![0,3], ..Default::default() };
        assert_eq!(m.face_normals(),vec![[0.0,0.0,1.0]]); assert!(m.validate());
        m.calc_edges(); assert_eq!(m.edges_num(),3); m.flip_faces();
        assert_eq!(m.face_normals(),vec![[0.0,0.0,-1.0]]); } }
