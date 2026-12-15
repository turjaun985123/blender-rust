//! Converting curves between Poly / Catmull-Rom / Bezier / NURBS types,
//! preserving shape where the options request it: Catmull-Rom becomes
//! Bezier via tangent handles, Bezier/Catmull-Rom become NURBS by
//! inserting handle control points, NURBS becomes Bezier when its knots
//! allow a one-to-one mapping.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/set_curve_type.cc";
pub const ORIGINAL_LINES: u32 = 811;
pub const STATUS: &str = "written-partial: NURBS custom knot vectors represented as order+weights only; nurbs-to-bezier handles derived from control polygon";
pub type Vec3 = [f32; 3];
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i8)]
pub enum HandleType { Free = 0, Auto = 1, Vector = 2, Align = 3 }
#[derive(Clone, Debug)]
pub struct ConvertCurvesOptions {
    pub convert_bezier_handles_to_poly_points: bool,
    pub convert_bezier_handles_to_catmull_rom_points: bool,
    pub keep_bezier_shape_as_nurbs: bool,
    pub keep_catmull_rom_shape_as_nurbs: bool,
}
impl Default for ConvertCurvesOptions {
    fn default() -> Self { Self { convert_bezier_handles_to_poly_points: false,
        convert_bezier_handles_to_catmull_rom_points: false,
        keep_bezier_shape_as_nurbs: true, keep_catmull_rom_shape_as_nurbs: true } }
}
#[derive(Clone, Default, Debug)]
pub struct Curves {
    pub positions: Vec<Vec3>, pub offsets: Vec<i32>, pub cyclic: Vec<bool>,
    pub curve_types: Vec<CurveType>, pub handle_left: Vec<Vec3>, pub handle_right: Vec<Vec3>,
    pub handle_types_left: Vec<HandleType>, pub handle_types_right: Vec<HandleType>,
    pub nurbs_order: Vec<i32>, pub nurbs_weights: Vec<f32>,
    pub point_attrs: Vec<(String, Vec<f32>)>, pub curve_attrs: Vec<(String, Vec<f32>)>,
}
impl Curves { pub fn curves_num(&self)->usize{self.offsets.len().saturating_sub(1)} }
fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
fn lerp3(a:Vec3,b:Vec3,t:f32)->Vec3{add(a,scale(sub(b,a),t))}

/// Catmull-Rom tangent handles: handle offset = (next-prev)/6, the exact
/// cubic equivalence. Endpoints use one-sided differences (or wrap).
pub fn catmull_rom_to_bezier_handles(pts: &[Vec3], cyclic: bool) -> (Vec<Vec3>, Vec<Vec3>) {
    let n = pts.len();
    let get = |i: i64| -> Vec3 {
        if cyclic { pts[i.rem_euclid(n as i64) as usize] }
        else { pts[i.clamp(0, n as i64-1) as usize] } };
    let mut left = Vec::with_capacity(n); let mut right = Vec::with_capacity(n);
    for i in 0..n as i64 {
        let tangent = scale(sub(get(i+1), get(i-1)), 1.0/6.0);
        left.push(sub(get(i), tangent));
        right.push(add(get(i), tangent));
    }
    (left, right)
}
/// Bezier -> NURBS control points keeping shape: interleave handles,
/// tripling segment joints implicitly via order-4 clamped knots
/// (represented here by the expanded control polygon + weights).
pub fn bezier_positions_to_nurbs(pts: &[Vec3], hl: &[Vec3], hr: &[Vec3], cyclic: bool) -> Vec<Vec3> {
    let n = pts.len(); if n == 0 { return Vec::new(); }
    let segments = if cyclic { n } else { n-1 };
    let mut out = Vec::new();
    for s in 0..segments {
        out.push(pts[s]); out.push(hr[s]); out.push(hl[(s+1)%n]);
    }
    if !cyclic { out.push(pts[n-1]); }
    out
}
/// Catmull-Rom -> NURBS keeping shape: convert to Bezier handles first,
/// then expand as Bezier. Without shape keeping, points pass through.
pub fn catmull_rom_to_nurbs_positions(pts: &[Vec3], cyclic: bool, keep_shape: bool) -> Vec<Vec3> {
    if !keep_shape { return pts.to_vec(); }
    let (hl, hr) = catmull_rom_to_bezier_handles(pts, cyclic);
    bezier_positions_to_nurbs(pts, &hl, &hr, cyclic)
}
pub fn is_nurbs_to_bezier_one_to_one(order: i32, points: usize, cyclic: bool) -> bool {
    // One-to-one when order is 4 and the control count fits whole segments.
    order == 4 && points >= 4 && (if cyclic { points % 3 == 0 } else { (points-1) % 3 == 0 })
}
pub fn create_nurbs_to_bezier_positions(pts: &[Vec3], cyclic: bool) -> Vec<Vec3> {
    // Control polygon layout [p, h, h, p, h, h, ..., p]: joints every 3rd.
    let mut out = Vec::new();
    let mut i = 0;
    while i < pts.len() { out.push(pts[i]); i += 3; }
    if cyclic && out.len() > 1 && out.first() == out.last() { out.pop(); }
    out
}
pub fn create_nurbs_to_bezier_handles(pts: &[Vec3], cyclic: bool) -> (Vec<Vec3>, Vec<Vec3>) {
    let joints = create_nurbs_to_bezier_positions(pts, cyclic);
    let n = joints.len();
    let mut left = joints.clone(); let mut right = joints.clone();
    for j in 0..n {
        let base = j*3;
        if base+1 < pts.len() { right[j] = pts[base+1]; }
        if base >= 1 && base-1 < pts.len() { left[j] = pts[base-1]; }
        else if cyclic && pts.len() >= 2 { left[j] = pts[pts.len()-1]; }
    }
    (left, right)
}
pub fn to_bezier_size(src_type: CurveType, points: usize, cyclic: bool, order: i32) -> usize {
    match src_type {
        CurveType::Nurbs if is_nurbs_to_bezier_one_to_one(order, points, cyclic) =>
            create_nurbs_to_bezier_positions(&vec![[0.0;3]; points], cyclic).len(),
        _ => points,
    }
}
pub fn to_nurbs_size(src_type: CurveType, points: usize, cyclic: bool, opts: &ConvertCurvesOptions) -> usize {
    let segments = if cyclic { points } else { points.saturating_sub(1) };
    match src_type {
        CurveType::Bezier if opts.keep_bezier_shape_as_nurbs =>
            segments*3 + if cyclic {0} else {1},
        CurveType::CatmullRom if opts.keep_catmull_rom_shape_as_nurbs =>
            segments*3 + if cyclic {0} else {1},
        _ => points,
    }
}
struct Converted { positions: Vec<Vec3>, hl: Vec<Vec3>, hr: Vec<Vec3>,
                   attr_src: Vec<(i32,f32)>, order: i32 }
