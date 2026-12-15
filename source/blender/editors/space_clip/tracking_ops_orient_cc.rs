//! Rust port of `source/blender/editors/space_clip/tracking_ops_orient.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops_orient.cc";
pub const ORIGINAL_LINES: u32 = 859;
pub const STATUS: &str = "written-partial: scene camera/object matrix application is external; bundle geometry (origin/plane/axis/scale) ported over stand-ins";

pub const OPERATORS: &[(&str, &str)] = &[("CLIP_OT_set_origin", "Set Origin"),
    ("CLIP_OT_set_plane", "Set Plane"), ("CLIP_OT_set_axis", "Set Axis"),
    ("CLIP_OT_set_scale", "Set Scale"), ("CLIP_OT_set_solution_scale", "Set Solution Scale"),
    ("CLIP_OT_apply_solution_scale", "Apply Solution Scale")];
pub const PLANE_ITEMS: &[(i32, &str)] = &[(0, "FLOOR"), (1, "WALL")];
pub const AXIS_ITEMS: &[(i32, &str)] = &[(0, "X"), (1, "Y")];
pub type Vec3 = [f32; 3];
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Vec3) -> Option<Vec3> { let l = length(a);
    if l > 1e-8 { Some(scale(a, 1.0 / l)) } else { None } }
#[derive(Clone, Debug)]
pub struct Bundle { pub pos: Vec3, pub selected: bool, pub has_bundle: bool }
pub fn count_selected_bundles(bundles: &[Bundle]) -> usize {
    bundles.iter().filter(|b| b.selected && b.has_bundle).count() }
/// Poll shared by orientation operators: solved reconstruction + selection.
pub fn set_orientation_poll(has_solution: bool, bundles: &[Bundle], min: usize) -> bool {
    has_solution && count_selected_bundles(bundles) >= min }
fn selected(bundles: &[Bundle]) -> Vec<Vec3> {
    bundles.iter().filter(|b| b.selected && b.has_bundle).map(|b| b.pos).collect() }
/// Origin offset: median (per component) or mean of selected bundles;
/// applying it translates every bundle so the origin sits at zero.
pub fn set_origin_exec(bundles: &mut [Bundle], use_median: bool) -> Option<Vec3> {
    let pts = selected(bundles); if pts.is_empty() { return None; }
    let origin = if use_median {
        let mut o = [0.0; 3];
        for c in 0..3 { let mut v: Vec<f32> = pts.iter().map(|p| p[c]).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            o[c] = v[v.len() / 2]; } o
    } else { scale(pts.iter().fold([0.0; 3], |acc, p| add(acc, *p)), 1.0 / pts.len() as f32) };
    for b in bundles.iter_mut() { if b.has_bundle { b.pos = sub(b.pos, origin); } }
    Some(origin)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaneKind { Floor = 0, Wall = 1 }
/// Rotation basis from 3 bundles: floor makes their normal +Z, wall makes
/// it -Y (facing the camera). Returns orthonormal (x, y, z) axes.
pub fn set_plane_exec(bundles: &[Bundle], plane: PlaneKind) -> Option<[Vec3; 3]> {
    let pts = selected(bundles); if pts.len() < 3 { return None; }
    let n = normalize(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))?;
    let x = normalize(sub(pts[1], pts[0]))?;
    match plane {
        PlaneKind::Floor => { let y = cross(n, x); Some([x, y, n]) }
        PlaneKind::Wall => { let z = normalize(cross(x, scale(n, -1.0)))?; Some([x, scale(n, -1.0), z]) }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AxisKind { X = 0, Y = 1 }
/// Direction between the first two selected bundles, to align to an axis.
pub fn set_axis_exec(bundles: &[Bundle], _axis: AxisKind) -> Option<Vec3> {
    let pts = selected(bundles); if pts.len() < 2 { return None; }
    normalize(sub(pts[1], pts[0]))
}
/// Scale factor so the distance between two selected bundles becomes
/// `distance`; applying it scales all bundles (and camera, externally).
pub fn do_set_scale(bundles: &mut [Bundle], distance: f32) -> Option<f32> {
    let pts = selected(bundles); if pts.len() < 2 || distance <= 0.0 { return None; }
    let cur = length(sub(pts[1], pts[0])); if cur <= 1e-8 { return None; }
    let f = distance / cur;
    for b in bundles.iter_mut() { if b.has_bundle { b.pos = scale(b.pos, f); } }
    Some(f)
}
/// Solution scale is stored on the reconstruction; apply bakes it in.
#[derive(Clone, Copy, Debug)]
pub struct SolutionScale { pub scale: f32 }
pub fn set_solution_scale_exec(s: &mut SolutionScale, distance: f32, current: f32) -> bool {
    if distance <= 0.0 || current <= 1e-8 { return false; }
    s.scale = distance / current; true
}
pub fn apply_solution_scale_exec(bundles: &mut [Bundle], s: &mut SolutionScale) -> f32 {
    let f = s.scale;
    for b in bundles.iter_mut() { if b.has_bundle { b.pos = scale(b.pos, f); } }
    s.scale = 1.0; f
}
pub fn set_solution_scale_poll(has_solution: bool) -> bool { has_solution }
#[cfg(test)]
mod tests { use super::*;
    fn b(x: f32, y: f32, z: f32) -> Bundle { Bundle { pos: [x, y, z], selected: true, has_bundle: true } }
    #[test] fn origin_plane_axis_scale() {
        let mut bs = vec![b(1.0,0.0,0.0), b(3.0,0.0,0.0), b(1.0,2.0,0.0)];
        assert!(set_orientation_poll(true, &bs, 3));
        let basis = set_plane_exec(&bs, PlaneKind::Floor).unwrap();
        assert!((basis[2][2] - 1.0).abs() < 1e-6);
        assert_eq!(set_axis_exec(&bs, AxisKind::X), Some([1.0, 0.0, 0.0]));
        assert_eq!(do_set_scale(&mut bs, 4.0), Some(2.0));
        let o = set_origin_exec(&mut bs, false).unwrap();
        assert!(o[0] > 0.0);
        let mut s = SolutionScale { scale: 1.0 };
        assert!(set_solution_scale_exec(&mut s, 10.0, 5.0));
        assert_eq!(apply_solution_scale_exec(&mut bs, &mut s), 2.0);
        assert_eq!(s.scale, 1.0);
    }
}
