//! Convert curves between poly / bezier / Catmull-Rom / NURBS types.
//!
//! Self-contained stand-in types; no upstream code copied. Approximations
//! for exact/OpenVDB/attribute kernels are named where they occur.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/GEO_set_curve_type.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: NURBS knot/weight handling approximated";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum CurveType { CatmullRom=0, Poly=1, Bezier=2, Nurbs=3 }
#[derive(Clone,Copy,Debug)]
pub struct ConvertCurvesOptions { pub convert_bezier_handles_to_poly_points:bool,
    pub convert_bezier_handles_to_catmull_rom_points:bool,
    pub keep_bezier_shape_as_nurbs:bool, pub keep_catmull_rom_shape_as_nurbs:bool }
impl Default for ConvertCurvesOptions { fn default()->Self{ Self{
    convert_bezier_handles_to_poly_points:false,
    convert_bezier_handles_to_catmull_rom_points:false,
    keep_bezier_shape_as_nurbs:true,keep_catmull_rom_shape_as_nurbs:true} } }
#[derive(Clone,Debug,Default)]
pub struct TypedCurves { pub curves:Curves, pub curve_type:Vec<CurveType>,
    pub handle_left:Vec<Vec3>, pub handle_right:Vec<Vec3>, pub weights:Vec<f32> }
fn auto_handles(pts:&[Vec3], cyclic:bool) -> (Vec<Vec3>,Vec<Vec3>) {
    let n=pts.len(); let mut hl=Vec::new(); let mut hr=Vec::new();
    for i in 0..n { let prev=pts[if i>0 {i-1} else if cyclic {n-1} else {i}];
        let next=pts[if i+1<n {i+1} else if cyclic {0} else {i}];
        let tang=scale(sub(next,prev),1.0/6.0);
        hl.push(sub(pts[i],tang)); hr.push(add(pts[i],tang)); }
    (hl,hr)
}
pub fn convert_curves(src:&TypedCurves, selection:&[bool], dst_type:CurveType,
    options:&ConvertCurvesOptions) -> TypedCurves {
    let mut out=TypedCurves::default(); out.curves.offsets.push(0);
    for ci in 0..src.curves.curves_num() { let pts=src.curves.curve(ci);
        let src_type=src.curve_type.get(ci).copied().unwrap_or(CurveType::Poly);
        if !selection.get(ci).copied().unwrap_or(true) || src_type==dst_type {
            out.curves.positions.extend_from_slice(pts);
            out.curves.radius.extend_from_slice(&src.curves.radius[src.curves.range(ci)]);
            out.handle_left.extend_from_slice(&src.handle_left[src.curves.range(ci)]);
            out.handle_right.extend_from_slice(&src.handle_right[src.curves.range(ci)]);
            out.weights.extend(std::iter::repeat(1.0).take(pts.len()));
            out.curves.offsets.push(out.curves.positions.len());
            out.curves.cyclic.push(src.curves.cyclic[ci]); out.curve_type.push(src_type); continue; }
        // Materialize handle points when converting away from bezier.
        let mut points:Vec<Vec3>=Vec::new();
        let materialize=(src_type==CurveType::Bezier)
            && ((dst_type==CurveType::Poly&&options.convert_bezier_handles_to_poly_points)
             || (dst_type==CurveType::CatmullRom&&options.convert_bezier_handles_to_catmull_rom_points)
             || (dst_type==CurveType::Nurbs&&options.keep_bezier_shape_as_nurbs));
        if materialize { for (i,p) in pts.iter().enumerate() { let gi=src.curves.offsets[ci]+i;
                if i>0 { points.push(src.handle_left[gi]); }
                points.push(*p);
                if i+1<pts.len() { points.push(src.handle_right[gi]); } } }
        else { points.extend_from_slice(pts); }
        let (hl,hr)=auto_handles(&points,src.curves.cyclic[ci]);
        out.curves.radius.extend(std::iter::repeat(0.01).take(points.len()));
        out.weights.extend(std::iter::repeat(1.0).take(points.len()));
        out.curves.positions.extend(points); out.handle_left.extend(hl); out.handle_right.extend(hr);
        out.curves.offsets.push(out.curves.positions.len());
        out.curves.cyclic.push(src.curves.cyclic[ci]); out.curve_type.push(dst_type); }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn poly_to_bezier() { let src=TypedCurves{curves:Curves::new(vec![vec![[0.,0.,0.],[1.,0.,0.],[2.,0.,0.]]]),
        curve_type:vec![CurveType::Poly],handle_left:vec![[0.;3];3],handle_right:vec![[0.;3];3],weights:vec![1.;3]};
        let out=convert_curves(&src,&[true],CurveType::Bezier,&ConvertCurvesOptions::default());
        assert_eq!(out.curve_type,vec![CurveType::Bezier]); assert_eq!(out.handle_left.len(),3); }
}
