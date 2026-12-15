//! Helper functions for Freestyle style-module writing. The pure
//! geometry/iteration helpers are implemented genuinely over stand-in
//! stroke/vertex types; the `_freestyle` kernel re-exports
//! (ContextFunctions, getCurrentScene, integrate) and the two helpers
//! that drive kernel objects (get_strokes via Operators,
//! get_chain_length via the chaining iterator) are the named omissions.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/modules/freestyle/utils.py";
pub const ORIGINAL_LINES: u32 = 682;
pub const STATUS: &str = "written-partial: _freestyle kernel (ContextFunctions/getCurrentScene/integrate re-exports, Operators.get_stroke*, chaining-iterator drive in get_chain_length)";

/// `__all__`, complete, in source order.
pub const ALL: &[&str] = &[
    "angle_x_normal", "bound", "bounding_box", "BoundingBox", "ContextFunctions",
    "curvature_from_stroke_vertex", "find_matching_vertex", "get_chain_length",
    "get_object_name", "get_strokes", "get_test_stroke", "getCurrentScene",
    "integrate", "is_poly_clockwise", "iter_distance_along_stroke",
    "iter_distance_from_camera", "iter_distance_from_object", "iter_material_value",
    "iter_t2d_along_stroke", "material_from_fedge", "normal_at_I0D", "pairwise",
    "phase_to_direction", "rgb_to_bw", "simplify", "stroke_curvature",
    "stroke_normal", "StrokeCollector", "tripplewise",
];

pub const IMPORTS: &[(&str, &[&str])] = &[
    ("_freestyle", &["ContextFunctions", "getCurrentScene", "integrate"]),
    ("freestyle.types", &["Interface0DIterator", "Stroke", "StrokeShader",
        "StrokeVertexIterator", "Operators"]),
    ("mathutils", &["Vector"]),
    ("functools", &["lru_cache", "namedtuple"]),
    ("math", &["cos", "sin", "pi", "atan2"]),
    ("itertools", &["tee", "compress"]),
];

/// 2D point stand-in for mathutils.Vector (x, y).
pub type Vec2 = [f64; 2];
/// 3D point stand-in.
pub type Vec3 = [f64; 3];

fn sub2(a: Vec2, b: Vec2) -> Vec2 { [a[0] - b[0], a[1] - b[1]] }
fn len2(a: Vec2) -> f64 { (a[0] * a[0] + a[1] * a[1]).sqrt() }
fn len3(a: Vec3) -> f64 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
/// mathutils Vector.orthogonal(): (-y, x).
fn orthogonal(a: Vec2) -> Vec2 { [-a[1], a[0]] }
fn normalized2(a: Vec2) -> Vec2 {
    let l = len2(a);
    if l == 0.0 { [0.0, 0.0] } else { [a[0] / l, a[1] / l] }
}

/// Named-tuple primitive storing lower/upper bounds (e.g. thickness).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundedProperty {
    pub min: f64,
    pub max: f64,
    pub delta: f64,
}

impl BoundedProperty {
    /// delta defaults to abs(max - min).
    pub fn new(minimum: f64, maximum: f64, delta: Option<f64>) -> Self {
        BoundedProperty { min: minimum, max: maximum,
            delta: delta.unwrap_or_else(|| (maximum - minimum).abs()) }
    }
    pub fn interpolate(&self, val: f64) -> f64 {
        let result = (self.max - val) / self.delta;
        1.0 - bound(0.0, result, 1.0)
    }
}

/// Convert rgb to a bw intensity value.
pub fn rgb_to_bw(r: f64, g: f64, b: f64) -> f64 {
    0.35 * r + 0.45 * g + 0.2 * b
}

/// x bounded by minimum and maximum: min(max(x, lower), higher).
pub fn bound(lower: f64, x: f64, higher: f64) -> f64 {
    if x <= lower { lower } else if x >= higher { higher } else { x }
}

