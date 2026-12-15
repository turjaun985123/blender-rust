//! Rust port of upstream Blender file
//! `source/blender/blenlib/intern/mesh_boolean.cc` (commit 7d892b4e).
//! Write-only conversion: tests written, not run.
//!
//! Exact-arithmetic mesh boolean (`BLI_mesh_boolean.hh`):
//! `boolean_mesh` / `boolean_trimesh` over `nshapes` input shapes
//! (intersect / union / difference), with faces keeping `orig`
//! back-references to the input.
//!
//! What is implemented for real:
//! - Arbitrary-precision rational arithmetic ([`Rational`], the
//!   `mpq_class` role) with exact conversion from `f64`; all
//!   intersection points, plane signs and subdivision splits are
//!   computed exactly, and vertices are deduplicated on exact
//!   coordinates (`IMeshArena::add_or_find_vert`).
//! - Triangle/triangle intersection segments (including coplanar
//!   overlap boundaries), subdivision of each input triangle by
//!   inserting segment endpoints and splitting along segment lines,
//!   per-subtriangle winding numbers per shape, and extraction by
//!   the upstream [`apply_bool_op`] winding rule (keep a triangle
//!   iff output-volume membership differs across it, flipping as
//!   needed). This is the same mathematical core as upstream's
//!   patch/cell winding propagation, evaluated directly.
//! - [`TriMeshTopology`], [`find_patches`], [`is_pwn`], [`Patch`],
//!   [`Cell`] winding bookkeeping, polymesh triangulation and
//!   dissolve-back-to-polygons (`polymesh_from_trimesh_with_dissolve`
//!   in simplified form).
//!
//! Omissions / divergences (hence `written-partial`):
//! - The upstream cell-graph machinery (`find_cells`,
//!   `sort_tris_around_edge`, `find_ambient_cell`,
//!   `finish_patch_cell_graph`, zero-volume cell extraction) and the
//!   separate raycast fallback for non-PWN input
//!   (`raycast_tris_boolean` / `raycast_patches_boolean`) are replaced
//!   by generalized-winding-number classification, which handles
//!   both cases uniformly but is evaluated in `f64` at points offset
//!   from each subtriangle; inputs with features thinner than that
//!   offset (relative 1e-7 of the bounding diagonal) can misclassify
//!   where upstream exact propagation would not.
//! - Subdivision splits along segment *lines*, so output can contain
//!   T-junctions and is not guaranteed piecewise-manifold (PWN) or
//!   conforming across original edges, unlike upstream.
//! - Coincident/zero-volume triangle stacks are deduplicated only
//!   when geometrically identical with the same shape and orientation;
//!   upstream's full stack semantics are not reproduced.
//! - `hole_tolerant` is accepted; both modes use winding
//!   classification (upstream uses it to pick raycast granularity).
//! - Dissolve merges only coplanar output triangles sharing an
//!   original face into one polygon when their union is a single
//!   simple loop; upstream's general face merging is not reproduced.
//! - Debug OBJ dumping (`write_obj_cell_patch`, `dump_test_spec`)
//!   is not ported. Pairwise intersection search is quadratic
//!   (bounding-box culled), no BVH.

use std::collections::{HashMap, HashSet};
use std::cmp::Ordering;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/mesh_boolean.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3755;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub const NO_INDEX: i32 = -1;

// ---------------------------------------------------------------------
// Arbitrary-precision integers and rationals (the `mpq_class` role).

/// Signed big integer: sign + little-endian u32 magnitude.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BigInt {
    sign: i8, // -1, 0, 1
    mag: Vec<u32>,
}
impl BigInt {
    pub fn zero() -> Self {
        Self { sign: 0, mag: Vec::new() }
    }
    pub fn one() -> Self {
        Self::from_i64(1)
    }
    pub fn from_i64(v: i64) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let m = v.unsigned_abs();
        let mut mag = vec![m as u32];
        if m >> 32 != 0 {
            mag.push((m >> 32) as u32);
        }
        Self {
            sign: if v < 0 { -1 } else { 1 },
            mag,
        }
    }
    fn normalized(mut self) -> Self {
        while self.mag.last() == Some(&0) {
            self.mag.pop();
        }
        if self.mag.is_empty() {
            self.sign = 0;
        }
        self
    }
    pub fn is_zero(&self) -> bool {
        self.sign == 0
    }
    pub fn signum(&self) -> i32 {
        self.sign as i32
    }
    pub fn neg(&self) -> Self {
        Self {
            sign: -self.sign,
            mag: self.mag.clone(),
        }
    }
    pub fn abs(&self) -> Self {
        Self {
            sign: if self.sign == 0 { 0 } else { 1 },
            mag: self.mag.clone(),
        }
    }
    fn cmp_mag(&self, other: &Self) -> Ordering {
        if self.mag.len() != other.mag.len() {
            return self.mag.len().cmp(&other.mag.len());
        }
        for i in (0..self.mag.len()).rev() {
            if self.mag[i] != other.mag[i] {
                return self.mag[i].cmp(&other.mag[i]);
            }
        }
        Ordering::Equal
    }
    fn add_mag(&self, other: &Self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.mag.len().max(other.mag.len()) + 1);
        let mut carry = 0u64;
        for i in 0..self.mag.len().max(other.mag.len()) {
            let a = *self.mag.get(i).unwrap_or(&0) as u64;
            let b = *other.mag.get(i).unwrap_or(&0) as u64;
            let s = a + b + carry;
            out.push(s as u32);
            carry = s >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        out
    }
    /// Magnitude subtraction, requires |self| >= |other|.
    fn sub_mag(&self, other: &Self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.mag.len());
        let mut borrow = 0i64;
        for i in 0..self.mag.len() {
            let a = self.mag[i] as i64;
            let b = *other.mag.get(i).unwrap_or(&0) as i64;
            let mut d = a - b - borrow;
            if d < 0 {
                d += 1 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(d as u32);
        }
        out
    }
    pub fn add(&self, other: &Self) -> Self {
        if self.sign == 0 {
            return other.clone();
        }
        if other.sign == 0 {
            return self.clone();
        }
        if self.sign == other.sign {
            Self {
                sign: self.sign,
                mag: self.add_mag(other),
            }
            .normalized()
        } else {
            match self.cmp_mag(other) {
                Ordering::Equal => Self::zero(),
                Ordering::Greater => Self {
                    sign: self.sign,
                    mag: self.sub_mag(other),
                }
                .normalized(),
                Ordering::Less => Self {
                    sign: other.sign,
                    mag: other.sub_mag(self),
                }
                .normalized(),
            }
        }
    }
    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }
    pub fn mul(&self, other: &Self) -> Self {
        if self.sign == 0 || other.sign == 0 {
            return Self::zero();
        }
        let mut mag = vec![0u32; self.mag.len() + other.mag.len()];
        for (i, &a) in self.mag.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.mag.iter().enumerate() {
                let cur = mag[i + j] as u64 + a as u64 * b as u64 + carry;
                mag[i + j] = cur as u32;
                carry = cur >> 32;
            }
            let mut k = i + other.mag.len();
            while carry != 0 {
                let cur = mag[k] as u64 + carry;
                mag[k] = cur as u32;
                carry = cur >> 32;
                k += 1;
            }
        }
        Self {
            sign: self.sign * other.sign,
            mag,
        }
        .normalized()
    }
    fn bit_len(&self) -> usize {
        match self.mag.last() {
            None => 0,
            Some(&top) => (self.mag.len() - 1) * 32 + (32 - top.leading_zeros() as usize),
        }
    }
    fn get_bit(&self, i: usize) -> bool {
        self.mag
            .get(i / 32)
            .map(|w| (w >> (i % 32)) & 1 == 1)
            .unwrap_or(false)
    }
    fn shl1(&self) -> Self {
        if self.sign == 0 {
            return Self::zero();
        }
        let mut mag = Vec::with_capacity(self.mag.len() + 1);
        let mut carry = 0u32;
        for &w in &self.mag {
            mag.push((w << 1) | carry);
            carry = w >> 31;
        }
        if carry != 0 {
            mag.push(carry);
        }
        Self { sign: self.sign, mag }.normalized()
    }
    /// (quotient, remainder) for magnitudes; divisor must be nonzero.
    /// Binary long division: simple and adequate at boolean scale.
    fn divmod_mag(&self, other: &Self) -> (Self, Self) {
        let mut quot = Self::zero();
        let mut rem = Self::zero();
        for i in (0..self.bit_len()).rev() {
            rem = rem.shl1();
            if self.get_bit(i) {
                if rem.mag.is_empty() {
                    rem.mag.push(1);
                } else {
                    rem.mag[0] |= 1;
                }
                rem.sign = 1;
            }
            if rem.cmp_mag(other) != Ordering::Less {
                rem = Self {
                    sign: 1,
                    mag: rem.sub_mag(other),
                }
                .normalized();
                let word = i / 32;
                if quot.mag.len() <= word {
                    quot.mag.resize(word + 1, 0);
                }
                quot.mag[word] |= 1 << (i % 32);
                quot.sign = 1;
            }
        }
        (quot.normalized(), rem.normalized())
    }
    pub fn div_exact(&self, other: &Self) -> Self {
        let (q, r) = self.abs().divmod_mag(&other.abs());
        debug_assert!(r.is_zero());
        if self.sign * other.sign < 0 {
            q.neg()
        } else {
            q
        }
    }
    pub fn gcd(&self, other: &Self) -> Self {
        let (mut a, mut b) = (self.abs(), other.abs());
        while !b.is_zero() {
            let (_, r) = a.divmod_mag(&b);
            a = b;
            b = r;
        }
        a
    }
    pub fn shl(&self, bits: usize) -> Self {
        if self.sign == 0 {
            return Self::zero();
        }
        let mut out = self.clone();
        for _ in 0..bits {
            out = out.shl1();
        }
        out
    }
    /// Approximate value as f64 (top 53 bits).
    pub fn to_f64(&self) -> f64 {
        if self.sign == 0 {
            return 0.0;
        }
        let bits = self.bit_len();
        let take = bits.min(53);
        let mut mantissa = 0u64;
        for i in 0..take {
            if self.get_bit(bits - 1 - i) {
                mantissa |= 1 << (52 - i);
            }
        }
        let exp = bits as i32 - 53;
        self.sign as f64 * (mantissa as f64) * (2f64).powi(exp)
    }
}
impl std::fmt::Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Hex magnitude; only used for exact-coordinate map keys.
        write!(f, "{}:", self.sign)?;
        for w in self.mag.iter().rev() {
            write!(f, "{w:08x}")?;
        }
        Ok(())
    }
}

