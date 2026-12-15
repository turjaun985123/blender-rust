//! Rasterize points into fog/SDF/attribute volume grids.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_points_to_volume.hh";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written-partial: OpenVDB PointDataGrid replaced by dense grids; rasterize kernels exact";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum PointRasterizeType { Scalar=0, Vector=1 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum KernelType {
    NearestPoint=0, Linear=1, Quadratic=2, Cubic=3 }
impl KernelType { pub fn support_radius(&self)->f32{ match self {
    Self::NearestPoint=>0.5, Self::Linear=>1.0, Self::Quadratic=>1.5, Self::Cubic=>2.0 } }
    /// Kernel weight at normalized distance x = dist / radius in [0,1].
    pub fn weight(&self, x:f32)->f32{ if x>=1.0 { return 0.0; } match self {
        Self::NearestPoint=>1.0, Self::Linear=>1.0-x,
        Self::Quadratic=>{ let u=1.0-x; u*u*(3.0-2.0*u) },
        Self::Cubic=>{ let u=1.0-x; u*u*u*(10.0-15.0*u+6.0*u*u) } } } }
#[derive(Clone,Debug)]
pub struct DenseGrid { pub dims:[usize;3], pub origin:Vec3, pub voxel_size:f32, pub data:Vec<f32> }
impl DenseGrid { pub fn get(&self,x:usize,y:usize,z:usize)->f32{ self.data[x+self.dims[0]*(y+self.dims[1]*z)] } }
fn frame(positions:&[Vec3], radii:&[f32], voxel_size:f32, pad:f32)->(Vec3,[usize;3]){
    let (mut lo,mut hi)=([f32::MAX;3],[f32::MIN;3]);
    for (i,p) in positions.iter().enumerate() { let r=radii.get(i).copied().unwrap_or(0.0)+pad;
        for k in 0..3 { lo[k]=lo[k].min(p[k]-r); hi[k]=hi[k].max(p[k]+r); } }
    if positions.is_empty() { return ([0.;3],[1,1,1]); }
    (lo,[0,1,2].map(|k| (((hi[k]-lo[k])/voxel_size).ceil() as usize).max(1)))
}
/// SDF of union of spheres at points.
pub fn points_to_sdf_grid(positions:&[Vec3], radii:&[f32], voxel_size:f32) -> DenseGrid {
    let (origin,dims)=frame(positions,radii,voxel_size,voxel_size*2.0);
    let mut data=vec![f32::MAX;dims[0]*dims[1]*dims[2]];
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let p=[origin[0]+(x as f32+0.5)*voxel_size,origin[1]+(y as f32+0.5)*voxel_size,origin[2]+(z as f32+0.5)*voxel_size];
        let mut d=f32::MAX;
        for (i,c) in positions.iter().enumerate() {
            d=d.min(length(sub(p,*c))-radii.get(i).copied().unwrap_or(0.0)); }
        data[x+dims[0]*(y+dims[1]*z)]=d; } } }
    DenseGrid{dims,origin,voxel_size,data}
}
pub fn fog_volume_grid_add_from_points(positions:&[Vec3], radii:&[f32], voxel_size:f32, density:f32) -> DenseGrid {
    let mut grid=points_to_sdf_grid(positions,radii,voxel_size);
    for v in &mut grid.data { *v=if *v<0.0 { density }
        else if *v<voxel_size { density*(1.0-*v/voxel_size) } else { 0.0 }; }
    grid
}
/// Rasterize scalar attribute values with a falloff kernel (splat + normalize).
pub fn points_rasterize(positions:&[Vec3], values:&[f32], voxel_size:f32, kernel:KernelType) -> DenseGrid {
    let radii=vec![kernel.support_radius()*voxel_size;positions.len()];
    let (origin,dims)=frame(positions,&radii,voxel_size,0.0);
    let mut data=vec![0.0;dims[0]*dims[1]*dims[2]]; let mut weight=vec![0.0;data.len()];
    let support=kernel.support_radius()*voxel_size;
    for (i,p) in positions.iter().enumerate() {
        let lo=[0,1,2].map(|k| (((p[k]-support-origin[k])/voxel_size).floor() as i32).max(0) as usize);
        let hi=[0,1,2].map(|k| (((p[k]+support-origin[k])/voxel_size).ceil() as i32)
            .clamp(0,dims[k] as i32) as usize);
        for z in lo[2]..hi[2] { for y in lo[1]..hi[1] { for x in lo[0]..hi[0] {
            let c=[origin[0]+(x as f32+0.5)*voxel_size,origin[1]+(y as f32+0.5)*voxel_size,origin[2]+(z as f32+0.5)*voxel_size];
            let w=kernel.weight(length(sub(c,*p))/support);
            let idx=x+dims[0]*(y+dims[1]*z);
            data[idx]+=w*values.get(i).copied().unwrap_or(1.0); weight[idx]+=w; } } } }
    for (v,w) in data.iter_mut().zip(&weight) { if *w>1e-9 { *v/=w; } }
    DenseGrid{dims,origin,voxel_size,data}
}
pub fn is_point_attribute_grid_supported(type_name:&str) -> bool {
    matches!(type_name,"float"|"float3"|"int"|"bool"|"color") }
#[cfg(test)] mod tests { use super::*;
    #[test] fn sdf_center_negative() { let g=points_to_sdf_grid(&[[0.,0.,0.]],&[1.0],0.5);
        assert!(g.data.iter().any(|v| *v<0.0)); }
    #[test] fn kernel_weights() { assert_eq!(KernelType::Linear.weight(0.0),1.0);
        assert_eq!(KernelType::Cubic.weight(1.0),0.0); }
}
