//! Resample a volume grid to a new voxel size / transform.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_volume_grid_resample.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: OpenVDB grid replaced by dense grid";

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

#[derive(Clone,Debug)]
pub struct DenseGrid { pub dims:[usize;3], pub origin:Vec3, pub voxel_size:f32, pub data:Vec<f32>, pub background:f32 }
impl DenseGrid {
    pub fn get(&self,c:[i32;3])->f32{
        if c.iter().zip(self.dims).any(|(v,d)| *v<0||*v as usize>=d) { return self.background; }
        self.data[c[0] as usize+self.dims[0]*(c[1] as usize+self.dims[1]*c[2] as usize)] }
    pub fn sample_trilinear(&self, world:Vec3)->f32{
        let idx=scale(sub(world,self.origin),1.0/self.voxel_size);
        let base=[idx[0].floor() as i32,idx[1].floor() as i32,idx[2].floor() as i32];
        let frac=[idx[0]-base[0] as f32,idx[1]-base[1] as f32,idx[2]-base[2] as f32];
        let mut sum=0.0;
        for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
            let w=(if dx==1 {frac[0]} else {1.0-frac[0]})
                 *(if dy==1 {frac[1]} else {1.0-frac[1]})
                 *(if dz==1 {frac[2]} else {1.0-frac[2]});
            sum+=w*self.get([base[0]+dx,base[1]+dy,base[2]+dz]); } } } sum }
}
pub fn volume_grid_resample(src:&DenseGrid, new_voxel_size:f32) -> DenseGrid {
    let scale_factor=src.voxel_size/new_voxel_size;
    let dims=[0,1,2].map(|k| ((src.dims[k] as f32*scale_factor).ceil() as usize).max(1));
    let mut data=vec![src.background;dims[0]*dims[1]*dims[2]];
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let world=[src.origin[0]+(x as f32+0.5)*new_voxel_size,
                   src.origin[1]+(y as f32+0.5)*new_voxel_size,
                   src.origin[2]+(z as f32+0.5)*new_voxel_size];
        data[x+dims[0]*(y+dims[1]*z)]=src.sample_trilinear(world); } } }
    DenseGrid{dims,origin:src.origin,voxel_size:new_voxel_size,data,background:src.background}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn downsample() { let g=DenseGrid{dims:[4,4,4],origin:[0.;3],voxel_size:1.0,
        data:vec![1.0;64],background:0.0};
        let out=volume_grid_resample(&g,2.0); assert_eq!(out.dims,[2,2,2]); }
}