/// Exact rational, normalized, denominator > 0 (`mpq_class`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    num: BigInt,
    den: BigInt,
}
impl Rational {
    pub fn zero() -> Self {
        Self {
            num: BigInt::zero(),
            den: BigInt::one(),
        }
    }
    pub fn from_i64(v: i64) -> Self {
        Self {
            num: BigInt::from_i64(v),
            den: BigInt::one(),
        }
    }
    pub fn new(num: BigInt, den: BigInt) -> Self {
        assert!(!den.is_zero(), "rational with zero denominator");
        if num.is_zero() {
            return Self::zero();
        }
        let (num, den) = if den.signum() < 0 {
            (num.neg(), den.neg())
        } else {
            (num, den)
        };
        let g = num.gcd(&den);
        if g == BigInt::one() {
            Self { num, den }
        } else {
            Self {
                num: num.div_exact(&g),
                den: den.div_exact(&g),
            }
        }
    }
    /// Exact value of an f64 (upstream `mpq_class(double)`).
    pub fn from_f64(v: f64) -> Self {
        if v == 0.0 || !v.is_finite() {
            return Self::zero();
        }
        let bits = v.to_bits();
        let sign = if bits >> 63 == 1 { -1i64 } else { 1 };
        let exp = ((bits >> 52) & 0x7ff) as i32;
        let frac = bits & ((1u64 << 52) - 1);
        let (mantissa, e) = if exp == 0 {
            (frac, -1074)
        } else {
            (frac | (1u64 << 52), exp - 1075)
        };
        let mut num = BigInt::from_i64(sign * mantissa as i64);
        // mantissa < 2^53 fits i64 after sign; rebuild magnitude safely:
        num = BigInt {
            sign: sign as i8,
            mag: vec![mantissa as u32, (mantissa >> 32) as u32],
        }
        .normalized();
        if e >= 0 {
            Self::new(num.shl(e as usize), BigInt::one())
        } else {
            Self::new(num, BigInt::one().shl((-e) as usize))
        }
    }
    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }
    pub fn signum(&self) -> i32 {
        self.num.signum()
    }
    pub fn neg(&self) -> Self {
        Self {
            num: self.num.neg(),
            den: self.den.clone(),
        }
    }
    pub fn add(&self, other: &Self) -> Self {
        Self::new(
            self.num.mul(&other.den).add(&other.num.mul(&self.den)),
            self.den.mul(&other.den),
        )
    }
    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }
    pub fn mul(&self, other: &Self) -> Self {
        Self::new(self.num.mul(&other.num), self.den.mul(&other.den))
    }
    pub fn div(&self, other: &Self) -> Self {
        Self::new(self.num.mul(&other.den), self.den.mul(&other.num))
    }
    pub fn cmp_rat(&self, other: &Self) -> Ordering {
        self.num
            .mul(&other.den)
            .sub(&other.num.mul(&self.den))
            .signum()
            .cmp(&0)
    }
    pub fn to_f64(&self) -> f64 {
        self.num.to_f64() / self.den.to_f64()
    }
}
impl std::fmt::Display for Rational {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

pub type RVec3 = [Rational; 3];
fn rvec_from_f64(p: [f64; 3]) -> RVec3 {
    [
        Rational::from_f64(p[0]),
        Rational::from_f64(p[1]),
        Rational::from_f64(p[2]),
    ]
}
fn rvec_to_f64(p: &RVec3) -> [f64; 3] {
    [p[0].to_f64(), p[1].to_f64(), p[2].to_f64()]
}
fn rsub(a: &RVec3, b: &RVec3) -> RVec3 {
    [a[0].sub(&b[0]), a[1].sub(&b[1]), a[2].sub(&b[2])]
}
fn rdot(a: &RVec3, b: &RVec3) -> Rational {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
}
fn rcross(a: &RVec3, b: &RVec3) -> RVec3 {
    [
        a[1].mul(&b[2]).sub(&a[2].mul(&b[1])),
        a[2].mul(&b[0]).sub(&a[0].mul(&b[2])),
        a[0].mul(&b[1]).sub(&a[1].mul(&b[0])),
    ]
}
/// Exact signed volume x6 of tetrahedron abcd (`orient3d` sign).
fn orient3d(a: &RVec3, b: &RVec3, c: &RVec3, d: &RVec3) -> Rational {
    rdot(&rsub(b, a), &rcross(&rsub(c, a), &rsub(d, a)))
}

// ---------------------------------------------------------------------
// IMesh types (from `BLI_mesh_intersect.hh`, owned-index form).

/// Upstream `Vert`: exact + double coordinates, id, orig index.
#[derive(Clone, Debug)]
pub struct Vert {
    pub co_exact: RVec3,
    pub co: [f64; 3],
    pub id: i32,
    pub orig: i32,
}
/// Upstream `Face`: vert indices, per-edge orig, intersect flags.
#[derive(Clone, Debug)]
pub struct Face {
    pub vert: Vec<usize>,
    pub edge_orig: Vec<i32>,
    pub is_intersect: Vec<bool>,
    pub id: i32,
    pub orig: i32,
}
impl Face {
    pub fn is_tri(&self) -> bool {
        self.vert.len() == 3
    }
    pub fn size(&self) -> usize {
        self.vert.len()
    }
}

/// Upstream `IMesh`: faces plus the verts they reference.
#[derive(Clone, Debug, Default)]
pub struct IMesh {
    pub verts: Vec<Vert>,
    pub faces: Vec<Face>,
}
impl IMesh {
    pub fn face_size(&self) -> usize {
        self.faces.len()
    }
    pub fn vert_size(&self) -> usize {
        self.verts.len()
    }
    /// Build from plain positions and polygon index lists.
    pub fn from_positions(positions: &[[f64; 3]], faces: &[Vec<usize>]) -> Self {
        let verts = positions
            .iter()
            .enumerate()
            .map(|(i, p)| Vert {
                co_exact: rvec_from_f64(*p),
                co: *p,
                id: i as i32,
                orig: i as i32,
            })
            .collect();
        let faces = faces
            .iter()
            .enumerate()
            .map(|(i, f)| Face {
                vert: f.clone(),
                edge_orig: vec![NO_INDEX; f.len()],
                is_intersect: vec![false; f.len()],
                id: i as i32,
                orig: i as i32,
            })
            .collect();
        Self { verts, faces }
    }
    /// Signed volume (divergence theorem); positive for outward CCW.
    pub fn signed_volume(&self) -> f64 {
        let mut v = 0.0;
        for f in &self.faces {
            for i in 1..f.vert.len().saturating_sub(1) {
                let a = self.verts[f.vert[0]].co;
                let b = self.verts[f.vert[i]].co;
                let c = self.verts[f.vert[i + 1]].co;
                v += a[0] * (b[1] * c[2] - b[2] * c[1])
                    - a[1] * (b[0] * c[2] - b[2] * c[0])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]);
            }
        }
        v / 6.0
    }
}

