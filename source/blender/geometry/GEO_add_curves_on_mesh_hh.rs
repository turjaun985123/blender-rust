//! Add new curves rooted at UV locations on a surface mesh.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_add_curves_on_mesh.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: attribute interpolation and KD-tree guide lookup approximated by nearest-root search";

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

#[derive(Clone, Debug, Default)]
pub struct AddCurvesOnMeshInputs {
    pub uvs: Vec<Vec2>, pub interpolate_length: bool, pub interpolate_radius: bool,
    pub interpolate_shape: bool, pub interpolate_point_count: bool, pub interpolate_resolution: bool,
    pub fallback_curve_length: f32, pub fallback_curve_radius: f32, pub fallback_point_count: i32,
    /// Surface triangles as corner indices into `surface_positions`.
    pub surface_positions: Vec<Vec3>, pub surface_corner_tris: Vec<[usize;3]>,
    pub surface_uvs: Vec<Vec2>, pub corner_normals: Vec<Vec3>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AddCurvesOnMeshOutputs { pub uv_error: bool, pub new_curves_range: (usize,usize), pub new_points_range: (usize,usize) }
/// Barycentric-interpolated, renormalized corner normal.
pub fn compute_surface_point_normal(tri: [usize;3], bary: Vec3, corner_normals: &[Vec3]) -> Vec3 {
    let mut n=[0.0;3]; for k in 0..3 { n=add(n, scale(corner_normals[tri[k]], bary[k])); } normalize(n)
}
fn barycentric_uv(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> Option<Vec3> {
    let d=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]); if d.abs()<1e-12 { return None; }
    let u=((b[1]-c[1])*(p[0]-c[0])+(c[0]-b[0])*(p[1]-c[1]))/d;
    let v=((c[1]-a[1])*(p[0]-c[0])+(a[0]-c[0])*(p[1]-c[1]))/d; let w=1.0-u-v;
    if u>=-1e-6 && v>=-1e-6 && w>=-1e-6 { Some([u,v,w]) } else { None }
}
/// Locate a UV in the surface (linear scan stand-in for ReverseUVSampler).
pub fn sample_surface(inputs: &AddCurvesOnMeshInputs, uv: Vec2) -> Option<(Vec3,Vec3)> {
    for tri in &inputs.surface_corner_tris {
        if let Some(b)=barycentric_uv(uv, inputs.surface_uvs[tri[0]], inputs.surface_uvs[tri[1]], inputs.surface_uvs[tri[2]]) {
            let mut pos=[0.0;3]; for k in 0..3 { pos=add(pos, scale(inputs.surface_positions[tri[k]], b[k])); }
            let n=if inputs.corner_normals.len()>tri[2] { compute_surface_point_normal(*tri,b,&inputs.corner_normals) }
                  else { normalize(cross(sub(inputs.surface_positions[tri[1]],inputs.surface_positions[tri[0]]), sub(inputs.surface_positions[tri[2]],inputs.surface_positions[tri[0]]))) };
            return Some((pos,n));
        }
    } None
}
pub fn add_curves_on_mesh(curves: &mut Curves, inputs: &AddCurvesOnMeshInputs) -> AddCurvesOnMeshOutputs {
    let start_curve=curves.curves_num(); let start_point=curves.points_num(); let mut uv_error=false;
    // Guide roots for interpolation (nearest search replaces KD-tree).
    let guides: Vec<(Vec3,usize)> = (0..start_curve).filter(|&i| !curves.curve(i).is_empty()).map(|i| (curves.curve(i)[0],i)).collect();
    for &uv in &inputs.uvs {
        let Some((root,normal))=sample_surface(inputs,uv) else { uv_error=true; continue; };
        let guide=guides.iter().min_by(|a,b| length(sub(a.0,root)).partial_cmp(&length(sub(b.0,root))).unwrap_or(std::cmp::Ordering::Equal)).map(|g| g.1);
        let (mut len, mut rad, mut count)=(inputs.fallback_curve_length, inputs.fallback_curve_radius, inputs.fallback_point_count.max(2) as usize);
        let mut shape: Option<Vec<Vec3>>=None;
        if let Some(g)=guide { let pts=curves.curve(g).to_vec();
            if inputs.interpolate_point_count || inputs.interpolate_resolution { count=pts.len().max(2); }
            if inputs.interpolate_length { len=pts.windows(2).map(|w| length(sub(w[1],w[0]))).sum(); }
            if inputs.interpolate_radius { rad=curves.radius[curves.offsets[g]]; }
            if inputs.interpolate_shape { shape=Some(pts.iter().map(|p| sub(*p,pts[0])).collect()); }
        }
        let base=curves.positions.len();
        for i in 0..count { let t=i as f32/(count-1) as f32;
            let p=match &shape { Some(s) if s.len()==count => add(root,s[i]), _ => add(root, scale(normal, len*t)) };
            curves.positions.push(p); curves.radius.push(rad); }
        let _=base; curves.offsets.push(curves.positions.len()); curves.cyclic.push(false);
    }
    AddCurvesOnMeshOutputs{ uv_error, new_curves_range:(start_curve,curves.curves_num()), new_points_range:(start_point,curves.points_num()) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn adds_curve_along_normal() { let mut c=Curves::default();
        let inp=AddCurvesOnMeshInputs{ uvs:vec![[0.25,0.25]], fallback_curve_length:2.0, fallback_curve_radius:0.1, fallback_point_count:3,
          surface_positions:vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]], surface_corner_tris:vec![[0,1,2]],
          surface_uvs:vec![[0.,0.],[1.,0.],[0.,1.]], ..Default::default() };
        let out=add_curves_on_mesh(&mut c,&inp); assert!(!out.uv_error); assert_eq!(c.points_num(),3);
        assert!((c.positions[2][2]-2.0).abs()<1e-5); }
    #[test] fn bad_uv_flagged() { let mut c=Curves::default(); let inp=AddCurvesOnMeshInputs{ uvs:vec![[2.,2.]], ..Default::default() };
        assert!(add_curves_on_mesh(&mut c,&inp).uv_error); }
}
