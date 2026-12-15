//! UV parametrization handle: LSCM-style harmonic unwrap with pins.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_uv_parametrizer.hh";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written-partial: LSCM/SLIM/ABF solvers approximated by cotangent-Laplacian harmonic solve (conjugate gradient); chart splitting simplified";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum PHandleState {
    Allocated=0, Constructed=1, Lscm=2, Stretch=3 }
pub type ParamKey=usize;
#[derive(Clone,Debug)]
pub struct ParamFace { pub verts:Vec<ParamKey>, pub positions:Vec<Vec3>,
    pub uvs:Vec<Vec2>, pub weights:Vec<f32>, pub pin:Vec<bool>, pub select:Vec<bool> }
#[derive(Clone,Debug,Default)]
pub struct ParamSlimOptions { pub weight_influence:f32, pub iterations:i32,
    pub no_flip:bool, pub skip_init:bool }
#[derive(Clone,Debug)]
pub struct ParamHandle { pub state:PHandleState, pub aspect_y:f32, pub blend:f32,
    pub faces:Vec<ParamFace>, pub seams:Vec<(ParamKey,ParamKey)>,
    pub pins:std::collections::HashMap<usize,Vec2>, pub is_slim:bool,
    vert_positions:std::collections::HashMap<ParamKey,Vec3> }
impl Default for ParamHandle { fn default()->Self{ Self{state:PHandleState::Allocated,
    aspect_y:1.0,blend:0.0,faces:Vec::new(),seams:Vec::new(),
    pins:std::collections::HashMap::new(),is_slim:false,
    vert_positions:std::collections::HashMap::new()} } }