/// Upstream `IMeshArena`: owns verts, deduplicates on exact coords.
#[derive(Default)]
pub struct IMeshArena {
    verts: Vec<Vert>,
    by_coord: HashMap<String, usize>,
    next_face_id: i32,
}
impl IMeshArena {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn reserve(&mut self, vert_hint: usize, _face_hint: usize) {
        self.verts.reserve(vert_hint);
    }
    pub fn tot_allocated_verts(&self) -> usize {
        self.verts.len()
    }
    /// Upstream `add_or_find_vert(const mpq3 &, int)`.
    pub fn add_or_find_vert_exact(&mut self, co: &RVec3, orig: i32) -> usize {
        let key = format!("{}|{}|{}", co[0], co[1], co[2]);
        if let Some(&i) = self.by_coord.get(&key) {
            return i;
        }
        let i = self.verts.len();
        self.verts.push(Vert {
            co_exact: co.clone(),
            co: rvec_to_f64(co),
            id: i as i32,
            orig,
        });
        self.by_coord.insert(key, i);
        i
    }
    /// Upstream `add_or_find_vert(const double3 &, int)`.
    pub fn add_or_find_vert(&mut self, co: [f64; 3], orig: i32) -> usize {
        self.add_or_find_vert_exact(&rvec_from_f64(co), orig)
    }
    pub fn find_vert(&self, co: &RVec3) -> Option<usize> {
        self.by_coord
            .get(&format!("{}|{}|{}", co[0], co[1], co[2]))
            .copied()
    }
    pub fn add_face(&mut self, verts: Vec<usize>, orig: i32, edge_orig: Vec<i32>) -> Face {
        let id = self.next_face_id;
        self.next_face_id += 1;
        let n = verts.len();
        Face {
            vert: verts,
            edge_orig: if edge_orig.len() == n {
                edge_orig
            } else {
                vec![NO_INDEX; n]
            },
            is_intersect: vec![false; n],
            id,
            orig,
        }
    }
    /// Materialize an `IMesh` containing only verts used by `faces`,
    /// remapped to a compact index range.
    pub fn finish(&self, faces: Vec<Face>) -> IMesh {
        let mut remap: HashMap<usize, usize> = HashMap::new();
        let mut verts: Vec<Vert> = Vec::new();
        let mut out_faces = Vec::with_capacity(faces.len());
        for mut f in faces {
            for v in &mut f.vert {
                let new = *remap.entry(*v).or_insert_with(|| {
                    verts.push(self.verts[*v].clone());
                    verts.len() - 1
                });
                *v = new;
            }
            out_faces.push(f);
        }
        for (i, v) in verts.iter_mut().enumerate() {
            v.id = i as i32;
        }
        IMesh {
            verts,
            faces: out_faces,
        }
    }
}

// ---------------------------------------------------------------------
// Topology, patches, cells (upstream `Edge`, `TriMeshTopology`,
// `Patch`, `PatchesInfo`, `Cell`, `CellsInfo`, `find_patches`,
// `is_pwn`, `apply_bool_op`).

/// Upstream `BoolOpType` (values match `BMESH_ISECT_BOOLEAN_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoolOpType {
    None = -1,
    Intersect = 0,
    Union = 1,
    Difference = 2,
}
pub fn bool_optype_name(op: BoolOpType) -> &'static str {
    match op {
        BoolOpType::None => "none",
        BoolOpType::Intersect => "intersect",
        BoolOpType::Union => "union",
        BoolOpType::Difference => "difference",
    }
}

/// Undirected edge between vert indices (upstream `Edge`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Edge(pub usize, pub usize);
impl Edge {
    pub fn new(a: usize, b: usize) -> Self {
        if a <= b {
            Edge(a, b)
        } else {
            Edge(b, a)
        }
    }
}

/// Upstream `TriMeshTopology`: edge->triangles, vert->edges.
pub struct TriMeshTopology {
    edge_tri: HashMap<Edge, Vec<usize>>,
    vert_edges: HashMap<usize, Vec<Edge>>,
}
impl TriMeshTopology {
    pub fn new(tm: &IMesh) -> Self {
        let mut edge_tri: HashMap<Edge, Vec<usize>> = HashMap::new();
        let mut vert_edges: HashMap<usize, Vec<Edge>> = HashMap::new();
        for (t, f) in tm.faces.iter().enumerate() {
            for i in 0..f.vert.len() {
                let (a, b) = (f.vert[i], f.vert[(i + 1) % f.vert.len()]);
                let e = Edge::new(a, b);
                edge_tri.entry(e).or_default().push(t);
                for v in [a, b] {
                    let list = vert_edges.entry(v).or_default();
                    if !list.contains(&e) {
                        list.push(e);
                    }
                }
            }
        }
        Self {
            edge_tri,
            vert_edges,
        }
    }
    pub fn edge_tris(&self, e: Edge) -> Option<&[usize]> {
        self.edge_tri.get(&e).map(|v| v.as_slice())
    }
    pub fn vert_edges(&self, v: usize) -> &[Edge] {
        self.vert_edges.get(&v).map(|v| v.as_slice()).unwrap_or(&[])
    }
    /// The other triangle on a manifold edge, if exactly two share it.
    pub fn other_tri_if_manifold(&self, e: Edge, t: usize) -> Option<usize> {
        match self.edge_tris(e) {
            Some([a, b]) => Some(if *a == t { *b } else { *a }),
            _ => None,
        }
    }
    pub fn edges(&self) -> impl Iterator<Item = (&Edge, &Vec<usize>)> {
        self.edge_tri.iter()
    }
}

/// Upstream `is_pwn`: piecewise manifold — every edge in exactly two
/// triangles traversed in opposite directions.
pub fn is_pwn(tm: &IMesh, topo: &TriMeshTopology) -> bool {
    for (e, tris) in topo.edges() {
        if tris.len() != 2 {
            return false;
        }
        let dir = |t: usize| -> i32 {
            let f = &tm.faces[t];
            for i in 0..f.vert.len() {
                let (a, b) = (f.vert[i], f.vert[(i + 1) % f.vert.len()]);
                if Edge::new(a, b) == *e {
                    return if a == e.0 { 1 } else { -1 };
                }
            }
            0
        };
        if dir(tris[0]) + dir(tris[1]) != 0 {
            return false;
        }
    }
    true
}

/// A maximal set of triangles joined by manifold edges (upstream `Patch`).
#[derive(Clone, Debug, Default)]
pub struct Patch {
    pub tri: Vec<usize>,
    pub cell_above: i32,
    pub cell_below: i32,
    pub component: i32,
}
impl Patch {
    pub fn new() -> Self {
        Self {
            tri: Vec::new(),
            cell_above: NO_INDEX,
            cell_below: NO_INDEX,
            component: NO_INDEX,
        }
    }
}
/// Upstream `PatchesInfo`.
#[derive(Clone, Debug)]
pub struct PatchesInfo {
    pub patch: Vec<Patch>,
    pub tri_patch: Vec<i32>,
}
impl PatchesInfo {
    pub fn tot_patch(&self) -> usize {
        self.patch.len()
    }
}
/// Upstream `find_patches`: flood fill across manifold edges only.
pub fn find_patches(tm: &IMesh, topo: &TriMeshTopology) -> PatchesInfo {
    let mut tri_patch = vec![NO_INDEX; tm.faces.len()];
    let mut patches: Vec<Patch> = Vec::new();
    for t in 0..tm.faces.len() {
        if tri_patch[t] != NO_INDEX {
            continue;
        }
        let pi = patches.len() as i32;
        let mut patch = Patch::new();
        let mut stack = vec![t];
        tri_patch[t] = pi;
        while let Some(cur) = stack.pop() {
            patch.tri.push(cur);
            let f = &tm.faces[cur];
            for i in 0..f.vert.len() {
                let e = Edge::new(f.vert[i], f.vert[(i + 1) % f.vert.len()]);
                if let Some(other) = topo.other_tri_if_manifold(e, cur) {
                    if tri_patch[other] == NO_INDEX {
                        tri_patch[other] = pi;
                        stack.push(other);
                    }
                }
            }
        }
        patches.push(patch);
    }
    PatchesInfo {
        patch: patches,
        tri_patch,
    }
}

