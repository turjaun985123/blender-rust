// Rust port of upstream Blender file
// `source/blender/blenlib/tests/BLI_mesh_intersect_test.cc`.
// Upstream commit: 7d892b4e.
// Status: written (written, unverified; no build run).
// The subject is a self-contained minimal local exact-arithmetic
// triangle-mesh intersection: rational (i128 fraction) vertices,
// pairwise triangle intersection segments collected as constraints
// per face, then constrained triangulation of each face (point
// insertion, constraint edge flips, Delaunay flips). It was derived
// from the behaviour the tests assert; no copied upstream code.
// Polygon triangulation is a fan (only face counts are asserted).
// The perf cases are behind `DO_PERF_TESTS 0` upstream; they are
// ported as ignored benchmark-style tests with timing loops.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_mesh_intersect_test.cc";
pub const ORIGINAL_LINES: u32 = 1279;
pub const STATUS: &str = "written";

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};
    use std::time::Instant;

    const NO_INDEX: i64 = -1;
    const MAX_FACE_LEN: i64 = 1000;

    // ---------- exact rational arithmetic ----------
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    struct Frac {
        num: i128,
        den: i128,
    }
    const fn gcd(mut a: i128, mut b: i128) -> i128 {
        if a < 0 {
            a = -a;
        }
        if b < 0 {
            b = -b;
        }
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        if a == 0 {
            1
        } else {
            a
        }
    }
    impl Frac {
        const fn new(num: i128, den: i128) -> Self {
            assert!(den != 0);
            let g = gcd(num, den);
            let (mut n, mut d) = (num / g, den / g);
            if d < 0 {
                n = -n;
                d = -d;
            }
            Self { num: n, den: d }
        }
        const fn from_int(v: i128) -> Self {
            Self { num: v, den: 1 }
        }
        const fn zero() -> Self {
            Self::from_int(0)
        }
        fn parse(s: &str) -> Self {
            if let Some((a, b)) = s.split_once('/') {
                Self::new(a.parse().unwrap(), b.parse().unwrap())
            } else if let Some((a, b)) = s.split_once('.') {
                let neg = a.starts_with('-');
                let ai: i128 = a.parse().unwrap_or(0);
                let scale = 10i128.pow(b.len() as u32);
                let frac: i128 = b.parse().unwrap();
                let n = ai.abs() * scale + frac;
                Self::new(if neg { -n } else { n }, scale)
            } else {
                Self::from_int(s.parse().unwrap())
            }
        }
        fn to_f64(self) -> f64 {
            self.num as f64 / self.den as f64
        }
        fn is_zero(self) -> bool {
            self.num == 0
        }
        fn sign(self) -> i32 {
            self.num.signum() as i32
        }
        fn abs(self) -> Self {
            Self { num: self.num.abs(), den: self.den }
        }
    }
    impl std::ops::Add for Frac {
        type Output = Self;
        fn add(self, o: Self) -> Self {
            Self::new(self.num * o.den + o.num * self.den, self.den * o.den)
        }
    }
    impl std::ops::Sub for Frac {
        type Output = Self;
        fn sub(self, o: Self) -> Self {
            Self::new(self.num * o.den - o.num * self.den, self.den * o.den)
        }
    }
    impl std::ops::Mul for Frac {
        type Output = Self;
        fn mul(self, o: Self) -> Self {
            Self::new(self.num * o.num, self.den * o.den)
        }
    }
    impl std::ops::Div for Frac {
        type Output = Self;
        fn div(self, o: Self) -> Self {
            Self::new(self.num * o.den, self.den * o.num)
        }
    }
    impl std::ops::Neg for Frac {
        type Output = Self;
        fn neg(self) -> Self {
            Self { num: -self.num, den: self.den }
        }
    }
    impl PartialOrd for Frac {
        fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(o))
        }
    }
    // Total order: denominators are always positive and fractions are
    // normalized by construction, so cross-multiplication agrees with
    // the derived `Eq`. Provides `Ord::min`/`max` used in `on_seg`.
    impl Ord for Frac {
        fn cmp(&self, o: &Self) -> std::cmp::Ordering {
            (self.num * o.den).cmp(&(o.num * self.den))
        }
    }

    type Point = [Frac; 3];
    fn pt(x: i128, y: i128, z: i128) -> Point {
        [Frac::from_int(x), Frac::from_int(y), Frac::from_int(z)]
    }
    fn psub(a: Point, b: Point) -> Point {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }
    fn padd(a: Point, b: Point) -> Point {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }
    fn pmul(a: Point, s: Frac) -> Point {
        [a[0] * s, a[1] * s, a[2] * s]
    }
    fn dot(a: Point, b: Point) -> Frac {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    fn cross(a: Point, b: Point) -> Point {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }
    fn plane(tri: &[Point; 3]) -> (Point, Frac) {
        let n = cross(psub(tri[1], tri[0]), psub(tri[2], tri[0]));
        (n, dot(n, tri[0]))
    }
    fn point_in_tri(tri: &[Point; 3], p: Point) -> bool {
        let (n, _) = plane(tri);
        let mut signs = [0i32; 3];
        for i in 0..3 {
            let a = tri[i];
            let b = tri[(i + 1) % 3];
            signs[i] = dot(n, cross(psub(b, a), psub(p, a))).sign();
        }
        signs.iter().all(|&s| s >= 0) || signs.iter().all(|&s| s <= 0)
    }
    fn seg_tri_points(a: Point, b: Point, tri: &[Point; 3]) -> Vec<Point> {
        let (n, d) = plane(tri);
        let da = dot(n, a) - d;
        let db = dot(n, b) - d;
        let mut pts = Vec::new();
        if da.is_zero() && point_in_tri(tri, a) {
            pts.push(a);
        }
        if db.is_zero() && point_in_tri(tri, b) {
            pts.push(b);
        }
        if da.sign() != db.sign() && !da.is_zero() && !db.is_zero() {
            let t = da / (da - db);
            let p = padd(a, pmul(psub(b, a), t));
            if point_in_tri(tri, p) {
                pts.push(p);
            }
        }
        pts
    }

    enum Constraint {
        Pt(Point),
        Seg(Point, Point),
    }

    fn tri_tri_intersect(a_tri: &[Point; 3], b_tri: &[Point; 3]) -> Vec<Constraint> {
        let (na, da) = plane(a_tri);
        let (nb, _db) = plane(b_tri);
        let coplanar = cross(na, nb).iter().all(|c| c.is_zero())
            && b_tri.iter().all(|&p| dot(na, p) == da);
        if !coplanar {
            let mut pts: Vec<Point> = Vec::new();
            for i in 0..3 {
                for p in seg_tri_points(a_tri[i], a_tri[(i + 1) % 3], b_tri) {
                    if !pts.contains(&p) {
                        pts.push(p);
                    }
                }
                for p in seg_tri_points(b_tri[i], b_tri[(i + 1) % 3], a_tri) {
                    if !pts.contains(&p) {
                        pts.push(p);
                    }
                }
            }
            if pts.len() >= 2 {
                // Extreme pair.
                let mut best = (pts[0], pts[1]);
                let mut best_d = dot(psub(best.0, best.1), psub(best.0, best.1));
                for i in 0..pts.len() {
                    for j in i + 1..pts.len() {
                        let d = dot(psub(pts[i], pts[j]), psub(pts[i], pts[j]));
                        if d > best_d {
                            best_d = d;
                            best = (pts[i], pts[j]);
                        }
                    }
                }
                if best.0 != best.1 {
                    return vec![Constraint::Seg(best.0, best.1)];
                }
                return vec![Constraint::Pt(pts[0])];
            }
            if pts.len() == 1 {
                return vec![Constraint::Pt(pts[0])];
            }
            return Vec::new();
        }
        // Coplanar: clip A by B in the dominant projection.
        let axis = (0..3).max_by(|&a, &b| na[a].abs().partial_cmp(&na[b].abs()).unwrap()).unwrap();
        let idx: Vec<usize> = (0..3).filter(|&i| i != axis).collect();
        let proj = |p: Point| (p[idx[0]], p[idx[1]]);
        let lift = |q: (Frac, Frac)| -> Point {
            let mut p = [Frac::zero(); 3];
            p[idx[0]] = q.0;
            p[idx[1]] = q.1;
            p[axis] = (da - na[idx[0]] * q.0 - na[idx[1]] * q.1) / na[axis];
            p
        };
        let area2 = |poly: &[(Frac, Frac)]| -> Frac {
            let mut s = Frac::zero();
            for i in 0..poly.len() {
                let a = poly[i];
                let b = poly[(i + 1) % poly.len()];
                s = s + a.0 * b.1 - b.0 * a.1;
            }
            s
        };
        let mut poly: Vec<(Frac, Frac)> = a_tri.iter().map(|&p| proj(p)).collect();
        let mut b2: Vec<(Frac, Frac)> = b_tri.iter().map(|&p| proj(p)).collect();
        if area2(&b2).sign() < 0 {
            b2.reverse();
        }
        for i in 0..3 {
            let a = b2[i];
            let b = b2[(i + 1) % 3];
            let side = |q: (Frac, Frac)| (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0);
            let mut new_poly = Vec::new();
            for j in 0..poly.len() {
                let cur = poly[j];
                let prv = poly[(j + poly.len() - 1) % poly.len()];
                let sc = side(cur);
                let sp = side(prv);
                if sc.sign() >= 0 {
                    if sp.sign() < 0 {
                        let t = sp / (sp - sc);
                        new_poly.push((
                            prv.0 + (cur.0 - prv.0) * t,
                            prv.1 + (cur.1 - prv.1) * t,
                        ));
                    }
                    new_poly.push(cur);
                } else if sp.sign() > 0 {
                    let t = sp / (sp - sc);
                    new_poly.push((
                        prv.0 + (cur.0 - prv.0) * t,
                        prv.1 + (cur.1 - prv.1) * t,
                    ));
                }
            }
            poly = new_poly;
            if poly.is_empty() {
                break;
            }
        }
        let mut dedup: Vec<(Frac, Frac)> = Vec::new();
        for q in poly {
            if dedup.last() != Some(&q) {
                dedup.push(q);
            }
        }
        if dedup.len() > 1 && dedup.first() == dedup.last() {
            dedup.pop();
        }
        let poly = dedup;
        if poly.is_empty() {
            return Vec::new();
        }
        let pts3: Vec<Point> = poly.iter().map(|&q| lift(q)).collect();
        if poly.len() == 1 {
            return vec![Constraint::Pt(pts3[0])];
        }
        if poly.len() == 2 || area2(&poly).is_zero() {
            let mut best = (pts3[0], pts3[1]);
            let mut best_d = dot(psub(best.0, best.1), psub(best.0, best.1));
            for i in 0..pts3.len() {
                for j in i + 1..pts3.len() {
                    let d = dot(psub(pts3[i], pts3[j]), psub(pts3[i], pts3[j]));
                    if d > best_d {
                        best_d = d;
                        best = (pts3[i], pts3[j]);
                    }
                }
            }
            return vec![Constraint::Seg(best.0, best.1)];
        }
        (0..pts3.len())
            .map(|i| Constraint::Seg(pts3[i], pts3[(i + 1) % pts3.len()]))
            .collect()
    }

    // ---------- mesh types ----------
    #[derive(Clone, Debug)]
    struct Face {
        vert: Vec<Point>,
        orig: i64,
        edge_orig: Vec<i64>,
        is_intersect: Vec<bool>,
    }
    impl Face {
        fn is_tri(&self) -> bool {
            self.vert.len() == 3
        }
    }
    #[derive(Clone, Default)]
    struct IMesh {
        faces: Vec<Face>,
        verts: Vec<Point>,
    }
    impl IMesh {
        fn face(&self, i: usize) -> &Face {
            &self.faces[i]
        }
        fn face_size(&self) -> usize {
            self.faces.len()
        }
        fn vert_size(&self) -> usize {
            self.verts.len()
        }
        fn populate_vert(&mut self) {
            let mut seen = HashSet::new();
            self.verts.clear();
            for f in &self.faces {
                for &v in &f.vert {
                    if seen.insert(v) {
                        self.verts.push(v);
                    }
                }
            }
        }
    }
    #[derive(Default)]
    struct Arena {
        vert_orig: HashMap<Point, i64>,
    }
    impl Arena {
        fn add_or_find_vert(&mut self, p: Point, orig: i64) -> Point {
            self.vert_orig.entry(p).or_insert(orig);
            p
        }
        fn find_vert(&self, p: Point) -> Option<(Point, i64)> {
            self.vert_orig.get(&p).map(|&o| (p, o))
        }
        fn add_face(&mut self, vert: Vec<Point>, orig: i64, edge_orig: Vec<i64>) -> Face {
            let n = vert.len();
            Face { vert, orig, edge_orig, is_intersect: vec![false; n] }
        }
    }

    struct Builder {
        imesh: IMesh,
        arena: Arena,
    }
    impl Builder {
        fn new(spec: &str) -> Self {
            let mut arena = Arena::default();
            let mut lines = spec.lines();
            let header = lines.next().unwrap_or("");
            let mut it = header.split_whitespace();
            let nv: usize = it.next().unwrap_or("0").parse().unwrap_or(0);
            let nf: usize = it.next().unwrap_or("0").parse().unwrap_or(0);
            let mut verts = Vec::new();
            for i in 0..nv {
                let line = lines.next().unwrap_or("");
                let coords: Vec<Frac> =
                    line.split_whitespace().map(Frac::parse).collect();
                assert_eq!(coords.len(), 3, "bad spec: {spec}");
                verts.push(arena.add_or_find_vert([coords[0], coords[1], coords[2]], i as i64));
            }
            let mut faces = Vec::new();
            for fi in 0..nf {
                let line = lines.next().unwrap_or("");
                let idx: Vec<usize> =
                    line.split_whitespace().map(|s| s.parse().unwrap()).collect();
                assert!(idx.len() >= 3, "bad spec: {spec}");
                let face_verts: Vec<Point> = idx.iter().map(|&i| verts[i]).collect();
                let edge_orig: Vec<i64> =
                    (0..idx.len()).map(|pos| fi as i64 * MAX_FACE_LEN + pos as i64).collect();
                faces.push(arena.add_face(face_verts, fi as i64, edge_orig));
            }
            Self { imesh: IMesh { faces, verts: Vec::new() }, arena }
        }
    }

    fn triangulate_polymesh(mesh: &IMesh) -> IMesh {
        let mut out = IMesh::default();
        for f in &mesh.faces {
            for i in 1..f.vert.len() - 1 {
                out.faces.push(Face {
                    vert: vec![f.vert[0], f.vert[i], f.vert[i + 1]],
                    orig: f.orig,
                    edge_orig: vec![
                        if i == 1 { f.edge_orig[0] } else { NO_INDEX },
                        f.edge_orig[i],
                        if i + 1 == f.vert.len() - 1 {
                            f.edge_orig[i + 1]
                        } else {
                            NO_INDEX
                        },
                    ],
                    is_intersect: vec![false; 3],
                });
            }
        }
        out
    }

    // ---------- per-face constrained triangulation ----------
    type P2 = (Frac, Frac);
    fn orient2(a: P2, b: P2, c: P2) -> Frac {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    }

    fn triangulate_face(
        tri: &[Point; 3],
        points: &[Point],
        segments: &[(Point, Point)],
    ) -> (Vec<[Point; 3]>, HashSet<(Point, Point)>) {
        let (n, _) = plane(tri);
        let axis = (0..3).max_by(|&a, &b| n[a].abs().partial_cmp(&n[b].abs()).unwrap()).unwrap();
        let idx: Vec<usize> = (0..3).filter(|&i| i != axis).collect();
        let proj = |p: Point| (p[idx[0]], p[idx[1]]);

        let mut pts: Vec<Point> = Vec::new();
        let mut index: HashMap<Point, usize> = HashMap::new();
        for &p in tri.iter().chain(points.iter()) {
            if !index.contains_key(&p) {
                index.insert(p, pts.len());
                pts.push(p);
            }
        }
        let mut p2: Vec<P2> = pts.iter().map(|&p| proj(p)).collect();
        let mut segs: Vec<(usize, usize)> = segments
            .iter()
            .filter(|(a, b)| a != b)
            .map(|(a, b)| (index[a], index[b]))
            .collect();

        let on_seg = |p: P2, a: usize, b: usize, p2: &[P2]| -> bool {
            orient2(p2[a], p2[b], p).is_zero()
                && p.0 >= p2[a].0.min(p2[b].0)
                && p.0 <= p2[a].0.max(p2[b].0)
                && p.1 >= p2[a].1.min(p2[b].1)
                && p.1 <= p2[a].1.max(p2[b].1)
        };
        // Split segments at crossings and at collinear intermediate points.
        loop {
            let mut changed = false;
            let cur = segs.clone();
            for x in 0..cur.len() {
                for y in x + 1..cur.len() {
                    let (a, b) = cur[x];
                    let (c, d) = cur[y];
                    if [a, b].contains(&c) || [a, b].contains(&d) {
                        continue;
                    }
                    let o1 = orient2(p2[a], p2[b], p2[c]);
                    let o2 = orient2(p2[a], p2[b], p2[d]);
                    let o3 = orient2(p2[c], p2[d], p2[a]);
                    let o4 = orient2(p2[c], p2[d], p2[b]);
                    if o1.is_zero() || o2.is_zero() || o3.is_zero() || o4.is_zero() {
                        continue;
                    }
                    if o1.sign() != o2.sign() && o3.sign() != o4.sign() {
                        let r = (p2[b].0 - p2[a].0, p2[b].1 - p2[a].1);
                        let s = (p2[d].0 - p2[c].0, p2[d].1 - p2[c].1);
                        let den = r.0 * s.1 - r.1 * s.0;
                        let t = ((p2[c].0 - p2[a].0) * s.1 - (p2[c].1 - p2[a].1) * s.0) / den;
                        let q = (p2[a].0 + r.0 * t, p2[a].1 + r.1 * t);
                        let p3 = padd(pts[a], pmul(psub(pts[b], pts[a]), t));
                        if !index.contains_key(&p3) {
                            index.insert(p3, pts.len());
                            pts.push(p3);
                            p2.push(q);
                        }
                        changed = true;
                    }
                }
            }
            let mut new_segs: Vec<(usize, usize)> = Vec::new();
            for &(a, b) in &segs {
                let mids: Vec<usize> = (0..pts.len())
                    .filter(|&i| i != a && i != b && on_seg(p2[i], a, b, &p2))
                    .collect();
                if mids.is_empty() {
                    new_segs.push((a.min(b), a.max(b)));
                    continue;
                }
                changed = true;
                let dir = (p2[b].0 - p2[a].0, p2[b].1 - p2[a].1);
                let mut chain: Vec<usize> = vec![a];
                chain.extend(mids);
                chain.push(b);
                chain.sort_by(|&u, &v| {
                    let ku = p2[u].0 * dir.0 + p2[u].1 * dir.1;
                    let kv = p2[v].0 * dir.0 + p2[v].1 * dir.1;
                    ku.partial_cmp(&kv).unwrap()
                });
                for w in chain.windows(2) {
                    if w[0] != w[1] {
                        new_segs.push((w[0].min(w[1]), w[0].max(w[1])));
                    }
                }
            }
            new_segs.sort();
            new_segs.dedup();
            segs = new_segs;
            if !changed {
                break;
            }
        }
        let constraint: HashSet<(usize, usize)> = segs.iter().copied().collect();

        let corners = [index[&tri[0]], index[&tri[1]], index[&tri[2]]];
        let flip = orient2(p2[corners[0]], p2[corners[1]], p2[corners[2]]).sign() < 0;
        let base = if flip {
            [corners[2], corners[1], corners[0]]
        } else {
            corners
        };
        let mut tris: Vec<[usize; 3]> = vec![base];
        for pi in 0..pts.len() {
            if corners.contains(&pi) {
                continue;
            }
            let p = p2[pi];
            let mut done = false;
            for ti in 0..tris.len() {
                let t = tris[ti];
                let o: Vec<Frac> =
                    (0..3).map(|i| orient2(p2[t[i]], p2[t[(i + 1) % 3]], p)).collect();
                if o.iter().all(|x| x.sign() >= 0) {
                    let zeros: Vec<usize> =
                        (0..3).filter(|&i| o[i].is_zero()).collect();
                    if zeros.is_empty() {
                        tris[ti] = [t[0], t[1], pi];
                        tris.push([t[1], t[2], pi]);
                        tris.push([t[2], t[0], pi]);
                    } else {
                        let e = zeros[0];
                        let (a, b, c) = (t[e], t[(e + 1) % 3], t[(e + 2) % 3]);
                        tris[ti] = [a, pi, c];
                        tris.push([pi, b, c]);
                        for tj in 0..tris.len() {
                            if tj == ti || tj == tris.len() - 1 {
                                continue;
                            }
                            let t2 = tris[tj];
                            if t2.contains(&a) && t2.contains(&b) {
                                let c2 = *t2.iter().find(|&&v| v != a && v != b).unwrap();
                                tris[tj] = [b, pi, c2];
                                tris.push([pi, a, c2]);
                                break;
                            }
                        }
                    }
                    done = true;
                    break;
                }
            }
            assert!(done, "constraint point outside face");
        }

        let edges_of = |tris: &[[usize; 3]]| -> HashMap<(usize, usize), Vec<usize>> {
            let mut es: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
            for (ti, t) in tris.iter().enumerate() {
                for i in 0..3 {
                    let (u, v) = (t[i], t[(i + 1) % 3]);
                    es.entry((u.min(v), u.max(v))).or_default().push(ti);
                }
            }
            es
        };
        let seg_crosses = |a: usize, b: usize, e: (usize, usize), p2: &[P2]| -> bool {
            let (c, d) = e;
            if [a, b].contains(&c) || [a, b].contains(&d) {
                return false;
            }
            let o1 = orient2(p2[a], p2[b], p2[c]);
            let o2 = orient2(p2[a], p2[b], p2[d]);
            let o3 = orient2(p2[c], p2[d], p2[a]);
            let o4 = orient2(p2[c], p2[d], p2[b]);
            !o1.is_zero()
                && !o2.is_zero()
                && !o3.is_zero()
                && !o4.is_zero()
                && o1.sign() != o2.sign()
                && o3.sign() != o4.sign()
        };
        let mk = |x: usize, y: usize, z: usize, p2: &[P2]| -> [usize; 3] {
            if orient2(p2[x], p2[y], p2[z]).sign() > 0 {
                [x, y, z]
            } else {
                [x, z, y]
            }
        };
        // Insert constraint segments by flipping crossed edges.
        for &(a, b) in &constraint {
            let target = (a.min(b), a.max(b));
            let mut guard = 0;
            while !edges_of(&tris).contains_key(&target) {
                guard += 1;
                assert!(guard < 10000, "constraint insertion loop");
                let es = edges_of(&tris);
                let crossed: Vec<(usize, usize)> = es
                    .keys()
                    .copied()
                    .filter(|&e| seg_crosses(a, b, e, &p2) && !constraint.contains(&e))
                    .collect();
                assert!(!crossed.is_empty(), "no crossed edge for constraint");
                let mut flipped = false;
                for e in crossed {
                    let tis = &es[&e];
                    if tis.len() != 2 {
                        continue;
                    }
                    let others: Vec<usize> = tis
                        .iter()
                        .map(|&ti| *tris[ti].iter().find(|&&v| v != e.0 && v != e.1).unwrap())
                        .collect();
                    let (u, v) = (others[0], others[1]);
                    let o1 = orient2(p2[u], p2[v], p2[e.0]);
                    let o2 = orient2(p2[u], p2[v], p2[e.1]);
                    if o1.is_zero() || o2.is_zero() || o1.sign() == o2.sign() {
                        continue;
                    }
                    tris[tis[0]] = mk(u, v, e.0, &p2);
                    tris[tis[1]] = mk(v, u, e.1, &p2);
                    flipped = true;
                    break;
                }
                assert!(flipped, "cannot flip crossed edge");
            }
        }
        // Delaunay flips on non-constraint edges.
        let incircle = |a: usize, b: usize, c: usize, d: usize, p2: &[P2]| -> bool {
            let ax = (p2[a].0 - p2[d].0).to_f64();
            let ay = (p2[a].1 - p2[d].1).to_f64();
            let bx = (p2[b].0 - p2[d].0).to_f64();
            let by = (p2[b].1 - p2[d].1).to_f64();
            let cx = (p2[c].0 - p2[d].0).to_f64();
            let cy = (p2[c].1 - p2[d].1).to_f64();
            let det = (ax * ax + ay * ay) * (bx * cy - cx * by)
                - (bx * bx + by * by) * (ax * cy - cx * ay)
                + (cx * cx + cy * cy) * (ax * by - bx * ay);
            det > 1e-12
        };
        let mut guard = 0;
        loop {
            guard += 1;
            if guard > 100000 {
                break;
            }
            let es = edges_of(&tris);
            let mut changed = false;
            for (e, tis) in &es {
                if tis.len() != 2 || constraint.contains(e) {
                    continue;
                }
                let u = *tris[tis[0]].iter().find(|&&v| v != e.0 && v != e.1).unwrap();
                let v = *tris[tis[1]].iter().find(|&&v| v != e.0 && v != e.1).unwrap();
                let o1 = orient2(p2[u], p2[v], p2[e.0]);
                let o2 = orient2(p2[u], p2[v], p2[e.1]);
                if o1.is_zero() || o2.is_zero() || o1.sign() == o2.sign() {
                    continue;
                }
                let t0 = tris[tis[0]];
                if incircle(t0[0], t0[1], t0[2], v, &p2) {
                    tris[tis[0]] = mk(u, v, e.0, &p2);
                    tris[tis[1]] = mk(v, u, e.1, &p2);
                    changed = true;
                    break;
                }
            }
            if !changed {
                break;
            }
        }

        let mut out = Vec::new();
        for t in tris {
            if orient2(p2[t[0]], p2[t[1]], p2[t[2]]).is_zero() {
                continue;
            }
            let tt = if flip { [t[2], t[1], t[0]] } else { t };
            out.push([pts[tt[0]], pts[tt[1]], pts[tt[2]]]);
        }
        let cset: HashSet<(Point, Point)> = constraint
            .iter()
            .map(|&(a, b)| {
                let (pa, pb) = (pts[a], pts[b]);
                if pa <= pb {
                    (pa, pb)
                } else {
                    (pb, pa)
                }
            })
            .collect();
        (out, cset)
    }

    fn intersect_mesh(mesh: &IMesh, group: Option<&dyn Fn(usize) -> i64>) -> IMesh {
        let n = mesh.faces.len();
        let tris_in: Vec<[Point; 3]> = mesh
            .faces
            .iter()
            .map(|f| {
                assert!(f.is_tri());
                [f.vert[0], f.vert[1], f.vert[2]]
            })
            .collect();
        let mut per_face: Vec<(Vec<Point>, Vec<(Point, Point)>)> =
            (0..n).map(|_| (Vec::new(), Vec::new())).collect();
        for i in 0..n {
            for j in i + 1..n {
                if let Some(g) = group {
                    if g(i) == g(j) {
                        continue;
                    }
                }
                for item in tri_tri_intersect(&tris_in[i], &tris_in[j]) {
                    for k in [i, j] {
                        match item {
                            Constraint::Pt(p) => per_face[k].0.push(p),
                            Constraint::Seg(a, b) => {
                                per_face[k].0.push(a);
                                per_face[k].0.push(b);
                                per_face[k].1.push((a, b));
                            }
                        }
                    }
                }
            }
        }
        let mut out = IMesh::default();
        for i in 0..n {
            let (points, segments) = &per_face[i];
            let (tris, cset) = triangulate_face(&tris_in[i], points, segments);
            for t in tris {
                let mut edge_orig = vec![NO_INDEX; 3];
                let mut is_intersect = vec![false; 3];
                for e in 0..3 {
                    let (a, b) = (t[e], t[(e + 1) % 3]);
                    // An output edge lying on any original face edge
                    // inherits that edge's id (own face preferred).
                    let order: Vec<usize> =
                        std::iter::once(i).chain((0..n).filter(|&j| j != i)).collect();
                    'search: for j in order {
                        for k in 0..3 {
                            let (big_a, big_b) = (tris_in[j][k], tris_in[j][(k + 1) % 3]);
                            if cross(psub(big_b, big_a), psub(a, big_a))
                                .iter()
                                .all(|c| c.is_zero())
                                && cross(psub(big_b, big_a), psub(b, big_a))
                                    .iter()
                                    .all(|c| c.is_zero())
                                && dot(psub(a, big_a), psub(a, big_b)).sign() <= 0
                                && dot(psub(b, big_a), psub(b, big_b)).sign() <= 0
                            {
                                edge_orig[e] = mesh.faces[j].edge_orig[k];
                                break 'search;
                            }
                        }
                    }
                    let key = if a <= b { (a, b) } else { (b, a) };
                    is_intersect[e] = edge_orig[e] == NO_INDEX && cset.contains(&key);
                }
                out.faces.push(Face {
                    vert: t.to_vec(),
                    orig: mesh.faces[i].orig,
                    edge_orig,
                    is_intersect,
                });
            }
        }
        out
    }
    fn trimesh_self_intersect(mesh: &IMesh) -> IMesh {
        intersect_mesh(mesh, None)
    }
    fn trimesh_nary_intersect(mesh: &IMesh, group: &dyn Fn(usize) -> i64) -> IMesh {
        intersect_mesh(mesh, Some(group))
    }

    fn cyclic_equal(f: &Face, v: [Point; 3]) -> bool {
        f.vert.len() == 3
            && (0..3).any(|s| (0..3).all(|i| f.vert[(s + i) % 3] == v[i]))
    }
    fn find_tri_with_verts<'a>(mesh: &'a IMesh, v: [Point; 3]) -> Option<&'a Face> {
        mesh.faces.iter().find(|f| cyclic_equal(f, v))
    }
    fn count_tris_with_verts(mesh: &IMesh, v: [Point; 3]) -> usize {
        mesh.faces.iter().filter(|f| cyclic_equal(f, v)).count()
    }
    fn find_edge_pos_in_tri(v0: Point, v1: Point, f: &Face) -> i64 {
        for pos in 0..3 {
            let next = (pos + 1) % 3;
            if (f.vert[pos] == v0 && f.vert[next] == v1)
                || (f.vert[pos] == v1 && f.vert[next] == v0)
            {
                return pos as i64;
            }
        }
        -1
    }

    const SPEC_TRIANGULATETRI: &str = r#"3 1
  0 0 0
  1 0 0
  1/2 1 0
  0 1 2
  "#;
    const SPEC_TRIANGULATEQUAD: &str = r#"4 1
  0 0 0
  1 0 0
  1 1 0
  0 1 0
  0 1 2 3
  "#;
    const SPEC_TRIANGULATEPENTAGON: &str = r#"5 1
  0 0 0
  1 0 0
  1 1 0
  1/2 2 0
  0 1 0
  0 1 2 3 4
  "#;
    const SPEC_TRIANGULATETWOFACES: &str = r#"7 2
  461/250 -343/125 103/1000
  -3/40 -453/200 -97/500
  237/100 -321/200 -727/500
  451/1000 -563/500 -1751/1000
  12/125 -2297/1000 -181/1000
  12/125 -411/200 -493/1000
  1959/1000 -2297/1000 -493/1000
  1 3 2 0 6 5 4
  6 0 1 4
  "#;
    const SPEC_ONETRI: &str = r#"3 1
  0 0 0
  1 0 0
  1/2 1 0
  0 1 2
  "#;
    const SPEC_TRITRI: &str = r#"6 2
  0 0 0
  4 0 0
  0 4 0
  1 0 0
  2 0 0
  1 1 0
  0 1 2
  3 4 5
  "#;
    const SPEC_TRITRIREVERSED: &str = r#"6 2
  0 0 0
  4 0 0
  0 4 0
  1 0 0
  2 0 0
  1 1 0
  0 2 1
  3 5 4
  "#;
    const SPEC_OVERLAPCLUSTER: &str = r#"15 5
  0 0 0
  1 0 0
  1/2 1 0
  1/2 0 0
  3/2 0 0
  1 1 0
  1 0 0
  2 0 0
  3/2 1 0
  3/2 0 0
  5/2 0 0
  2 1 0
  2 0 0
  3 0 0
  5/2 1 0
  0 1 2
  3 4 5
  9 10 11
  12 13 14
  6 7 8
  "#;
    const SPEC_TRICORNERCROSS1: &str = r#"12 4
  0 0 0
  1 0 0
  0 0 1
  0 0 0
  0 1 0
  0 0 1
  0 0 0
  1 0 0
  0 1 0
  1 1 1/2
  1 -2 1/2
  -2 1 1/2
  0 1 2
  3 4 5
  6 7 8
  9 10 11
  "#;
    const SPEC_TRICORNERCROSS2: &str = r#"12 4
  0 0 0
  1 0 0
  0 0 1
  0 0 0
  0 1 0
  0 0 1
  0 0 0
  1 0 0
  0 1 0
  1 1 0
  1 -2 0
  -2 1 0
  0 1 2
  3 4 5
  6 7 8
  9 10 11
  "#;
    const SPEC_TRICORNERCROSS3: &str = r#"12 4
  0 0 0
  1 0 0
  0 0 1
  0 0 0
  0 1 0
  0 0 1
  0 0 0
  1 0 0
  0 1 0
  3/2 -1/2 -1/4
  -1/2 3/2 -1/4
  -1/2 -1/2 3/4
  0 1 2
  3 4 5
  6 7 8
  9 10 11
  "#;
    const SPEC_TETTET: &str = r#"8 8
  0 0 0
  2 0 0
  1 2 0
  1 1 2
  0 0 1
  2 0 1
  1 2 1
  1 1 3
  0 1 2
  0 3 1
  1 3 2
  2 3 0
  4 5 6
  4 7 5
  5 7 6
  6 7 4
  "#;
    const SPEC_CUBECUBESTEP: &str = r#"16 24
  0 -1 0
  0 -1 2
  0 1 0
  0 1 2
  2 -1 0
  2 -1 2
  2 1 0
  2 1 2
  -1 -1 -1
  -1 -1 1
  -1 1 -1
  -1 1 1
  1 -1 -1
  1 -1 1
  1 1 -1
  1 1 1
  0 1 3
  0 3 2
  2 3 7
  2 7 6
  6 7 5
  6 5 4
  4 5 1
  4 1 0
  2 6 4
  2 4 0
  7 3 1
  7 1 5
  8 9 11
  8 11 10
  10 11 15
  10 15 14
  14 15 13
  14 13 12
  12 13 9
  12 9 8
  10 14 12
  10 12 8
  15 11 9
  15 9 13
  "#;
    const SPEC_RECTCROSS: &str = r#"8 4
  3/2 0 1
  -3/2 0 1
  -3/2 0 -1
  3/2 0 -1
  1 0 -5
  -1 0 -5
  1 0 5
  -1 0 5
  1 0 3
  1 3 2
  5 4 6
  5 6 7
  "#;
    const TWO_TRI_VERTS: [Point; 78] = [

[Frac::from_int(1), Frac::from_int(1), Frac::from_int(1)],
[Frac::from_int(1), Frac::from_int(4), Frac::from_int(1)],
[Frac::from_int(1), Frac::from_int(1), Frac::from_int(4)],
[Frac::from_int(2), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(-3), Frac::from_int(3), Frac::from_int(2)],
[Frac::from_int(-4), Frac::from_int(1), Frac::from_int(3)],
[Frac::from_int(2), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(-3), Frac::from_int(3), Frac::from_int(2)],
[Frac::from_int(0), Frac::from_int(3), Frac::from_int(5)],
[Frac::from_int(2), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(-3), Frac::from_int(3), Frac::from_int(2)],
[Frac::from_int(0), Frac::from_int(3), Frac::from_int(3)],
[Frac::from_int(1), Frac::from_int(0), Frac::from_int(0)],
[Frac::from_int(2), Frac::from_int(4), Frac::from_int(1)],
[Frac::from_int(-3), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(0), Frac::from_int(2), Frac::from_int(1)],
[Frac::from_int(-2), Frac::from_int(3), Frac::from_int(3)],
[Frac::from_int(0), Frac::from_int(1), Frac::from_int(3)],
[Frac::new(15, 10), Frac::from_int(2), Frac::new(5, 10)],
[Frac::from_int(-2), Frac::from_int(3), Frac::from_int(3)],
[Frac::from_int(0), Frac::from_int(1), Frac::from_int(3)],
[Frac::from_int(1), Frac::from_int(0), Frac::from_int(0)],
[Frac::from_int(-2), Frac::from_int(3), Frac::from_int(3)],
[Frac::from_int(0), Frac::from_int(1), Frac::from_int(3)],
[Frac::from_int(1), Frac::from_int(0), Frac::from_int(0)],
[Frac::from_int(-3), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(0), Frac::from_int(1), Frac::from_int(3)],
[Frac::from_int(1), Frac::from_int(0), Frac::from_int(0)],
[Frac::from_int(-1), Frac::from_int(1), Frac::from_int(1)],
[Frac::from_int(0), Frac::from_int(1), Frac::from_int(3)],
[Frac::from_int(3), Frac::from_int(-1), Frac::from_int(-1)],
[Frac::from_int(-1), Frac::from_int(1), Frac::from_int(1)],
[Frac::from_int(0), Frac::from_int(1), Frac::from_int(3)],
[Frac::from_int(0), Frac::new(5, 10), Frac::new(5, 10)],
[Frac::from_int(-1), Frac::from_int(1), Frac::from_int(1)],
[Frac::from_int(0), Frac::from_int(1), Frac::from_int(3)],
[Frac::from_int(2), Frac::from_int(1), Frac::from_int(1)],
[Frac::from_int(3), Frac::from_int(5), Frac::from_int(2)],
[Frac::from_int(-2), Frac::from_int(3), Frac::from_int(3)],
[Frac::from_int(2), Frac::from_int(1), Frac::from_int(1)],
[Frac::from_int(3), Frac::from_int(5), Frac::from_int(2)],
[Frac::from_int(-2), Frac::from_int(3), Frac::from_int(4)],
[Frac::from_int(2), Frac::from_int(2), Frac::from_int(5)],
[Frac::from_int(-3), Frac::from_int(3), Frac::from_int(5)],
[Frac::from_int(0), Frac::from_int(3), Frac::from_int(10)],
[Frac::from_int(0), Frac::from_int(0), Frac::from_int(0)],
[Frac::from_int(4), Frac::from_int(4), Frac::from_int(0)],
[Frac::from_int(-4), Frac::from_int(2), Frac::from_int(4)],
[Frac::from_int(0), Frac::new(15, 10), Frac::from_int(1)],
[Frac::from_int(1), Frac::new(25, 10), Frac::from_int(1)],
[Frac::from_int(-1), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(3), Frac::from_int(0), Frac::from_int(-2)],
[Frac::from_int(7), Frac::from_int(4), Frac::from_int(-2)],
[Frac::from_int(-1), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(3), Frac::from_int(0), Frac::from_int(-2)],
[Frac::from_int(3), Frac::from_int(6), Frac::from_int(2)],
[Frac::from_int(-1), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(7), Frac::from_int(4), Frac::from_int(-2)],
[Frac::from_int(3), Frac::from_int(6), Frac::from_int(2)],
[Frac::from_int(-1), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(5), Frac::from_int(2), Frac::from_int(-2)],
[Frac::from_int(1), Frac::from_int(4), Frac::from_int(2)],
[Frac::from_int(-3), Frac::from_int(0), Frac::from_int(2)],
[Frac::from_int(2), Frac::from_int(2), Frac::from_int(0)],
[Frac::from_int(1), Frac::from_int(4), Frac::from_int(2)],
[Frac::from_int(-3), Frac::from_int(0), Frac::from_int(2)],
[Frac::from_int(0), Frac::from_int(0), Frac::from_int(0)],
[Frac::from_int(4), Frac::from_int(4), Frac::from_int(0)],
[Frac::from_int(-3), Frac::from_int(0), Frac::from_int(2)],
[Frac::from_int(0), Frac::from_int(0), Frac::from_int(0)],
[Frac::from_int(4), Frac::from_int(4), Frac::from_int(0)],
[Frac::from_int(-1), Frac::from_int(2), Frac::from_int(2)],
[Frac::from_int(2), Frac::from_int(2), Frac::from_int(0)],
[Frac::from_int(4), Frac::from_int(4), Frac::from_int(0)],
[Frac::from_int(0), Frac::from_int(3), Frac::from_int(2)],
[Frac::from_int(0), Frac::from_int(0), Frac::from_int(0)],
[Frac::from_int(-4), Frac::from_int(2), Frac::from_int(4)],
[Frac::from_int(4), Frac::from_int(4), Frac::from_int(0)]
    ];

    #[test]
    fn mesh() {
        let mut arena = Arena::default();
        let verts = vec![
            arena.add_or_find_vert(pt(0, 0, 1), 0),
            arena.add_or_find_vert(pt(1, 0, 1), 1),
            arena.add_or_find_vert(
                [Frac::new(1, 2), Frac::from_int(1), Frac::from_int(1)],
                2,
            ),
        ];
        let faces = vec![arena.add_face(verts, 0, vec![10, 11, 12])];
        let mesh = IMesh { faces, verts: Vec::new() };
        assert!(mesh.face(0).is_tri());
    }

    #[test]
    fn triangulate_tri() {
        let mb = Builder::new(SPEC_TRIANGULATETRI);
        let im_tri = triangulate_polymesh(&mb.imesh);
        assert_eq!(im_tri.face_size(), 1);
    }
    #[test]
    fn triangulate_quad() {
        let mb = Builder::new(SPEC_TRIANGULATEQUAD);
        let im_tri = triangulate_polymesh(&mb.imesh);
        assert_eq!(im_tri.face_size(), 2);
    }
    #[test]
    fn triangulate_pentagon() {
        let mb = Builder::new(SPEC_TRIANGULATEPENTAGON);
        let im_tri = triangulate_polymesh(&mb.imesh);
        assert_eq!(im_tri.face_size(), 3);
    }
    #[test]
    fn triangulate_two_faces() {
        let mb = Builder::new(SPEC_TRIANGULATETWOFACES);
        let im_tri = triangulate_polymesh(&mb.imesh);
        assert_eq!(im_tri.face_size(), 7);
    }

    #[test]
    fn one_tri() {
        let mb = Builder::new(SPEC_ONETRI);
        let mut imesh = trimesh_self_intersect(&mb.imesh);
        imesh.populate_vert();
        assert_eq!(imesh.vert_size(), 3);
        assert_eq!(imesh.face_size(), 1);
        let f_in = mb.imesh.face(0);
        let f_out = imesh.face(0);
        assert_eq!(f_in.orig, f_out.orig);
        for i in 0..3 {
            assert_eq!(f_in.vert[i], f_out.vert[i]);
            assert_eq!(f_in.edge_orig[i], f_out.edge_orig[i]);
        }
    }

    fn tri_tri_check(spec: &str, reversed: bool) {
        let mb = Builder::new(spec);
        let mut out = trimesh_self_intersect(&mb.imesh);
        out.populate_vert();
        assert_eq!(out.vert_size(), 6);
        assert_eq!(out.face_size(), 6);
        let v: Vec<Point> = [
            pt(0, 0, 0),
            pt(4, 0, 0),
            pt(0, 4, 0),
            pt(1, 0, 0),
            pt(2, 0, 0),
            pt(1, 1, 0),
        ]
        .iter()
        .map(|&p| mb.arena.find_vert(p).unwrap().0)
        .collect();
        assert_eq!(mb.arena.find_vert(pt(0, 0, 0)).unwrap().1, 0);
        assert_eq!(mb.arena.find_vert(pt(4, 0, 0)).unwrap().1, 1);
        let (f0, f1, f2, f3, f4) = if !reversed {
            (
                find_tri_with_verts(&out, [v[4], v[1], v[5]]),
                find_tri_with_verts(&out, [v[3], v[4], v[5]]),
                find_tri_with_verts(&out, [v[0], v[3], v[5]]),
                find_tri_with_verts(&out, [v[0], v[5], v[2]]),
                find_tri_with_verts(&out, [v[5], v[1], v[2]]),
            )
        } else {
            (
                find_tri_with_verts(&out, [v[4], v[5], v[1]]),
                find_tri_with_verts(&out, [v[3], v[5], v[4]]),
                find_tri_with_verts(&out, [v[0], v[5], v[3]]),
                find_tri_with_verts(&out, [v[0], v[2], v[5]]),
                find_tri_with_verts(&out, [v[5], v[2], v[1]]),
            )
        };
        assert!(f0.is_some() && f1.is_some() && f2.is_some() && f3.is_some() && f4.is_some());
        let (f0, f1, f2, f3, f4) = (f0.unwrap(), f1.unwrap(), f2.unwrap(), f3.unwrap(), f4.unwrap());
        assert_eq!(
            count_tris_with_verts(
                &out,
                if reversed { [v[3], v[5], v[4]] } else { [v[3], v[4], v[5]] }
            ),
            2
        );
        assert_eq!(f0.orig, 0);
        assert!(f1.orig == 0 || f1.orig == 1);
        assert_eq!(f2.orig, 0);
        assert_eq!(f3.orig, 0);
        assert_eq!(f4.orig, 0);
        let e03 = find_edge_pos_in_tri(v[0], v[3], f2);
        let e34 = find_edge_pos_in_tri(v[3], v[4], f1);
        let e45 = find_edge_pos_in_tri(v[4], v[5], f1);
        let e05 = find_edge_pos_in_tri(v[0], v[5], f3);
        let e15 = find_edge_pos_in_tri(v[1], v[5], f0);
        assert!(e03 != -1 && e34 != -1 && e45 != -1 && e05 != -1 && e15 != -1);
        if !reversed {
            assert_eq!(f2.edge_orig[e03 as usize], 0);
            assert!(f1.edge_orig[e34 as usize] == 0
                || f1.edge_orig[e34 as usize] == MAX_FACE_LEN);
            assert_eq!(f1.edge_orig[e45 as usize], MAX_FACE_LEN + 1);
        } else {
            assert_eq!(f2.edge_orig[e03 as usize], 2);
            assert!(f1.edge_orig[e34 as usize] == 2
                || f1.edge_orig[e34 as usize] == MAX_FACE_LEN + 2);
            assert_eq!(f1.edge_orig[e45 as usize], MAX_FACE_LEN + 1);
        }
        assert_eq!(f3.edge_orig[e05 as usize], NO_INDEX);
        assert_eq!(f0.edge_orig[e15 as usize], NO_INDEX);
    }

    #[test]
    fn tri_tri() {
        tri_tri_check(SPEC_TRITRI, false);
    }
    #[test]
    fn tri_tri_reversed() {
        tri_tri_check(SPEC_TRITRIREVERSED, true);
    }

    #[test]
    fn two_tris() {
        let verts: Vec<Point> = TWO_TRI_VERTS.to_vec();
        let test_tris: [(usize, usize, usize, usize); 23] = [
            (0, 1, 8, 8),
            (0, 2, 8, 8),
            (0, 3, 8, 7),
            (4, 5, 6, 4),
            (4, 6, 6, 3),
            (4, 7, 5, 2),
            (4, 8, 4, 2),
            (4, 9, 5, 3),
            (4, 10, 6, 4),
            (4, 11, 6, 4),
            (4, 12, 6, 2),
            (4, 13, 6, 2),
            (0, 14, 6, 2),
            (15, 16, 6, 8),
            (15, 17, 8, 8),
            (15, 18, 10, 12),
            (15, 19, 8, 10),
            (15, 20, 12, 14),
            (15, 21, 10, 11),
            (15, 22, 5, 4),
            (15, 23, 4, 4),
            (15, 24, 5, 4),
            (15, 25, 3, 2),
        ];
        let perms = [[0, 1, 2], [0, 2, 1], [1, 0, 2]];
        for &(t0, t1, nv_out, nf_out) in &test_tris {
            for i in 0..3 {
                for j in 0..3 {
                    let _ = j;
                    let mut arena = Arena::default();
                    // Note: upstream indexes the second triangle's
                    // permutation with `i`, not `j`; preserved here.
                    let f0_verts: Vec<Point> = (0..3)
                        .map(|k| arena.add_or_find_vert(verts[3 * t0 + perms[i][k]], k as i64))
                        .collect();
                    let f1_verts: Vec<Point> = (0..3)
                        .map(|k| {
                            arena.add_or_find_vert(verts[3 * t1 + perms[i][k]], k as i64 + 3)
                        })
                        .collect();
                    let in_mesh = IMesh {
                        faces: vec![
                            arena.add_face(f0_verts, 0, vec![0, 1, 2]),
                            arena.add_face(f1_verts, 1, vec![3, 4, 5]),
                        ],
                        verts: Vec::new(),
                    };
                    let mut out_mesh = trimesh_self_intersect(&in_mesh);
                    out_mesh.populate_vert();
                    assert_eq!(out_mesh.vert_size(), nv_out);
                    assert_eq!(out_mesh.face_size(), nf_out);
                }
            }
        }
    }

    fn spec_counts(spec: &str, nv: usize, nf: usize) -> (Builder, IMesh) {
        let mb = Builder::new(spec);
        let mut out = trimesh_self_intersect(&mb.imesh);
        out.populate_vert();
        assert_eq!(out.vert_size(), nv);
        assert_eq!(out.face_size(), nf);
        (mb, out)
    }

    #[test]
    fn overlap_cluster() {
        spec_counts(SPEC_OVERLAPCLUSTER, 16, 18);
    }
    #[test]
    fn tri_corner_cross1() {
        spec_counts(SPEC_TRICORNERCROSS1, 10, 14);
    }
    #[test]
    fn tri_corner_cross2() {
        spec_counts(SPEC_TRICORNERCROSS2, 7, 8);
    }
    #[test]
    fn tri_corner_cross3() {
        spec_counts(SPEC_TRICORNERCROSS3, 10, 16);
    }

    #[test]
    fn tet_tet() {
        let (mb, out) = spec_counts(SPEC_TETTET, 11, 20);
        let half = Frac::new(1, 2);
        let three_half = Frac::new(3, 2);
        let one = Frac::from_int(1);
        let v1 = mb.arena.find_vert(pt(2, 0, 0)).unwrap().0;
        let v8 = mb.arena.find_vert([half, half, one]).unwrap_or(([half, half, one], NO_INDEX)).0;
        let v9 = mb
            .arena
            .find_vert([three_half, half, one])
            .unwrap_or(([three_half, half, one], NO_INDEX))
            .0;
        let f = find_tri_with_verts(&out, [v1, v8, v9]).expect("tri (v1, v8, v9)");
        assert_eq!(f.orig, 1);
        let v1pos = if f.vert[0] == v1 {
            0
        } else if f.vert[1] == v1 {
            1
        } else {
            2
        };
        assert_eq!(f.edge_orig[v1pos], NO_INDEX);
        assert_eq!(f.edge_orig[(v1pos + 1) % 3], NO_INDEX);
        assert_eq!(f.edge_orig[(v1pos + 2) % 3], 1001);
        assert!(!f.is_intersect[v1pos]);
        assert!(f.is_intersect[(v1pos + 1) % 3]);
        assert!(!f.is_intersect[(v1pos + 2) % 3]);
    }

    #[test]
    fn cube_cube_step() {
        spec_counts(SPEC_CUBECUBESTEP, 22, 56);
        let mb2 = Builder::new(SPEC_CUBECUBESTEP);
        let mut out2 = trimesh_nary_intersect(&mb2.imesh, &|t| if t < 12 { 0 } else { 1 });
        out2.populate_vert();
        assert_eq!(out2.vert_size(), 22);
        assert_eq!(out2.face_size(), 56);
    }

    #[test]
    fn rect_cross() {
        spec_counts(SPEC_RECTCROSS, 17, 28);
    }

    // ---------- perf cases (DO_PERF_TESTS 0 upstream) ----------
    fn frac_from_f64(v: f64) -> Frac {
        // Rational approximation; exactness is not asserted in perf cases.
        Frac::new((v * 1_000_000_000.0).round() as i128, 1_000_000_000)
    }
    fn sphere_faces(
        nrings: usize,
        center: [f64; 3],
        radius: f64,
        vid_start: i64,
        fid_start: i64,
        arena: &mut Arena,
    ) -> Vec<Face> {
        let nsegs = 2 * nrings;
        let verts_num = nsegs * (nrings - 1) + 2;
        let mut vert: Vec<Point> = vec![pt(0, 0, 0); verts_num];
        let vert_index = |seg: usize, ring: usize| -> usize {
            if ring == 0 {
                verts_num - 2
            } else if ring == nrings {
                verts_num - 1
            } else {
                seg * (nrings - 1) + (ring - 1)
            }
        };
        let mut vid = vid_start;
        for s in 0..nsegs {
            let phi = s as f64 * 2.0 * std::f64::consts::PI / nsegs as f64;
            for r in 1..nrings {
                let theta = r as f64 * std::f64::consts::PI / nrings as f64;
                let p = [
                    frac_from_f64(radius * theta.sin() * phi.cos() + center[0]),
                    frac_from_f64(radius * theta.sin() * phi.sin() + center[1]),
                    frac_from_f64(radius * theta.cos() + center[2]),
                ];
                vert[vert_index(s, r)] = arena.add_or_find_vert(p, vid);
                vid += 1;
            }
        }
        let top = arena.add_or_find_vert(
            [
                frac_from_f64(center[0]),
                frac_from_f64(center[1]),
                frac_from_f64(center[2] + radius),
            ],
            vid,
        );
        vid += 1;
        let bot = arena.add_or_find_vert(
            [
                frac_from_f64(center[0]),
                frac_from_f64(center[1]),
                frac_from_f64(center[2] - radius),
            ],
            vid,
        );
        vert[vert_index(0, 0)] = top;
        vert[vert_index(0, nrings)] = bot;
        let mut faces = Vec::new();
        let mut fid = fid_start;
        for s in 0..nsegs {
            let snext = (s + 1) % nsegs;
            for r in 0..nrings {
                let i0 = vert_index(s, r);
                let i1 = vert_index(s, r + 1);
                let i2 = vert_index(snext, r + 1);
                let i3 = vert_index(snext, r);
                if r == 0 {
                    faces.push(arena.add_face(vec![vert[i0], vert[i1], vert[i2]], fid, vec![0; 3]));
                    fid += 1;
                } else if r == nrings - 1 {
                    faces.push(arena.add_face(vec![vert[i0], vert[i1], vert[i3]], fid, vec![0; 3]));
                    fid += 1;
                } else {
                    faces.push(arena.add_face(vec![vert[i0], vert[i1], vert[i2]], fid, vec![0; 3]));
                    fid += 1;
                    faces.push(arena.add_face(vec![vert[i2], vert[i3], vert[i0]], fid, vec![0; 3]));
                    fid += 1;
                }
            }
        }
        faces
    }
    fn grid_faces(
        x_subdiv: usize,
        y_subdiv: usize,
        size: f64,
        center: [f64; 3],
        rot_deg: f64,
        vid_start: i64,
        fid_start: i64,
        arena: &mut Arena,
    ) -> Vec<Face> {
        let mut vert = vec![pt(0, 0, 0); x_subdiv * y_subdiv];
        let r = size / 2.0;
        let dx = size / (x_subdiv - 1) as f64;
        let dy = size / (y_subdiv - 1) as f64;
        let rot = rot_deg * std::f64::consts::PI / 180.0;
        let mut vid = vid_start;
        for iy in 0..y_subdiv {
            for ix in 0..x_subdiv {
                let xx = ix as f64 * dx - r;
                let yy = iy as f64 * dy - r;
                let (x, y) = if rot_deg != 0.0 {
                    (
                        center[0] + xx * rot.cos() - yy * rot.sin(),
                        center[1] + xx * rot.sin() + yy * rot.cos(),
                    )
                } else {
                    (center[0] + xx, center[1] + yy)
                };
                let p = [frac_from_f64(x), frac_from_f64(y), frac_from_f64(center[2])];
                vert[iy * x_subdiv + ix] = arena.add_or_find_vert(p, vid);
                vid += 1;
            }
        }
        let mut faces = Vec::new();
        let mut fid = fid_start;
        for iy in 0..y_subdiv - 1 {
            for ix in 0..x_subdiv - 1 {
                let i0 = iy * x_subdiv + ix;
                let i1 = (iy + 1) * x_subdiv + ix;
                let i2 = (iy + 1) * x_subdiv + ix + 1;
                let i3 = iy * x_subdiv + ix + 1;
                faces.push(arena.add_face(vec![vert[i0], vert[i1], vert[i2]], fid, vec![0; 3]));
                fid += 1;
                faces.push(arena.add_face(vec![vert[i2], vert[i3], vert[i0]], fid, vec![0; 3]));
                fid += 1;
            }
        }
        faces
    }
    fn perf_run(mesh: &IMesh, split: Option<usize>) {
        let start = Instant::now();
        let out = match split {
            Some(nf) => trimesh_nary_intersect(mesh, &|t| if t < nf { 0 } else { 1 }),
            None => trimesh_self_intersect(mesh),
        };
        println!(
            "intersect time: {:?}, out faces: {}",
            start.elapsed(),
            out.face_size()
        );
    }
    fn sphere_sphere_test(nrings: usize, y_offset: f64, use_self: bool) {
        let mut arena = Arena::default();
        let mut faces = sphere_faces(nrings, [0.0, 0.0, 0.0], 1.0, 0, 0, &mut arena);
        let nf = faces.len();
        let nv = (2 * nrings) * (nrings - 1) + 2;
        faces.extend(sphere_faces(
            nrings,
            [0.0, y_offset, 0.0],
            1.0,
            nv as i64,
            nv as i64,
            &mut arena,
        ));
        let mesh = IMesh { faces, verts: Vec::new() };
        perf_run(&mesh, if use_self { None } else { Some(nf) });
    }
    fn sphere_grid_test(nrings: usize, grid_level: usize, z_offset: f64, use_self: bool) {
        let mut arena = Arena::default();
        let mut faces = sphere_faces(nrings, [0.0, 0.0, z_offset], 1.0, 0, 0, &mut arena);
        let nf = faces.len();
        let nv = (2 * nrings) * (nrings - 1) + 2;
        let subdivs = 1usize << grid_level;
        faces.extend(grid_faces(
            subdivs,
            subdivs,
            4.0,
            [0.0, 0.0, 0.0],
            0.0,
            nv as i64,
            nv as i64,
            &mut arena,
        ));
        let mesh = IMesh { faces, verts: Vec::new() };
        perf_run(&mesh, if use_self { None } else { Some(nf) });
    }
    fn grid_grid_test(
        x_level_1: usize,
        y_level_1: usize,
        x_level_2: usize,
        y_level_2: usize,
        x_off: f64,
        y_off: f64,
        rot_deg: f64,
        use_self: bool,
    ) {
        let mut arena = Arena::default();
        let mut faces = grid_faces(
            1 << x_level_1,
            1 << y_level_1,
            4.0,
            [0.0, 0.0, 0.0],
            0.0,
            0,
            0,
            &mut arena,
        );
        let nf = faces.len();
        let nv = (1usize << x_level_1) * (1usize << y_level_1);
        faces.extend(grid_faces(
            1 << x_level_2,
            1 << y_level_2,
            4.0,
            [x_off, y_off, 0.0],
            rot_deg,
            nv as i64,
            nv as i64,
            &mut arena,
        ));
        let mesh = IMesh { faces, verts: Vec::new() };
        perf_run(&mesh, if use_self { None } else { Some(nf) });
    }

    #[test]
    #[ignore = "benchmark"]
    fn perf_sphere_sphere() {
        sphere_sphere_test(512, 0.5, false);
    }
    #[test]
    #[ignore = "benchmark"]
    fn perf_sphere_sphere_self() {
        sphere_sphere_test(64, 0.5, true);
    }
    #[test]
    #[ignore = "benchmark"]
    fn perf_sphere_grid() {
        sphere_grid_test(512, 4, 0.1, false);
    }
    #[test]
    #[ignore = "benchmark"]
    fn perf_sphere_grid_self() {
        sphere_grid_test(64, 4, 0.1, true);
    }
    #[test]
    #[ignore = "benchmark"]
    fn perf_grid_grid() {
        grid_grid_test(8, 2, 4, 2, 0.1, 0.1, 0.0, false);
    }
    #[test]
    #[ignore = "benchmark"]
    fn perf_grid_grid_tilt() {
        grid_grid_test(8, 2, 4, 2, 0.0, 0.0, 1.0, false);
    }
}