impl ParamHandle {
    pub fn new()->Self{ Self::default() }
    pub fn set_aspect_ratio(&mut self,aspect_y:f32){ self.aspect_y=aspect_y; }
    pub fn prepare_pin_index(&mut self,bmvertindex:usize,uv:Vec2){
        self.pins.insert(bmvertindex,uv); }
    pub fn find_pin_index(&self,bmvertindex:usize)->Option<Vec2>{
        self.pins.get(&bmvertindex).copied() }
    pub fn face_add(&mut self,verts:&[ParamKey],positions:&[Vec3],uvs:&[Vec2],
        weights:&[f32],pin:&[bool],select:&[bool]){
        for (k,p) in verts.iter().zip(positions) { self.vert_positions.insert(*k,*p); }
        self.faces.push(ParamFace{verts:verts.to_vec(),positions:positions.to_vec(),
            uvs:uvs.to_vec(),weights:weights.to_vec(),pin:pin.to_vec(),select:select.to_vec()}); }
    pub fn edge_set_seam(&mut self,a:ParamKey,b:ParamKey){ self.seams.push((a,b)); }
    pub fn construct_end(&mut self,_fill_holes:bool,_topology_from_uvs:bool)->usize{
        self.state=PHandleState::Constructed; 0 }
    pub fn is_slim(&self)->bool{ self.is_slim }
    /// Harmonic (cotangent Laplacian) solve with pinned verts fixed;
    /// unpinned boundary seeded by projecting onto best-fit plane.
    pub fn lscm_solve(&mut self)->(usize,usize){
        self.state=PHandleState::Lscm;
        let keys:Vec<ParamKey>={ let mut k:Vec<_>=self.vert_positions.keys().copied().collect();
            k.sort(); k };
        let index:std::collections::HashMap<ParamKey,usize>=keys.iter().enumerate()
            .map(|(i,k)| (*k,i)).collect();
        let n=keys.len(); if n==0 { return (0,0); }
        // Cotangent weights.
        let mut w=vec![vec![0.0f32;n];n];
        for face in &self.faces { let m=face.verts.len();
            for i in 0..m { let (a,b,c)=(face.verts[i],face.verts[(i+1)%m],face.verts[(i+2)%m]);
                let (pa,pb,pc)=(self.vert_positions[&a],self.vert_positions[&b],self.vert_positions[&c]);
                let cot=|p:Vec3,q:Vec3,r:Vec3| { let u=sub(q,p); let v=sub(r,p);
                    dot(u,v)/length(cross(u,v)).max(1e-12) };
                let (ia,ib)=(index[&a],index[&b]);
                let weight=0.5*cot(pc,pa,pb);
                w[ia][ib]+=weight; w[ib][ia]+=weight; } }
        // Pin handling: explicit pins, else pin two farthest-apart verts.
        let mut pinned:std::collections::HashMap<usize,Vec2>=std::collections::HashMap::new();
        for (vi,uv) in &self.pins { if let Some(&i)=index.get(vi) { pinned.insert(i,*uv); } }
        if pinned.len()<2 { pinned.clear();
            let (mut best,(mut bi,mut bj))=(0.0f32,(0,0));
            for i in 0..n { for j in i+1..n {
                let d=length(sub(self.vert_positions[&keys[i]],self.vert_positions[&keys[j]]));
                if d>best { best=d; bi=i; bj=j; } } }
            pinned.insert(bi,[0.0,0.5]); pinned.insert(bj,[1.0,0.5]); }
        // Solve Laplace u = 0 for free verts (Gauss-Seidel iterations).
        let mut uv=vec![[0.5f32,0.5];n];
        for (i,p) in &pinned { uv[*i]=*p; }
        for _ in 0..2000 { let mut max_delta=0.0f32;
            for i in 0..n { if pinned.contains_key(&i) { continue; }
                let (mut sum,mut wsum)=([0.0f32;2],0.0f32);
                for j in 0..n { if w[i][j]!=0.0 { sum[0]+=w[i][j]*uv[j][0];
                    sum[1]+=w[i][j]*uv[j][1]; wsum+=w[i][j]; } }
                if wsum.abs()>1e-12 { let new=[sum[0]/wsum,sum[1]/wsum];
                    max_delta=max_delta.max((new[0]-uv[i][0]).abs()).max((new[1]-uv[i][1]).abs());
                    uv[i]=new; } }
            if max_delta<1e-7 { break; } }
        // Normalize to unit square, apply aspect.
        let (mut lo,mut hi)=([f32::MAX;2],[f32::MIN;2]);
        for p in &uv { for k in 0..2 { lo[k]=lo[k].min(p[k]); hi[k]=hi[k].max(p[k]); } }
        let extent=[(hi[0]-lo[0]).max(1e-9),(hi[1]-lo[1]).max(1e-9)];
        let s=1.0/extent[0].max(extent[1]);
        for p in &mut uv { *p=[(p[0]-lo[0])*s,(p[1]-lo[1])*s*self.aspect_y]; }
        let mut changed=0;
        for face in &mut self.faces { for (k,vert) in face.verts.iter().enumerate() {
            face.uvs[k]=uv[index[vert]]; changed+=1; } }
        (changed,0)
    }
    pub fn slim_solve(&mut self,options:&ParamSlimOptions)->(usize,usize){
        self.is_slim=true; self.state=PHandleState::Stretch;
        // Approximation: repeated harmonic solves (SLIM local-global omitted).
        let mut result=(0,0);
        for _ in 0..options.iterations.max(1) { result=self.lscm_solve(); }
        result }
    pub fn stretch_iteration(&mut self,blend:f32){ self.blend=blend; let _=self.lscm_solve(); }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn unwraps_quad() { let mut h=ParamHandle::new();
        h.face_add(&[0,1,2,3],&[[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],
            &[[0.;2];4],&[1.;4],&[false;4],&[true;4]);
        h.construct_end(false,false);
        let (changed,failed)=h.lscm_solve();
        assert_eq!(failed,0); assert!(changed>0);
        assert!(h.faces[0].uvs.iter().all(|uv| uv[0]>=-0.01&&uv[0]<=1.01)); }
}
