// Trilinear / B-spline sampling kernels for volume grids (dense-grid stand-in for OpenVDB).
//
// Self-contained stand-in types; no upstream code copied. Approximations
// for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_grid_samplers.hh";
pub const ORIGINAL_LINES: u32 = 451;
pub const STATUS: &str = "written-partial: OpenVDB tree accessor replaced by dense grid; kernels exact";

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

/// Dense scalar grid, x-fastest. `background` returned outside.
#[derive(Clone,Debug)]
pub struct DenseGrid { pub dims:[usize;3], pub origin:Vec3, pub voxel_size:f32, pub data:Vec<f32>, pub background:f32 }
impl DenseGrid {
    pub fn new(dims:[usize;3], voxel_size:f32) -> Self { Self{dims,origin:[0.;3],voxel_size,data:vec![0.0;dims[0]*dims[1]*dims[2]],background:0.0} }
    pub fn index(&self,c:[i32;3]) -> Option<usize> {
        if c.iter().zip(self.dims).any(|(v,d)| *v<0||*v as usize>=d) { return None; }
        Some(c[0] as usize + self.dims[0]*(c[1] as usize + self.dims[1]*c[2] as usize)) }
    pub fn get(&self,c:[i32;3]) -> f32 { self.index(c).map(|i| self.data[i]).unwrap_or(self.background) }
    pub fn set(&mut self,c:[usize;3],v:f32){ let i=c[0]+self.dims[0]*(c[1]+self.dims[1]*c[2]); self.data[i]=v; }
    pub fn world_to_index(&self,p:Vec3) -> Vec3 { scale(sub(p,self.origin),1.0/self.voxel_size) }
}
/// 1D kernel: value/gradient weights at offset. Upstream sample_tree uses
/// index_box start floor(coord - support_range + 1) and center
/// floor(coord + sample_offset); BASE_OFFSET is center minus that start
/// (nearest/linear 0, quadratic/cubic 1).
pub trait Kernel { const BASE_OFFSET:i32; const SAMPLE_OFFSET:f32;
    fn weights(t:f32) -> Vec<f32>; fn gradient_weights(t:f32) -> Vec<f32>; }
pub struct NearestPointKernel; pub struct LinearKernel;
pub struct QuadraticBSplineKernel; pub struct CubicBSplineKernel;
impl Kernel for NearestPointKernel { const BASE_OFFSET:i32=0; const SAMPLE_OFFSET:f32=0.5;
    fn weights(_:f32)->Vec<f32>{vec![1.0]} fn gradient_weights(_:f32)->Vec<f32>{vec![0.0]} }
impl Kernel for LinearKernel { const BASE_OFFSET:i32=0; const SAMPLE_OFFSET:f32=0.0;
    fn weights(t:f32)->Vec<f32>{vec![1.0-t,t]} fn gradient_weights(_:f32)->Vec<f32>{vec![-1.0,1.0]} }
impl Kernel for QuadraticBSplineKernel { const BASE_OFFSET:i32=1; const SAMPLE_OFFSET:f32=0.5;
    fn weights(t:f32)->Vec<f32>{ let u=t-0.5; vec![0.5*(0.5-u).powi(2), 0.75-u*u, 0.5*(0.5+u).powi(2)] }
    fn gradient_weights(t:f32)->Vec<f32>{ let u=t-0.5; vec![u-0.5, -2.0*u, u+0.5] } }
impl Kernel for CubicBSplineKernel { const BASE_OFFSET:i32=1; const SAMPLE_OFFSET:f32=0.0;
    fn weights(t:f32)->Vec<f32>{ let t2=t*t; let t3=t2*t;
        vec![(1.0-3.0*t+3.0*t2-t3)/6.0,(4.0-6.0*t2+3.0*t3)/6.0,(1.0+3.0*t+3.0*t2-3.0*t3)/6.0,t3/6.0] }
    fn gradient_weights(t:f32)->Vec<f32>{ let t2=t*t;
        vec![(-1.0+2.0*t-t2)/2.0,(-4.0*t+3.0*t2)/2.0,(1.0+2.0*t-3.0*t2)/2.0,t2/2.0] } }
fn axis<K:Kernel>(coord:f32) -> (i32,f32) { let c=coord+K::SAMPLE_OFFSET; let base=c.floor() as i32;
    (base-K::BASE_OFFSET, c-c.floor()) }
pub fn sample_value<K:Kernel>(grid:&DenseGrid, index_coord:Vec3) -> f32 {
    let (bx,tx)=axis::<K>(index_coord[0]); let (by,ty)=axis::<K>(index_coord[1]); let (bz,tz)=axis::<K>(index_coord[2]);
    let (wx,wy,wz)=(K::weights(tx),K::weights(ty),K::weights(tz)); let mut sum=0.0;
    for (k,wzk) in wz.iter().enumerate() { for (j,wyj) in wy.iter().enumerate() { for (i,wxi) in wx.iter().enumerate() {
        sum+=wxi*wyj*wzk*grid.get([bx+i as i32,by+j as i32,bz+k as i32]); } } } sum
}
pub fn sample_gradient<K:Kernel>(grid:&DenseGrid, index_coord:Vec3) -> Vec3 {
    let axes=[axis::<K>(index_coord[0]),axis::<K>(index_coord[1]),axis::<K>(index_coord[2])];
    let w=[K::weights(axes[0].1),K::weights(axes[1].1),K::weights(axes[2].1)];
    let g=[K::gradient_weights(axes[0].1),K::gradient_weights(axes[1].1),K::gradient_weights(axes[2].1)];
    let mut grad=[0.0;3];
    for k in 0..w[2].len() { for j in 0..w[1].len() { for i in 0..w[0].len() {
        let v=grid.get([axes[0].0+i as i32,axes[1].0+j as i32,axes[2].0+k as i32]);
        grad[0]+=g[0][i]*w[1][j]*w[2][k]*v; grad[1]+=w[0][i]*g[1][j]*w[2][k]*v; grad[2]+=w[0][i]*w[1][j]*g[2][k]*v;
    } } } grad
}
pub fn sample_world<K:Kernel>(grid:&DenseGrid, p:Vec3) -> f32 { sample_value::<K>(grid, grid.world_to_index(p)) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn linear_midpoint() { let mut g=DenseGrid::new([2,1,1],1.0); g.set([1,0,0],2.0);
        assert!((sample_value::<LinearKernel>(&g,[0.5,0.,0.])-1.0).abs()<1e-6); }
    #[test] fn cubic_weights_sum_one() { assert!((CubicBSplineKernel::weights(0.3).iter().sum::<f32>()-1.0).abs()<1e-6); }
    #[test] fn gradient_of_ramp() { let mut g=DenseGrid::new([4,1,1],1.0); for x in 0..4 { g.set([x,0,0],x as f32); }
        assert!((sample_gradient::<LinearKernel>(&g,[1.5,0.,0.])[0]-1.0).abs()<1e-6); }
}
