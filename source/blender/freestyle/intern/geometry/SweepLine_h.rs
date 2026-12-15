//! SweepLine.h: Intersection, Segment, binary_rule, SweepLine over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/SweepLine.h";
pub const ORIGINAL_LINES: u32 = 321;
pub const STATUS: &str = "written";
pub const M_EPSILON: f64 = 0.00000001;
pub const MEM_TAGS: &[&str] = &["Freestyle:Intersection", "Freestyle:Segment", "Freestyle:SweepLine"];
pub type Point = [f64; 2];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Intersection { pub edge_a: u64, pub edge_b: u64,
    pub t_a: f64, pub t_b: f64, pub userdata: Option<u64> }
impl Intersection {
    pub fn new(edge_a: u64, t_a: f64, edge_b: u64, t_b: f64) -> Self {
        Self { edge_a, edge_b, t_a, t_b, userdata: None } }
    pub fn get_parameter(&self, edge: u64) -> f64 {
        if edge == self.edge_a { self.t_a }
        else if edge == self.edge_b { self.t_b } else { 0.0 } }
}
fn point_lt(a: Point, b: Point) -> bool { a[0] < b[0] || (a[0] == b[0] && a[1] < b[1]) }
#[derive(Clone, Debug, PartialEq)]
pub struct Segment { pub edge: u64, pub a: Point, pub b: Point,
    pub intersections: Vec<Intersection>, pub order: bool }
impl Segment {
    pub fn new(edge: u64, ia: Point, ib: Point) -> Self {
        if point_lt(ia, ib) { Self { edge, a: ia, b: ib, intersections: Vec::new(), order: true } }
        else { Self { edge, a: ib, b: ia, intersections: Vec::new(), order: false } } }
    pub fn point(&self, i: u16) -> Point { if i % 2 == 0 { self.a } else { self.b } }
    pub fn add_intersection(&mut self, i: Intersection) { self.intersections.push(i); }
    pub fn common_vertex(&self, s: &Segment) -> Option<Point> {
        if self.a == s.a || self.a == s.b { return Some(self.a); }
        if self.b == s.a || self.b == s.b { return Some(self.b); }
        None }
    /// Endpoints in original edge order.
    pub fn ordered_points(&self) -> (Point, Point) {
        if self.order { (self.a, self.b) } else { (self.b, self.a) } }
}
pub trait BinaryRule { fn applies(&self, a: &Segment, b: &Segment) -> bool { let _ = (a, b); true } }
pub struct AlwaysRule;
impl BinaryRule for AlwaysRule {}
fn seg_intersect(p1: Point, p2: Point, p3: Point, p4: Point, eps: f64)
    -> Option<(f64, f64)> {
    let coeff = |p: Point, q: Point| (q[1]-p[1], p[0]-q[0], q[0]*p[1]-p[0]*q[1]);
    let (a1, b1, c1) = coeff(p1, p2);
    let r3 = a1*p3[0]+b1*p3[1]+c1; let r4 = a1*p4[0]+b1*p4[1]+c1;
    if r3 != 0.0 && r4 != 0.0 && r3 * r4 > 0.0 { return None; }
    let (a2, b2, c2) = coeff(p3, p4);
    let r1 = a2*p1[0]+b2*p1[1]+c2; let r2 = a2*p2[0]+b2*p2[1]+c2;
    if r1 != 0.0 && r2 != 0.0 && r1 * r2 > 0.0 { return None; }
    let denom = a1*b2 - a2*b1;
    if denom.abs() < eps { return None; }
    let (d1, e1) = (p1[1]-p3[1], p1[0]-p3[0]);
    Some(((-b2*d1 - a2*e1) / denom, (-b1*d1 - a1*e1) / denom)) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SweepLine { pub active: Vec<Segment>,
    pub intersected_edges: Vec<u64>, pub intersections: Vec<Intersection> }
impl SweepLine {
    pub fn new() -> Self { Self::default() }
    pub fn add<R: BinaryRule>(&mut self, seg: Segment, rule: &R, epsilon: f64) {
        let (v0, v1) = seg.ordered_points();
        let mut found: Vec<Intersection> = Vec::new();
        for cur in self.active.iter_mut() {
            if !rule.applies(&seg, cur) { continue; }
            let (v2, v3) = cur.ordered_points();
            if seg.common_vertex(cur).is_some() { continue; }
            if let Some((t, u)) = seg_intersect(v0, v1, v2, v3, epsilon) {
                let inter = Intersection::new(seg.edge, t, cur.edge, u);
                found.push(inter); cur.add_intersection(inter); } }
        let mut seg = seg;
        for inter in &found { seg.add_intersection(*inter); }
        self.intersections.extend(found);
        self.active.push(seg); }
    pub fn remove(&mut self, edge: u64) {
        if let Some(pos) = self.active.iter().position(|s| s.edge == edge) {
            let seg = self.active.remove(pos);
            if !seg.intersections.is_empty() { self.intersected_edges.push(edge); } } }
    /// process(): remove ending segments first, then add starting ones.
    pub fn process<R: BinaryRule>(&mut self, p: Point, segments: Vec<Segment>,
                                  rule: &R, epsilon: f64) {
        let mut to_add = Vec::new();
        for seg in segments {
            if p == seg.point(0) { to_add.push(seg); } else { self.remove(seg.edge); } }
        for seg in to_add { self.add(seg, rule, epsilon); } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() {
        let s = Segment::new(1, [2.0, 2.0], [0.0, 0.0]);
        assert!(!s.order); assert_eq!(s.a, [0.0, 0.0]);
        assert_eq!(s.ordered_points(), ([2.0,2.0], [0.0,0.0]));
        let mut sw = SweepLine::new();
        sw.add(Segment::new(1, [0.0,0.0], [2.0,2.0]), &AlwaysRule, M_EPSILON);
        sw.add(Segment::new(2, [0.0,2.0], [2.0,0.0]), &AlwaysRule, M_EPSILON);
        assert_eq!(sw.intersections.len(), 1);
        assert!((sw.intersections[0].t_a - 0.5).abs() < 1e-12);
        assert_eq!(sw.intersections[0].get_parameter(99), 0.0);
        sw.remove(1); assert_eq!(sw.intersected_edges, vec![1]);
        // common-vertex segments are skipped
        let mut sw2 = SweepLine::new();
        sw2.add(Segment::new(1, [0.0,0.0], [1.0,1.0]), &AlwaysRule, M_EPSILON);
        sw2.add(Segment::new(2, [1.0,1.0], [2.0,0.0]), &AlwaysRule, M_EPSILON);
        assert!(sw2.intersections.is_empty()); } }
