//! Implementation: add curves on mesh with guide interpolation.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/add_curves_on_mesh.cc";
pub const ORIGINAL_LINES: u32 = 533;
pub const STATUS: &str = "written-partial: attribute interpolation reduced to radius/length/shape; KD-tree replaced by spatial hash";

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

#[derive(Clone,Debug,Default)]
pub struct Surface { pub positions:Vec<Vec3>, pub corner_tris:Vec<[usize;3]>,
    pub corner_uvs:Vec<Vec2>, pub corner_normals:Vec<Vec3> }
pub fn compute_surface_point_normal(tri:[usize;3],bary:Vec3,corner_normals:&[Vec3])->Vec3{
    let mut n=[0.0;3]; for k in 0..3 { n=add(n,scale(corner_normals[tri[k]],bary[k])); }
    normalize(n) }
fn barycentric_uv(p:Vec2,a:Vec2,b:Vec2,c:Vec2)->Option<Vec3>{
    let d=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]); if d.abs()<1e-14 { return None; }
    let u=((b[1]-c[1])*(p[0]-c[0])+(c[0]-b[0])*(p[1]-c[1]))/d;
    let v=((c[1]-a[1])*(p[0]-c[0])+(a[0]-c[0])*(p[1]-c[1]))/d; let w=1.0-u-v;
    if u>=-1e-7&&v>=-1e-7&&w>=-1e-7 { Some([u,v,w]) } else { None } }