/// True if the stroke (polyline points) is oriented clockwise.
/// The closing segment counts only when first/last differ by > 1e-3.
pub fn is_poly_clockwise(points: &[Vec2]) -> bool {
    if points.len() < 2 { return false; }
    let mut v: f64 = pairwise(points).iter()
        .map(|(v1, v2)| (v2[0] - v1[0]) * (v1[1] + v2[1])).sum();
    let (v1, v2) = (points[0], points[points.len() - 1]);
    if len2(sub2(v1, v2)) > 1e-3 {
        v += (v2[0] - v1[0]) * (v1[1] + v2[1]);
    }
    v > 0.0
}

/// Material stand-in: diffuse/specular/line RGBA, shininess, priority.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub diffuse: [f64; 4],
    pub specular: [f64; 4],
    pub line: [f64; 4],
    pub shininess: f64,
    pub priority: i32,
}

/// FEdge stand-in for material selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FEdge {
    pub is_smooth: bool,
    pub material: Material,
    pub material_right: Material,
    pub material_left: Material,
}

/// Diffuse material of an FEdge: smooth edges use their material;
/// sharp edges pick right vs left by line-color priority (right only
/// when strictly higher).
pub fn material_from_fedge(fe: Option<&FEdge>) -> Option<Material> {
    let fe = fe?;
    if fe.is_smooth {
        Some(fe.material)
    } else if fe.material_right.priority > fe.material_left.priority {
        Some(fe.material_right)
    } else {
        Some(fe.material_left)
    }
}

/// Object name of the first vertex's fedge viewshape, if any.
/// (get_object_name over stand-ins: pass the resolved name or None.)
pub fn get_object_name(first_fedge_viewshape_name: Option<&str>) -> Option<&str> {
    first_fedge_viewshape_name
}

/// (min, max) coordinates of the stroke's vertices.
pub fn bounding_box(points: &[Vec2]) -> (Vec2, Vec2) {
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for p in points {
        for i in 0..2 {
            if p[i] < min[i] { min[i] = p[i]; }
            if p[i] > max[i] { max[i] = p[i]; }
        }
    }
    (min, max)
}

/// Normal at vertex `index` of a polyline, using actual point data:
/// single-vertex corner case gives (0,0); ends use the sole segment;
/// interior uses prev->next. Orthogonal, normalized.
pub fn normal_at(points: &[Vec2], index: usize) -> Vec2 {
    let n = points.len();
    if n <= 1 { return [0.0, 0.0]; }
    let (a, b) = if index == 0 {
        (points[0], points[1])
    } else if index >= n - 1 {
        (points[n - 2], points[n - 1])
    } else {
        (points[index - 1], points[index + 1])
    };
    normalized2(orthogonal(sub2(b, a)))
}

/// Unsigned angle between the point's normal and the X axis, radians.
pub fn angle_x_normal(points: &[Vec2], index: usize) -> f64 {
    let normal = normal_at(points, index);
    normal[1].atan2(normal[0]).abs()
}

/// 3D curvature of a stroke vertex from its two SVertex curvature
/// tuples (index 4), interpolated by t2d; None if both are missing.
pub fn curvature_from_stroke_vertex(
    c1: Option<[f64; 5]>, c2: Option<[f64; 5]>, t2d: f64,
) -> Option<f64> {
    match (c1, c2) {
        (None, None) => None,
        (None, Some(c)) => Some(c[4]),
        (Some(c), None) => Some(c[4]),
        (Some(a), Some(b)) => Some(a[4] + t2d * (b[4] - a[4])),
    }
}

/// (phase, direction) pairs: phase i/(length-1), direction
/// (cos 2pi*phase, sin 2pi*phase). Source is lru_cached (maxsize 32).
pub fn phase_to_direction(length: usize) -> Vec<(f64, Vec2)> {
    (0..length).map(|i| {
        let phase = i as f64 / (length - 1) as f64;
        let a = 2.0 * std::f64::consts::PI * phase;
        (phase, [a.cos(), a.sin()])
    }).collect()
}

/// Square distance between point p and segment p1-p2.
pub fn get_square_segment_distance(p: Vec2, p1: Vec2, p2: Vec2) -> f64 {
    let (mut x, mut y) = (p1[0], p1[1]);
    let (dx, dy) = (p2[0] - p1[0], p2[1] - p1[1]);
    if dx != 0.0 || dy != 0.0 {
        let t = ((p[0] - x) * dx + (p[1] - y) * dy) / (dx * dx + dy * dy);
        if t > 1.0 {
            x = p2[0]; y = p2[1];
        } else if t > 0.0 {
            x += dx * t; y += dy * t;
        }
    }
    let (dx, dy) = (p[0] - x, p[1] - y);
    dx * dx + dy * dy
}

