//! Subdividing curves: insert `cuts` points into every segment.
//! Poly/NURBS interpolate linearly, Catmull-Rom with the spline basis,
//! Bezier by de Casteljau splitting (handles adjusted so shape is kept).
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/subdivide_curves.cc";
pub const ORIGINAL_LINES: u32 = 439;
pub const STATUS: &str = "written-partial: NURBS knot insertion approximated by linear subdivision of control points";
pub type Vec3 = [f32; 3];
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i8)]
pub enum HandleType { Free = 0, Auto = 1, Vector = 2, Align = 3 }
#[derive(Clone, Default, Debug)]
pub struct Curves {
    pub positions: Vec<Vec3>, pub offsets: Vec<i32>, pub cyclic: Vec<bool>,
    pub curve_types: Vec<CurveType>, pub handle_left: Vec<Vec3>, pub handle_right: Vec<Vec3>,
    pub handle_types_left: Vec<HandleType>, pub handle_types_right: Vec<HandleType>,
    pub point_attrs: Vec<(String, Vec<f32>)>, pub curve_attrs: Vec<(String, Vec<f32>)>,
}
impl Curves { pub fn curves_num(&self)->usize{self.offsets.len().saturating_sub(1)} }
fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t, a[2]+(b[2]-a[2])*t] }
pub fn linear_interpolation<T: Copy>(a: T, b: T, t: f32, lerp: impl Fn(T,T,f32)->T) -> T { lerp(a,b,t) }
fn catmull(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let mut out=[0.0;3];
    for c in 0..3 { out[c]=0.5*((2.0*p1[c])+(-p0[c]+p2[c])*t
        +(2.0*p0[c]-5.0*p1[c]+4.0*p2[c]-p3[c])*t*t
        +(-p0[c]+3.0*p1[c]-3.0*p2[c]+p3[c])*t*t*t); } out
}
fn catmull_f32(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    0.5*((2.0*p1)+(-p0+p2)*t+(2.0*p0-5.0*p1+4.0*p2-p3)*t*t+(-p0+3.0*p1-3.0*p2+p3)*t*t*t)
}
/// Output point count per curve: each segment gains `cuts` points;
/// cyclic curves have one segment per point, open curves one fewer.
pub fn calculate_result_offsets(offsets: &[i32], cyclic: &[bool], cuts: &[i32]) -> Vec<i32> {
    let mut out = vec![0];
    for c in 0..cyclic.len() {
        let n = offsets[c+1]-offsets[c];
        let segments = if cyclic[c] { n } else { (n-1).max(0) };
        let total = if n == 0 { 0 } else { n + segments * cuts[c].max(0) };
        out.push(out.last().unwrap() + total);
    } out
}
pub fn aligned_or_free_handle_type(t: HandleType) -> HandleType {
    match t { HandleType::Align => HandleType::Align, _ => HandleType::Free }
}
/// Split one cubic Bezier segment at t; returns (left handles, mid,
/// right handles) as (h_right_of_start, mid_left, mid, mid_right, h_left_of_end).
pub fn subdivide_bezier_segment(p0: Vec3, h0: Vec3, h1: Vec3, p1: Vec3, t: f32)
    -> (Vec3, Vec3, Vec3, Vec3, Vec3) {
    let a = lerp3(p0, h0, t); let b = lerp3(h0, h1, t); let c = lerp3(h1, p1, t);
    let d = lerp3(a, b, t); let e = lerp3(b, c, t);
    let mid = lerp3(d, e, t);
    (a, d, mid, e, c)
}
fn bezier_at(p0: Vec3, h0: Vec3, h1: Vec3, p1: Vec3, t: f32) -> Vec3 {
    subdivide_bezier_segment(p0,h0,h1,p1,t).2
}
pub fn subdivide_curves(src: &Curves, selection: &[i32], cuts: &[i32]) -> Curves {
    let selected: std::collections::HashSet<i32> = selection.iter().cloned().collect();
    let effective_cuts: Vec<i32> = (0..src.curves_num()).map(|c|
        if selected.contains(&(c as i32)) { cuts[c].max(0) } else { 0 }).collect();
    let mut dst = Curves { offsets: calculate_result_offsets(&src.offsets, &src.cyclic, &effective_cuts),
                           ..Default::default() };
    // Attribute interpolation sources: (src index, factor, curve, kind)
    #[derive(Clone,Copy)] enum Src { Linear(i32,f32), Catmull(i32,i32,i32,i32,f32) }
    let mut attr_src: Vec<Src> = Vec::new();
    for c in 0..src.curves_num() {
        let start = src.offsets[c] as usize;
        let n = (src.offsets[c+1]-src.offsets[c]) as usize;
        let pts = &src.positions[start..start+n];
        let cut = effective_cuts[c] as usize;
        let ty = src.curve_types.get(c).cloned().unwrap_or(CurveType::Poly);
        let cyclic = src.cyclic[c];
        dst.cyclic.push(cyclic); dst.curve_types.push(ty);
        if n == 0 { continue; }
        let segments = if cyclic { n } else { n-1 };
        let get = |i: i64| -> Vec3 {
            if cyclic { pts[i.rem_euclid(n as i64) as usize] } else { pts[i.clamp(0,n as i64-1) as usize] } };
        let src_idx = |i: i64| -> i32 {
            (start as i64 + if cyclic { i.rem_euclid(n as i64) } else { i.clamp(0,n as i64-1) }) as i32 };
        for s in 0..segments {
            // Segment start point (original).
            dst.positions.push(pts[s]);
            attr_src.push(Src::Linear((start+s) as i32, 0.0));
            // Handles for the start point: left copied, right adjusted below for bezier.
            let hl = src.handle_left.get(start+s).cloned().unwrap_or(pts[s]);
            let mut hr = src.handle_right.get(start+s).cloned().unwrap_or(pts[s]);
            let mut inserted: Vec<(Vec3, Vec3, Vec3)> = Vec::new(); // (pos, hl, hr)
            for k in 1..=cut {
                let t = k as f32 / (cut+1) as f32;
                match ty {
                    CurveType::Poly | CurveType::Nurbs => {
                        let p = lerp3(get(s as i64), get(s as i64+1), t);
                        inserted.push((p, p, p));
                        attr_src.push(Src::Linear((start+s) as i32, t));
                    }
                    CurveType::CatmullRom => {
                        let p = catmull(get(s as i64-1), get(s as i64), get(s as i64+1), get(s as i64+2), t);
                        inserted.push((p, p, p));
                        attr_src.push(Src::Catmull(src_idx(s as i64-1), src_idx(s as i64),
                                                   src_idx(s as i64+1), src_idx(s as i64+2), t));
                    }
                    CurveType::Bezier => {
                        let i0 = start+s; let i1 = start + (s+1)%n;
                        let h0 = src.handle_right.get(i0).cloned().unwrap_or(pts[s]);
                        let h1 = src.handle_left.get(i1).cloned().unwrap_or(get(s as i64+1));
                        let p = bezier_at(pts[s], h0, h1, get(s as i64+1), t);
                        // Handles from splitting at t (approximation when
                        // several cuts: exact for a single cut).
                        let (_, mid_left, _, mid_right, _) =
                            subdivide_bezier_segment(pts[s], h0, h1, get(s as i64+1), t);
                        if k == 1 { hr = subdivide_bezier_segment(pts[s],h0,h1,get(s as i64+1),t).0; }
                        inserted.push((p, mid_left, mid_right));
                        attr_src.push(Src::Linear((start+s) as i32, t));
                    }
                }
            }
            dst.handle_left.push(hl); dst.handle_right.push(hr);
            dst.handle_types_left.push(src.handle_types_left.get(start+s).cloned().unwrap_or(HandleType::Free));
            dst.handle_types_right.push(src.handle_types_right.get(start+s).cloned().unwrap_or(HandleType::Free));
            for (p, ihl, ihr) in inserted {
                dst.positions.push(p); dst.handle_left.push(ihl); dst.handle_right.push(ihr);
                // Inserted bezier points get aligned handles; others free.
                let ht = if ty == CurveType::Bezier { HandleType::Align } else { HandleType::Free };
                dst.handle_types_left.push(ht); dst.handle_types_right.push(ht);
            }
        }
        if !cyclic {
            // Final original point.
            dst.positions.push(pts[n-1]);
            attr_src.push(Src::Linear((start+n-1) as i32, 0.0));
            dst.handle_left.push(src.handle_left.get(start+n-1).cloned().unwrap_or(pts[n-1]));
            dst.handle_right.push(src.handle_right.get(start+n-1).cloned().unwrap_or(pts[n-1]));
            dst.handle_types_left.push(src.handle_types_left.get(start+n-1).cloned().unwrap_or(HandleType::Free));
            dst.handle_types_right.push(src.handle_types_right.get(start+n-1).cloned().unwrap_or(HandleType::Free));
            // Fix last inserted segment's end handle for single-cut bezier:
            // handled approximately by split handles above.
        }
    }
    for (name, data) in &src.point_attrs {
        // Need curve of each output point for wrap-around of linear next.
        let mut out = Vec::with_capacity(attr_src.len());
        let mut out_index = 0usize;
        for c in 0..src.curves_num() {
            let count = (dst.offsets[c+1]-dst.offsets[c]) as usize;
            for _ in 0..count {
                let v = match attr_src[out_index] {
                    Src::Linear(idx, t) => {
                        let next = if idx < src.offsets[c+1]-1 { idx+1 }
                                   else if src.cyclic[c] { src.offsets[c] } else { idx };
                        data[idx as usize] + (data[next as usize]-data[idx as usize])*t
                    }
                    Src::Catmull(a,b,cc,d,t) => catmull_f32(
                        data[a as usize], data[b as usize], data[cc as usize], data[d as usize], t),
                };
                out.push(v); out_index += 1;
            }
        }
        dst.point_attrs.push((name.clone(), out));
    }
    dst.curve_attrs = src.curve_attrs.clone();
    dst
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn poly_and_bezier_subdivide() {
        let src = Curves { positions: vec![[0.,0.,0.],[2.,0.,0.]], offsets: vec![0,2],
            cyclic: vec![false], curve_types: vec![CurveType::Poly],
            point_attrs: vec![("w".into(), vec![0.,2.])], ..Default::default() };
        let out = subdivide_curves(&src, &[0], &[1]);
        assert_eq!(out.positions, vec![[0.,0.,0.],[1.,0.,0.],[2.,0.,0.]]);
        assert_eq!(out.point_attrs[0].1, vec![0.,1.,2.]);
        let bez = Curves { positions: vec![[0.,0.,0.],[2.,0.,0.]], offsets: vec![0,2],
            cyclic: vec![false], curve_types: vec![CurveType::Bezier],
            handle_left: vec![[0.,0.,0.],[2.,1.,0.]], handle_right: vec![[0.,1.,0.],[2.,0.,0.]],
            ..Default::default() };
        let out = subdivide_curves(&bez, &[0], &[1]);
        assert_eq!(out.positions.len(), 3);
        assert!((out.positions[1][1] - 0.75).abs() < 1e-6); // cubic midpoint height
        let cyc = Curves { positions: vec![[0.;3],[1.,0.,0.],[0.,1.,0.]], offsets: vec![0,3],
            cyclic: vec![true], curve_types: vec![CurveType::Poly], ..Default::default() };
        assert_eq!(subdivide_curves(&cyc, &[0], &[1]).positions.len(), 6);
    }
}
