// Curve simplification by Ramer-Douglas-Peucker over a generic attribute:
// a point is kept when its value deviates from the value interpolated
// (by positional projection) between the range endpoints by > epsilon.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/simplify_curves.cc";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written";
pub type Vec3 = [f32; 3];
pub trait Interpolate: Copy {
    fn lerp(self, other: Self, t: f32) -> Self;
    fn distance(self, other: Self) -> f32;
}
impl Interpolate for f32 {
    fn lerp(self, o: Self, t: f32) -> Self { self + (o - self) * t }
    fn distance(self, o: Self) -> f32 { (self - o).abs() }
}
impl Interpolate for [f32; 2] {
    fn lerp(self, o: Self, t: f32) -> Self { [self[0].lerp(o[0],t), self[1].lerp(o[1],t)] }
    fn distance(self, o: Self) -> f32 { ((self[0]-o[0]).powi(2)+(self[1]-o[1]).powi(2)).sqrt() }
}
impl Interpolate for Vec3 {
    fn lerp(self, o: Self, t: f32) -> Self { [self[0].lerp(o[0],t), self[1].lerp(o[1],t), self[2].lerp(o[2],t)] }
    fn distance(self, o: Self) -> f32 { ((self[0]-o[0]).powi(2)+(self[1]-o[1]).powi(2)+(self[2]-o[2]).powi(2)).sqrt() }
}
pub fn perpendicular_distance<T: Interpolate>(positions: &[Vec3], data: &[T],
                                              first: usize, last: usize, index: usize) -> f32 {
    let ray = [positions[last][0]-positions[first][0],
               positions[last][1]-positions[first][1],
               positions[last][2]-positions[first][2]];
    let ray2 = ray[0]*ray[0]+ray[1]*ray[1]+ray[2]*ray[2];
    let lambda = if ray2 == 0.0 { 0.0 } else {
        (ray[0]*(positions[index][0]-positions[first][0])
       + ray[1]*(positions[index][1]-positions[first][1])
       + ray[2]*(positions[index][2]-positions[first][2])) / ray2
    };
    data[index].distance(data[first].lerp(data[last], lambda))
}
/// Iterative RDP on `range`; marks `points_to_delete` inside the range.
pub fn ramer_douglas_peucker<T: Interpolate>(range: std::ops::Range<usize>, positions: &[Vec3],
                                             epsilon: f32, data: &[T], points_to_delete: &mut [bool]) {
    for d in &mut points_to_delete[range.clone()] { *d = false; }
    let mut stack = vec![range];
    while let Some(sub) = stack.pop() {
        if sub.end - sub.start < 3 { continue; }
        let (mut max_dist, mut max_rel) = (-1.0f32, 0usize);
        for i in sub.start+1..sub.end-1 {
            let dist = perpendicular_distance(positions, data, sub.start, sub.end-1, i);
            if dist > max_dist { max_dist = dist; max_rel = i - sub.start; }
        }
        if max_dist > epsilon {
            stack.push(sub.start..sub.start+max_rel+1);
            stack.push(sub.start+max_rel..sub.end);
        } else {
            for d in &mut points_to_delete[sub.start+1..sub.end-1] { *d = true; }
        }
    }
}
fn find_ranges(mask: &[bool], value: bool) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new(); let mut start = None;
    for (i, &v) in mask.iter().enumerate() {
        match (v == value, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => { out.push(s..i); start = None; }
            _ => {}
        }
    }
    if let Some(s) = start { out.push(s..mask.len()); } out
}
/// Simplify one curve; `points_to_delete` pre-marks the selected ranges.
pub fn curve_simplify<T: Interpolate>(positions: &[Vec3], cyclic: bool, epsilon: f32,
                                      data: &[T], points_to_delete: &mut [bool]) {
    for range in find_ranges(points_to_delete, true) {
        ramer_douglas_peucker(range, positions, epsilon, data, points_to_delete);
    }
    let n = positions.len();
    if cyclic && n > 2 {
        // Closing segment: last point judged against (second-last -> first).
        if perpendicular_distance(positions, data, n-2, 0, n-1) <= epsilon {
            points_to_delete[n-1] = true;
        }
    }
}
/// Whole-curves entry: returns indices of points to delete.
/// Non-positive epsilon deletes nothing; unselected curves untouched.
pub fn simplify_curve_attribute<T: Interpolate>(positions: &[Vec3], curves_selection: &[i32],
    points_by_curve: &[i32], cyclic: &[bool], epsilon: f32, data: &[T]) -> Vec<i32> {
    let mut delete = vec![false; positions.len()];
    if epsilon <= 0.0 { return Vec::new(); }
    for &c in curves_selection {
        let range = points_by_curve[c as usize] as usize..points_by_curve[c as usize+1] as usize;
        for d in &mut delete[range.clone()] { *d = true; }
        let (pos, dat) = (&positions[range.clone()], &data[range.clone()]);
        let mut local = delete[range.clone()].to_vec();
        curve_simplify(pos, cyclic[c as usize], epsilon, dat, &mut local);
        delete[range].copy_from_slice(&local);
    }
    delete.iter().enumerate().filter(|(_, &d)| d).map(|(i, _)| i as i32).collect()
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn straight_line_collapses_spike_kept() {
        let pos: Vec<Vec3> = (0..5).map(|i| [i as f32, 0., 0.]).collect();
        let flat = pos.clone();
        assert_eq!(simplify_curve_attribute(&pos, &[0], &[0,5], &[false], 0.01, &flat), vec![1,2,3]);
        // Tent, not lone spike: flanks pass through points 1/3 exactly, so
        // RDP deletes them; a lone spike would keep them (deviation ~0.447).
        let spiked: Vec<Vec3> = vec![[0.,0.,0.],[1.,0.5,0.],[2.,1.,0.],[3.,0.5,0.],[4.,0.,0.]];
        assert_eq!(simplify_curve_attribute(&spiked, &[0], &[0,5], &[false], 0.01, &spiked), vec![1,3]);
        assert!(simplify_curve_attribute(&pos, &[0], &[0,5], &[false], 0.0, &flat).is_empty());
    }
}
