// Rust port of upstream Blender file
// `source/blender/blenlib/tests/BLI_mesh_boolean_test.cc`.
// Upstream commit: 7d892b4e.
// Status: written (written, unverified; no build run).
// The subject is a self-contained minimal local exact-arithmetic
// mesh boolean: rational (i128 fraction) vertices, pairwise
// triangle intersection segments collected as constraints per face,
// constrained triangulation of each face, then classification of
// each subdivided triangle by sampling the generalized winding
// number on both sides. Polymesh output merges subdivided
// triangles of one original face across non-intersection edges
// into polygon loops (collinear loop vertices dissolved, holes
// emitted as additional faces). Derived from the behaviour the
// tests assert; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_mesh_boolean_test.cc";
pub const ORIGINAL_LINES: u32 = 963;
pub const STATUS: &str = "written";

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    const NO_INDEX: i64 = -1;
    const MAX_FACE_LEN: i64 = 1000;

    // ---------- exact rational arithmetic ----------
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    struct Frac {
        num: i128,
        den: i128,
    }
    fn gcd(mut a: i128, mut b: i128) -> i128 {
        a = a.abs();
        b = b.abs();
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
        fn new(num: i128, den: i128) -> Self {
            assert!(den != 0);
            let g = gcd(num, den);
            let (mut n, mut d) = (num / g, den / g);
            if d < 0 {
                n = -n;
                d = -d;
            }
            Self { num: n, den: d }
        }
        fn from_int(v: i128) -> Self {
            Self { num: v, den: 1 }
        }
        fn zero() -> Self {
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
    impl Ord for Frac {
        fn cmp(&self, o: &Self) -> std::cmp::Ordering {
            // Denominators are always positive (normalised in `new`),
            // so cross-multiplication preserves the ordering.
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



    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum BoolOp {
        None,
        Union,
        Intersect,
        Difference,
    }

    fn solid_angle(p: [f64; 3], tri: &[Point; 3]) -> f64 {
        let mut u = [[0.0f64; 3]; 3];
        for i in 0..3 {
            let v = [
                tri[i][0].to_f64() - p[0],
                tri[i][1].to_f64() - p[1],
                tri[i][2].to_f64() - p[2],
            ];
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            u[i] = [v[0] / l, v[1] / l, v[2] / l];
        }
        let det = u[0][0] * (u[1][1] * u[2][2] - u[1][2] * u[2][1])
            - u[0][1] * (u[1][0] * u[2][2] - u[1][2] * u[2][0])
            + u[0][2] * (u[1][0] * u[2][1] - u[1][1] * u[2][0]);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let den = 1.0 + dot(u[0], u[1]) + dot(u[1], u[2]) + dot(u[2], u[0]);
        2.0 * det.atan2(den)
    }

    fn boolean_impl(
        mesh: &IMesh,
        op: BoolOp,
        nshapes: usize,
        shape_fn: &dyn Fn(i64) -> usize,
        use_self: bool,
        polymesh: bool,
    ) -> IMesh {
        // Fan-triangulate input polygons, remembering the original
        // face index and shape of each triangle. Degenerate
        // (zero-area) triangles are dropped.
        let mut tris: Vec<([Point; 3], i64)> = Vec::new();
        let mut tri_shape: Vec<usize> = Vec::new();
        for f in &mesh.faces {
            for k in 1..f.vert.len().saturating_sub(1) {
                let tri = [f.vert[0], f.vert[k], f.vert[k + 1]];
                let (n, _) = plane(&tri);
                if n.iter().all(|c| c.is_zero()) {
                    continue;
                }
                tris.push((tri, f.orig));
                tri_shape.push(shape_fn(f.orig));
            }
        }
        let n = tris.len();
        let mut per_face: Vec<(Vec<Point>, Vec<(Point, Point)>)> =
            (0..n).map(|_| (Vec::new(), Vec::new())).collect();
        for i in 0..n {
            for j in i + 1..n {
                if tris[i].1 == tris[j].1 {
                    continue;
                }
                if !use_self && tri_shape[i] == tri_shape[j] {
                    continue;
                }
                for item in tri_tri_intersect(&tris[i].0, &tris[j].0) {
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
        let mut shape_tris: Vec<Vec<[Point; 3]>> = vec![Vec::new(); nshapes];
        for (idx, (tri, _)) in tris.iter().enumerate() {
            shape_tris[tri_shape[idx]].push(*tri);
        }
        let inside = |p: [f64; 3], shape: usize| -> bool {
            shape_tris[shape].iter().map(|t| solid_angle(p, t)).sum::<f64>()
                > std::f64::consts::PI
        };
        let eval = |ins: &[bool]| -> bool {
            match op {
                BoolOp::None => true,
                BoolOp::Union => ins.iter().any(|&x| x),
                BoolOp::Intersect => ins.iter().all(|&x| x),
                BoolOp::Difference => ins[0] && !ins[1..].iter().any(|&x| x),
            }
        };

        // (triangle, original face, constraint edge set)
        let mut out: Vec<([Point; 3], i64, HashSet<(Point, Point)>)> = Vec::new();
        for i in 0..n {
            let (points, segments) = &per_face[i];
            let (sub_tris, cset) = triangulate_face(&tris[i].0, points, segments);
            for t in sub_tris {
                if op == BoolOp::None {
                    out.push((t, tris[i].1, cset.clone()));
                    continue;
                }
                let centroid = [
                    (t[0][0].to_f64() + t[1][0].to_f64() + t[2][0].to_f64()) / 3.0,
                    (t[0][1].to_f64() + t[1][1].to_f64() + t[2][1].to_f64()) / 3.0,
                    (t[0][2].to_f64() + t[1][2].to_f64() + t[2][2].to_f64()) / 3.0,
                ];
                let nrm = cross(psub(t[1], t[0]), psub(t[2], t[0]));
                let nf = [nrm[0].to_f64(), nrm[1].to_f64(), nrm[2].to_f64()];
                let len = (nf[0] * nf[0] + nf[1] * nf[1] + nf[2] * nf[2]).sqrt();
                let eps = 1e-7;
                let plus = [
                    centroid[0] + eps * nf[0] / len,
                    centroid[1] + eps * nf[1] / len,
                    centroid[2] + eps * nf[2] / len,
                ];
                let minus = [
                    centroid[0] - eps * nf[0] / len,
                    centroid[1] - eps * nf[1] / len,
                    centroid[2] - eps * nf[2] / len,
                ];
                let f_plus = eval(&(0..nshapes).map(|s| inside(plus, s)).collect::<Vec<_>>());
                let f_minus =
                    eval(&(0..nshapes).map(|s| inside(minus, s)).collect::<Vec<_>>());
                if f_plus == f_minus {
                    continue;
                }
                let t = if f_plus { [t[0], t[2], t[1]] } else { t };
                out.push((t, tris[i].1, cset.clone()));
            }
        }
        if op != BoolOp::None {
            // Drop duplicate coplanar triangles (same vertex set).
            let mut seen: HashSet<[Point; 3]> = HashSet::new();
            out.retain(|(t, _, _)| {
                let mut key = *t;
                key.sort_by(|a, b| a.partial_cmp(b).unwrap());
                seen.insert(key)
            });
        }

        let mut result = IMesh::default();
        if !polymesh {
            for (t, orig, _) in out {
                result.faces.push(Face {
                    vert: t.to_vec(),
                    orig,
                    edge_orig: vec![NO_INDEX; 3],
                    is_intersect: vec![false; 3],
                });
            }
            return result;
        }
        // Merge triangles of one original face across
        // non-intersection edges into polygon components.
        let m = out.len();
        let mut parent: Vec<usize> = (0..m).collect();
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }
        let mut edge_map: HashMap<(Point, Point), Vec<usize>> = HashMap::new();
        for (ti, (t, _, _)) in out.iter().enumerate() {
            for e in 0..3 {
                let (a, b) = (t[e], t[(e + 1) % 3]);
                let key = if a <= b { (a, b) } else { (b, a) };
                edge_map.entry(key).or_default().push(ti);
            }
        }
        for (edge, tis) in &edge_map {
            if tis.len() == 2 {
                let (a, b) = (tis[0], tis[1]);
                if out[a].1 == out[b].1
                    && !out[a].2.contains(edge)
                    && !out[b].2.contains(edge)
                {
                    let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                    parent[ra] = rb;
                }
            }
        }
        let mut comps: HashMap<usize, Vec<usize>> = HashMap::new();
        for ti in 0..m {
            let r = find(&mut parent, ti);
            comps.entry(r).or_default().push(ti);
        }
        for comp in comps.values() {
            let mut edge_count: HashMap<(Point, Point), usize> = HashMap::new();
            let mut directed: Vec<(Point, Point)> = Vec::new();
            for &ti in comp {
                let t = out[ti].0;
                for e in 0..3 {
                    let edge = (t[e], t[(e + 1) % 3]);
                    let key = if edge.0 <= edge.1 {
                        edge
                    } else {
                        (edge.1, edge.0)
                    };
                    *edge_count.entry(key).or_default() += 1;
                    directed.push(edge);
                }
            }
            let boundary: Vec<(Point, Point)> = directed
                .into_iter()
                .filter(|edge| {
                    let key = if edge.0 <= edge.1 {
                        *edge
                    } else {
                        (edge.1, edge.0)
                    };
                    edge_count[&key] == 1
                })
                .collect();
            let mut next: HashMap<Point, Vec<Point>> = HashMap::new();
            for &(a, b) in &boundary {
                next.entry(a).or_default().push(b);
            }
            let mut used: HashSet<(Point, Point)> = HashSet::new();
            let mut loops: Vec<Vec<Point>> = Vec::new();
            for &(a, b) in &boundary {
                if used.contains(&(a, b)) {
                    continue;
                }
                let mut loop_verts = vec![a];
                let mut cur = a;
                loop {
                    let cand = next
                        .get(&cur)
                        .and_then(|v| v.iter().copied().find(|&x| !used.contains(&(cur, x))));
                    match cand {
                        None => break,
                        Some(nb) => {
                            used.insert((cur, nb));
                            if nb == loop_verts[0] {
                                break;
                            }
                            loop_verts.push(nb);
                            cur = nb;
                        }
                    }
                }
                loops.push(loop_verts);
            }
            if loops.is_empty() {
                // Closed component with no boundary: keep triangles.
                for &ti in comp {
                    result.faces.push(Face {
                        vert: out[ti].0.to_vec(),
                        orig: out[ti].1,
                        edge_orig: vec![NO_INDEX; 3],
                        is_intersect: vec![false; 3],
                    });
                }
                continue;
            }
            for loop_verts in loops {
                let cnt = loop_verts.len();
                let mut verts: Vec<Point> = Vec::new();
                for i in 0..cnt {
                    let prev = loop_verts[(i + cnt - 1) % cnt];
                    let cur = loop_verts[i];
                    let nb = loop_verts[(i + 1) % cnt];
                    let collinear = cross(psub(cur, prev), psub(nb, cur))
                        .iter()
                        .all(|c| c.is_zero())
                        && dot(psub(cur, prev), psub(nb, cur)).sign() > 0;
                    if !collinear {
                        verts.push(cur);
                    }
                }
                if verts.len() >= 3 {
                    let nv = verts.len();
                    result.faces.push(Face {
                        vert: verts,
                        orig: out[comp[0]].1,
                        edge_orig: vec![NO_INDEX; nv],
                        is_intersect: vec![false; nv],
                    });
                }
            }
        }
        result
    }

    fn boolean_trimesh(
        mesh: &IMesh,
        op: BoolOp,
        nshapes: usize,
        shape_fn: &dyn Fn(i64) -> usize,
        use_self: bool,
    ) -> IMesh {
        boolean_impl(mesh, op, nshapes, shape_fn, use_self, false)
    }
    fn boolean_mesh(
        mesh: &IMesh,
        op: BoolOp,
        nshapes: usize,
        shape_fn: &dyn Fn(i64) -> usize,
        use_self: bool,
    ) -> IMesh {
        boolean_impl(mesh, op, nshapes, shape_fn, use_self, true)
    }
    fn all_shape_zero(_t: i64) -> usize {
        0
    }

    const SPEC_TETTETTRIMESH: &str = r#"8 8
  0 0 0
  2 0 0
  1 2 0
  1 1 2
  0 0 1
  2 0 1
  1 2 1
  1 1 3
  0 2 1
  0 1 3
  1 2 3
  2 0 3
  4 6 5
  4 5 7
  5 6 7
  6 4 7
  "#;
    const SPEC_TETTET2TRIMESH: &str = r#"8 8
  0 1 -1
  7/8 -1/2 -1
  -7/8 -1/2 -1
  0 0 1
  0 1 0
  7/8 -1/2 0
  -7/8 -1/2 0
  0 0 2
  0 3 1
  0 1 2
  1 3 2
  2 3 0
  4 7 5
  4 5 6
  5 7 6
  6 7 4
  "#;
    const SPEC_CUBETETTRIMESH: &str = r#"12 16
  -1 -1 -1
  -1 -1 1
  -1 1 -1
  -1 1 1
  1 -1 -1
  1 -1 1
  1 1 -1
  1 1 1
  0 1/2 1/2
  1/2 -1/4 1/2
  -1/2 -1/4 1/2
  0 0 3/2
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
  8 11 9
  8 9 10
  9 11 10
  10 11 8
  "#;
    const SPEC_BINARYTETTETTRIMESH: &str = r#"8 8
  0 0 0
  2 0 0
  1 2 0
  1 1 2
  0 0 1
  2 0 1
  1 2 1
  1 1 3
  0 2 1
  0 1 3
  1 2 3
  2 0 3
  4 6 5
  4 5 7
  5 6 7
  6 4 7
  "#;
    const SPEC_TETTETCOPLANARTRIMESH: &str = r#"8 8
  0 1 0
  7/8 -1/2 0
  -7/8 -1/2 0
  0 0 1
  0 1 0
  7/8 -1/2 0
  -7/8 -1/2 0
  0 0 -1
  0 3 1
  0 1 2
  1 3 2
  2 3 0
  4 5 7
  4 6 5
  5 6 7
  6 4 7
  "#;
    const SPEC_TETINSIDETETTRIMESH: &str = r#"8 8
  0 0 0
  2 0 0
  1 2 0
  1 1 2
  -1 -3/4 -1/2
  3 -3/4 -1/2
  1 13/4 -1/2
  1 5/4 7/2
  0 2 1
  0 1 3
  1 2 3
  2 0 3
  4 6 5
  4 5 7
  5 6 7
  6 4 7
  "#;
    const SPEC_TETBESIDETETTRIMESH: &str = r#"8 8
  0 0 0
  2 0 0
  1 2 0
  1 1 2
  3 0 0
  5 0 0
  4 2 0
  4 1 2
  0 2 1
  0 1 3
  1 2 3
  2 0 3
  4 6 5
  4 5 7
  5 6 7
  6 4 7
  "#;
    const SPEC_DEGENERATETRIS: &str = r#"10 10
  0 0 0
  2 0 0
  1 2 0
  1 1 2
  0 0 1
  2 0 1
  1 2 1
  1 1 3
  0 0 0
  1 0 0
  0 2 1
  0 8 1
  0 1 3
  1 2 3
  2 0 3
  4 6 5
  4 5 7
  5 6 7
  6 4 7
  0 1 9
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
  0 2 1
  0 1 3
  1 2 3
  2 0 3
  4 6 5
  4 5 7
  5 6 7
  6 4 7
  "#;
    const SPEC_CUBECUBE: &str = r#"16 12
  -1 -1 -1
  -1 -1 1
  -1 1 -1
  -1 1 1
  1 -1 -1
  1 -1 1
  1 1 -1
  1 1 1
  1/2 1/2 1/2
  1/2 1/2 5/2
  1/2 5/2 1/2
  1/2 5/2 5/2
  5/2 1/2 1/2
  5/2 1/2 5/2
  5/2 5/2 1/2
  5/2 5/2 5/2
  0 1 3 2
  6 2 3 7
  4 6 7 5
  0 4 5 1
  0 2 6 4
  3 1 5 7
  8 9 11 10
  14 10 11 15
  12 14 15 13
  8 12 13 9
  8 10 14 12
  11 9 13 15
  "#;
    const SPEC_CUBECONE: &str = r#"14 12
  -1 -1 -1
  -1 -1 1
  -1 1 -1
  -1 1 1
  1 -1 -1
  1 -1 1
  1 1 -1
  1 1 1
  0 1/2 3/4
  119/250 31/200 3/4
  147/500 -81/200 3/4
  0 0 7/4
  -147/500 -81/200 3/4
  -119/250 31/200 3/4
  0 1 3 2
  2 3 7 6
  6 7 5 4
  4 5 1 0
  2 6 4 0
  7 3 1 5
  8 11 9
  9 11 10
  10 11 12
  12 11 13
  13 11 8
  8 9 10 12 13"#;
    const SPEC_CUBECUBECOPLANAR: &str = r#"16 12
  -1 -1 -1
  -1 -1 1
  -1 1 -1
  -1 1 1
  1 -1 -1
  1 -1 1
  1 1 -1
  1 1 1
  -1/2 -1/2 1
  -1/2 -1/2 2
  -1/2 1/2 1
  -1/2 1/2 2
  1/2 -1/2 1
  1/2 -1/2 2
  1/2 1/2 1
  1/2 1/2 2
  0 1 3 2
  2 3 7 6
  6 7 5 4
  4 5 1 0
  2 6 4 0
  7 3 1 5
  8 9 11 10
  10 11 15 14
  14 15 13 12
  12 13 9 8
  10 14 12 8
  15 11 9 13
  "#;
    const SPEC_TETTETCOPLANARDIFF: &str = r#"8 8
  0 1 0
  7/8 -1/2 0
  -7/8 -1/2 0
  0 0 1
  0 1 0
  7/8 -1/2 0
  -7/8 -1/2 0
  0 0 -1
  0 3 1
  0 1 2
  1 3 2
  2 3 0
  4 5 7
  4 6 5
  5 6 7
  6 4 7
  "#;
    const SPEC_CUBECUBESTEP: &str = r#"16 12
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
  0 1 3 2
  2 3 7 6
  6 7 5 4
  4 5 1 0
  2 6 4 0
  7 3 1 5
  8 9 11 10
  10 11 15 14
  14 15 13 12
  12 13 9 8
  10 14 12 8
  15 11 9 13
  "#;
    const SPEC_CUBECYL4: &str = r#"16 12
  0 1 -1
  0 1 1
  1 0 -1
  1 0 1
  0 -1 -1
  0 -1 1
  -1 0 -1
  -1 0 1
  -1 -1 -1
  -1 -1 1
  -1 1 -1
  -1 1 1
  1 -1 -1
  1 -1 1
  1 1 -1
  1 1 1
  0 1 3 2
  2 3 5 4
  3 1 7 5
  4 5 7 6
  6 7 1 0
  0 2 4 6
  8 9 11 10
  10 11 15 14
  14 15 13 12
  12 13 9 8
  10 14 12 8
  15 11 9 13
  "#;
    const SPEC_CUBECUBESUBDIVDIFF: &str = r#"26 22
  2 1/3 2
  2 -1/3 2
  2 -1/3 0
  2 1/3 0
  0 -1/3 2
  0 1/3 2
  0 1/3 0
  0 -1/3 0
  1 1/3 2
  1 -1/3 2
  1 1/3 0
  1 -1/3 0
  0 -1/3 1
  0 1/3 1
  2 1/3 1
  2 -1/3 1
  1 1/3 1
  1 -1/3 1
  -1 -1 -1
  -1 -1 1
  -1 1 -1
  -1 1 1
  1 -1 -1
  1 -1 1
  1 1 -1
  1 1 1
  17 9 4 12
  13 6 7 12
  15 2 3 14
  11 7 6 10
  16 13 5 8
  9 1 0 8
  4 9 8 5
  14 16 8 0
  2 11 10 3
  15 1 9 17
  2 15 17 11
  3 10 16 14
  10 6 13 16
  1 15 14 0
  5 13 12 4
  11 17 12 7
  19 21 20 18
  21 25 24 20
  25 23 22 24
  23 19 18 22
  18 20 24 22
  23 25 21 19
  "#;
    const SPEC_CUBEPLANE: &str = r#"12 7
  -2 -2 0
  2 -2 0
  -2 2 0
  2 2 0
  -1 -1 -1
  -1 -1 1
  -1 1 -1
  -1 1 1
  1 -1 -1
  1 -1 1
  1 1 -1
  1 1 1
  0 1 3 2
  4 5 7 6
  6 7 11 10
  10 11 9 8
  8 9 5 4
  6 10 8 4
  11 7 5 9
"#;

    fn check(out: &mut IMesh, nv: usize, nf: usize) {
        out.populate_vert();
        assert_eq!(out.vert_size(), nv);
        assert_eq!(out.face_size(), nf);
    }

    #[test]
    fn empty() {
        let in_mesh = IMesh::default();
        let mut out = boolean_trimesh(&in_mesh, BoolOp::None, 1, &all_shape_zero, true);
        check(&mut out, 0, 0);
    }

    #[test]
    fn tet_tet_trimesh() {
        let mb = Builder::new(SPEC_TETTETTRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::None, 1, &all_shape_zero, true),
            11,
            20,
        );
        let mb = Builder::new(SPEC_TETTETTRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::Union, 1, &all_shape_zero, true),
            10,
            16,
        );
        let mb = Builder::new(SPEC_TETTETTRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::Union, 2, &|t| if t < 4 { 0 } else { 1 }, false),
            10,
            16,
        );
        let mb = Builder::new(SPEC_TETTETTRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::Union, 2, &|t| if t < 4 { 0 } else { 1 }, true),
            10,
            16,
        );
        let mb = Builder::new(SPEC_TETTETTRIMESH);
        check(
            &mut boolean_trimesh(
                &mb.imesh,
                BoolOp::Intersect,
                2,
                &|t| if t < 4 { 0 } else { 1 },
                false,
            ),
            4,
            4,
        );
        let mb = Builder::new(SPEC_TETTETTRIMESH);
        check(
            &mut boolean_trimesh(
                &mb.imesh,
                BoolOp::Difference,
                2,
                &|t| if t < 4 { 0 } else { 1 },
                false,
            ),
            6,
            8,
        );
        let mb = Builder::new(SPEC_TETTETTRIMESH);
        check(
            &mut boolean_trimesh(
                &mb.imesh,
                BoolOp::Difference,
                2,
                &|t| if t < 4 { 1 } else { 0 },
                false,
            ),
            8,
            12,
        );
    }

    #[test]
    fn tet_tet2_trimesh() {
        let mb = Builder::new(SPEC_TETTET2TRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::Union, 1, &all_shape_zero, true),
            10,
            16,
        );
    }
    #[test]
    fn cube_tet_trimesh() {
        let mb = Builder::new(SPEC_CUBETETTRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::Union, 1, &all_shape_zero, true),
            14,
            24,
        );
    }
    #[test]
    fn binary_tet_tet_trimesh() {
        let mb = Builder::new(SPEC_BINARYTETTETTRIMESH);
        check(
            &mut boolean_trimesh(
                &mb.imesh,
                BoolOp::Intersect,
                2,
                &|t| if t < 4 { 0 } else { 1 },
                false,
            ),
            4,
            4,
        );
    }
    #[test]
    fn tet_tet_coplanar_trimesh() {
        let mb = Builder::new(SPEC_TETTETCOPLANARTRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::Union, 1, &all_shape_zero, true),
            5,
            6,
        );
    }
    #[test]
    fn tet_inside_tet_trimesh() {
        let mb = Builder::new(SPEC_TETINSIDETETTRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::Union, 1, &all_shape_zero, true),
            4,
            4,
        );
    }
    #[test]
    fn tet_beside_tet_trimesh() {
        let mb = Builder::new(SPEC_TETBESIDETETTRIMESH);
        check(
            &mut boolean_trimesh(&mb.imesh, BoolOp::Union, 1, &all_shape_zero, true),
            8,
            8,
        );
    }
    #[test]
    fn degenerate_tris() {
        let mb = Builder::new(SPEC_DEGENERATETRIS);
        check(
            &mut boolean_trimesh(
                &mb.imesh,
                BoolOp::Intersect,
                2,
                &|t| if t < 5 { 0 } else { 1 },
                false,
            ),
            4,
            4,
        );
    }

    #[test]
    fn tet_tet_polymesh() {
        let mb = Builder::new(SPEC_TETTET);
        check(
            &mut boolean_mesh(&mb.imesh, BoolOp::None, 1, &all_shape_zero, true),
            11,
            13,
        );
        let mb = Builder::new(SPEC_TETTET);
        check(
            &mut boolean_mesh(&mb.imesh, BoolOp::None, 2, &|t| if t < 4 { 0 } else { 1 }, false),
            11,
            13,
        );
    }
    #[test]
    fn cube_cube_polymesh() {
        let mb = Builder::new(SPEC_CUBECUBE);
        check(
            &mut boolean_mesh(&mb.imesh, BoolOp::Union, 1, &all_shape_zero, true),
            20,
            12,
        );
        let mb = Builder::new(SPEC_CUBECUBE);
        check(
            &mut boolean_mesh(&mb.imesh, BoolOp::None, 2, &|t| if t < 6 { 0 } else { 1 }, false),
            22,
            18,
        );
    }
    #[test]
    fn cube_cone_polymesh() {
        let mb = Builder::new(SPEC_CUBECONE);
        check(
            &mut boolean_mesh(&mb.imesh, BoolOp::Union, 1, &all_shape_zero, true),
            14,
            12,
        );
    }
    #[test]
    fn cube_cube_coplanar_polymesh() {
        let mb = Builder::new(SPEC_CUBECUBECOPLANAR);
        check(
            &mut boolean_mesh(&mb.imesh, BoolOp::Union, 2, &|t| if t < 6 { 0 } else { 1 }, false),
            16,
            12,
        );
    }
    #[test]
    fn tet_tet_coplanar_diff_polymesh() {
        let mb = Builder::new(SPEC_TETTETCOPLANARDIFF);
        check(
            &mut boolean_mesh(
                &mb.imesh,
                BoolOp::Difference,
                2,
                &|t| if t < 4 { 0 } else { 1 },
                false,
            ),
            4,
            4,
        );
    }
    #[test]
    fn cube_cube_step_polymesh() {
        let mb = Builder::new(SPEC_CUBECUBESTEP);
        check(
            &mut boolean_mesh(
                &mb.imesh,
                BoolOp::Difference,
                2,
                &|t| if t < 6 { 0 } else { 1 },
                false,
            ),
            12,
            8,
        );
    }
    #[test]
    fn cube_cyl4_polymesh() {
        let mb = Builder::new(SPEC_CUBECYL4);
        check(
            &mut boolean_mesh(
                &mb.imesh,
                BoolOp::Difference,
                2,
                &|t| if t < 6 { 1 } else { 0 },
                false,
            ),
            16,
            20,
        );
    }
    #[test]
    fn cube_cube_subdiv_diff_polymesh() {
        let mb = Builder::new(SPEC_CUBECUBESUBDIVDIFF);
        check(
            &mut boolean_mesh(
                &mb.imesh,
                BoolOp::Difference,
                2,
                &|t| if t < 16 { 1 } else { 0 },
                false,
            ),
            16,
            10,
        );
    }
    #[test]
    fn cube_plane_polymesh() {
        let mb = Builder::new(SPEC_CUBEPLANE);
        check(
            &mut boolean_mesh(
                &mb.imesh,
                BoolOp::Difference,
                2,
                &|t| if t >= 1 { 0 } else { 1 },
                false,
            ),
            8,
            6,
        );
    }
}