/// Upstream `Cell`: region between patches with per-shape winding.
#[derive(Clone, Debug, Default)]
pub struct Cell {
    pub patches: HashSet<usize>,
    pub winding: Vec<i32>,
    pub merged_to: i32,
    pub winding_assigned: bool,
    pub in_output_volume: bool,
    pub zero_volume: bool,
}
impl Cell {
    pub fn new() -> Self {
        Self {
            merged_to: NO_INDEX,
            ..Default::default()
        }
    }
    pub fn add_patch(&mut self, p: usize) {
        self.patches.insert(p);
        self.zero_volume = false;
    }
    pub fn init_winding(&mut self, n: usize) {
        self.winding = vec![0; n];
    }
    pub fn seed_ambient_winding(&mut self) {
        self.winding.iter_mut().for_each(|w| *w = 0);
        self.winding_assigned = true;
    }
    /// Upstream `Cell::set_winding_and_in_output_volume`.
    pub fn set_winding_from(&mut self, from: &Cell, shape: i32, delta: i32, op: BoolOpType) {
        self.winding = from.winding.clone();
        if shape >= 0 && (shape as usize) < self.winding.len() {
            self.winding[shape as usize] += delta;
        }
        self.winding_assigned = true;
        self.in_output_volume = apply_bool_op(op, &self.winding);
    }
    /// Upstream `Cell::check_for_zero_volume` (two geometrically
    /// identical single-triangle patches).
    pub fn check_for_zero_volume(&mut self, pinfo: &PatchesInfo, mesh: &IMesh) {
        if self.patches.len() != 2 {
            return;
        }
        let ps: Vec<usize> = self.patches.iter().copied().collect();
        let (p1, p2) = (&pinfo.patch[ps[0]], &pinfo.patch[ps[1]]);
        if p1.tri.len() == 1 && p2.tri.len() == 1 {
            self.zero_volume = tris_have_same_verts(mesh, p1.tri[0], p2.tri[0]);
        }
    }
}
/// Upstream `CellsInfo` (container only; see module omissions).
#[derive(Clone, Debug, Default)]
pub struct CellsInfo {
    pub cell: Vec<Cell>,
}
impl CellsInfo {
    pub fn init_windings(&mut self, nshapes: usize) {
        for c in &mut self.cell {
            c.init_winding(nshapes);
        }
    }
}
/// Upstream `tris_have_same_verts`.
pub fn tris_have_same_verts(mesh: &IMesh, t1: usize, t2: usize) -> bool {
    let mut a = mesh.faces[t1].vert.clone();
    let mut b = mesh.faces[t2].vert.clone();
    a.sort_unstable();
    b.sort_unstable();
    a == b && a.len() == 3
}

/// Upstream `apply_bool_op`: is a point with these per-shape winding
/// numbers inside the boolean result?
pub fn apply_bool_op(op: BoolOpType, winding: &[i32]) -> bool {
    if winding.is_empty() {
        return false;
    }
    match op {
        BoolOpType::Intersect => winding.iter().all(|&w| w != 0),
        BoolOpType::Union => winding.iter().any(|&w| w != 0),
        BoolOpType::Difference => {
            // Shape 0 minus the union of the rest.
            if winding[0] == 0 {
                return false;
            }
            if winding.len() == 1 {
                return true;
            }
            !winding[1..].iter().any(|&w| w >= 1)
        }
        BoolOpType::None => false,
    }
}

// ---------------------------------------------------------------------
// Exact triangle intersection + subdivision (the role of
// `trimesh_nary_intersect` in mesh_intersect.cc, simplified).

#[derive(Clone, Debug)]
struct SubTri {
    v: [usize; 3], // arena vert indices
    orig: i32,
    shape: i32,
    edge_orig: [i32; 3],
}

fn tri_points(arena: &IMeshArena, t: &SubTri) -> [RVec3; 3] {
    [
        arena.verts[t.v[0]].co_exact.clone(),
        arena.verts[t.v[1]].co_exact.clone(),
        arena.verts[t.v[2]].co_exact.clone(),
    ]
}
/// Dominant axis of a triangle normal (for exact 2D projection tests).
fn dominant_axis(pts: &[RVec3; 3]) -> usize {
    let n = rcross(&rsub(&pts[1], &pts[0]), &rsub(&pts[2], &pts[0]));
    let f = rvec_to_f64(&n);
    let mut best = 0;
    for i in 1..3 {
        if f[i].abs() > f[best].abs() {
            best = i;
        }
    }
    best
}
fn project(p: &RVec3, drop: usize) -> [Rational; 2] {
    match drop {
        0 => [p[1].clone(), p[2].clone()],
        1 => [p[0].clone(), p[2].clone()],
        _ => [p[0].clone(), p[1].clone()],
    }
}
fn orient2d_rat(a: &[Rational; 2], b: &[Rational; 2], c: &[Rational; 2]) -> Rational {
    b[0].sub(&a[0])
        .mul(&c[1].sub(&a[1]))
        .sub(&b[1].sub(&a[1]).mul(&c[0].sub(&a[0])))
}
/// Barycentric sign triple of point in triangle plane (projected).
fn point_in_tri_signs(pts: &[RVec3; 3], p: &RVec3) -> [i32; 3] {
    let drop = dominant_axis(pts);
    let (a, b, c, q) = (
        project(&pts[0], drop),
        project(&pts[1], drop),
        project(&pts[2], drop),
        project(p, drop),
    );
    [
        orient2d_rat(&a, &b, &q).signum(),
        orient2d_rat(&b, &c, &q).signum(),
        orient2d_rat(&c, &a, &q).signum(),
    ]
}
fn point_in_tri(pts: &[RVec3; 3], p: &RVec3) -> bool {
    let s = point_in_tri_signs(pts, p);
    s.iter().all(|&x| x >= 0) || s.iter().all(|&x| x <= 0)
}

/// Intersection segment endpoints of two triangles, exact.
/// Coplanar overlap returns the overlap polygon boundary segments.
fn tri_tri_segments(a: &[RVec3; 3], b: &[RVec3; 3]) -> Vec<[RVec3; 2]> {
    let da: Vec<Rational> = a.iter().map(|p| orient3d(&b[0], &b[1], &b[2], p)).collect();
    let db: Vec<Rational> = b.iter().map(|p| orient3d(&a[0], &a[1], &a[2], p)).collect();
    if da.iter().all(|d| d.is_zero()) && db.iter().all(|d| d.is_zero()) {
        return coplanar_overlap_segments(a, b);
    }
    let mut pts: Vec<RVec3> = Vec::new();
    let mut push = |p: RVec3, pts: &mut Vec<RVec3>| {
        if !pts.contains(&p) {
            pts.push(p);
        }
    };
    // Edge/plane crossings of A against B's plane, inside B; and vice versa.
    for (tri, other, dists) in [(a, b, &da), (b, a, &db)] {
        for i in 0..3 {
            let j = (i + 1) % 3;
            let (di, dj) = (&dists[i], &dists[j]);
            if di.is_zero() {
                if point_in_tri(other, &tri[i]) {
                    push(tri[i].clone(), &mut pts);
                }
            } else if di.signum() * dj.signum() < 0 {
                // p = tri[i] + t (tri[j]-tri[i]), t = di/(di-dj)
                let t = di.div(&di.sub(dj));
                let mut p = tri[i].clone();
                for k in 0..3 {
                    p[k] = p[k].add(&t.mul(&tri[j][k].sub(&tri[i][k])));
                }
                if point_in_tri(other, &p) {
                    push(p, &mut pts);
                }
            }
        }
    }
    if pts.len() < 2 {
        return Vec::new();
    }
    // Farthest pair spans the segment.
    let (mut best, mut pair) = (-1.0f64, [pts[0].clone(), pts[1].clone()]);
    for i in 0..pts.len() {
        for j in (i + 1)..pts.len() {
            let (p, q) = (rvec_to_f64(&pts[i]), rvec_to_f64(&pts[j]));
            let d = (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2);
            if d > best {
                best = d;
                pair = [pts[i].clone(), pts[j].clone()];
            }
        }
    }
    if best <= 0.0 {
        Vec::new()
    } else {
        vec![pair]
    }
}
/// Coplanar case: clip polygon A by B's half-planes (projected,
/// exact), return boundary segments of the overlap.
fn coplanar_overlap_segments(a: &[RVec3; 3], b: &[RVec3; 3]) -> Vec<[RVec3; 2]> {
    let drop = dominant_axis(a);
    let orient_sign = {
        let pa: Vec<[Rational; 2]> = a.iter().map(|p| project(p, drop)).collect();
        orient2d_rat(&pa[0], &pa[1], &pa[2]).signum()
    };
    if orient_sign == 0 {
        return Vec::new();
    }
    // Keep 3D points; clip against each directed edge plane of B
    // (plane through edge, perpendicular to the common plane): sign
    // test via projected orient with B's orientation.
    let pb: Vec<[Rational; 2]> = b.iter().map(|p| project(p, drop)).collect();
    let b_sign = orient2d_rat(&pb[0], &pb[1], &pb[2]).signum();
    if b_sign == 0 {
        return Vec::new();
    }
    let mut poly: Vec<RVec3> = a.to_vec();
    for i in 0..3 {
        let (e0, e1) = (&pb[i], &pb[(i + 1) % 3]);
        let side = |p: &RVec3| -> Rational {
            let q = project(p, drop);
            let o = orient2d_rat(e0, e1, &q);
            if b_sign > 0 {
                o
            } else {
                o.neg()
            }
        };
        let mut out: Vec<RVec3> = Vec::new();
        if poly.is_empty() {
            break;
        }
        for k in 0..poly.len() {
            let (cur, nxt) = (&poly[k], &poly[(k + 1) % poly.len()]);
            let (sc, sn) = (side(cur), side(nxt));
            if sc.signum() >= 0 {
                out.push(cur.clone());
            }
            if sc.signum() * sn.signum() < 0 {
                let t = sc.div(&sc.sub(&sn));
                let mut p = cur.clone();
                for m in 0..3 {
                    p[m] = p[m].add(&t.mul(&nxt[m].sub(&cur[m])));
                }
                out.push(p);
            }
        }
        poly = out;
    }
    poly.dedup();
    if poly.len() < 2 {
        return Vec::new();
    }
    (0..poly.len())
        .map(|i| [poly[i].clone(), poly[(i + 1) % poly.len()].clone()])
        .filter(|s| s[0] != s[1])
        .collect()
}