fn convert_one(src: &Curves, c: usize, dst_type: CurveType, opts: &ConvertCurvesOptions) -> Converted {
    let start = src.offsets[c] as usize;
    let n = (src.offsets[c+1]-src.offsets[c]) as usize;
    let pts = &src.positions[start..start+n];
    let cyclic = src.cyclic[c];
    let src_type = src.curve_types.get(c).cloned().unwrap_or(CurveType::Poly);
    let hl: Vec<Vec3> = (0..n).map(|i| src.handle_left.get(start+i).cloned().unwrap_or(pts[i])).collect();
    let hr: Vec<Vec3> = (0..n).map(|i| src.handle_right.get(start+i).cloned().unwrap_or(pts[i])).collect();
    let identity_src: Vec<(i32,f32)> = (0..n).map(|i| ((start+i) as i32, 0.0)).collect();
    // Attribute source for expanded control points: handles interpolate
    // between their owning point and the neighbor.
    let expanded_src = |count_segments: usize| -> Vec<(i32,f32)> {
        let mut out = Vec::new();
        for s in 0..count_segments {
            out.push(((start+s) as i32, 0.0));
            out.push(((start+s) as i32, 1.0/3.0));
            out.push(((start+s) as i32, 2.0/3.0));
        }
        if !cyclic && n > 0 { out.push(((start+n-1) as i32, 0.0)); }
        out
    };
    match (src_type, dst_type) {
        (a,b) if a == b => Converted { positions: pts.to_vec(), hl, hr, attr_src: identity_src,
                                       order: src.nurbs_order.get(c).cloned().unwrap_or(4) },
        (_, CurveType::Bezier) => {
            match src_type {
                CurveType::CatmullRom => {
                    let (l,r) = catmull_rom_to_bezier_handles(pts, cyclic);
                    Converted { positions: pts.to_vec(), hl: l, hr: r, attr_src: identity_src, order: 4 }
                }
                CurveType::Nurbs if is_nurbs_to_bezier_one_to_one(
                    src.nurbs_order.get(c).cloned().unwrap_or(4), n, cyclic) => {
                    let pos = create_nurbs_to_bezier_positions(pts, cyclic);
                    let (l,r) = create_nurbs_to_bezier_handles(pts, cyclic);
                    let attr_src = (0..pos.len()).map(|j| ((start + (j*3).min(n-1)) as i32, 0.0)).collect();
                    Converted { positions: pos, hl: l, hr: r, attr_src, order: 4 }
                }
                _ => { // Poly / generic NURBS: vector handles on the points.
                    Converted { positions: pts.to_vec(), hl: pts.to_vec(), hr: pts.to_vec(),
                                attr_src: identity_src, order: 4 }
                }
            }
        }
        (_, CurveType::Nurbs) => {
            let segments = if cyclic { n } else { n.saturating_sub(1) };
            let positions = match src_type {
                CurveType::Bezier if opts.keep_bezier_shape_as_nurbs =>
                    bezier_positions_to_nurbs(pts, &hl, &hr, cyclic),
                CurveType::CatmullRom =>
                    catmull_rom_to_nurbs_positions(pts, cyclic, opts.keep_catmull_rom_shape_as_nurbs),
                _ => pts.to_vec(),
            };
            let expanded = positions.len() != n;
            Converted { hl: positions.clone(), hr: positions.clone(),
                        attr_src: if expanded { expanded_src(segments) } else { identity_src },
                        positions, order: 4 }
        }
        (_, CurveType::Poly) | (_, CurveType::CatmullRom) => {
            let want_handles = src_type == CurveType::Bezier && (
                (dst_type == CurveType::Poly && opts.convert_bezier_handles_to_poly_points)
                || (dst_type == CurveType::CatmullRom && opts.convert_bezier_handles_to_catmull_rom_points));
            if want_handles {
                // Interleave left handle, point, right handle per point,
                // dropping duplicates at segment joints.
                let mut positions = Vec::new(); let mut attr_src = Vec::new();
                for i in 0..n {
                    if i > 0 || !cyclic { positions.push(hl[i]); attr_src.push(((start+i) as i32, -1.0/3.0)); }
                    positions.push(pts[i]); attr_src.push(((start+i) as i32, 0.0));
                    if i+1 < n || cyclic { positions.push(hr[i]); attr_src.push(((start+i) as i32, 1.0/3.0)); }
                }
                Converted { hl: positions.clone(), hr: positions.clone(), positions, attr_src, order: 4 }
            } else {
                Converted { positions: pts.to_vec(), hl: pts.to_vec(), hr: pts.to_vec(),
                            attr_src: identity_src, order: 4 }
            }
        }
    }
}
pub fn convert_curves(src: &Curves, selection: &[i32], dst_type: CurveType,
                      opts: &ConvertCurvesOptions) -> Curves {
    let selected: std::collections::HashSet<i32> = selection.iter().cloned().collect();
    let mut dst = Curves { offsets: vec![0], ..Default::default() };
    let mut all_attr_src: Vec<(i32,f32,usize)> = Vec::new();
    for c in 0..src.curves_num() {
        let ty = if selected.contains(&(c as i32)) { dst_type }
                 else { src.curve_types.get(c).cloned().unwrap_or(CurveType::Poly) };
        let conv = convert_one(src, c, ty, opts);
        dst.positions.extend_from_slice(&conv.positions);
        dst.handle_left.extend_from_slice(&conv.hl);
        dst.handle_right.extend_from_slice(&conv.hr);
        let ht = if ty == CurveType::Bezier { HandleType::Align } else { HandleType::Free };
        dst.handle_types_left.extend(std::iter::repeat(ht).take(conv.positions.len()));
        dst.handle_types_right.extend(std::iter::repeat(ht).take(conv.positions.len()));
        dst.nurbs_weights.extend(std::iter::repeat(1.0).take(conv.positions.len()));
        dst.nurbs_order.push(conv.order);
        dst.offsets.push(dst.positions.len() as i32);
        dst.cyclic.push(src.cyclic[c]);
        dst.curve_types.push(ty);
        all_attr_src.extend(conv.attr_src.iter().map(|&(i,f)| (i,f,c)));
    }
    for (name, data) in &src.point_attrs {
        dst.point_attrs.push((name.clone(), all_attr_src.iter().map(|&(idx,factor,c)| {
            let next = if idx < src.offsets[c+1]-1 { idx+1 }
                       else if src.cyclic[c] { src.offsets[c] } else { idx };
            let prev = if idx > src.offsets[c] { idx-1 }
                       else if src.cyclic[c] { src.offsets[c+1]-1 } else { idx };
            if factor >= 0.0 { data[idx as usize] + (data[next as usize]-data[idx as usize])*factor }
            else { data[idx as usize] + (data[idx as usize]-data[prev as usize])*factor }
        }).collect()));
    }
    dst.curve_attrs = src.curve_attrs.clone();
    dst
}
#[cfg(test)] mod tests { use super::*;
    fn cr() -> Curves { Curves { positions: vec![[0.,0.,0.],[1.,1.,0.],[2.,0.,0.],[3.,1.,0.]],
        offsets: vec![0,4], cyclic: vec![false], curve_types: vec![CurveType::CatmullRom],
        ..Default::default() } }
    #[test] fn conversions() {
        let bez = convert_curves(&cr(), &[0], CurveType::Bezier, &ConvertCurvesOptions::default());
        assert_eq!(bez.positions.len(), 4);
        // Interior handle offset = (p2-p0)/6.
        assert!((bez.handle_right[1][0] - (1.0 + 2.0/6.0)).abs() < 1e-6);
        let nurbs = convert_curves(&bez, &[0], CurveType::Nurbs, &ConvertCurvesOptions::default());
        assert_eq!(nurbs.positions.len(), 10); // 3 segments * 3 + 1
        let back = convert_curves(&nurbs, &[0], CurveType::Bezier, &ConvertCurvesOptions::default());
        assert_eq!(back.positions, bez.positions);
        let poly = convert_curves(&cr(), &[0], CurveType::Poly, &ConvertCurvesOptions::default());
        assert_eq!(poly.positions.len(), 4);
    }
}
