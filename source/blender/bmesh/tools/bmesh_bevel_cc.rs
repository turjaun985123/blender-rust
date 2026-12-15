//! Rust port of upstream Blender file
//! `source/blender/bmesh/tools/bmesh_bevel.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Bevel tagged edges (or tagged vertices) of a manifold mesh.
//!
//! What is ported faithfully:
//! - the parameter/state types (`BevVert`, `EdgeHalf`, `BoundVert`,
//!   `Profile`, `ProfileSpacing`, `VMesh`, face/angle kinds);
//! - superellipse profile mathematics: exponent conversion, even-chord
//!   spacing (including the line/circle/square special cases), the
//!   unit-square map from profile space to 3D, custom-profile sampling;
//! - offset-type conversion (offset/width/depth), weights, material
//!   inheritance, seam/sharp marking of bevel boundaries, tagging of
//!   newly created geometry, `limit_offset` clamping;
//! - vertex analysis: incident edges ordered around the vertex normal
//!   with the faces between them (`bevel_vert_construct`).
//!
//! Construction differs from upstream and is the main omission (hence
//! `written-partial`): upstream builds a vertex mesh per affected
//! vertex (ADJ subdivision pattern, cube-corner and pipe special cases,
//! miter patch/arc patterns, cutoff method) and stitches profile
//! strips between them. This port instead insets each affected face by
//! offsetting its beveled edges in the face plane, builds profile
//! strips between the inset edges of the two faces sharing a beveled
//! edge, and fills the resulting boundary loop around each affected
//! vertex with an n-gon (1 segment) or a centroid fan (more segments).
//! Consequences, all named omissions:
//! - no ADJ/cutoff vertex-mesh patterns, no miter patch/arc (sharp
//!   miters only; `spread` unused), vertex patches are fans, so
//!   multi-segment corners are less smooth than upstream;
//! - no UV/custom-data interpolation or UV merging, no loop-data
//!   representative-face choice (`MathLayerInfo`/`UVFace` are kept as
//!   data only), custom-profile orientation is not regularized and
//!   profile handles are sampled as a polyline;
//! - offset adjustment is a single clamp, not upstream's iterative
//!   width-evening (`adjust_offsets`) or collision search
//!   (`bevel_limit_offset` uses face-local bounds only);
//! - percent/absolute offset types and vertex-bevel width/depth are
//!   approximated (documented at the conversion site);
//! - harden-normals corner normals are approximated; face-strength
//!   assignment is simplified;
//! - non-manifold tagged edges are skipped (upstream asserts manifold);
//!   wire edges are kept only when both endpoints survive.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_bevel.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 8485;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};

pub const BEVEL_EPSILON: f32 = 1e-6;
pub const BEVEL_EPSILON_BIG: f32 = 1e-4;
/// Superellipse exponent for a square (outward) profile.
pub const PRO_SQUARE_R: f32 = 1e4;
pub const PRO_CIRCLE_R: f32 = 2.0;
pub const PRO_LINE_R: f32 = 1.0;
/// Superellipse exponent for a square-in (concave) profile.
pub const PRO_SQUARE_IN_R: f32 = 0.0;