/// Insert point `v` into the subtriangle list of one original
/// triangle (fan split), exact containment tests.
fn insert_point(arena: &IMeshArena, tris: &mut Vec<SubTri>, v: usize) {
    let p = arena.verts[v].co_exact.clone();
    for i in 0..tris.len() {
        if tris[i].v.contains(&v) {
            return;
        }
        let pts = tri_points(arena, &tris[i]);
        if !orient3d(&pts[0], &pts[1], &pts[2], &p).is_zero() {
            continue;
        }
        let signs = point_in_tri_signs(&pts, &p);
        let inside = signs.iter().all(|&s| s >= 0) || signs.iter().all(|&s| s <= 0);
        if !inside {
            continue;
        }
        let t = tris.remove(i);
        // Fan around p; degenerate pieces (p on an edge) drop out.
        for e in 0..3 {
            let (a, b) = (t.v[e], t.v[(e + 1) % 3]);
            if a != v && b != v {
                let cand = SubTri {
                    v: [a, b, v],
                    orig: t.orig,
                    shape: t.shape,
                    edge_orig: [t.edge_orig[e], NO_INDEX, NO_INDEX],
                };
                let cp = tri_points(arena, &cand);
                if !rcross(&rsub(&cp[1], &cp[0]), &rsub(&cp[2], &cp[0]))
                    .iter()
                    .all(|x| x.is_zero())
                {
                    tris.push(cand);
                }
            }
        }
        return;
    }
}

/// Split subtriangles crossed by segment `s` along its line
/// (exact polygon clip by the plane through the segment normal to
/// the triangle plane).
fn split_by_segment(arena: &mut IMeshArena, tris: &mut Vec<SubTri>, s: [usize; 2]) {
    let (sa, sb) = (
        arena.verts[s[0]].co_exact.clone(),
        arena.verts[s[1]].co_exact.clone(),
    );
    let seg_dir = rsub(&sb, &sa);
    let mut i = 0;
    while i < tris.len() {
        let pts = tri_points(arena, &tris[i]);
        let n = rcross(&rsub(&pts[1], &pts[0]), &rsub(&pts[2], &pts[0]));
        if n.iter().all(|x| x.is_zero()) {
            i += 1;
            continue;
        }
        // Signed distance-like value: dot(cross(n, seg_dir), p - sa).
        let m = rcross(&n, &seg_dir);
        if m.iter().all(|x| x.is_zero()) {
            i += 1; // segment parallel to triangle normal: no split
            continue;
        }
        let signs: Vec<Rational> = pts.iter().map(|p| rdot(&m, &rsub(p, &sa))).collect();
        let has_pos = signs.iter().any(|x| x.signum() > 0);
        let has_neg = signs.iter().any(|x| x.signum() < 0);
        if !has_pos || !has_neg {
            i += 1;
            continue;
        }
        // Only split if the segment itself (not just its line) meets
        // the triangle: projected interval overlap along seg_dir and
        // segment midpoint near the triangle plane region.
        let t = tris.remove(i);
        for keep_positive in [true, false] {
            // Sutherland-Hodgman clip of the triangle polygon.
            let mut poly: Vec<usize> = t.v.to_vec();
            let mut poly_signs: Vec<Rational> = signs.clone();
            let mut out: Vec<usize> = Vec::new();
            let mut out_signs: Vec<Rational> = Vec::new();
            for k in 0..poly.len() {
                let cur = poly[k];
                let nxt = poly[(k + 1) % poly.len()];
                let (sc, sn) = (poly_signs[k].clone(), poly_signs[(k + 1) % poly.len()].clone());
                let in_cur = if keep_positive {
                    sc.signum() >= 0
                } else {
                    sc.signum() <= 0
                };
                if in_cur {
                    out.push(cur);
                    out_signs.push(sc.clone());
                }
                if sc.signum() * sn.signum() < 0 {
                    let tt = sc.div(&sc.sub(&sn));
                    let (pc, pn) = (
                        arena.verts[cur].co_exact.clone(),
                        arena.verts[nxt].co_exact.clone(),
                    );
                    let mut p = pc.clone();
                    for m2 in 0..3 {
                        p[m2] = p[m2].add(&tt.mul(&pn[m2].sub(&pc[m2])));
                    }
                    let nv = arena.add_or_find_vert_exact(&p, NO_INDEX);
                    out.push(nv);
                    out_signs.push(Rational::zero());
                }
            }
            poly = out;
            poly_signs = out_signs;
            let _ = poly_signs;
            poly.dedup();
            if poly.len() > 1 && poly.first() == poly.last() {
                poly.pop();
            }
            // Fan triangulate (polygon is convex: triangle clipped by
            // a half-plane).
            for k in 1..poly.len().saturating_sub(1) {
                let cand = SubTri {
                    v: [poly[0], poly[k], poly[k + 1]],
                    orig: t.orig,
                    shape: t.shape,
                    edge_orig: [NO_INDEX; 3],
                };
                let cp = tri_points(arena, &cand);
                if !rcross(&rsub(&cp[1], &cp[0]), &rsub(&cp[2], &cp[0]))
                    .iter()
                    .all(|x| x.is_zero())
                {
                    tris.push(cand);
                }
            }
        }
        // Do not advance i: new pieces appended at the end have the
        // segment on their boundary, so they will not re-split.
    }
}

// ---------------------------------------------------------------------
// Winding classification + extraction (upstream
// `propagate_windings_and_in_output_volume` +
// `extract_from_in_output_volume_diffs`, via generalized winding).

