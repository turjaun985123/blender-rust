//! Rasterize a mesh into density / SDF volume grids.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_mesh_to_volume.hh";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written-partial: OpenVDB grid replaced by dense grid; SDF via closest-triangle distance";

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

#[derive(Clone,Debug)]
pub struct DenseGrid { pub dims:[usize;3], pub origin:Vec3, pub voxel_size:f32, pub data:Vec<f32> }
impl DenseGrid { pub fn get(&self,x:usize,y:usize,z:usize)->f32{ self.data[x+self.dims[0]*(y+self.dims[1]*z)] } }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ResolutionMode { VoxelSize, VoxelAmount }
#[derive(Clone,Copy,Debug)] pub struct MeshToVolumeResolution { pub mode:ResolutionMode, pub value:f32 }
pub fn volume_compute_voxel_size(bounds_min:Vec3, bounds_max:Vec3, resolution:MeshToVolumeResolution,
    exterior_band_width:f32) -> f32 {
    match resolution.mode { ResolutionMode::VoxelSize=>resolution.value.max(1e-6),
        ResolutionMode::VoxelAmount=>{ let diag=length(sub(bounds_max,bounds_min));
            (diag+2.0*exterior_band_width)/resolution.value.max(1.0) } }
}
fn closest_on_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->Vec3{
    // Barycentric clamp approximation of closest point.
    let (ab,ac,ap)=(sub(b,a),sub(c,a),sub(p,a));
    let (d1,d2)=(dot(ab,ap),dot(ac,ap)); if d1<=0.0&&d2<=0.0 { return a; }
    let (bp)=(sub(p,b)); let (d3,d4)=(dot(ab,bp),dot(ac,bp));
    if d3>=0.0&&d4<=d3 { return b; }
    let vc=d1*d4-d3*d2;
    if vc<=0.0&&d1>=0.0&&d3<=0.0 { return add(a,scale(ab,d1/(d1-d3))); }
    let cp=sub(p,c); let (d5,d6)=(dot(ab,cp),dot(ac,cp));
    if d6>=0.0&&d5<=d6 { return c; }
    let vb=d5*d2-d1*d6;
    if vb<=0.0&&d2>=0.0&&d6<=0.0 { return add(a,scale(ac,d2/(d2-d6))); }
    let va=d3*d6-d5*d4;
    if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0 { let w=(d4-d3)/((d4-d3)+(d5-d6));
        return add(b,scale(sub(c,b),w)); }
    let denom=1.0/(va+vb+vc); add(a,add(scale(ab,vb*denom),scale(ac,vc*denom)))
}
fn point_in_mesh(p:Vec3, mesh:&Mesh)->bool{ let mut hits=0;
    for f in &mesh.faces { for i in 1..f.len().saturating_sub(1) {
        let (a,b,c)=(mesh.positions[f[0]],mesh.positions[f[i]],mesh.positions[f[i+1]]);
        let (e1,e2)=(sub(b,a),sub(c,a)); let pv=cross([1.,0.,0.],e2); let det=dot(e1,pv);
        if det.abs()<1e-12 { continue; } let tv=sub(p,a); let u=dot(tv,pv)/det;
        if !(0.0..=1.0).contains(&u) { continue; } let qv=cross(tv,e1); let v=dot([1.,0.,0.],qv)/det;
        if v>=0.0&&u+v<=1.0&&dot(e2,qv)/det>1e-9 { hits+=1; } } } hits%2==1 }
fn grid_frame(mesh:&Mesh, voxel_size:f32, band:f32)->(Vec3,[usize;3]){
    let (mut lo,mut hi)=([f32::MAX;3],[f32::MIN;3]);
    for p in &mesh.positions { for k in 0..3 { lo[k]=lo[k].min(p[k]); hi[k]=hi[k].max(p[k]); } }
    let origin=[lo[0]-band,lo[1]-band,lo[2]-band];
    let dims=[0,1,2].map(|k| (((hi[k]+band-origin[k])/voxel_size).ceil() as usize).max(1));
    (origin,dims)
}
pub fn mesh_to_sdf_grid(mesh:&Mesh, voxel_size:f32, half_band_width:f32) -> DenseGrid {
    let (origin,dims)=grid_frame(mesh,voxel_size,half_band_width);
    let mut data=vec![half_band_width;dims[0]*dims[1]*dims[2]];
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let p=[origin[0]+(x as f32+0.5)*voxel_size,origin[1]+(y as f32+0.5)*voxel_size,origin[2]+(z as f32+0.5)*voxel_size];
        let mut d=f32::MAX;
        for f in &mesh.faces { for i in 1..f.len().saturating_sub(1) {
            d=d.min(length(sub(p,closest_on_triangle(p,mesh.positions[f[0]],mesh.positions[f[i]],mesh.positions[f[i+1]])))); } }
        let signed=if point_in_mesh(p,mesh) {-d} else {d};
        data[x+dims[0]*(y+dims[1]*z)]=signed.clamp(-half_band_width,half_band_width); } } }
    DenseGrid{dims,origin,voxel_size,data}
}
pub fn mesh_to_density_grid(mesh:&Mesh, voxel_size:f32, interior_band_width:f32, density:f32) -> DenseGrid {
    let mut grid=mesh_to_sdf_grid(mesh,voxel_size,interior_band_width.max(voxel_size));
    for v in &mut grid.data { *v=if *v<0.0 { density } else if *v<voxel_size { density*(1.0-*v/voxel_size) } else { 0.0 }; }
    grid
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn sdf_signs() { let s=0.5; let v=[[-s,-s,-s],[s,-s,-s],[s,s,-s],[-s,s,-s],[-s,-s,s],[s,-s,s],[s,s,s],[-s,s,s]];
        let m=Mesh{positions:v.to_vec(),edges:vec![],faces:vec![vec![0,3,2,1],vec![4,5,6,7],vec![0,1,5,4],vec![1,2,6,5],vec![2,3,7,6],vec![3,0,4,7]]};
        let g=mesh_to_sdf_grid(&m,0.25,0.5);
        assert!(g.data.iter().any(|v| *v<0.0)); assert!(g.data.iter().any(|v| *v>0.0)); }
}
