//! Reverse UV lookup: find triangle + barycentric weights for a UV query.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_reverse_uv_sampler.hh";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ResultType { None, Ok, Multiple }
#[derive(Clone,Copy,Debug)] pub struct SampleResult { pub result_type:ResultType,
    pub tri_index:i32, pub bary_weights:Vec3 }
impl Default for SampleResult { fn default()->Self{ Self{result_type:ResultType::None,tri_index:-1,bary_weights:[0.;3]} } }
pub struct ReverseUVSampler { uv_map:Vec<Vec2>, corner_tris:Vec<[usize;3]>,
    resolution:usize, grid:Vec<Vec<usize>>, bounds:(Vec2,Vec2) }
impl ReverseUVSampler {
    pub fn new(uv_map:Vec<Vec2>, corner_tris:Vec<[usize;3]>) -> Self {
        let resolution=((corner_tris.len() as f32).sqrt() as usize).clamp(1,256);
        let (mut lo,mut hi)=([f32::MAX;2],[f32::MIN;2]);
        for uv in &uv_map { for k in 0..2 { lo[k]=lo[k].min(uv[k]); hi[k]=hi[k].max(uv[k]); } }
        if uv_map.is_empty() { lo=[0.;2]; hi=[1.;2]; }
        let mut grid=vec![Vec::new();resolution*resolution];
        let cell=|v:f32,lo:f32,hi:f32| -> usize {
            (((v-lo)/((hi-lo).max(1e-9)))*resolution as f32).floor()
                .clamp(0.0,(resolution-1) as f32) as usize };
        for (ti,tri) in corner_tris.iter().enumerate() {
            let (mut tlo,mut thi)=([f32::MAX;2],[f32::MIN;2]);
            for &c in tri { for k in 0..2 { tlo[k]=tlo[k].min(uv_map[c][k]); thi[k]=thi[k].max(uv_map[c][k]); } }
            for y in cell(tlo[1],lo[1],hi[1])..=cell(thi[1],lo[1],hi[1]) {
                for x in cell(tlo[0],lo[0],hi[0])..=cell(thi[0],lo[0],hi[0]) {
                    grid[y*resolution+x].push(ti); } } }
        Self{uv_map,corner_tris,resolution,grid,bounds:(lo,hi)}
    }
    fn barycentric(&self, tri:[usize;3], p:Vec2) -> Option<Vec3> {
        let (a,b,c)=(self.uv_map[tri[0]],self.uv_map[tri[1]],self.uv_map[tri[2]]);
        let d=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]);
        if d.abs()<1e-14 { return None; }
        let u=((b[1]-c[1])*(p[0]-c[0])+(c[0]-b[0])*(p[1]-c[1]))/d;
        let v=((c[1]-a[1])*(p[0]-c[0])+(a[0]-c[0])*(p[1]-c[1]))/d;
        let w=1.0-u-v;
        if u>=-1e-7&&v>=-1e-7&&w>=-1e-7 { Some([u,v,w]) } else { None }
    }
    pub fn sample(&self, query_uv:Vec2) -> SampleResult {
        let (lo,hi)=self.bounds;
        let cell=|v:f32,lo:f32,hi:f32| -> usize {
            (((v-lo)/((hi-lo).max(1e-9)))*self.resolution as f32).floor()
                .clamp(0.0,(self.resolution-1) as f32) as usize };
        let candidates=&self.grid[cell(query_uv[1],lo[1],hi[1])*self.resolution+cell(query_uv[0],lo[0],hi[0])];
        let mut result=SampleResult::default();
        for &ti in candidates { if let Some(bary)=self.barycentric(self.corner_tris[ti],query_uv) {
            if result.result_type==ResultType::Ok { result.result_type=ResultType::Multiple; return result; }
            result=SampleResult{result_type:ResultType::Ok,tri_index:ti as i32,bary_weights:bary}; } }
        result
    }
    pub fn sample_many(&self, query_uvs:&[Vec2]) -> Vec<SampleResult> {
        query_uvs.iter().map(|uv| self.sample(*uv)).collect() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn finds_tri() { let s=ReverseUVSampler::new(vec![[0.,0.],[1.,0.],[0.,1.]],vec![[0,1,2]]);
        let r=s.sample([0.25,0.25]); assert_eq!(r.result_type,ResultType::Ok); assert_eq!(r.tri_index,0);
        assert_eq!(s.sample([2.,2.]).result_type,ResultType::None); }
}
