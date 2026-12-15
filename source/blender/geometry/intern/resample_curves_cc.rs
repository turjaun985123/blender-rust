//! Resampling curves to uniform arc-length spacing: by count, by segment
//! length, or to the evaluated points. Curves are first evaluated to a
//! dense polyline (per type), then sampled by cumulative length with
//! attribute interpolation; tangent/normal can be emitted.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/resample_curves.cc";
pub const ORIGINAL_LINES: u32 = 704;
pub const STATUS: &str = "written-partial: evaluation uses fixed per-segment sampling instead of resolution attribute; NURBS evaluated as uniform B-spline approximation";
pub type Vec3 = [f32; 3];
/// DNA_curves_types.h values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
#[derive(Clone, Default, Debug)]
pub struct Curves {
    pub positions: Vec<Vec3>, pub offsets: Vec<i32>, pub cyclic: Vec<bool>,
    pub curve_types: Vec<CurveType>, pub handle_left: Vec<Vec3>, pub handle_right: Vec<Vec3>,
    pub point_attrs: Vec<(String, Vec<f32>)>, pub curve_attrs: Vec<(String, Vec<f32>)>,
}
impl Curves {
    pub fn curves_num(&self) -> usize { self.offsets.len().saturating_sub(1) }
    pub fn points(&self, c: usize) -> &[Vec3] {
        &self.positions[self.offsets[c] as usize..self.offsets[c+1] as usize] }
}
fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t, a[2]+(b[2]-a[2])*t] }
fn dist(a: Vec3, b: Vec3) -> f32 {
    ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt() }
fn catmull(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let mut out = [0.0;3];
    for c in 0..3 {
        out[c] = 0.5*((2.0*p1[c]) + (-p0[c]+p2[c])*t
            + (2.0*p0[c]-5.0*p1[c]+4.0*p2[c]-p3[c])*t*t
            + (-p0[c]+3.0*p1[c]-3.0*p2[c]+p3[c])*t*t*t);
    } out
}
fn bezier(p0: Vec3, h0: Vec3, h1: Vec3, p1: Vec3, t: f32) -> Vec3 {
    let u = 1.0-t;
    let mut out = [0.0;3];
    for c in 0..3 {
        out[c] = u*u*u*p0[c] + 3.0*u*u*t*h0[c] + 3.0*u*t*t*h1[c] + t*t*t*p1[c];
    } out
}
/// Evaluated polyline plus, per evaluated point, (src point index, factor
/// toward next src point) for attribute interpolation.
pub struct EvalData { pub points: Vec<Vec3>, pub src_index: Vec<i32>, pub factor: Vec<f32> }
pub fn evaluate_curve(curves: &Curves, c: usize, resolution: usize) -> EvalData {
    let pts = curves.points(c);
    let n = pts.len();
    let start = curves.offsets[c] as usize;
    let cyclic = curves.cyclic[c];
    let ty = curves.curve_types.get(c).cloned().unwrap_or(CurveType::Poly);
    let mut out = EvalData { points: Vec::new(), src_index: Vec::new(), factor: Vec::new() };
    if n == 0 { return out; }
    if ty == CurveType::Poly || n < 2 {
        for i in 0..n { out.points.push(pts[i]); out.src_index.push((start+i) as i32); out.factor.push(0.0); }
        if cyclic && n > 1 { out.points.push(pts[0]); out.src_index.push(start as i32); out.factor.push(0.0); }
        return out;
    }
    let segments = if cyclic { n } else { n-1 };
    let get = |i: i64| -> Vec3 {
        if cyclic { pts[i.rem_euclid(n as i64) as usize] }
        else { pts[i.clamp(0, n as i64-1) as usize] }
    };
    for s in 0..segments {
        for k in 0..resolution {
            let t = k as f32 / resolution as f32;
            let p = match ty {
                CurveType::CatmullRom | CurveType::Nurbs =>
                    catmull(get(s as i64-1), get(s as i64), get(s as i64+1), get(s as i64+2), t),
                CurveType::Bezier => {
                    let i0 = start + s; let i1 = start + (s+1) % n;
                    let h0 = curves.handle_right.get(i0).cloned().unwrap_or(pts[s]);
                    let h1 = curves.handle_left.get(i1).cloned().unwrap_or(get(s as i64+1));
                    bezier(pts[s], h0, h1, get(s as i64+1), t)
                }
                CurveType::Poly => unreachable!(),
            };
            out.points.push(p);
            out.src_index.push((start+s) as i32);
            out.factor.push(t);
        }
    }
    // Final point.
    let last = if cyclic { pts[0] } else { pts[n-1] };
    out.points.push(last);
    out.src_index.push((start + if cyclic {0} else {n-1}) as i32);
    out.factor.push(0.0);
    out
}
pub fn cumulative_lengths(points: &[Vec3]) -> Vec<f32> {
    let mut out = vec![0.0; points.len()];
    for i in 1..points.len() { out[i] = out[i-1] + dist(points[i-1], points[i]); } out
}
pub fn get_count_input_max_one(count: i32) -> i32 { count.max(1) }
pub fn get_count_from_length(length: f32, segment_length: f32, keep_last_segment: bool) -> i32 {
    if segment_length <= 0.0 { return 1; }
    let segments = (length / segment_length).round() as i32;
    if keep_last_segment { (segments+1).max(2) } else { (segments+1).max(1) }
}
/// Sample evaluated data at arc length `s`: (position, src index, factor).
fn sample_at(eval: &EvalData, lengths: &[f32], s: f32) -> (Vec3, i32, f32) {
    let total = *lengths.last().unwrap_or(&0.0);
    let s = s.clamp(0.0, total);
    let seg = match lengths.binary_search_by(|v| v.partial_cmp(&s).unwrap()) {
        Ok(i) => i.min(lengths.len()-2),
        Err(i) => (i-1).min(lengths.len()-2),
    };
    let seg_len = lengths[seg+1]-lengths[seg];
    let t = if seg_len > 0.0 { (s-lengths[seg])/seg_len } else { 0.0 };
    (lerp3(eval.points[seg], eval.points[seg+1], t),
     eval.src_index[seg],
     eval.factor[seg] + (eval.factor[seg+1]-eval.factor[seg])*t)
}
fn normalize(v: Vec3) -> Vec3 {
    let l = dist(v, [0.0;3]); if l > 0.0 { [v[0]/l, v[1]/l, v[2]/l] } else { [1.0,0.0,0.0] }
}
#[derive(Clone, Default)]
pub struct ResampleOptions { pub tangent_attr: Option<String>, pub normal_attr: Option<String>,
                             pub resolution: usize }