fn solid_angle(p: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let sub = |x: [f64; 3], y: [f64; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
    let (va, vb, vc) = (sub(a, p), sub(b, p), sub(c, p));
    let la = (va[0].powi(2) + va[1].powi(2) + va[2].powi(2)).sqrt();
    let lb = (vb[0].powi(2) + vb[1].powi(2) + vb[2].powi(2)).sqrt();
    let lc = (vc[0].powi(2) + vc[1].powi(2) + vc[2].powi(2)).sqrt();
    if la == 0.0 || lb == 0.0 || lc == 0.0 {
        return 0.0;
    }
    let det = va[0] * (vb[1] * vc[2] - vb[2] * vc[1])
        - va[1] * (vb[0] * vc[2] - vb[2] * vc[0])
        + va[2] * (vb[0] * vc[1] - vb[1] * vc[0]);
    let denom = la * lb * lc
        + la * (vb[0] * vc[0] + vb[1] * vc[1] + vb[2] * vc[2])
        + lb * (vc[0] * va[0] + vc[1] * va[1] + vc[2] * va[2])
        + lc * (va[0] * vb[0] + va[1] * vb[1] + va[2] * vb[2]);
    2.0 * det.atan2(denom)
}
/// Rounded generalized winding number of each shape at point `p`.
fn windings_at(shapes: &[Vec<[[f64; 3]; 3]>], p: [f64; 3]) -> Vec<i32> {
    shapes
        .iter()
        .map(|tris| {
            let sum: f64 = tris.iter().map(|t| solid_angle(p, t[0], t[1], t[2])).sum();
            (sum / (4.0 * std::f64::consts::PI)).round() as i32
        })
        .collect()
}

/// Upstream `boolean_trimesh`. `shape_fn` maps a triangle index in
/// `tm_in` to its shape in `0..nshapes` (or -1 for none).
pub fn boolean_trimesh(
    tm_in: &IMesh,
    op: BoolOpType,
    nshapes: i32,
    shape_fn: &dyn Fn(i32) -> i32,
    use_self: bool,
    _hole_tolerant: bool,
    arena: &mut IMeshArena,
) -> IMesh {
    if tm_in.faces.is_empty() || op == BoolOpType::None {
        return tm_in.clone();
    }
    // Register input verts in the arena (exact dedup).
    let mut vert_map: Vec<usize> = Vec::with_capacity(tm_in.verts.len());
    for v in &tm_in.verts {
        vert_map.push(arena.add_or_find_vert_exact(&v.co_exact, v.orig));
    }
    // Input triangles (skip degenerate), with shape assignment.
    #[derive(Clone)]
    struct InTri {
        v: [usize; 3],
        orig: i32,
        shape: i32,
        edge_orig: [i32; 3],
    }
    let mut in_tris: Vec<InTri> = Vec::new();
    for (ti, f) in tm_in.faces.iter().enumerate() {
        if f.vert.len() != 3 {
            continue;
        }
        let v = [
            vert_map[f.vert[0]],
            vert_map[f.vert[1]],
            vert_map[f.vert[2]],
        ];
        if v[0] == v[1] || v[1] == v[2] || v[2] == v[0] {
            continue;
        }
        let pts = [
            arena.verts[v[0]].co_exact.clone(),
            arena.verts[v[1]].co_exact.clone(),
            arena.verts[v[2]].co_exact.clone(),
        ];
        if rcross(&rsub(&pts[1], &pts[0]), &rsub(&pts[2], &pts[0]))
            .iter()
            .all(|x| x.is_zero())
        {
            continue;
        }
        in_tris.push(InTri {
            v,
            orig: if f.orig != NO_INDEX { f.orig } else { ti as i32 },
            shape: shape_fn(ti as i32),
            edge_orig: [
                f.edge_orig.first().copied().unwrap_or(NO_INDEX),
                f.edge_orig.get(1).copied().unwrap_or(NO_INDEX),
                f.edge_orig.get(2).copied().unwrap_or(NO_INDEX),
            ],
        });
    }
    // Bounding boxes for pair culling.
    let bbox = |arena: &IMeshArena, v: [usize; 3]| {
        let (mut mn, mut mx) = ([f64::MAX; 3], [f64::MIN; 3]);
        for &vi in &v {
            let c = arena.verts[vi].co;
            for k in 0..3 {
                mn[k] = mn[k].min(c[k]);
                mx[k] = mx[k].max(c[k]);
            }
        }
        (mn, mx)
    };
    let boxes: Vec<([f64; 3], [f64; 3])> = in_tris.iter().map(|t| bbox(arena, t.v)).collect();
    // Intersection segments per input triangle.
    let mut segments: Vec<Vec<[usize; 2]>> = vec![Vec::new(); in_tris.len()];
    for i in 0..in_tris.len() {
        for j in (i + 1)..in_tris.len() {
            let (si, sj) = (in_tris[i].shape, in_tris[j].shape);
            if si < 0 || sj < 0 {
                continue;
            }
            if si == sj && !use_self {
                continue;
            }
            let (a, b) = (&boxes[i], &boxes[j]);
            if (0..3).any(|k| a.1[k] < b.0[k] || b.1[k] < a.0[k]) {
                continue;
            }
            let pa = [
                arena.verts[in_tris[i].v[0]].co_exact.clone(),
                arena.verts[in_tris[i].v[1]].co_exact.clone(),
                arena.verts[in_tris[i].v[2]].co_exact.clone(),
            ];
            let pb = [
                arena.verts[in_tris[j].v[0]].co_exact.clone(),
                arena.verts[in_tris[j].v[1]].co_exact.clone(),
                arena.verts[in_tris[j].v[2]].co_exact.clone(),
            ];
            for seg in tri_tri_segments(&pa, &pb) {
                let va = arena.add_or_find_vert_exact(&seg[0], NO_INDEX);
                let vb = arena.add_or_find_vert_exact(&seg[1], NO_INDEX);
                if va != vb {
                    segments[i].push([va, vb]);
                    segments[j].push([va, vb]);
                }
            }
        }
    }
    // Subdivide each input triangle.
    let mut sub_tris: Vec<SubTri> = Vec::new();
    for (i, t) in in_tris.iter().enumerate() {
        let mut pieces = vec![SubTri {
            v: t.v,
            orig: t.orig,
            shape: t.shape,
            edge_orig: t.edge_orig,
        }];
        for seg in &segments[i] {
            insert_point(arena, &mut pieces, seg[0]);
            insert_point(arena, &mut pieces, seg[1]);
        }
        for seg in &segments[i] {
            split_by_segment(arena, &mut pieces, *seg);
        }
        sub_tris.extend(pieces);
    }
    // Deduplicate identical same-shape same-orientation subtriangles
    // (coincident stacks; see module omissions).
    {
        let mut seen: HashSet<([usize; 3], i32)> = HashSet::new();
        sub_tris.retain(|t| {
            // Canonical cyclic rotation.
            let mut rots = [t.v, [t.v[1], t.v[2], t.v[0]], [t.v[2], t.v[0], t.v[1]]];
            rots.sort();
            seen.insert((rots[0], t.shape))
        });
    }
    // Shape triangle soup for winding evaluation.
    let nshapes = nshapes.max(0) as usize;
    let mut shapes: Vec<Vec<[[f64; 3]; 3]>> = vec![Vec::new(); nshapes];
    for t in &in_tris {
        if t.shape >= 0 && (t.shape as usize) < nshapes {
            shapes[t.shape as usize].push([
                arena.verts[t.v[0]].co,
                arena.verts[t.v[1]].co,
                arena.verts[t.v[2]].co,
            ]);
        }
    }
    // Classification offset scale.
    let (mut mn, mut mx) = ([f64::MAX; 3], [f64::MIN; 3]);
    for v in &arena.verts {
        for k in 0..3 {
            mn[k] = mn[k].min(v.co[k]);
            mx[k] = mx[k].max(v.co[k]);
        }
    }
    let diag = ((mx[0] - mn[0]).powi(2) + (mx[1] - mn[1]).powi(2) + (mx[2] - mn[2]).powi(2))
        .sqrt()
        .max(1e-12);
    let offset = diag * 1e-7;
    let mut out_faces: Vec<Face> = Vec::new();
    for t in &sub_tris {
        if t.shape < 0 {
            // Not part of any shape: pass through (see omissions).
            out_faces.push(arena.add_face(t.v.to_vec(), t.orig, t.edge_orig.to_vec()));
            continue;
        }
        let pts: [[f64; 3]; 3] = [
            arena.verts[t.v[0]].co,
            arena.verts[t.v[1]].co,
            arena.verts[t.v[2]].co,
        ];
        let centroid = [
            (pts[0][0] + pts[1][0] + pts[2][0]) / 3.0,
            (pts[0][1] + pts[1][1] + pts[2][1]) / 3.0,
            (pts[0][2] + pts[1][2] + pts[2][2]) / 3.0,
        ];
        let e1 = [
            pts[1][0] - pts[0][0],
            pts[1][1] - pts[0][1],
            pts[1][2] - pts[0][2],
        ];
        let e2 = [
            pts[2][0] - pts[0][0],
            pts[2][1] - pts[0][1],
            pts[2][2] - pts[0][2],
        ];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let len = (n[0].powi(2) + n[1].powi(2) + n[2].powi(2)).sqrt();
        if len == 0.0 {
            continue;
        }
        let unit = [n[0] / len, n[1] / len, n[2] / len];
        let plus = [
            centroid[0] + unit[0] * offset,
            centroid[1] + unit[1] * offset,
            centroid[2] + unit[2] * offset,
        ];
        let minus = [
            centroid[0] - unit[0] * offset,
            centroid[1] - unit[1] * offset,
            centroid[2] - unit[2] * offset,
        ];
        let in_plus = apply_bool_op(op, &windings_at(&shapes, plus));
        let in_minus = apply_bool_op(op, &windings_at(&shapes, minus));
        if in_plus == in_minus {
            continue; // interior or exterior sheet, not output boundary
        }
        let mut v = t.v.to_vec();
        let mut eo = t.edge_orig.to_vec();
        if in_plus {
            // Output volume on the +normal side: flip so the normal
            // points out of the output volume.
            v.swap(1, 2);
            eo.swap(0, 2);
        }
        out_faces.push(arena.add_face(v, t.orig, eo));
    }
    arena.finish(out_faces)
}

/// Triangulate a polymesh (upstream `triangulate_polymesh`):
/// ear clipping in the dominant-axis projection, exact signs.
/// Added diagonals get `edge_orig = NO_INDEX`; triangle `orig`
/// is the source face index.
pub fn triangulate_polymesh(imesh: &IMesh, arena: &mut IMeshArena) -> IMesh {
    let mut vert_map: Vec<usize> = Vec::with_capacity(imesh.verts.len());
    for v in &imesh.verts {
        vert_map.push(arena.add_or_find_vert_exact(&v.co_exact, v.orig));
    }
    let mut out: Vec<Face> = Vec::new();
    for (fi, f) in imesh.faces.iter().enumerate() {
        let poly: Vec<usize> = f.vert.iter().map(|&v| vert_map[v]).collect();
        if poly.len() < 3 {
            continue;
        }
        let edge_orig_of = |a: usize, b: usize| -> i32 {
            for i in 0..poly.len() {
                if poly[i] == a && poly[(i + 1) % poly.len()] == b {
                    return f.edge_orig.get(i).copied().unwrap_or(NO_INDEX);
                }
            }
            NO_INDEX
        };
        // Projection + orientation sign.
        let pts: Vec<RVec3> = poly
            .iter()
            .map(|&v| arena.verts[v].co_exact.clone())
            .collect();
        let drop = dominant_axis(&[pts[0].clone(), pts[1].clone(), pts[2].clone()]);
        let proj: Vec<[Rational; 2]> = pts.iter().map(|p| project(p, drop)).collect();
        let mut area2 = Rational::zero();
        for i in 0..proj.len() {
            let (p, q) = (&proj[i], &proj[(i + 1) % proj.len()]);
            area2 = area2.add(&p[0].mul(&q[1]).sub(&q[0].mul(&p[1])));
        }
        let orient = if area2.signum() < 0 { -1 } else { 1 };
        let mut idx: Vec<usize> = (0..poly.len()).collect();
        let mut guard = 0;
        while idx.len() > 3 {
            guard += 1;
            if guard > poly.len() * poly.len() + 16 {
                break;
            }
            let mut clipped = false;
            for k in 0..idx.len() {
                let (ia, ib, ic) = (
                    idx[(k + idx.len() - 1) % idx.len()],
                    idx[k],
                    idx[(k + 1) % idx.len()],
                );
                let o = orient2d_rat(&proj[ia], &proj[ib], &proj[ic]).signum() * orient;
                if o <= 0 {
                    continue;
                }
                // Ear must contain no other polygon vertex.
                let contains = idx.iter().any(|&m| {
                    if m == ia || m == ib || m == ic {
                        return false;
                    }
                    let s = [
                        orient2d_rat(&proj[ia], &proj[ib], &proj[m]).signum() * orient,
                        orient2d_rat(&proj[ib], &proj[ic], &proj[m]).signum() * orient,
                        orient2d_rat(&proj[ic], &proj[ia], &proj[m]).signum() * orient,
                    ];
                    s.iter().all(|&x| x > 0)
                });
                if contains {
                    continue;
                }
                out.push(arena.add_face(
                    vec![poly[ia], poly[ib], poly[ic]],
                    fi as i32,
                    vec![
                        edge_orig_of(poly[ia], poly[ib]),
                        edge_orig_of(poly[ib], poly[ic]),
                        edge_orig_of(poly[ic], poly[ia]),
                    ],
                ));
                idx.remove(k);
                clipped = true;
                break;
            }
            if !clipped {
                break; // degenerate polygon; fan fallback below
            }
        }
        if idx.len() == 3 {
            let (ia, ib, ic) = (idx[0], idx[1], idx[2]);
            out.push(arena.add_face(
                vec![poly[ia], poly[ib], poly[ic]],
                fi as i32,
                vec![
                    edge_orig_of(poly[ia], poly[ib]),
                    edge_orig_of(poly[ib], poly[ic]),
                    edge_orig_of(poly[ic], poly[ia]),
                ],
            ));
        } else if idx.len() > 3 {
            for k in 1..idx.len() - 1 {
                out.push(arena.add_face(
                    vec![poly[idx[0]], poly[idx[k]], poly[idx[k + 1]]],
                    fi as i32,
                    vec![NO_INDEX; 3],
                ));
            }
        }
    }
    arena.finish(out)
}

/// Upstream `approx_in_line` (double version).
pub fn approx_in_line(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> bool {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ];
    let scale = (ab[0].powi(2) + ab[1].powi(2) + ab[2].powi(2)).sqrt()
        * (ac[0].powi(2) + ac[1].powi(2) + ac[2].powi(2)).sqrt();
    scale == 0.0
        || (cross[0].powi(2) + cross[1].powi(2) + cross[2].powi(2)).sqrt() <= 1e-9 * scale
}

/// Simplified `polymesh_from_trimesh_with_dissolve`: group output
/// triangles by original face; merge each group into one polygon
/// when its boundary is a single loop; drop collinear verts.
pub fn polymesh_from_trimesh_with_dissolve(tm_out: &IMesh, _imesh: &IMesh, arena: &mut IMeshArena) -> IMesh {
    let mut vert_map: Vec<usize> = Vec::with_capacity(tm_out.verts.len());
    for v in &tm_out.verts {
        vert_map.push(arena.add_or_find_vert_exact(&v.co_exact, v.orig));
    }
    let mut groups: HashMap<i32, Vec<usize>> = HashMap::new();
    let mut order: Vec<i32> = Vec::new();
    for (i, f) in tm_out.faces.iter().enumerate() {
        let key = f.orig;
        if !groups.contains_key(&key) {
            order.push(key);
        }
        groups.entry(key).or_default().push(i);
    }
    let mut out: Vec<Face> = Vec::new();
    for key in order {
        let tris = &groups[&key];
        let merged = if key >= 0 && tris.len() > 1 {
            merge_group_polygon(tm_out, tris)
        } else {
            None
        };
        match merged {
            Some(loop_verts) => {
                let mapped: Vec<usize> = loop_verts.iter().map(|&v| vert_map[v]).collect();
                out.push(arena.add_face(mapped, key, Vec::new()));
            }
            None => {
                for &ti in tris {
                    let f = &tm_out.faces[ti];
                    out.push(arena.add_face(
                        f.vert.iter().map(|&v| vert_map[v]).collect(),
                        f.orig,
                        f.edge_orig.clone(),
                    ));
                }
            }
        }
    }
    arena.finish(out)
}
fn merge_group_polygon(tm: &IMesh, tris: &[usize]) -> Option<Vec<usize>> {
    // Boundary = directed edges whose reverse is absent in the group.
    let mut directed: HashSet<(usize, usize)> = HashSet::new();
    for &ti in tris {
        let f = &tm.faces[ti];
        for i in 0..f.vert.len() {
            directed.insert((f.vert[i], f.vert[(i + 1) % f.vert.len()]));
        }
    }
    let mut next: HashMap<usize, usize> = HashMap::new();
    for &(a, b) in &directed {
        if !directed.contains(&(b, a)) {
            if next.insert(a, b).is_some() {
                return None; // branching boundary
            }
        }
    }
    if next.len() < 3 {
        return None;
    }
    let start = *next.keys().next()?;
    let mut loop_verts = vec![start];
    let mut cur = start;
    loop {
        cur = *next.get(&cur)?;
        if cur == start {
            break;
        }
        loop_verts.push(cur);
        if loop_verts.len() > next.len() {
            return None;
        }
    }
    if loop_verts.len() != next.len() {
        return None; // multiple loops
    }
    // Drop collinear verts (dissolve_verts role).
    let mut i = 0;
    while loop_verts.len() > 3 && i < loop_verts.len() {
        let n = loop_verts.len();
        let (a, b, c) = (
            tm.verts[loop_verts[(i + n - 1) % n]].co,
            tm.verts[loop_verts[i]].co,
            tm.verts[loop_verts[(i + 1) % n]].co,
        );
        if approx_in_line(a, b, c) {
            loop_verts.remove(i);
        } else {
            i += 1;
        }
    }
    Some(loop_verts)
}

/// Upstream `boolean_mesh`. `shape_fn` maps an input face index to
/// its shape (`-1..nshapes`). `imesh_triangulated`, when given, is a
/// triangulation whose face `orig` maps back to `imesh` faces.
pub fn boolean_mesh(
    imesh: &IMesh,
    op: BoolOpType,
    nshapes: i32,
    shape_fn: &dyn Fn(i32) -> i32,
    use_self: bool,
    hole_tolerant: bool,
    imesh_triangulated: Option<&IMesh>,
    arena: &mut IMeshArena,
) -> IMesh {
    let owned;
    let tm_in = match imesh_triangulated {
        Some(t) => t,
        None => {
            owned = triangulate_polymesh(imesh, arena);
            &owned
        }
    };
    // Shape of a triangulated triangle = shape of its original face.
    let tri_shape = |t: i32| -> i32 {
        let orig = tm_in.faces[t as usize].orig;
        shape_fn(if orig != NO_INDEX { orig } else { t })
    };
    let tm_out = boolean_trimesh(
        tm_in,
        op,
        nshapes,
        &tri_shape,
        use_self,
        hole_tolerant,
        arena,
    );
    polymesh_from_trimesh_with_dissolve(&tm_out, imesh, arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rational_exact_arithmetic() {
        let a = Rational::from_f64(0.1);
        let b = Rational::from_f64(0.2);
        // Exact binary fractions: 0.1 + 0.2 != 0.3 exactly, and the
        // rational sum must reflect that.
        assert_ne!(a.add(&b), Rational::from_f64(0.3));
        assert_eq!(
            Rational::from_i64(1).div(&Rational::from_i64(3))
                .mul(&Rational::from_i64(3)),
            Rational::from_i64(1)
        );
        assert_eq!(Rational::from_f64(-2.5).to_f64(), -2.5);
        assert_eq!(Rational::from_f64(1e300).div(&Rational::from_f64(1e300)), Rational::from_i64(1));
    }

    #[test]
    fn apply_bool_op_truth_table() {
        assert!(apply_bool_op(BoolOpType::Intersect, &[1, 1]));
        assert!(!apply_bool_op(BoolOpType::Intersect, &[1, 0]));
        assert!(apply_bool_op(BoolOpType::Union, &[0, 2]));
        assert!(!apply_bool_op(BoolOpType::Union, &[0, 0]));
        assert!(apply_bool_op(BoolOpType::Difference, &[1, 0]));
        assert!(!apply_bool_op(BoolOpType::Difference, &[1, 1]));
        assert!(!apply_bool_op(BoolOpType::Difference, &[0, 0]));
        assert!(apply_bool_op(BoolOpType::Difference, &[1]));
    }

    /// Axis-aligned cube [lo,hi]^3 as 12 outward triangles.
    fn cube(lo: f64, hi: f64) -> (Vec<[f64; 3]>, Vec<Vec<usize>>) {
        let v = vec![
            [lo, lo, lo], [hi, lo, lo], [hi, hi, lo], [lo, hi, lo],
            [lo, lo, hi], [hi, lo, hi], [hi, hi, hi], [lo, hi, hi],
        ];
        let quads = [
            [0, 3, 2, 1], // bottom -z
            [4, 5, 6, 7], // top +z
            [0, 1, 5, 4], // front -y
            [2, 3, 7, 6], // back +y
            [0, 4, 7, 3], // left -x
            [1, 2, 6, 5], // right +x
        ];
        let mut faces = Vec::new();
        for q in quads {
            faces.push(vec![q[0], q[1], q[2]]);
            faces.push(vec![q[0], q[2], q[3]]);
        }
        (v, faces)
    }
    fn two_cubes() -> (IMesh, Vec<i32>) {
        // Cube A [0,2]^3 (shape 0), cube B [1,3]^3 (shape 1).
        let (va, fa) = cube(0.0, 2.0);
        let (vb, fb) = cube(1.0, 3.0);
        let mut verts = va;
        let offset = verts.len();
        verts.extend(vb);
        let mut faces = fa;
        let mut shapes = vec![0; faces.len()];
        for f in fb {
            faces.push(f.into_iter().map(|i| i + offset).collect());
            shapes.push(1);
        }
        (IMesh::from_positions(&verts, &faces), shapes)
    }

    #[test]
    fn cube_boolean_volumes() {
        let (mesh, shapes) = two_cubes();
        let shape_fn = |t: i32| shapes[t as usize];
        // Overlap is [1,2]^3 = 1; each cube volume 8.
        let mut arena = IMeshArena::new();
        let union = boolean_trimesh(&mesh, BoolOpType::Union, 2, &shape_fn, false, false, &mut arena);
        assert!((union.signed_volume() - 15.0).abs() < 1e-6, "union {}", union.signed_volume());
        let mut arena = IMeshArena::new();
        let inter = boolean_trimesh(&mesh, BoolOpType::Intersect, 2, &shape_fn, false, false, &mut arena);
        assert!((inter.signed_volume() - 1.0).abs() < 1e-6, "intersect {}", inter.signed_volume());
        let mut arena = IMeshArena::new();
        let diff = boolean_trimesh(&mesh, BoolOpType::Difference, 2, &shape_fn, false, false, &mut arena);
        assert!((diff.signed_volume() - 7.0).abs() < 1e-6, "difference {}", diff.signed_volume());
    }

    #[test]
    fn disjoint_union_keeps_both() {
        let (va, fa) = cube(0.0, 1.0);
        let (vb, fb) = cube(3.0, 4.0);
        let mut verts = va;
        let offset = verts.len();
        verts.extend(vb);
        let mut faces = fa;
        let mut shapes = vec![0; faces.len()];
        for f in fb {
            faces.push(f.into_iter().map(|i| i + offset).collect());
            shapes.push(1);
        }
        let mesh = IMesh::from_positions(&verts, &faces);
        let mut arena = IMeshArena::new();
        let out = boolean_trimesh(&mesh, BoolOpType::Union, 2, &|t| shapes[t as usize], false, false, &mut arena);
        assert!((out.signed_volume() - 2.0).abs() < 1e-9);
        let topo = TriMeshTopology::new(&out);
        assert!(is_pwn(&out, &topo));
    }

    #[test]
    fn boolean_mesh_polymesh_roundtrip() {
        // Single cube as quads, union with itself shifted: use
        // boolean_mesh dissolve path.
        let (va, _) = cube(0.0, 2.0);
        let (vb, _) = cube(1.0, 3.0);
        let mut verts = va;
        let offset = verts.len();
        verts.extend(vb);
        let quads = [
            [0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
            [2, 3, 7, 6], [0, 4, 7, 3], [1, 2, 6, 5],
        ];
        let mut faces: Vec<Vec<usize>> = quads.iter().map(|q| q.to_vec()).collect();
        let mut shapes = vec![0; faces.len()];
        for q in quads {
            faces.push(q.iter().map(|i| i + offset).collect());
            shapes.push(1);
        }
        let mesh = IMesh::from_positions(&verts, &faces);
        let mut arena = IMeshArena::new();
        let out = boolean_mesh(
            &mesh,
            BoolOpType::Intersect,
            2,
            &|t| shapes[t as usize],
            false,
            false,
            None,
            &mut arena,
        );
        assert!((out.signed_volume() - 1.0).abs() < 1e-6, "vol {}", out.signed_volume());
        assert!(out.faces.iter().all(|f| f.orig >= 0));
    }

    #[test]
    fn patches_and_pwn_on_cube() {
        let (v, f) = cube(0.0, 1.0);
        let mesh = IMesh::from_positions(&v, &f);
        let topo = TriMeshTopology::new(&mesh);
        assert!(is_pwn(&mesh, &topo));
        let pinfo = find_patches(&mesh, &topo);
        assert_eq!(pinfo.tot_patch(), 1);
        assert_eq!(pinfo.patch[0].tri.len(), 12);
    }
}