/// Douglas-Peucker simplification (squared tolerance), iterative with
/// explicit stacks as in the source.
pub fn simplify_douglas_peucker(points: &[Vec2], sq_tolerance: f64) -> Vec<Vec2> {
    let length = points.len();
    if length <= 2 { return points.to_vec(); }
    let mut markers = vec![false; length];
    markers[0] = true;
    markers[length - 1] = true;
    let mut first_stack: Vec<usize> = Vec::new();
    let mut last_stack: Vec<usize> = Vec::new();
    let mut first = 0usize;
    let mut last = length - 1;
    loop {
        let mut max_sqdist = 0.0;
        let mut index = first;
        for i in first..last {
            let sqdist = get_square_segment_distance(points[i], points[first], points[last]);
            if sqdist > max_sqdist {
                index = i;
                max_sqdist = sqdist;
            }
        }
        if max_sqdist > sq_tolerance {
            markers[index] = true;
            first_stack.push(first);
            last_stack.push(index);
            first_stack.push(index);
            last_stack.push(last);
        }
        match (first_stack.pop(), last_stack.pop()) {
            (Some(f), Some(l)) if l != 0 => { first = f; last = l; }
            _ => break,
        }
    }
    points.iter().zip(&markers).filter(|(_, m)| **m).map(|(p, _)| *p).collect()
}

/// Simplify with (unsquared) tolerance: maximum allowed deviation.
pub fn simplify(points: &[Vec2], tolerance: f64) -> Vec<Vec2> {
    simplify_douglas_peucker(points, tolerance * tolerance)
}

/// Bounding box of two 2D vectors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingBox {
    pub minimum: Vec2,
    pub maximum: Vec2,
    pub size: usize,
    pub corners: (Vec2, Vec2),
}

impl BoundingBox {
    pub fn new(minimum: Vec2, maximum: Vec2) -> Self {
        BoundingBox { minimum, maximum, size: 2, corners: (minimum, maximum) }
    }
    pub fn from_sequence(sequence: &[Vec2]) -> Self {
        let (min, max) = bounding_box(sequence);
        BoundingBox::new(min, max)
    }
    /// True if self is inside other.
    pub fn inside(&self, other: &BoundingBox) -> bool {
        self.minimum[0] >= other.minimum[0] && self.minimum[1] >= other.minimum[1]
            && self.maximum[0] <= other.maximum[0] && self.maximum[1] <= other.maximum[1]
    }
    pub fn repr(&self) -> String {
        format!("BoundingBox({:?}, {:?})", self.minimum, self.maximum)
    }
}

/// StrokeShader that collects and stores stroke objects (here, their
/// point lists).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeCollector {
    pub strokes: Vec<Vec<Vec2>>,
}

impl StrokeCollector {
    pub fn new() -> Self { StrokeCollector { strokes: Vec::new() } }
    pub fn shade(&mut self, stroke: Vec<Vec2>) { self.strokes.push(stroke); }
}

/// First candidate whose id matches, or None (find_matching_vertex).
pub fn find_matching_vertex<'a, T>(id: i64, candidates: &'a [(i64, T)]) -> Option<&'a T> {
    candidates.iter().find(|(cid, _)| *cid == id).map(|(_, v)| v)
}

/// Consecutive (prev, current) pairs.
pub fn pairwise<T: Copy>(items: &[T]) -> Vec<(T, T)> {
    items.windows(2).map(|w| (w[0], w[1])).collect()
}

/// Consecutive triples (source spelling: tripplewise).
pub fn tripplewise<T: Copy>(items: &[T]) -> Vec<(T, T, T)> {
    items.windows(3).map(|w| (w[0], w[1], w[2])).collect()
}

/// Total 2D length of a polyline.
pub fn polyline_length(points: &[Vec2]) -> f64 {
    pairwise(points).iter().map(|(a, b)| len2(sub2(*b, *a))).sum()
}