fn resample_impl(src: &Curves, selection: &[i32], counts: &[i32], opts: &ResampleOptions) -> Curves {
    let resolution = if opts.resolution == 0 { 16 } else { opts.resolution };
    let selected: std::collections::HashSet<i32> = selection.iter().cloned().collect();
    let mut dst = Curves { offsets: vec![0], ..Default::default() };
    let mut tangents: Vec<Vec3> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    // Per output point: (src point, factor to next src point, curve).
    let mut interp: Vec<(i32, f32, usize)> = Vec::new();
    for c in 0..src.curves_num() {
        let pts = src.points(c);
        if !selected.contains(&(c as i32)) || pts.is_empty() {
            // Copy unselected curves verbatim (defaults for new attrs).
            let start = src.offsets[c];
            dst.positions.extend_from_slice(pts);
            for i in 0..pts.len() {
                interp.push((start+i as i32, 0.0, c));
                tangents.push([1.0,0.0,0.0]); normals.push([0.0,0.0,1.0]);
            }
        } else {
            let eval = evaluate_curve(src, c, resolution);
            let lengths = cumulative_lengths(&eval.points);
            let total = *lengths.last().unwrap_or(&0.0);
            let count = get_count_input_max_one(counts[c]) as usize;
            let cyclic = src.cyclic[c];
            for k in 0..count {
                let s = if count == 1 { 0.0 }
                        else if cyclic { total * k as f32 / count as f32 }
                        else { total * k as f32 / (count-1) as f32 };
                let (pos, src_idx, factor) = sample_at(&eval, &lengths, s);
                // Tangent from a small arc-length step.
                let eps = (total * 0.001).max(1e-6);
                let ahead = sample_at(&eval, &lengths, (s+eps).min(total)).0;
                let behind = sample_at(&eval, &lengths, (s-eps).max(0.0)).0;
                let tangent = normalize([ahead[0]-behind[0], ahead[1]-behind[1], ahead[2]-behind[2]]);
                // Normal: arbitrary perpendicular (upstream uses curve normal mode).
                let up = if tangent[2].abs() < 0.9 { [0.0,0.0,1.0] } else { [0.0,1.0,0.0] };
                let normal = normalize([tangent[1]*up[2]-tangent[2]*up[1],
                                        tangent[2]*up[0]-tangent[0]*up[2],
                                        tangent[0]*up[1]-tangent[1]*up[0]]);
                dst.positions.push(pos);
                interp.push((src_idx, factor, c));
                tangents.push(tangent); normals.push(normal);
            }
        }
        dst.offsets.push(dst.positions.len() as i32);
        dst.cyclic.push(src.cyclic[c]);
        dst.curve_types.push(CurveType::Poly); // resampled output is poly
    }
    dst.handle_left = dst.positions.clone();
    dst.handle_right = dst.positions.clone();
    for (name, data) in &src.point_attrs {
        let out: Vec<f32> = interp.iter().map(|&(idx, factor, c)| {
            let curve_end = src.offsets[c+1]-1;
            let next = if idx < curve_end { idx+1 }
                       else if src.cyclic[c] { src.offsets[c] } else { idx };
            data[idx as usize] + (data[next as usize]-data[idx as usize]) * factor
        }).collect();
        dst.point_attrs.push((name.clone(), out));
    }
    if let Some(name) = &opts.tangent_attr {
        for (axis, suffix) in [(0,"_x"),(1,"_y"),(2,"_z")] {
            dst.point_attrs.push((format!("{name}{suffix}"), tangents.iter().map(|t| t[axis]).collect()));
        }
    }
    if let Some(name) = &opts.normal_attr {
        for (axis, suffix) in [(0,"_x"),(1,"_y"),(2,"_z")] {
            dst.point_attrs.push((format!("{name}{suffix}"), normals.iter().map(|t| t[axis]).collect()));
        }
    }
    dst.curve_attrs = src.curve_attrs.clone();
    dst
}
pub fn resample_to_count(src: &Curves, selection: &[i32], counts: &[i32], opts: &ResampleOptions) -> Curves {
    resample_impl(src, selection, counts, opts)
}
pub fn resample_to_length(src: &Curves, selection: &[i32], segment_lengths: &[f32],
                          keep_last_segment: bool, opts: &ResampleOptions) -> Curves {
    let resolution = if opts.resolution == 0 { 16 } else { opts.resolution };
    let counts: Vec<i32> = (0..src.curves_num()).map(|c| {
        let eval = evaluate_curve(src, c, resolution);
        let total = *cumulative_lengths(&eval.points).last().unwrap_or(&0.0);
        get_count_from_length(total, segment_lengths[c], keep_last_segment)
    }).collect();
    resample_impl(src, selection, &counts, opts)
}
pub fn resample_to_evaluated(src: &Curves, selection: &[i32], opts: &ResampleOptions) -> Curves {
    let resolution = if opts.resolution == 0 { 16 } else { opts.resolution };
    let counts: Vec<i32> = (0..src.curves_num()).map(|c| {
        evaluate_curve(src, c, resolution).points.len() as i32
    }).collect();
    // Evaluated resample keeps evaluated spacing, not uniform: emulate by
    // count resample only for poly-like uniform cases is wrong, so build
    // directly from evaluated points for selected curves.
    let selected: std::collections::HashSet<i32> = selection.iter().cloned().collect();
    if selected.is_empty() { return resample_impl(src, selection, &counts, opts); }
    let mut dst = Curves { offsets: vec![0], ..Default::default() };
    let mut interp: Vec<(i32,f32,usize)> = Vec::new();
    for c in 0..src.curves_num() {
        if selected.contains(&(c as i32)) {
            let eval = evaluate_curve(src, c, resolution);
            // Drop duplicated closing point for cyclic curves.
            let take = if src.cyclic[c] && eval.points.len() > 1 { eval.points.len()-1 } else { eval.points.len() };
            for i in 0..take {
                dst.positions.push(eval.points[i]);
                interp.push((eval.src_index[i], eval.factor[i], c));
            }
        } else {
            let start = src.offsets[c];
            dst.positions.extend_from_slice(src.points(c));
            for i in 0..src.points(c).len() { interp.push((start+i as i32, 0.0, c)); }
        }
        dst.offsets.push(dst.positions.len() as i32);
        dst.cyclic.push(src.cyclic[c]);
        dst.curve_types.push(CurveType::Poly);
    }
    dst.handle_left = dst.positions.clone(); dst.handle_right = dst.positions.clone();
    for (name, data) in &src.point_attrs {
        dst.point_attrs.push((name.clone(), interp.iter().map(|&(idx,factor,c)| {
            let next = if idx < src.offsets[c+1]-1 { idx+1 } else if src.cyclic[c] { src.offsets[c] } else { idx };
            data[idx as usize] + (data[next as usize]-data[idx as usize])*factor
        }).collect()));
    }
    dst.curve_attrs = src.curve_attrs.clone();
    dst
}
#[cfg(test)] mod tests { use super::*;
    fn line() -> Curves { Curves { positions: vec![[0.,0.,0.],[3.,0.,0.],[3.,4.,0.]],
        offsets: vec![0,3], cyclic: vec![false], curve_types: vec![CurveType::Poly],
        point_attrs: vec![("w".into(), vec![0.,3.,7.])], ..Default::default() } }
    #[test] fn count_and_length() {
        let out = resample_to_count(&line(), &[0], &[8], &ResampleOptions::default());
        assert_eq!(out.positions.len(), 8);
        assert_eq!(out.positions[0], [0.,0.,0.]); assert_eq!(out.positions[7], [3.,4.,0.]);
        // Uniform spacing: consecutive distances equal (total length 7).
        let d = |a:Vec3,b:Vec3| dist(a,b);
        assert!((d(out.positions[0],out.positions[1]) - 1.0).abs() < 1e-5);
        let by_len = resample_to_length(&line(), &[0], &[1.0], false, &ResampleOptions::default());
        assert_eq!(by_len.positions.len(), 8);
        assert_eq!(get_count_from_length(0.1, 1.0, false), 1);
        assert_eq!(get_count_from_length(0.1, 1.0, true), 2);
    }
}