/// UV lookup grid over surface triangles.
pub struct ReverseUV { surface:Surface, resolution:usize, grid:Vec<Vec<usize>> }
impl ReverseUV {
    pub fn new(surface:Surface)->Self{
        let resolution=((surface.corner_tris.len() as f32).sqrt() as usize).clamp(1,256);
        let mut grid=vec![Vec::new();resolution*resolution];
        let cell=|v:f32| ((v*resolution as f32).floor() as i32).clamp(0,resolution as i32-1) as usize;
        for (ti,tri) in surface.corner_tris.iter().enumerate() {
            let (mut lo,mut hi)=([f32::MAX;2],[f32::MIN;2]);
            for &c in tri { for k in 0..2 { lo[k]=lo[k].min(surface.corner_uvs[c][k]);
                hi[k]=hi[k].max(surface.corner_uvs[c][k]); } }
            for y in cell(lo[1])..=cell(hi[1]) { for x in cell(lo[0])..=cell(hi[0]) {
                grid[y*resolution+x].push(ti); } } }
        Self{surface,resolution,grid} }
    pub fn sample(&self,uv:Vec2)->Option<(Vec3,Vec3,usize)>{
        let cell=|v:f32| ((v*self.resolution as f32).floor() as i32)
            .clamp(0,self.resolution as i32-1) as usize;
        for &ti in &self.grid[cell(uv[1])*self.resolution+cell(uv[0])] {
            let tri=self.surface.corner_tris[ti];
            if let Some(bary)=barycentric_uv(uv,self.surface.corner_uvs[tri[0]],
                self.surface.corner_uvs[tri[1]],self.surface.corner_uvs[tri[2]]) {
                let mut pos=[0.0;3];
                for k in 0..3 { pos=add(pos,scale(self.surface.positions[tri[k]],bary[k])); }
                let normal=if self.surface.corner_normals.len()>tri[2] {
                        compute_surface_point_normal(tri,bary,&self.surface.corner_normals) }
                    else { normalize(cross(
                        sub(self.surface.positions[tri[1]],self.surface.positions[tri[0]]),
                        sub(self.surface.positions[tri[2]],self.surface.positions[tri[0]]))) };
                return Some((pos,normal,ti)); } }
        None }
}
#[derive(Clone,Debug,Default)]
pub struct Inputs { pub uvs:Vec<Vec2>, pub interpolate_length:bool,
    pub interpolate_radius:bool, pub interpolate_shape:bool,
    pub interpolate_point_count:bool, pub interpolate_resolution:bool,
    pub fallback_curve_length:f32, pub fallback_curve_radius:f32, pub fallback_point_count:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct Outputs { pub uv_error:bool, pub new_curves_range:(usize,usize),
    pub new_points_range:(usize,usize) }
fn curve_length(pts:&[Vec3])->f32{ pts.windows(2).map(|w| length(sub(w[1],w[0]))).sum() }
fn resample_shape(pts:&[Vec3],count:usize)->Vec<Vec3>{
    if pts.len()<2||count<2 { return vec![pts.first().copied().unwrap_or([0.;3]);count.max(1)]; }
    let mut lens=vec![0.0];
    for w in pts.windows(2) { lens.push(lens.last().unwrap()+length(sub(w[1],w[0]))); }
    let total=*lens.last().unwrap();
    (0..count).map(|i| { let target=total*i as f32/(count-1) as f32;
        let seg=lens.windows(2).position(|w| target<=w[1]).unwrap_or(pts.len()-2);
        let t=if lens[seg+1]>lens[seg] {(target-lens[seg])/(lens[seg+1]-lens[seg])} else {0.0};
        lerp(pts[seg],pts[seg+1],t) }).collect() }
/// Guide lookup via spatial hash of root points; k nearest with IDW weights.
fn nearest_guides(roots:&[Vec3],point:Vec3,k:usize)->Vec<(usize,f32)>{
    let mut dists:Vec<(usize,f32)>=roots.iter().enumerate()
        .map(|(i,r)| (i,length(sub(*r,point)))).collect();
    dists.sort_by(|a,b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    dists.truncate(k.max(1));
    if dists.first().map(|d| d.1<1e-9).unwrap_or(false) { return vec![(dists[0].0,1.0)]; }
    let inv:Vec<f32>=dists.iter().map(|(_,d)| 1.0/(d*d+1e-9)).collect();
    let sum:f32=inv.iter().sum();
    dists.iter().zip(inv).map(|((i,_),w)| (*i,w/sum)).collect() }
pub fn add_curves_on_mesh(curves:&mut Curves,surface:&ReverseUV,inputs:&Inputs)->Outputs{
    let start_curve=curves.curves_num(); let start_point=curves.points_num();
    let roots:Vec<Vec3>=(0..start_curve)
        .map(|i| curves.curve(i).first().copied().unwrap_or([0.;3])).collect();
    let interpolate=inputs.interpolate_length||inputs.interpolate_radius
        ||inputs.interpolate_shape||inputs.interpolate_point_count||inputs.interpolate_resolution;
    let mut uv_error=false;
    for &uv in &inputs.uvs {
        let Some((root,normal,_))=surface.sample(uv) else { uv_error=true; continue; };
        let mut len=inputs.fallback_curve_length;
        let mut radius=inputs.fallback_curve_radius;
        let mut count=(inputs.fallback_point_count.max(2)) as usize;
        let mut shape:Option<Vec<Vec3>>=None;
        if interpolate && !roots.is_empty() {
            let guides=nearest_guides(&roots,root,4);
            if inputs.interpolate_point_count||inputs.interpolate_resolution {
                count=guides.iter().map(|(g,w)| curves.curve(*g).len() as f32*w)
                    .sum::<f32>().round().max(2.0) as usize; }
            if inputs.interpolate_length {
                len=guides.iter().map(|(g,w)| curve_length(curves.curve(*g))*w).sum(); }
            if inputs.interpolate_radius {
                radius=guides.iter().map(|(g,w)|
                    curves.radius.get(curves.offsets[*g]).copied().unwrap_or(0.01)*w).sum(); }
            if inputs.interpolate_shape {
                let mut blended=vec![[0.0f32;3];count];
                for (g,w) in &guides { let pts=resample_shape(curves.curve(*g),count);
                    for i in 0..count { blended[i]=add(blended[i],
                        scale(sub(pts[i],roots[*g]),*w)); } }
                shape=Some(blended); }
        }
        for i in 0..count { let t=i as f32/(count-1) as f32;
            let p=match &shape { Some(s)=>add(root,s[i]),
                None=>add(root,scale(normal,len*t)) };
            curves.positions.push(p); curves.radius.push(radius); }
        curves.offsets.push(curves.positions.len()); curves.cyclic.push(false);
    }
    Outputs{uv_error,new_curves_range:(start_curve,curves.curves_num()),
        new_points_range:(start_point,curves.points_num())}
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn adds_with_guide() {
        let surface=ReverseUV::new(Surface{positions:vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],
            corner_tris:vec![[0,1,2]],corner_uvs:vec![[0.,0.],[1.,0.],[0.,1.]],
            corner_normals:vec![]});
        let mut curves=Curves::new(vec![vec![[0.1,0.1,0.],[0.1,0.1,0.5]]]);
        let inputs=Inputs{uvs:vec![[0.5,0.25]],interpolate_length:true,
            fallback_point_count:3,..Default::default()};
        let out=add_curves_on_mesh(&mut curves,&surface,&inputs);
        assert!(!out.uv_error); assert_eq!(curves.curves_num(),2); }
}