/// Progress along the stroke per vertex, 0..1 (first vertex yields 0).
pub fn iter_t2d_along_stroke(points: &[Vec2]) -> Vec<f64> {
    let total = polyline_length(points);
    let mut out = vec![0.0];
    let mut distance = 0.0;
    for (prev, curr) in pairwise(points) {
        distance += len2(sub2(curr, prev));
        out.push(if total != 0.0 { (distance / total).min(1.0) } else { 0.0 });
    }
    out
}

/// Shared range mapping of iter_distance_from_camera/_object:
/// inside (range_min, range_max) -> (d - range_min)/normfac,
/// below -> 0, at/above -> 1. (Camera variant uses `range_min >
/// distance` for the low branch, object variant `distance <
/// range_min`; equal-to-min maps to 1 in the first and 0 in the
/// second — preserved via `low_is_strict`.)
fn distance_factor(distance: f64, range_min: f64, range_max: f64, normfac: f64,
                   low_is_strict: bool) -> f64 {
    if range_min < distance && distance < range_max {
        (distance - range_min) / normfac
    } else if if low_is_strict { distance < range_min } else { range_min > distance } {
        0.0
    } else {
        1.0
    }
}

/// Per-vertex camera-distance factors (distance = |point_3d|).
pub fn iter_distance_from_camera(points_3d: &[Vec3], range_min: f64, range_max: f64,
                                 normfac: f64) -> Vec<f64> {
    points_3d.iter()
        .map(|p| distance_factor(len3(*p), range_min, range_max, normfac, false))
        .collect()
}

/// Per-vertex distance-to-object factors.
pub fn iter_distance_from_object(points_3d: &[Vec3], location: Vec3, range_min: f64,
                                 range_max: f64, normfac: f64) -> Vec<f64> {
    points_3d.iter()
        .map(|p| {
            let d = len3([p[0] - location[0], p[1] - location[1], p[2] - location[2]]);
            distance_factor(d, range_min, range_max, normfac, true)
        })
        .collect()
}

/// Material attribute value per iter_material_value's attribute names;
/// Err for unexpected attribute (source raises ValueError).
pub fn material_value(material: &Material, attribute: &str) -> Result<f64, String> {
    let bw = |c: [f64; 4]| rgb_to_bw(c[0], c[1], c[2]);
    Ok(match attribute {
        "LINE" => bw(material.line),
        "DIFF" => bw(material.diffuse),
        "SPEC" => bw(material.specular),
        "LINE_R" => material.line[0],
        "LINE_G" => material.line[1],
        "LINE_B" => material.line[2],
        "LINE_A" => material.line[3],
        "DIFF_R" => material.diffuse[0],
        "DIFF_G" => material.diffuse[1],
        "DIFF_B" => material.diffuse[2],
        "ALPHA" => material.diffuse[3],
        "SPEC_R" => material.specular[0],
        "SPEC_G" => material.specular[1],
        "SPEC_B" => material.specular[2],
        "SPEC_HARDNESS" => material.shininess,
        other => return Err(format!("unexpected material attribute: {other}")),
    })
}

/// Absolute distance along the stroke up to each vertex.
pub fn iter_distance_along_stroke(points: &[Vec2]) -> Vec<f64> {
    let mut out = vec![0.0];
    let mut distance = 0.0;
    for (prev, curr) in pairwise(points) {
        distance += len2(sub2(curr, prev));
        out.push(distance);
    }
    out
}

/// 2D curvature per vertex: K = 4*area/(a*b*c) over the circumcircle
/// of (prev, current, succ), absolute; ends and degenerate cases 0.
pub fn stroke_curvature(points: &[Vec2]) -> Vec<f64> {
    let n = points.len();
    (0..n).map(|i| {
        if i == 0 || i + 1 >= n { return 0.0; }
        let (prev, current, succ) = (points[i - 1], points[i], points[i + 1]);
        let ab = sub2(current, prev);
        let bc = sub2(succ, current);
        let ac = sub2(prev, succ);
        let (a, b, c) = (len2(ab), len2(bc), len2(ac));
        if a * b * c == 0.0 { return 0.0; }
        let area = 0.5 * (ab[0] * ac[1] - ab[1] * ac[0]); // 2D cross
        (4.0 * area / (a * b * c)).abs()
    }).collect()
}