/* ------------------------------------------------------------------ */
/* Mode enums (values match bmesh_operators.hh)                        */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelOffsetType {
    #[default]
    Offset = 0,
    Width = 1,
    Depth = 2,
    Percent = 3,
    Absolute = 4,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelProfileType {
    #[default]
    Superellipse = 0,
    Custom = 1,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelAffectType {
    Vertices = 0,
    #[default]
    Edges = 1,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelMiter {
    #[default]
    Sharp = 0,
    Patch = 1,
    Arc = 2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BevelVMeshMethod {
    #[default]
    Adj = 0,
    Cutoff = 1,
}

/// Face classification; ordering matters upstream
/// (`Recon > Edge > Vert`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum FKind {
    #[default]
    None = 0,
    Orig = 1,
    Vert = 2,
    Edge = 3,
    Recon = 4,
}

/// Whether an angle is below, at, or above 180 degrees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AngleKind {
    Smaller = -1,
    Straight = 0,
    Larger = 1,
}

/// Kind of vertex mesh replacing a vertex.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeshKind {
    #[default]
    None,
    Poly,
    Adj,
    TriFan,
    Cutoff,
}

/* ------------------------------------------------------------------ */
/* Mesh model                                                          */

#[derive(Clone, Copy, Debug, Default)]
pub struct Vert {
    pub co: [f32; 3],
    pub tag: bool,
    pub select: bool,
    /// Bevel weight (custom-data layer upstream).
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Edge {
    pub v: [usize; 2],
    pub tag: bool,
    pub select: bool,
    pub seam: bool,
    pub sharp: bool,
    pub weight: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub verts: Vec<usize>,
    pub tag: bool,
    pub select: bool,
    pub mat: i32,
    pub kind: FKind,
    /// Weighted-normal face strength (0 = unset).
    pub strength: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
}

impl Mesh {
    pub fn add_vert(&mut self, co: [f32; 3]) -> usize {
        self.verts.push(Vert { co, weight: 1.0, ..Default::default() });
        self.verts.len() - 1
    }

    pub fn add_face(&mut self, verts: &[usize]) -> usize {
        for i in 0..verts.len() {
            self.ensure_edge(verts[i], verts[(i + 1) % verts.len()]);
        }
        self.faces.push(Face { verts: verts.to_vec(), ..Default::default() });
        self.faces.len() - 1
    }

    pub fn edge_index(&self, a: usize, b: usize) -> Option<usize> {
        self.edges
            .iter()
            .position(|e| (e.v[0] == a && e.v[1] == b) || (e.v[0] == b && e.v[1] == a))
    }

    pub fn ensure_edge(&mut self, a: usize, b: usize) -> usize {
        if let Some(i) = self.edge_index(a, b) {
            return i;
        }
        self.edges.push(Edge { v: [a, b], weight: 1.0, ..Default::default() });
        self.edges.len() - 1
    }

    /// Normalized Newell normal (zero for a degenerate face).
    pub fn face_normal(&self, face: usize) -> [f32; 3] {
        let verts = &self.faces[face].verts;
        let mut n = [0.0f32; 3];
        for i in 0..verts.len() {
            let a = self.verts[verts[i]].co;
            let b = self.verts[verts[(i + 1) % verts.len()]].co;
            n = add(n, cross(a, b));
        }
        normalize(n)
    }

    pub fn signed_volume(&self) -> f64 {
        let mut vol = 0.0f64;
        for face in &self.faces {
            for i in 1..face.verts.len().saturating_sub(1) {
                let a = self.verts[face.verts[0]].co;
                let b = self.verts[face.verts[i]].co;
                let c = self.verts[face.verts[i + 1]].co;
                vol += dot64(a, cross64(b, c)) / 6.0;
            }
        }
        vol
    }
}

/* ------------------------------------------------------------------ */
/* Small vector helpers                                                */

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = len(a);
    if l > 0.0 {
        scale(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}
fn cross64(a: [f32; 3], b: [f32; 3]) -> [f64; 3] {
    [
        a[1] as f64 * b[2] as f64 - a[2] as f64 * b[1] as f64,
        a[2] as f64 * b[0] as f64 - a[0] as f64 * b[2] as f64,
        a[0] as f64 * b[1] as f64 - a[1] as f64 * b[0] as f64,
    ]
}
fn dot64(a: [f32; 3], b: [f64; 3]) -> f64 {
    a[0] as f64 * b[0] + a[1] as f64 * b[1] + a[2] as f64 * b[2]
}

/// Are two directions nearly parallel (within ~2 degrees)?
pub fn nearly_parallel(d1: [f32; 3], d2: [f32; 3]) -> bool {
    nearly_parallel_normalized(normalize(d1), normalize(d2))
}

pub fn nearly_parallel_normalized(d1: [f32; 3], d2: [f32; 3]) -> bool {
    // 1 - cos(2 degrees).
    dot(d1, d2).abs() > 1.0 - 0.000_609
}

/// Tag an element as bevel output (`flag_out_edge`/`flag_out_vert`).
pub fn flag_out_edge(e: &mut Edge) {
    e.tag = true;
}
pub fn flag_out_vert(v: &mut Vert) {
    v.tag = true;
}
pub fn disable_flag_out_edge(e: &mut Edge) {
    e.tag = false;
}

pub fn record_face_kind(f: &mut Face, kind: FKind) {
    f.kind = kind;
}
pub fn get_face_kind(f: &Face) -> FKind {
    f.kind
}

/* ------------------------------------------------------------------ */
/* Analysis types                                                      */

/// A constructed vertex, sometimes later instantiated in the mesh.
#[derive(Clone, Copy, Debug, Default)]
pub struct NewVert {
    pub vert: Option<usize>,
    pub co: [f32; 3],
}

/// Data for one end of an edge involved in a bevel.
#[derive(Clone, Debug, Default)]
pub struct EdgeHalf {
    pub edge: usize,
    /// Face between this edge and the previous edge around the vert.
    pub fprev: Option<usize>,
    /// Face between this edge and the next edge around the vert.
    pub fnext: Option<usize>,
    pub profile_index: i32,
    pub seg: i32,
    pub offset_l: f32,
    pub offset_r: f32,
    pub offset_l_spec: f32,
    pub offset_r_spec: f32,
    pub is_bev: bool,
    /// True when the vertex is `edge.v[1]`.
    pub is_rev: bool,
    pub is_seam: bool,
}

/// Profile specification: a path from `start` to `end` through the
/// superellipse family, mapped from the unit square whose corners are
/// start `(0,1)`, middle `(1,1)`, end `(1,0)`.
#[derive(Clone, Debug, Default)]
pub struct Profile {
    pub super_r: f32,
    pub height: f32,
    pub start: [f32; 3],
    pub middle: [f32; 3],
    pub end: [f32; 3],
    pub plane_no: [f32; 3],
    pub plane_co: [f32; 3],
    pub proj_dir: [f32; 3],
    /// `seg + 1` calculated profile points.
    pub prof_co: Vec<[f32; 3]>,
    /// Like `prof_co` for the next power-of-two segment count.
    pub prof_co_2: Vec<[f32; 3]>,
    pub special_params: bool,
}

/// Un-transformed 2D profile point locations with even chord spacing,
/// cached for the current segment count and superellipse exponent.
#[derive(Clone, Debug, Default)]
pub struct ProfileSpacing {
    pub xvals: Vec<f64>,
    pub yvals: Vec<f64>,
    pub xvals_2: Vec<f64>,
    pub yvals_2: Vec<f64>,
    pub seg_2: usize,
    /// How far "out" the profile is (for vertex-mesh subdivision).
    pub fullness: f32,
}

/// Connected components of faces in UV space, for representative-face
/// choice. This port has no UV layers, so `has_math_layers` is false
/// and components are plain face connectivity.
#[derive(Clone, Debug, Default)]
pub struct MathLayerInfo {
    pub face_component: Vec<i32>,
    pub has_math_layers: bool,
}

pub fn math_layer_info_init(mesh: &Mesh) -> MathLayerInfo {
    let mut comp = vec![-1i32; mesh.faces.len()];
    let mut next = 0;
    for start in 0..mesh.faces.len() {
        if comp[start] >= 0 {
            continue;
        }
        let mut stack = vec![start];
        comp[start] = next;
        while let Some(f) = stack.pop() {
            let verts = &mesh.faces[f].verts;
            for (g, face) in mesh.faces.iter().enumerate() {
                if comp[g] < 0 && face.verts.iter().filter(|v| verts.contains(v)).count() >= 2 {
                    comp[g] = next;
                    stack.push(g);
                }
            }
        }
        next += 1;
    }
    MathLayerInfo { face_component: comp, has_math_layers: false }
}

/// A bevel face plus the original face it is attached to in UV space.
#[derive(Clone, Copy, Debug)]
pub struct UVFace {
    pub face: usize,
    pub attached_frep: Option<usize>,
}

/// An element of the cyclic boundary around an affected vertex: here,
/// one inset face corner.
#[derive(Clone, Debug, Default)]
pub struct BoundVert {
    pub nv: NewVert,
    pub face: usize,
    pub corner: usize,
    pub index: usize,
    pub profile: Profile,
    pub any_seam: bool,
    pub is_arc_start: bool,
    pub is_patch_start: bool,
    pub is_profile_start: bool,
}

/// Mesh structure replacing a vertex.
#[derive(Clone, Debug, Default)]
pub struct VMesh {
    pub mesh: Vec<NewVert>,
    pub count: usize,
    pub seg: usize,
    pub mesh_kind: MeshKind,
}

/// Data for a vertex involved in a bevel.
#[derive(Clone, Debug, Default)]
pub struct BevVert {
    pub vert: usize,
    pub edgecount: usize,
    pub selcount: usize,
    pub wirecount: usize,
    pub offset: f32,
    pub any_seam: bool,
    /// Incident edges in CCW order around the vertex normal
    /// (wire edges excluded when beveling edges).
    pub edges: Vec<EdgeHalf>,
    pub wire_edges: Vec<usize>,
    pub vmesh: Option<VMesh>,
}

/// Parameters and state for one bevel run (upstream `BevelParams`,
/// which is also the public argument bundle in this port).
#[derive(Clone, Debug)]
pub struct BevelParams {
    pub offset: f32,
    pub offset_type: BevelOffsetType,
    pub profile_type: BevelProfileType,
    pub affect_type: BevelAffectType,
    pub segments: i32,
    pub profile: f32,
    pub use_weights: bool,
    pub limit_offset: bool,
    pub loop_slide: bool,
    pub mark_seam: bool,
    pub mark_sharp: bool,
    pub harden_normals: bool,
    /// Vertex-group weight per vertex, for vertex bevels.
    pub dvert_weights: Option<Vec<f32>>,
    pub mat_nr: i32,
    pub face_strength_mode: i32,
    pub miter_outer: BevelMiter,
    pub miter_inner: BevelMiter,
    pub spread: f32,
    /// Custom profile path points in profile space.
    pub custom_profile: Option<Vec<[f32; 2]>>,
    pub vmesh_method: BevelVMeshMethod,
}

impl Default for BevelParams {
    fn default() -> Self {
        Self {
            offset: 0.1,
            offset_type: BevelOffsetType::Offset,
            profile_type: BevelProfileType::Superellipse,
            affect_type: BevelAffectType::Edges,
            segments: 1,
            profile: 0.5,
            use_weights: false,
            limit_offset: false,
            loop_slide: true,
            mark_seam: false,
            mark_sharp: false,
            harden_normals: false,
            dvert_weights: None,
            mat_nr: -1,
            face_strength_mode: 0,
            miter_outer: BevelMiter::Sharp,
            miter_inner: BevelMiter::Sharp,
            spread: 0.1,
            custom_profile: None,
            vmesh_method: BevelVMeshMethod::Adj,
        }
    }
}

impl BevelParams {
    pub fn seg(&self) -> usize {
        self.segments.max(1) as usize
    }

    /// Superellipse exponent with upstream special-case snapping.
    pub fn pro_super_r(&self) -> f32 {
        if self.profile >= 0.950 {
            return PRO_SQUARE_R;
        }
        if !(self.profile > 0.0) {
            return PRO_SQUARE_IN_R;
        }
        let r = -std::f32::consts::LN_2 / self.profile.sqrt().ln();
        if (r - PRO_CIRCLE_R).abs() < 1e-4 {
            PRO_CIRCLE_R
        } else if (r - PRO_LINE_R).abs() < 1e-4 {
            PRO_LINE_R
        } else if r < 1e-4 {
            PRO_SQUARE_IN_R
        } else {
            r
        }
    }
}

/* ------------------------------------------------------------------ */
/* Profile mathematics                                                 */

/// Coordinate on the superellipse `x^r + y^r = 1` at `x`.
/// For `r <= 1` the function is mirrored across `y = x` for numerical
/// stability, as upstream (`rbig` says which form to use).
pub fn superellipse_co(x: f64, r: f32, rbig: bool) -> f64 {
    let r = r as f64;
    if rbig {
        (1.0 - x.powf(r)).max(0.0).powf(1.0 / r)
    } else {
        1.0 - (1.0 - (1.0 - x).powf(r)).max(0.0).powf(1.0 / r)
    }
}

/// Find `x > x0` so the chord from `(x0, superellipse_co(x0))` to
/// `(x, superellipse_co(x))` has length `dtarget` (secant iteration).
fn find_superellipse_chord_endpoint(x0: f64, dtarget: f64, r: f32, rbig: bool) -> f64 {
    let y0 = superellipse_co(x0, r, rbig);
    let mut lo = (x0 + std::f64::consts::FRAC_1_SQRT_2 * dtarget).min(1.0);
    let mut hi = (x0 + dtarget).min(1.0);
    let err = |x: f64| {
        let y = superellipse_co(x, r, rbig);
        ((x - x0).powi(2) + (y - y0).powi(2)).sqrt() - dtarget
    };
    let (mut elo, mut ehi) = (err(lo), err(hi));
    for _ in 0..50 {
        if (hi - lo).abs() < 1e-13 {
            break;
        }
        let x = if (ehi - elo).abs() > 0.0 {
            hi - ehi * (hi - lo) / (ehi - elo)
        } else {
            0.5 * (lo + hi)
        };
        let x = x.clamp(lo.min(hi), lo.max(hi));
        let e = err(x);
        if e.abs() < 1e-13 {
            return x;
        }
        if e < 0.0 {
            lo = x;
            elo = e;
        } else {
            hi = x;
            ehi = e;
        }
    }
    0.5 * (lo + hi)
}

/// Equidistant points on the superellipse quadrant, from `(0, 1)` to
/// `(1, 0)`: `n + 1` `(x, y)` pairs with equal chord lengths.
pub fn find_even_superellipse_chords(n: usize, r: f32) -> (Vec<f64>, Vec<f64>) {
    let n = n.max(1);
    let mut xvals = vec![0.0; n + 1];
    let mut yvals = vec![0.0; n + 1];
    if r == PRO_LINE_R {
        for i in 0..=n {
            xvals[i] = i as f64 / n as f64;
            yvals[i] = 1.0 - xvals[i];
        }
        return (xvals, yvals);
    }
    if r == PRO_CIRCLE_R {
        for i in 0..=n {
            let a = std::f64::consts::FRAC_PI_2 * i as f64 / n as f64;
            xvals[i] = a.sin();
            yvals[i] = a.cos();
        }
        return (xvals, yvals);
    }
    if r == PRO_SQUARE_IN_R || r >= PRO_SQUARE_R {
        // Profile runs along two sides of the unit square: through
        // (0,0) for square-in, through (1,1) for square-out.
        let total = 2.0;
        for i in 0..=n {
            let s = total * i as f64 / n as f64;
            let (x, y) = if r == PRO_SQUARE_IN_R {
                if s <= 1.0 { (0.0, 1.0 - s) } else { (s - 1.0, 0.0) }
            } else if s <= 1.0 {
                (s, 1.0)
            } else {
                (1.0, 2.0 - s)
            };
            xvals[i] = x;
            yvals[i] = y;
        }
        return (xvals, yvals);
    }
    // General case: iteratively reposition points (in the half of the
    // quadrant before the x=y diagonal) to equalize chord lengths,
    // then mirror.
    let rbig = r > 1.0;
    let mx = if rbig {
        0.5f64.powf(1.0 / r as f64)
    } else {
        1.0 - 0.5f64.powf(1.0 / r as f64)
    };
    let imax = (n + 1) / 2 - 1;
    for i in 0..=imax {
        xvals[i] = i as f64 * mx / n as f64 * 2.0;
        yvals[i] = superellipse_co(xvals[i], r, rbig);
    }
    yvals[0] = 1.0;
    for _ in 0..10 {
        let mut sum = 0.0;
        let mut dmin = 2.0f64;
        let mut dmax = 0.0f64;
        for i in 0..imax {
            let d = ((xvals[i + 1] - xvals[i]).powi(2) + (yvals[i + 1] - yvals[i]).powi(2)).sqrt();
            sum += d;
            dmin = dmin.min(d);
            dmax = dmax.max(d);
        }
        let davg = if n % 2 == 1 {
            (sum + std::f64::consts::FRAC_1_SQRT_2 * (yvals[imax] - xvals[imax]))
                / (imax as f64 + 0.5)
        } else {
            (sum + ((xvals[imax] - mx).powi(2) + (yvals[imax] - mx).powi(2)).sqrt())
                / (imax as f64 + 1.0)
        };
        if dmax - davg <= 1e-7 && davg - dmin <= 1e-7 {
            break;
        }
        for i in 1..=imax {
            xvals[i] = find_superellipse_chord_endpoint(xvals[i - 1], davg, r, rbig);
            yvals[i] = superellipse_co(xvals[i], r, rbig);
        }
    }
    if n % 2 == 0 {
        xvals[imax + 1] = mx;
        yvals[imax + 1] = mx;
    }
    for i in imax + 1..=n {
        yvals[i] = xvals[n - i];
        xvals[i] = yvals[n - i];
    }
    if !rbig {
        for i in 0..=n {
            let (x, y) = (xvals[i], yvals[i]);
            xvals[i] = 1.0 - y;
            yvals[i] = 1.0 - x;
        }
    }
    (xvals, yvals)
}

/// Sample a custom profile polyline at `n + 1` arc-length-even points.
pub fn sample_custom_profile(path: &[[f32; 2]], n: usize) -> (Vec<f64>, Vec<f64>) {
    let n = n.max(1);
    let pts: Vec<(f64, f64)> = if path.len() >= 2 {
        path.iter().map(|p| (p[0] as f64, p[1] as f64)).collect()
    } else {
        vec![(0.0, 1.0), (1.0, 0.0)]
    };
    let mut cum = vec![0.0; pts.len()];
    for i in 1..pts.len() {
        cum[i] = cum[i - 1]
            + ((pts[i].0 - pts[i - 1].0).powi(2) + (pts[i].1 - pts[i - 1].1).powi(2)).sqrt();
    }
    let total = *cum.last().unwrap_or(&0.0);
    let mut xvals = Vec::with_capacity(n + 1);
    let mut yvals = Vec::with_capacity(n + 1);
    for k in 0..=n {
        if total <= 0.0 {
            xvals.push(k as f64 / n as f64);
            yvals.push(1.0 - k as f64 / n as f64);
            continue;
        }
        let target = total * k as f64 / n as f64;
        let seg = cum.windows(2).position(|w| target <= w[1]).unwrap_or(pts.len() - 2);
        let span = cum[seg + 1] - cum[seg];
        let t = if span > 0.0 { (target - cum[seg]) / span } else { 0.0 };
        xvals.push((pts[seg].0 + t * (pts[seg + 1].0 - pts[seg].0)).clamp(0.0, 1.0));
        yvals.push((pts[seg].1 + t * (pts[seg + 1].1 - pts[seg].1)).clamp(0.0, 1.0));
    }
    (xvals, yvals)
}

/// Fill profile spacing for the run (`set_profile_spacing`), including
/// the power-of-two resolution used by vertex-mesh subdivision.
pub fn set_profile_spacing(bp: &BevelParams) -> ProfileSpacing {
    let seg = bp.seg();
    let seg_2 = seg.next_power_of_two();
    let sample = |n: usize| -> (Vec<f64>, Vec<f64>) {
        if bp.profile_type == BevelProfileType::Custom {
            sample_custom_profile(bp.custom_profile.as_deref().unwrap_or(&[]), n)
        } else {
            find_even_superellipse_chords(n, bp.pro_super_r())
        }
    };
    let (xvals, yvals) = sample(seg);
    let (xvals_2, yvals_2) = if seg_2 == seg {
        (xvals.clone(), yvals.clone())
    } else {
        sample(seg_2)
    };
    let fullness = find_profile_fullness(&xvals, &yvals);
    ProfileSpacing { xvals, yvals, xvals_2, yvals_2, seg_2, fullness }
}

/// How far out the profile bulges: the profile point closest to the
/// diagonal, measured as `(x + y) / 2` (0.5 for a line, ~0.707 for a
/// circle, 1 for square-out).
pub fn find_profile_fullness(xvals: &[f64], yvals: &[f64]) -> f32 {
    xvals
        .iter()
        .zip(yvals)
        .map(|(x, y)| (x + y) as f32 / 2.0)
        .fold(0.0f32, f32::max)
}

/// Affine map from the unit square to the parallelogram with corners
/// `va` (at `(0,1)`), `vmid` (at `(1,1)`), `vb` (at `(1,0)`).
/// Returns `(origin, x_axis, y_axis)`; `None` if degenerate.
pub fn make_unit_square_map(
    va: [f32; 3],
    vmid: [f32; 3],
    vb: [f32; 3],
) -> Option<([f32; 3], [f32; 3], [f32; 3])> {
    let va_vmid = sub(vmid, va);
    let vb_vmid = sub(vmid, vb);
    if len(va_vmid) <= BEVEL_EPSILON || len(vb_vmid) <= BEVEL_EPSILON {
        return None;
    }
    if nearly_parallel_normalized(normalize(va_vmid), normalize(vb_vmid)) {
        return None;
    }
    let origin = sub(add(va, vb), vmid);
    Some((origin, va_vmid, vb_vmid))
}

/// Calculate the 3D profile points for a profile (`calculate_profile`).
pub fn calculate_profile(profile: &mut Profile, spacing: &ProfileSpacing, seg: usize, reversed: bool) {
    let map = make_unit_square_map(profile.start, profile.middle, profile.end);
    let build = |n: usize, xvals: &[f64], yvals: &[f64]| -> Vec<[f32; 3]> {
        (0..=n)
            .map(|k| {
                if k == 0 {
                    return profile.start;
                }
                if k == n {
                    return profile.end;
                }
                match map {
                    Some((origin, x_axis, y_axis)) => {
                        let (x, y) = if reversed {
                            (yvals[n - k] as f32, xvals[n - k] as f32)
                        } else {
                            (xvals[k] as f32, yvals[k] as f32)
                        };
                        add(origin, add(scale(x_axis, x), scale(y_axis, y)))
                    }
                    None => {
                        let t = k as f32 / n as f32;
                        add(profile.start, scale(sub(profile.end, profile.start), t))
                    }
                }
            })
            .collect()
    };
    profile.prof_co = build(seg, &spacing.xvals, &spacing.yvals);
    profile.prof_co_2 = build(spacing.seg_2, &spacing.xvals_2, &spacing.yvals_2);
    if let Some((origin, x_axis, y_axis)) = map {
        // Height: distance between the (0,0) and (1,1) corners mapped.
        profile.height = len(add(x_axis, y_axis));
        let _ = origin;
    }
}

/// Profile point `i` of `nseg` (`get_profile_point`); `nseg` is either
/// the run's segment count or a power of two up to `seg_2`.
pub fn get_profile_point(profile: &Profile, i: usize, nseg: usize, seg: usize, seg_2: usize) -> [f32; 3] {
    if seg == 1 {
        return if i == 0 { profile.start } else { profile.end };
    }
    if nseg == seg {
        profile.prof_co[i.min(profile.prof_co.len() - 1)]
    } else {
        let subsample = (seg_2 / nseg.max(1)).max(1);
        profile.prof_co_2[(i * subsample).min(profile.prof_co_2.len() - 1)]
    }
}

/* ------------------------------------------------------------------ */
/* Vertex analysis                                                     */

/// Angle kind of the corner at `v` between directions to `a` and `b`
/// in a face with normal `face_no` (CCW from `a` to `b`).
pub fn edges_angle_kind(v: [f32; 3], a: [f32; 3], b: [f32; 3], face_no: [f32; 3]) -> AngleKind {
    let da = normalize(sub(a, v));
    let db = normalize(sub(b, v));
    let s = dot(face_no, cross(da, db));
    if s > BEVEL_EPSILON_BIG {
        AngleKind::Smaller
    } else if s < -BEVEL_EPSILON_BIG {
        AngleKind::Larger
    } else {
        AngleKind::Straight
    }
}

/// Analyze a vertex: incident edges ordered CCW around the vertex
/// normal, with the faces between consecutive edges
/// (`bevel_vert_construct`, analysis part).
pub fn bevel_vert_construct(
    mesh: &Mesh,
    v: usize,
    beveled_edges: &HashSet<usize>,
    bp: &BevelParams,
) -> BevVert {
    let mut incident: Vec<usize> = mesh
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.v.contains(&v))
        .map(|(i, _)| i)
        .collect();
    let face_of_edge = |e: usize| -> Vec<usize> {
        mesh.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                let n = f.verts.len();
                (0..n).any(|i| {
                    let (a, b) = (f.verts[i], f.verts[(i + 1) % n]);
                    mesh.edge_index(a, b) == Some(e)
                })
            })
            .map(|(i, _)| i)
            .collect()
    };
    let wire_edges: Vec<usize> = incident
        .iter()
        .copied()
        .filter(|&e| face_of_edge(e).is_empty())
        .collect();
    if bp.affect_type == BevelAffectType::Edges {
        incident.retain(|e| !wire_edges.contains(e));
    }
    // Vertex normal: average of incident face normals.
    let mut normal = [0.0f32; 3];
    for (fi, f) in mesh.faces.iter().enumerate() {
        if f.verts.contains(&v) {
            normal = add(normal, mesh.face_normal(fi));
        }
    }
    normal = normalize(normal);
    if len(normal) == 0.0 {
        normal = [0.0, 0.0, 1.0];
    }
    let helper = if normal[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let tangent = normalize(cross(helper, normal));
    let bitangent = cross(normal, tangent);
    let co = mesh.verts[v].co;
    let other = |e: usize| {
        let edge = &mesh.edges[e];
        if edge.v[0] == v { edge.v[1] } else { edge.v[0] }
    };
    incident.sort_by(|&a, &b| {
        let angle = |e: usize| {
            let d = sub(mesh.verts[other(e)].co, co);
            dot(d, bitangent).atan2(dot(d, tangent))
        };
        angle(a).partial_cmp(&angle(b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    // Face between consecutive edges: a face containing v and both
    // other endpoints.
    let face_between = |e1: usize, e2: usize| -> Option<usize> {
        mesh.faces.iter().position(|f| {
            f.verts.contains(&v) && f.verts.contains(&other(e1)) && f.verts.contains(&other(e2))
        })
    };
    let m = incident.len();
    let edges: Vec<EdgeHalf> = incident
        .iter()
        .enumerate()
        .map(|(i, &e)| EdgeHalf {
            edge: e,
            fprev: if m > 1 { face_between(incident[(i + m - 1) % m], e) } else { None },
            fnext: if m > 1 { face_between(e, incident[(i + 1) % m]) } else { None },
            seg: bp.seg() as i32,
            is_bev: beveled_edges.contains(&e),
            is_rev: mesh.edges[e].v[1] == v,
            is_seam: mesh.edges[e].seam,
            ..Default::default()
        })
        .collect();
    BevVert {
        vert: v,
        edgecount: m,
        selcount: edges.iter().filter(|e| e.is_bev).count(),
        wirecount: wire_edges.len(),
        any_seam: edges.iter().any(|e| e.is_seam),
        edges,
        wire_edges,
        ..Default::default()
    }
}

/* ------------------------------------------------------------------ */
/* Offset conversion                                                   */

/// Inward unit direction of a directed edge within its face.
fn inward_dir(mesh: &Mesh, face: usize, a: usize, b: usize) -> [f32; 3] {
    let t = normalize(sub(mesh.verts[b].co, mesh.verts[a].co));
    normalize(cross(mesh.face_normal(face), t))
}

/// Face-offset distance for a beveled edge: how far into each adjacent
/// face the bevel boundary sits. Converts width/depth exactly from the
/// angle between the faces' inward directions; percent is of the
/// shortest adjacent edge length and absolute is taken as the offset
/// itself (both approximations of upstream's slide-based measures).
pub fn bevel_offset_for_edge(
    mesh: &Mesh,
    edge: usize,
    faces: &[usize],
    bp: &BevelParams,
) -> f32 {
    let e = &mesh.edges[edge];
    let mut amount = bp.offset;
    if bp.use_weights {
        amount *= e.weight.clamp(0.0, 1.0);
    }
    if faces.len() != 2 {
        return amount;
    }
    // Inward directions: face where the loop runs v0->v1 and the other.
    let inward = |face: usize| -> [f32; 3] {
        let verts = &mesh.faces[face].verts;
        let n = verts.len();
        for i in 0..n {
            if verts[i] == e.v[0] && verts[(i + 1) % n] == e.v[1] {
                return inward_dir(mesh, face, e.v[0], e.v[1]);
            }
            if verts[i] == e.v[1] && verts[(i + 1) % n] == e.v[0] {
                return inward_dir(mesh, face, e.v[1], e.v[0]);
            }
        }
        [0.0; 3]
    };
    let (u1, u2) = (inward(faces[0]), inward(faces[1]));
    let cos_alpha = dot(u1, u2).clamp(-1.0, 1.0);
    let sin_half = ((1.0 - cos_alpha) / 2.0).max(0.0).sqrt();
    let cos_half = ((1.0 + cos_alpha) / 2.0).max(0.0).sqrt();
    match bp.offset_type {
        BevelOffsetType::Offset | BevelOffsetType::Absolute => amount,
        BevelOffsetType::Width => {
            if sin_half > BEVEL_EPSILON {
                amount / (2.0 * sin_half)
            } else {
                amount
            }
        }
        BevelOffsetType::Depth => {
            if cos_half > BEVEL_EPSILON {
                amount / cos_half
            } else {
                amount
            }
        }
        BevelOffsetType::Percent => {
            let mut min_len = f32::INFINITY;
            for &face in faces {
                let verts = &mesh.faces[face].verts;
                let n = verts.len();
                for i in 0..n {
                    let (a, b) = (verts[i], verts[(i + 1) % n]);
                    if mesh.edge_index(a, b) != Some(edge) {
                        min_len = min_len.min(len(sub(mesh.verts[b].co, mesh.verts[a].co)));
                    }
                }
            }
            if min_len.is_finite() {
                amount / 100.0 * min_len
            } else {
                amount
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Construction                                                        */

#[derive(Clone, Debug, Default)]
pub struct BevelResult {
    pub new_faces: usize,
    pub new_verts: usize,
    /// Tagged edges skipped for not being manifold (exactly 2 faces).
    pub skipped_nonmanifold: usize,
    /// `limit_offset` reduced some offset.
    pub clamped_offset: bool,
    pub bev_verts: Vec<BevVert>,
    /// Per-face corner normals when `harden_normals` was set
    /// (approximation: new faces flat, original faces smoothed).
    pub corner_normals: Option<Vec<Vec<[f32; 3]>>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum VertKey {
    Orig(usize),
    Corner(usize, usize),          // (face, corner)
    Profile(usize, usize, usize),  // (edge, end 0/1, profile index)
    Slide(usize, usize),           // (edge, vert): vertex-bevel point on an edge
    PatchCenter(usize),            // boundary loop index
}

fn solve3(rows: [[f32; 3]; 3], rhs: [f32; 3]) -> Option<[f32; 3]> {
    let det = dot(rows[0], cross(rows[1], rows[2]));
    if det.abs() < 1e-12 {
        return None;
    }
    let replace = |col: usize| -> [[f32; 3]; 3] {
        let mut m = rows;
        for r in 0..3 {
            m[r][col] = rhs[r];
        }
        m
    };
    Some([
        dot(replace(0)[0], cross(replace(0)[1], replace(0)[2])) / det,
        dot(replace(1)[0], cross(replace(1)[1], replace(1)[2])) / det,
        dot(replace(2)[0], cross(replace(2)[1], replace(2)[2])) / det,
    ])
}

/// Bevel the mesh in place (`BM_mesh_bevel`). Only tagged edges (or
/// tagged verts, per `affect_type`) are beveled; newly created
/// geometry is tagged.
pub fn bm_mesh_bevel(mesh: &mut Mesh, bp: &BevelParams) -> BevelResult {
    let mut result = BevelResult::default();
    if !(bp.offset > 0.0) {
        return result;
    }
    let seg = bp.seg();
    let spacing = set_profile_spacing(bp);
    let _math_layers = math_layer_info_init(mesh);

    // Faces per edge.
    let edge_faces: Vec<Vec<usize>> = mesh
        .edges
        .iter()
        .enumerate()
        .map(|(ei, _)| {
            mesh.faces
                .iter()
                .enumerate()
                .filter(|(_, f)| {
                    let n = f.verts.len();
                    (0..n).any(|i| mesh.edge_index(f.verts[i], f.verts[(i + 1) % n]) == Some(ei))
                })
                .map(|(fi, _)| fi)
                .collect()
        })
        .collect();

    // Which edges are beveled, and by how much.
    let mut edge_offset: HashMap<usize, f32> = HashMap::new();
    if bp.affect_type == BevelAffectType::Edges {
        for (ei, e) in mesh.edges.iter().enumerate() {
            if !e.tag {
                continue;
            }
            if edge_faces[ei].len() != 2 {
                result.skipped_nonmanifold += 1;
                continue;
            }
            let mut d = bevel_offset_for_edge(mesh, ei, &edge_faces[ei], bp);
            if bp.limit_offset {
                // Clamp so the inset cannot cross the opposite side of
                // either face, nor overrun adjacent edges.
                let mut limit = f32::INFINITY;
                for &face in &edge_faces[ei] {
                    let verts = &mesh.faces[face].verts;
                    let n = verts.len();
                    for i in 0..n {
                        let (a, b) = (verts[i], verts[(i + 1) % n]);
                        if mesh.edge_index(a, b) == Some(ei) {
                            // Distance from the edge line to every other
                            // vert of the face.
                            let u = inward_dir(mesh, face, a, b);
                            for &v in verts {
                                if v != a && v != b {
                                    limit = limit.min(dot(u, sub(mesh.verts[v].co, mesh.verts[a].co)));
                                }
                            }
                        } else {
                            limit = limit.min(len(sub(mesh.verts[b].co, mesh.verts[a].co)));
                        }
                    }
                }
                if limit.is_finite() && d > 0.49 * limit {
                    d = 0.49 * limit;
                    result.clamped_offset = true;
                }
            }
            if d > BEVEL_EPSILON {
                edge_offset.insert(ei, d);
            }
        }
        if edge_offset.is_empty() {
            return result;
        }
    }
    let beveled: HashSet<usize> = edge_offset.keys().copied().collect();

    // Affected verts and their analysis.
    let affected: Vec<usize> = match bp.affect_type {
        BevelAffectType::Edges => {
            let mut set: Vec<usize> = Vec::new();
            for &ei in &beveled {
                for v in mesh.edges[ei].v {
                    if !set.contains(&v) {
                        set.push(v);
                    }
                }
            }
            set
        }
        BevelAffectType::Vertices => mesh
            .verts
            .iter()
            .enumerate()
            .filter(|(_, v)| v.tag)
            .map(|(i, _)| i)
            .collect(),
    };
    if affected.is_empty() {
        return result;
    }
    result.bev_verts = affected
        .iter()
        .map(|&v| bevel_vert_construct(mesh, v, &beveled, bp))
        .collect();

    // Inset corner point for every face corner.
    // (co, is_new)
    let mut corners: HashMap<(usize, usize), ([f32; 3], bool)> = HashMap::new();
    let mut bound_verts: Vec<BoundVert> = Vec::new();
    for (fi, face) in mesh.faces.iter().enumerate() {
        let n = face.verts.len();
        let face_no = mesh.face_normal(fi);
        for i in 0..n {
            let v = face.verts[i];
            let co = mesh.verts[v].co;
            let prev = face.verts[(i + n - 1) % n];
            let next = face.verts[(i + 1) % n];
            let (point, is_new) = match bp.affect_type {
                BevelAffectType::Edges => {
                    let e_prev = mesh.edge_index(prev, v);
                    let e_next = mesh.edge_index(v, next);
                    let d_prev = e_prev.and_then(|e| edge_offset.get(&e)).copied().unwrap_or(0.0);
                    let d_next = e_next.and_then(|e| edge_offset.get(&e)).copied().unwrap_or(0.0);
                    if d_prev <= 0.0 && d_next <= 0.0 {
                        (co, false)
                    } else {
                        let u_prev = inward_dir(mesh, fi, prev, v);
                        let u_next = inward_dir(mesh, fi, v, next);
                        let solved = solve3(
                            [face_no, u_prev, u_next],
                            [
                                dot(face_no, co),
                                dot(u_prev, mesh.verts[prev].co) + d_prev,
                                dot(u_next, co) + d_next,
                            ],
                        );
                        match solved {
                            Some(p) => (p, true),
                            None => {
                                // Parallel offset lines: slide along the
                                // inward bisector.
                                let bis = normalize(add(u_prev, u_next));
                                (add(co, scale(bis, d_prev.max(d_next))), true)
                            }
                        }
                    }
                }
                BevelAffectType::Vertices => {
                    if !mesh.verts[v].tag {
                        (co, false)
                    } else {
                        let mut amount = bp.offset;
                        if bp.use_weights {
                            let w = bp
                                .dvert_weights
                                .as_ref()
                                .and_then(|ws| ws.get(v).copied())
                                .unwrap_or(mesh.verts[v].weight);
                            amount *= w.clamp(0.0, 1.0);
                        }
                        if bp.offset_type == BevelOffsetType::Percent {
                            let min_len = len(sub(mesh.verts[prev].co, co))
                                .min(len(sub(mesh.verts[next].co, co)));
                            amount = amount / 100.0 * min_len;
                        }
                        let t_prev = normalize(sub(mesh.verts[prev].co, co));
                        let t_next = normalize(sub(mesh.verts[next].co, co));
                        let sin_theta = len(cross(t_prev, t_next));
                        if sin_theta > BEVEL_EPSILON {
                            // Inset so the distance to both edges is
                            // `amount`.
                            (add(co, scale(add(t_prev, t_next), amount / sin_theta)), true)
                        } else {
                            let inward = normalize(cross(face_no, t_next));
                            (add(co, scale(inward, amount)), true)
                        }
                    }
                }
            };
            if is_new {
                bound_verts.push(BoundVert {
                    nv: NewVert { vert: None, co: point },
                    face: fi,
                    corner: i,
                    index: bound_verts.len(),
                    any_seam: mesh
                        .edge_index(prev, v)
                        .map(|e| mesh.edges[e].seam)
                        .unwrap_or(false),
                    ..Default::default()
                });
            }
            corners.insert((fi, i), (point, is_new));
        }
    }
    let _ = &bound_verts;

    // Vertex creation by key.
    let mut new_mesh = Mesh::default();
    let mut vert_of_key: HashMap<VertKey, usize> = HashMap::new();
    let mut key_of_vert: Vec<VertKey> = Vec::new();
    let mut get_vert = |new_mesh: &mut Mesh,
                        vert_of_key: &mut HashMap<VertKey, usize>,
                        key_of_vert: &mut Vec<VertKey>,
                        key: VertKey,
                        co: [f32; 3],
                        tag: bool|
     -> usize {
        *vert_of_key.entry(key).or_insert_with(|| {
            new_mesh.verts.push(Vert { co, tag, weight: 1.0, ..Default::default() });
            key_of_vert.push(key);
            new_mesh.verts.len() - 1
        })
    };
    let corner_key = |fi: usize, i: usize, mesh: &Mesh, corners: &HashMap<(usize, usize), ([f32; 3], bool)>| -> (VertKey, [f32; 3], bool) {
        let (co, is_new) = corners[&(fi, i)];
        if is_new {
            (VertKey::Corner(fi, i), co, true)
        } else {
            (VertKey::Orig(mesh.faces[fi].verts[i]), co, false)
        }
    };

    // Inset (reconstructed / original) faces.
    let mut out_faces: Vec<Face> = Vec::new();
    for (fi, face) in mesh.faces.iter().enumerate() {
        let n = face.verts.len();
        let mut loop_keys: Vec<VertKey> = Vec::new();
        let mut any_new = false;
        for i in 0..n {
            // Vertex bevel: a tagged corner is replaced by two slide
            // points on the incident edges, shared with adjacent faces.
            if bp.affect_type == BevelAffectType::Vertices && mesh.verts[face.verts[i]].tag {
                let v = face.verts[i];
                let prev = face.verts[(i + n - 1) % n];
                let next = face.verts[(i + 1) % n];
                let mut amount = bp.offset;
                if bp.use_weights {
                    let w = bp
                        .dvert_weights
                        .as_ref()
                        .and_then(|ws| ws.get(v).copied())
                        .unwrap_or(mesh.verts[v].weight);
                    amount *= w.clamp(0.0, 1.0);
                }
                for other in [prev, next] {
                    let Some(ei) = mesh.edge_index(v, other) else { continue };
                    let edge_len = len(sub(mesh.verts[other].co, mesh.verts[v].co));
                    let mut slide = if bp.offset_type == BevelOffsetType::Percent {
                        amount / 100.0 * edge_len
                    } else {
                        amount
                    };
                    if bp.limit_offset {
                        slide = slide.min(0.49 * edge_len);
                    }
                    let dir = normalize(sub(mesh.verts[other].co, mesh.verts[v].co));
                    let co = add(mesh.verts[v].co, scale(dir, slide.min(edge_len)));
                    let key = VertKey::Slide(ei, v);
                    get_vert(&mut new_mesh, &mut vert_of_key, &mut key_of_vert, key, co, true);
                    if loop_keys.last() != Some(&key) {
                        loop_keys.push(key);
                    }
                    any_new = true;
                }
            } else {
                let (key, co, is_new) = corner_key(fi, i, mesh, &corners);
                any_new |= is_new;
                get_vert(&mut new_mesh, &mut vert_of_key, &mut key_of_vert, key, co, is_new);
                if loop_keys.last() != Some(&key) {
                    loop_keys.push(key);
                }
            }
            // Insert corner points of other faces that lie on this
            // (non-beveled) edge, so neighbours share the subdivision.
            let a = face.verts[i];
            let b = face.verts[(i + 1) % n];
            let e_next = mesh.edge_index(a, b);
            if bp.affect_type == BevelAffectType::Vertices
                || e_next.map(|e| beveled.contains(&e)).unwrap_or(false)
            {
                continue;
            }
            let (ca, cb) = (mesh.verts[a].co, mesh.verts[b].co);
            let ab = sub(cb, ca);
            let ab_len2 = dot(ab, ab);
            if ab_len2 <= 0.0 {
                continue;
            }
            let mut inserted: Vec<(f32, VertKey, [f32; 3])> = Vec::new();
            for (&(fj, j), &(p, is_new)) in &corners {
                if fj == fi || !is_new {
                    continue;
                }
                let vj = mesh.faces[fj].verts[j];
                if vj != a && vj != b {
                    continue;
                }
                let t = dot(sub(p, ca), ab) / ab_len2;
                if t <= 1e-6 || t >= 1.0 - 1e-6 {
                    continue;
                }
                let closest = add(ca, scale(ab, t));
                if len(sub(p, closest)) < 1e-5 {
                    inserted.push((t, VertKey::Corner(fj, j), p));
                }
            }
            inserted.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
            for (_, key, p) in inserted {
                get_vert(&mut new_mesh, &mut vert_of_key, &mut key_of_vert, key, p, true);
                if loop_keys.last() != Some(&key) {
                    loop_keys.push(key);
                    any_new = true;
                }
            }
        }
        if loop_keys.len() > 1 && loop_keys.first() == loop_keys.last() {
            loop_keys.pop();
        }
        if loop_keys.len() < 3 {
            continue;
        }
        let verts: Vec<usize> = loop_keys.iter().map(|k| vert_of_key[k]).collect();
        out_faces.push(Face {
            verts,
            tag: any_new,
            select: face.select,
            mat: face.mat,
            kind: if any_new { FKind::Recon } else { FKind::Orig },
            strength: face.strength,
        });
    }

    // Profile strips along beveled edges.
    let mut strip_boundary_pairs: HashSet<(usize, usize)> = HashSet::new();
    for &ei in &beveled {
        let e = mesh.edges[ei];
        let (a, b) = (e.v[0], e.v[1]);
        // f_a: face whose loop runs a->b; f_b: the other.
        let (f_a, f_b) = {
            let mut fa = edge_faces[ei][0];
            for &fi in &edge_faces[ei] {
                let verts = &mesh.faces[fi].verts;
                let n = verts.len();
                if (0..n).any(|i| verts[i] == a && verts[(i + 1) % n] == b) {
                    fa = fi;
                }
            }
            let fb = if edge_faces[ei][0] == fa { edge_faces[ei][1] } else { edge_faces[ei][0] };
            (fa, fb)
        };
        let corner_at = |fi: usize, v: usize| -> (VertKey, [f32; 3]) {
            let i = mesh.faces[fi].verts.iter().position(|&x| x == v).unwrap_or(0);
            let (key, co, _) = corner_key(fi, i, mesh, &corners);
            (key, co)
        };
        // Profile points at each end.
        let mut end_points: [Vec<(VertKey, [f32; 3])>; 2] = [Vec::new(), Vec::new()];
        for (end, &v) in [a, b].iter().enumerate() {
            let (key_a, co_a) = corner_at(f_a, v);
            let (key_b, co_b) = corner_at(f_b, v);
            let v_co = mesh.verts[v].co;
            let edge_dir = normalize(sub(mesh.verts[b].co, mesh.verts[a].co));
            let perp = |p: [f32; 3]| -> [f32; 3] {
                let d = sub(v_co, p);
                sub(d, scale(edge_dir, dot(d, edge_dir)))
            };
            let middle = scale(
                add(add(co_a, perp(co_a)), add(co_b, perp(co_b))),
                0.5,
            );
            let mut profile = Profile {
                super_r: bp.pro_super_r(),
                start: co_a,
                middle,
                end: co_b,
                ..Default::default()
            };
            calculate_profile(&mut profile, &spacing, seg, false);
            for k in 0..=seg {
                let co = get_profile_point(&profile, k, seg, seg, spacing.seg_2);
                let key = if k == 0 {
                    key_a
                } else if k == seg {
                    key_b
                } else {
                    VertKey::Profile(ei, end, k)
                };
                end_points[end].push((key, co));
            }
        }
        for end in 0..2 {
            for (key, co) in &end_points[end] {
                get_vert(&mut new_mesh, &mut vert_of_key, &mut key_of_vert, *key, *co, true);
            }
        }
        let mat = if bp.mat_nr >= 0 { bp.mat_nr } else { mesh.faces[f_a].mat };
        for k in 0..seg {
            let quad_keys = [
                end_points[0][k].0,
                end_points[0][k + 1].0,
                end_points[1][k + 1].0,
                end_points[1][k].0,
            ];
            let verts: Vec<usize> = quad_keys.iter().map(|key| vert_of_key[key]).collect();
            if k == 0 || k == seg - 1 {
                // Longitudinal boundary edges of the strip.
                let (p, q) = if k == 0 {
                    (verts[0], verts[3])
                } else {
                    (verts[1], verts[2])
                };
                strip_boundary_pairs.insert((p.min(q), p.max(q)));
            }
            out_faces.push(Face {
                verts,
                tag: true,
                select: e.select,
                mat,
                kind: FKind::Edge,
                strength: 0,
            });
            result.new_faces += 1;
        }
    }

    // Fill boundary loops around affected verts (vertex patches).
    let mut directed: HashMap<(usize, usize), usize> = HashMap::new();
    for f in &out_faces {
        for i in 0..f.verts.len() {
            *directed.entry((f.verts[i], f.verts[(i + 1) % f.verts.len()])).or_default() += 1;
        }
    }
    let mut boundary_next: HashMap<usize, Vec<usize>> = HashMap::new();
    for f in &out_faces {
        if f.kind == FKind::Orig {
            continue;
        }
        for i in 0..f.verts.len() {
            let (x, y) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
            if !directed.contains_key(&(y, x)) {
                boundary_next.entry(x).or_default().push(y);
            }
        }
    }
    let orig_boundary_edge = |x: usize, y: usize, key_of_vert: &[VertKey], mesh: &Mesh| -> bool {
        // An original open-boundary edge between surviving original
        // verts must not be capped.
        if let (VertKey::Orig(a), VertKey::Orig(b)) = (key_of_vert[x], key_of_vert[y]) {
            if let Some(ei) = mesh.edge_index(a, b) {
                return edge_faces[ei].len() < 2;
            }
        }
        false
    };
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut loop_index = 0usize;
    let starts: Vec<usize> = boundary_next.keys().copied().collect();
    for start in starts {
        loop {
            // Walk one loop from `start` using unvisited boundary edges.
            let mut loop_verts: Vec<usize> = Vec::new();
            let mut cur = start;
            let mut ok = true;
            loop {
                let nexts = boundary_next.get(&cur).cloned().unwrap_or_default();
                let Some(&next) = nexts.iter().find(|&&y| !visited.contains(&(cur, y))) else {
                    break;
                };
                visited.insert((cur, next));
                if orig_boundary_edge(cur, next, &key_of_vert, mesh) {
                    ok = false;
                }
                loop_verts.push(cur);
                cur = next;
                if cur == start {
                    break;
                }
                if loop_verts.len() > new_mesh.verts.len() + 2 {
                    ok = false;
                    break;
                }
            }
            if cur != start || loop_verts.len() < 3 {
                break;
            }
            if ok {
                // Patch winding is the reverse of the boundary walk.
                let mut patch: Vec<usize> = loop_verts.iter().rev().copied().collect();
                // Rotate so the loop is canonical-ish (smallest first).
                if let Some(pos) = patch.iter().position(|&v| v == *patch.iter().min().unwrap()) {
                    patch.rotate_left(pos);
                }
                let has_profile = patch
                    .iter()
                    .any(|&v| matches!(key_of_vert[v], VertKey::Profile(..)));
                let mat = if bp.mat_nr >= 0 { bp.mat_nr } else { 0 };
                if seg == 1 || (!has_profile && bp.affect_type == BevelAffectType::Edges) {
                    out_faces.push(Face {
                        verts: patch,
                        tag: true,
                        select: false,
                        mat,
                        kind: FKind::Vert,
                        strength: 0,
                    });
                    result.new_faces += 1;
                } else {
                    let centroid = scale(
                        patch.iter().fold([0.0f32; 3], |acc, &v| add(acc, new_mesh.verts[v].co)),
                        1.0 / patch.len() as f32,
                    );
                    // Raise the fan center toward the original vertex.
                    let nearest = affected
                        .iter()
                        .min_by(|&&x, &&y| {
                            let dx = len(sub(mesh.verts[x].co, centroid));
                            let dy = len(sub(mesh.verts[y].co, centroid));
                            dx.partial_cmp(&dy).unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .copied();
                    let center_co = match nearest {
                        Some(v) => add(
                            centroid,
                            scale(sub(mesh.verts[v].co, centroid), spacing.fullness * 0.5),
                        ),
                        None => centroid,
                    };
                    let center = get_vert(
                        &mut new_mesh,
                        &mut vert_of_key,
                        &mut key_of_vert,
                        VertKey::PatchCenter(loop_index),
                        center_co,
                        true,
                    );
                    for i in 0..patch.len() {
                        out_faces.push(Face {
                            verts: vec![patch[i], patch[(i + 1) % patch.len()], center],
                            tag: true,
                            select: false,
                            mat,
                            kind: FKind::Vert,
                            strength: 0,
                        });
                        result.new_faces += 1;
                    }
                }
            }
            loop_index += 1;
            // Continue while `start` still has unvisited boundary edges.
            let remaining = boundary_next
                .get(&start)
                .map(|nexts| nexts.iter().any(|&y| !visited.contains(&(start, y))))
                .unwrap_or(false);
            if !remaining {
                break;
            }
        }
    }

    // Face strength modes (simplified): 1 = new faces medium,
    // 2 = new medium + affected strong, 3 = all strong.
    if bp.face_strength_mode > 0 {
        for f in out_faces.iter_mut() {
            f.strength = match (bp.face_strength_mode, f.kind) {
                (1, FKind::Edge | FKind::Vert) => 2,
                (2, FKind::Edge | FKind::Vert) => 2,
                (2, FKind::Recon) => 3,
                (3, _) => 3,
                _ => f.strength,
            };
        }
    }

    new_mesh.faces = out_faces;

    // Rebuild edges; mark strip boundaries seam/sharp as requested and
    // keep surviving wire edges.
    let old_edge: HashMap<(usize, usize), Edge> = mesh
        .edges
        .iter()
        .map(|e| ((e.v[0].min(e.v[1]), e.v[0].max(e.v[1])), *e))
        .collect();
    let faces_snapshot: Vec<Vec<usize>> =
        new_mesh.faces.iter().map(|f| f.verts.clone()).collect();
    for verts in &faces_snapshot {
        for i in 0..verts.len() {
            let (x, y) = (verts[i], verts[(i + 1) % verts.len()]);
            let idx = new_mesh.ensure_edge(x, y);
            if strip_boundary_pairs.contains(&(x.min(y), x.max(y))) {
                if bp.mark_seam {
                    new_mesh.edges[idx].seam = true;
                }
                if bp.mark_sharp {
                    new_mesh.edges[idx].sharp = true;
                }
                new_mesh.edges[idx].tag = true;
            }
            if let (VertKey::Orig(a), VertKey::Orig(b)) = (key_of_vert[x], key_of_vert[y]) {
                if let Some(old) = old_edge.get(&(a.min(b), a.max(b))) {
                    new_mesh.edges[idx].seam = old.seam;
                    new_mesh.edges[idx].sharp = old.sharp;
                    new_mesh.edges[idx].weight = old.weight;
                }
            }
        }
    }
    for (ei, e) in mesh.edges.iter().enumerate() {
        if edge_faces[ei].is_empty() {
            if let (Some(&x), Some(&y)) = (
                vert_of_key.get(&VertKey::Orig(e.v[0])),
                vert_of_key.get(&VertKey::Orig(e.v[1])),
            ) {
                let idx = new_mesh.ensure_edge(x, y);
                new_mesh.edges[idx].seam = e.seam;
                new_mesh.edges[idx].sharp = e.sharp;
            }
        }
    }

    // Drop verts that ended up unused.
    let used: HashSet<usize> = new_mesh
        .faces
        .iter()
        .flat_map(|f| f.verts.iter().copied())
        .chain(new_mesh.edges.iter().flat_map(|e| e.v))
        .collect();
    if used.len() < new_mesh.verts.len() {
        let mut remap = vec![usize::MAX; new_mesh.verts.len()];
        let mut verts = Vec::new();
        for (i, v) in new_mesh.verts.iter().enumerate() {
            if used.contains(&i) {
                remap[i] = verts.len();
                verts.push(*v);
            }
        }
        for f in new_mesh.faces.iter_mut() {
            for v in f.verts.iter_mut() {
                *v = remap[*v];
            }
        }
        for e in new_mesh.edges.iter_mut() {
            e.v = [remap[e.v[0]], remap[e.v[1]]];
        }
        new_mesh.verts = verts;
    }
    result.new_verts = new_mesh.verts.iter().filter(|v| v.tag).count();

    if bp.harden_normals {
        // Approximation: new faces flat; original/reconstructed faces
        // smooth over their own kind.
        let mut corner_normals: Vec<Vec<[f32; 3]>> = Vec::new();
        for (fi, f) in new_mesh.faces.iter().enumerate() {
            let flat = new_mesh.face_normal(fi);
            let mut normals = Vec::new();
            for &v in &f.verts {
                if matches!(f.kind, FKind::Edge | FKind::Vert) {
                    normals.push(flat);
                } else {
                    let mut acc = [0.0f32; 3];
                    for (gj, g) in new_mesh.faces.iter().enumerate() {
                        if g.verts.contains(&v)
                            && matches!(g.kind, FKind::Orig | FKind::Recon)
                        {
                            acc = add(acc, new_mesh.face_normal(gj));
                        }
                    }
                    let n = normalize(acc);
                    normals.push(if len(n) > 0.0 { n } else { flat });
                }
            }
            corner_normals.push(normals);
        }
        result.corner_normals = Some(corner_normals);
    }

    *mesh = new_mesh;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(tag_all_edges: bool) -> Mesh {
        let mut m = Mesh::default();
        for co in [
            [-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0],
        ] {
            m.add_vert(co);
        }
        for f in [
            [0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
            [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7],
        ] {
            m.add_face(&f);
        }
        if tag_all_edges {
            for e in m.edges.iter_mut() {
                e.tag = true;
            }
        }
        m
    }

    fn assert_watertight(m: &Mesh) {
        let mut directed: HashMap<(usize, usize), i32> = HashMap::new();
        for f in &m.faces {
            for i in 0..f.verts.len() {
                *directed.entry((f.verts[i], f.verts[(i + 1) % f.verts.len()])).or_default() += 1;
            }
        }
        for (&(a, b), &n) in &directed {
            assert_eq!(directed.get(&(b, a)), Some(&n), "edge {a}->{b} unpaired");
        }
    }

    #[test]
    fn profile_spacing_special_cases() {
        let (x, y) = find_even_superellipse_chords(4, PRO_CIRCLE_R);
        for i in 0..=4 {
            assert!((x[i] * x[i] + y[i] * y[i] - 1.0).abs() < 1e-12);
        }
        let (x, y) = find_even_superellipse_chords(2, PRO_LINE_R);
        assert_eq!((x[1], y[1]), (0.5, 0.5));
        // General exponent: equal chords, endpoints exact.
        let (x, y) = find_even_superellipse_chords(5, 3.0);
        assert_eq!((x[0], y[0]), (0.0, 1.0));
        assert_eq!((x[5], y[5]), (1.0, 0.0));
        let chords: Vec<f64> = (0..5)
            .map(|i| ((x[i + 1] - x[i]).powi(2) + (y[i + 1] - y[i]).powi(2)).sqrt())
            .collect();
        for c in &chords {
            assert!((c - chords[0]).abs() < 1e-6, "chords {chords:?}");
        }
    }

    #[test]
    fn cube_bevel_one_segment() {
        let mut m = cube(true);
        let bp = BevelParams { offset: 0.1, segments: 1, ..Default::default() };
        let r = bm_mesh_bevel(&mut m, &bp);
        assert_eq!(r.skipped_nonmanifold, 0);
        // 6 inset + 12 strips + 8 corner triangles.
        assert_eq!(m.faces.len(), 26);
        assert_eq!(m.verts.len(), 24);
        assert_watertight(&m);
        let vol = m.signed_volume();
        assert!(vol < 8.0 && vol > 7.0, "volume {vol}");
        assert!(m.faces.iter().filter(|f| f.kind == FKind::Edge).all(|f| f.tag));
    }

    #[test]
    fn cube_bevel_three_segments_round() {
        let mut m = cube(true);
        let bp = BevelParams { offset: 0.2, segments: 3, profile: 0.5, ..Default::default() };
        bm_mesh_bevel(&mut m, &bp);
        // 6 inset + 12*3 strips + 8 corners * 9 fan triangles.
        assert_eq!(m.faces.len(), 6 + 36 + 72);
        assert_watertight(&m);
        let vol = m.signed_volume();
        assert!(vol < 8.0 && vol > 6.5, "volume {vol}");
    }

    #[test]
    fn single_edge_bevel() {
        let mut m = cube(false);
        let e = m.edge_index(2, 6).unwrap();
        m.edges[e].tag = true;
        let bp = BevelParams { offset: 0.2, segments: 2, ..Default::default() };
        bm_mesh_bevel(&mut m, &bp);
        assert_watertight(&m);
        let vol = m.signed_volume();
        assert!(vol < 8.0 && vol > 7.5, "volume {vol}");
    }

    #[test]
    fn vertex_bevel() {
        let mut m = cube(false);
        m.verts[6].tag = true;
        let bp = BevelParams {
            offset: 0.3,
            segments: 1,
            affect_type: BevelAffectType::Vertices,
            ..Default::default()
        };
        bm_mesh_bevel(&mut m, &bp);
        // 3 reconstructed + 3 original + 1 corner triangle.
        assert_eq!(m.faces.len(), 7);
        assert_eq!(m.verts.len(), 10);
        assert_watertight(&m);
        assert!(m.signed_volume() < 8.0);
    }

    #[test]
    fn offset_types_and_noop() {
        let m = cube(true);
        // Cube dihedral: width w => face offset w / sqrt(2).
        let bp = BevelParams {
            offset: std::f32::consts::SQRT_2 * 0.1,
            offset_type: BevelOffsetType::Width,
            ..Default::default()
        };
        let faces: Vec<usize> = (0..m.faces.len())
            .filter(|&fi| m.faces[fi].verts.contains(&2) && m.faces[fi].verts.contains(&6))
            .collect();
        let e = m.edge_index(2, 6).unwrap();
        assert!((bevel_offset_for_edge(&m, e, &faces, &bp) - 0.1).abs() < 1e-6);

        let mut m = cube(true);
        let bp = BevelParams { offset: 0.0, ..Default::default() };
        bm_mesh_bevel(&mut m, &bp);
        assert_eq!(m.faces.len(), 6);
    }

    #[test]
    fn limit_offset_clamps() {
        let mut m = cube(true);
        let bp = BevelParams { offset: 5.0, segments: 1, limit_offset: true, ..Default::default() };
        let r = bm_mesh_bevel(&mut m, &bp);
        assert!(r.clamped_offset);
        assert_watertight(&m);
        assert!(m.signed_volume() > 0.0);
    }

    #[test]
    fn analysis_and_helpers() {
        assert!(nearly_parallel([1.0, 0.0, 0.0], [2.0, 0.001, 0.0]));
        assert!(!nearly_parallel([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
        let m = cube(true);
        let beveled: HashSet<usize> = (0..m.edges.len()).collect();
        let bv = bevel_vert_construct(&m, 6, &beveled, &BevelParams::default());
        assert_eq!(bv.edgecount, 3);
        assert_eq!(bv.selcount, 3);
        assert!(bv.edges.iter().all(|e| e.fprev.is_some() && e.fnext.is_some()));
        assert_eq!(
            edges_angle_kind([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            AngleKind::Smaller
        );
    }
}