/// Per-vertex 2D normals from actual stroke geometry.
pub fn stroke_normal(points: &[Vec2]) -> Vec<Vec2> {
    (0..points.len()).map(|i| normal_at(points, i)).collect()
}

/// get_test_stroke fixture: points and ids of the static test stroke.
pub const TEST_STROKE_POINTS: &[Vec3] = &[
    [1.0, 5.0, 3.0], [1.0, 2.0, 9.0], [6.0, 2.0, 3.0],
    [7.0, 2.0, 3.0], [2.0, 6.0, 3.0], [2.0, 8.0, 3.0],
];
pub const TEST_STROKE_IDS: &[(i64, i64)] =
    &[(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5)];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bound_and_bw() {
        assert_eq!(bound(0.0, -1.0, 1.0), 0.0);
        assert_eq!(bound(0.0, 0.5, 1.0), 0.5);
        assert_eq!(bound(0.0, 2.0, 1.0), 1.0);
        assert!((rgb_to_bw(1.0, 1.0, 1.0) - 1.0).abs() < 1e-12);
        let bp = BoundedProperty::new(0.0, 10.0, None);
        assert_eq!(bp.delta, 10.0);
        assert_eq!(bp.interpolate(10.0), 1.0);
        assert_eq!(bp.interpolate(0.0), 0.0);
    }
    #[test]
    fn clockwise_and_bbox() {
        let cw = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
        assert!(is_poly_clockwise(&cw));
        let mut ccw = cw;
        ccw.reverse();
        assert!(!is_poly_clockwise(&ccw));
        assert_eq!(bounding_box(&cw), ([0.0, 0.0], [1.0, 1.0]));
        let bb = BoundingBox::from_sequence(&cw);
        assert!(bb.inside(&BoundingBox::new([-1.0, -1.0], [2.0, 2.0])));
    }
    #[test]
    fn simplify_keeps_corners() {
        let pts = [[0.0, 0.0], [1.0, 0.01], [2.0, 0.0], [3.0, 1.0]];
        assert_eq!(simplify(&pts, 0.1), vec![[0.0, 0.0], [2.0, 0.0], [3.0, 1.0]]);
        assert_eq!(get_square_segment_distance([1.0, 1.0], [0.0, 0.0], [2.0, 0.0]), 1.0);
    }
    #[test]
    fn distances_and_t2d() {
        let pts = [[0.0, 0.0], [3.0, 0.0], [3.0, 4.0]];
        assert_eq!(iter_distance_along_stroke(&pts), [0.0, 3.0, 7.0]);
        assert_eq!(iter_t2d_along_stroke(&pts), [0.0, 3.0 / 7.0, 1.0]);
        let cam = iter_distance_from_camera(&[[0.0, 0.0, 5.0]], 0.0, 10.0, 10.0);
        assert_eq!(cam, [0.5]);
    }
    #[test]
    fn curvature_and_normals() {
        // Right-angle corner: circumradius of the triple.
        let pts = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let k = stroke_curvature(&pts);
        assert_eq!(k[0], 0.0);
        assert!((k[1] - 2.0f64.sqrt()).abs() < 1e-9);
        let normals = stroke_normal(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]);
        assert_eq!(normals[1], [0.0, 1.0]);
        assert!((angle_x_normal(&pts, 1) - 3.0 * std::f64::consts::FRAC_PI_4).abs() < 1e-9);
    }
    #[test]
    fn material_values() {
        let m = Material { diffuse: [1.0, 0.0, 0.0, 0.5], specular: [0.0; 4],
            line: [0.0, 1.0, 0.0, 1.0], shininess: 42.0, priority: 0 };
        assert_eq!(material_value(&m, "ALPHA"), Ok(0.5));
        assert_eq!(material_value(&m, "SPEC_HARDNESS"), Ok(42.0));
        assert!(material_value(&m, "NOPE").is_err());
    }
    #[test]
    fn phase_directions() {
        let dirs = phase_to_direction(5);
        assert_eq!(dirs.len(), 5);
        assert_eq!(dirs[0], (0.0, [1.0, 0.0]));
        assert!((dirs[1].1[1] - 1.0).abs() < 1e-12);
    }
}
