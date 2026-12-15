//! Rust port of `mask.cc`: mask data-block, layers, Bezier splines with
//! feather weights, shape-key animation data, coordinate conversion,
//! handle calculation, parenting matrices and the spline clipboard.
//!
//! Points are addressed by index instead of pointer. Movie-clip/image
//! size and tracking lookups are caller inputs; blend IO and RNA path
//! fixing are named in [`STATUS`].

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mask.cc";
pub const ORIGINAL_LINES: usize = 2049;
pub const STATUS: &str = "written-partial: blend-file read/write, RNA/dynamic-override path fixing on layer rename (returned as data), and movie-clip/image/tracking lookups (caller inputs) are omitted; spline, feather, shape, handle, parenting-matrix and clipboard logic is implemented";

pub type Vec2 = [f32; 2];

/// Spline flags (`DNA_mask_types.h`).
pub mod spline_flag {
    pub const MASK_SPLINE_SELECT: i16 = 1 << 0;
    pub const MASK_SPLINE_CYCLIC: i16 = 1 << 1;
    pub const MASK_SPLINE_NOFILL: i16 = 1 << 2;
    pub const MASK_SPLINE_NOINTERSECT: i16 = 1 << 3;
}

pub const MASK_SPLINE_INTERP_LINEAR: i8 = 1;
pub const MASK_SPLINE_INTERP_EASE: i8 = 2;
pub const MASK_SPLINE_OFFSET_EVEN: i8 = 0;
pub const MASK_SPLINE_OFFSET_SMOOTH: i8 = 1;

pub mod layer_flag {
    pub const MASK_LAYERFLAG_LOCKED: i8 = 1 << 4;
    pub const MASK_LAYERFLAG_SELECT: i8 = 1 << 5;
    pub const MASK_LAYERFLAG_FILL_DISCRETE: i8 = 1 << 6;
    pub const MASK_LAYERFLAG_FILL_OVERLAP: i8 = (1u8 << 7) as i8;
}

pub mod visibility_flag {
    pub const MASK_HIDE_VIEW: i8 = 1 << 0;
    pub const MASK_HIDE_SELECT: i8 = 1 << 1;
    pub const MASK_HIDE_RENDER: i8 = 1 << 2;
}

pub mod blend_mode {
    pub const MASK_BLEND_ADD: i8 = 0;
    pub const MASK_BLEND_SUBTRACT: i8 = 1;
    pub const MASK_BLEND_LIGHTEN: i8 = 2;
    pub const MASK_BLEND_DARKEN: i8 = 3;
    pub const MASK_BLEND_MUL: i8 = 4;
    pub const MASK_BLEND_REPLACE: i8 = 5;
    pub const MASK_BLEND_DIFFERENCE: i8 = 6;
    pub const MASK_BLEND_MERGE_ADD: i8 = 7;
    pub const MASK_BLEND_MERGE_SUBTRACT: i8 = 8;
}

pub const MASK_BLENDFLAG_INVERT: i8 = 1 << 0;
pub const MASK_FILL_SOLVER_SWEEP_LINE: i8 = 0;
pub const MASK_FILL_SOLVER_CDT: i8 = 1;
pub const MASK_SHAPE_SELECT: i8 = 1 << 0;
pub const MASK_PARENT_POINT_TRACK: i32 = 0;
pub const MASK_PARENT_PLANE_TRACK: i32 = 1;

/// Bezier handle types (`DNA_curve_enums.h`).
pub mod handle_type {
    pub const HD_FREE: u8 = 0;
    pub const HD_AUTO: u8 = 1;
    pub const HD_VECT: u8 = 2;
    pub const HD_ALIGN: u8 = 3;
    pub const HD_AUTO_ANIM: u8 = 4;
    pub const HD_ALIGN_DOUBLESIDE: u8 = 5;
}

pub const BEZT_FLAG_SELECT: u8 = 1 << 0;
pub const SELECT: i32 = 1;

/// `eMaskWhichHandle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhichHandle {
    None = 0,
    Stick = 1,
    Left = 2,
    Right = 3,
    Both = 4,
}

/// `eMaskhandleMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleMode {
    Stick = 1,
    IndividualHandles = 2,
}

/// `eMaskSign` for spline projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskSign {
    Neg = -1,
    Any = 0,
    Pos = 1,
}

/// Bezier triple: left handle, centre, right handle (2D used, z kept for
/// parity with DNA).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub weight: f32,
    pub radius: f32,
    pub h1: u8,
    pub h2: u8,
    pub f1: u8,
    pub f2: u8,
    pub f3: u8,
}

impl Default for BezTriple {
    fn default() -> Self {
        BezTriple {
            vec: [[0.0; 3]; 3],
            weight: 0.0,
            radius: 0.0,
            h1: handle_type::HD_FREE,
            h2: handle_type::HD_FREE,
            f1: 0,
            f2: 0,
            f3: 0,
        }
    }
}

impl BezTriple {
    pub fn at(co: Vec2) -> Self {
        let mut bezt = BezTriple::default();
        bezt.vec = [
            [co[0], co[1], 0.0],
            [co[0], co[1], 0.0],
            [co[0], co[1], 0.0],
        ];
        bezt
    }
    pub fn co(&self) -> Vec2 {
        [self.vec[1][0], self.vec[1][1]]
    }
}

/// Feather weight sample along a segment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaskSplinePointUw {
    pub u: f32,
    pub w: f32,
    pub flag: i32,
}

/// Parenting info (`MaskParent`).
#[derive(Clone, Debug, PartialEq)]
pub struct MaskParent {
    pub id_type: u16,
    pub parent_type: i32,
    pub id: Option<u64>,
    pub parent: String,
    pub sub_parent: String,
    pub parent_orig: Vec2,
    pub parent_corners_orig: [Vec2; 4],
}

impl Default for MaskParent {
    fn default() -> Self {
        MaskParent {
            // ID_MC, set by BKE_mask_parent_init.
            id_type: ((b'C' as u16) << 8) | (b'M' as u16),
            parent_type: MASK_PARENT_POINT_TRACK,
            id: None,
            parent: String::new(),
            sub_parent: String::new(),
            parent_orig: [0.0, 0.0],
            parent_corners_orig: [[0.0; 2]; 4],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaskSplinePoint {
    pub bezt: BezTriple,
    pub uw: Vec<MaskSplinePointUw>,
    pub parent: MaskParent,
}

impl MaskSplinePoint {
    pub fn new(co: Vec2) -> Self {
        MaskSplinePoint { bezt: BezTriple::at(co), uw: Vec::new(), parent: MaskParent::default() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskSpline {
    pub flag: i16,
    pub offset_mode: i8,
    pub weight_interp: i8,
    pub points: Vec<MaskSplinePoint>,
    pub parent: MaskParent,
    /// Deformed copy of the points (parenting applied), runtime only.
    pub points_deform: Vec<MaskSplinePoint>,
}

impl Default for MaskSpline {
    fn default() -> Self {
        MaskSpline {
            flag: 0,
            offset_mode: MASK_SPLINE_OFFSET_EVEN,
            weight_interp: 0,
            points: Vec::new(),
            parent: MaskParent::default(),
            points_deform: Vec::new(),
        }
    }
}

impl MaskSpline {
    /// Spline with its single initial point, as `BKE_mask_spline_add`
    /// creates (ease weight interpolation, parent initialised).
    pub fn new() -> Self {
        MaskSpline {
            weight_interp: MASK_SPLINE_INTERP_EASE,
            points: vec![MaskSplinePoint::default()],
            ..Default::default()
        }
    }

    pub fn is_cyclic(&self) -> bool {
        self.flag & spline_flag::MASK_SPLINE_CYCLIC != 0
    }

    /// `BKE_mask_spline_point_array`: deformed points when present.
    pub fn active_points(&self) -> &[MaskSplinePoint] {
        if self.points_deform.is_empty() {
            &self.points
        } else {
            &self.points_deform
        }
    }

    pub fn next_index(&self, index: usize) -> Option<usize> {
        let tot = self.points.len();
        if tot == 0 || index >= tot {
            return None;
        }
        if index == tot - 1 {
            if self.is_cyclic() {
                Some(0)
            } else {
                None
            }
        } else {
            Some(index + 1)
        }
    }

    pub fn prev_index(&self, index: usize) -> Option<usize> {
        let tot = self.points.len();
        if tot == 0 || index >= tot {
            return None;
        }
        if index == 0 {
            if self.is_cyclic() {
                Some(tot - 1)
            } else {
                None
            }
        } else {
            Some(index - 1)
        }
    }

    /// `BKE_mask_spline_ensure_deform`.
    pub fn ensure_deform(&mut self) {
        if self.points_deform.len() != self.points.len() {
            self.points_deform = vec![MaskSplinePoint::default(); self.points.len()];
        }
    }

    /// Cubic Bezier point on the segment starting at `index`
    /// (`BKE_mask_point_segment_co`), using deformed points when present.
    pub fn segment_co(&self, index: usize, u: f32) -> Vec2 {
        let points = self.active_points();
        let Some(point) = points.get(index) else {
            return [0.0, 0.0];
        };
        let Some(next) = self.next_index(index) else {
            return point.bezt.co();
        };
        let bezt = &point.bezt;
        let bezt_next = &points[next].bezt;
        cubic_bezier(
            bezt.co(),
            [bezt.vec[2][0], bezt.vec[2][1]],
            [bezt_next.vec[0][0], bezt_next.vec[0][1]],
            bezt_next.co(),
            u,
        )
    }

    /// Segment normal (`BKE_mask_point_normal`): finite-difference
    /// tangent rotated to an orthogonal direction.
    pub fn point_normal(&self, index: usize, u: f32) -> Vec2 {
        let points = self.active_points();
        let Some(point) = points.get(index) else {
            return [0.0, 0.0];
        };
        let du = 0.05f32;
        let prev = self.prev_index(index);
        let next = self.next_index(index);
        if u - du < 0.0 && prev.is_none() {
            let co = self.segment_co(index, u + du);
            return orthogonal(sub(co, point.bezt.co()));
        }
        if u + du > 1.0 && next.is_none() {
            let co = self.segment_co(index, u - du);
            return orthogonal(sub(point.bezt.co(), co));
        }
        let prev_co = if u - du < 0.0 {
            self.segment_co(prev.unwrap(), 1.0 + (u - du))
        } else {
            self.segment_co(index, u - du)
        };
        let co = self.segment_co(index, u);
        let next_co = if u + du > 1.0 {
            self.segment_co(next.unwrap(), u + du - 1.0)
        } else {
            self.segment_co(index, u + du)
        };
        let dir1 = normalize(sub(co, prev_co));
        let dir2 = normalize(sub(next_co, co));
        orthogonal(add(dir1, dir2))
    }

    fn interp_weight(&self, index: usize, next: usize, u: f32) -> f32 {
        let points = self.active_points();
        points[index].bezt.weight * (1.0 - u) + points[next].bezt.weight * u
    }

    /// `BKE_mask_point_weight_scalar`.
    pub fn point_weight_scalar(&self, index: usize, u: f32) -> f32 {
        let points = self.active_points();
        let Some(point) = points.get(index) else {
            return 0.0;
        };
        let Some(next) = self.next_index(index) else {
            return point.bezt.weight;
        };
        if u <= 0.0 {
            return point.bezt.weight;
        }
        if u >= 1.0 {
            return points[next].bezt.weight;
        }
        self.interp_weight(index, next, u)
    }

    /// `BKE_mask_point_weight`: feather weight with UW samples and
    /// linear/ease interpolation between them.
    pub fn point_weight(&self, index: usize, u: f32) -> f32 {
        let points = self.active_points();
        let Some(point) = points.get(index) else {
            return 0.0;
        };
        let Some(next) = self.next_index(index) else {
            return point.bezt.weight;
        };
        if u <= 0.0 {
            return point.bezt.weight;
        }
        if u >= 1.0 {
            return points[next].bezt.weight;
        }
        let tot_uw = point.uw.len();
        let (mut cur_u, mut cur_w, mut next_u, mut next_w) = (0.0, 0.0, 0.0, 0.0);
        for i in 0..=tot_uw {
            if i == 0 {
                cur_u = 0.0;
                cur_w = 1.0;
            } else {
                cur_u = point.uw[i - 1].u;
                cur_w = point.uw[i - 1].w;
            }
            if i == tot_uw {
                next_u = 1.0;
                next_w = 1.0;
            } else {
                next_u = point.uw[i].u;
                next_w = point.uw[i].w;
            }
            if u >= cur_u && u <= next_u {
                break;
            }
        }
        let fac = (u - cur_u) / (next_u - cur_u);
        cur_w *= self.interp_weight(index, next, cur_u);
        next_w *= self.interp_weight(index, next, next_u);
        if self.weight_interp == MASK_SPLINE_INTERP_EASE {
            cur_w + (next_w - cur_w) * (3.0 * fac * fac - 2.0 * fac * fac * fac)
        } else {
            (1.0 - fac) * cur_w + fac * next_w
        }
    }

    /// `BKE_mask_spline_project_co`: find the segment parameter whose
    /// normal best points at `co`, searching outward from `start_u`.
    pub fn project_co(&self, index: usize, start_u: f32, co: Vec2, sign: MaskSign) -> f32 {
        let proj_eps_sq = 1e-3f32 * 1e-3;
        let n = 1000;
        let du = 1.0 / n as f32;
        let (mut u, mut u1, mut u2) = (-1.0f32, start_u, start_u);
        let mut ang = -1.0f32;
        while u1 > 0.0 || u2 < 1.0 {
            for (uu, is_first) in [(u1, true), (u2, false)] {
                if (is_first && uu < 0.0) || (!is_first && uu > 1.0) {
                    continue;
                }
                let seg_co = self.segment_co(index, uu);
                let normal = self.point_normal(index, uu);
                let v = sub(co, seg_co);
                let sign_ok = match sign {
                    MaskSign::Any => true,
                    MaskSign::Neg => dot(v, normal) <= 0.0,
                    MaskSign::Pos => dot(v, normal) >= 0.0,
                };
                if !sign_ok {
                    continue;
                }
                if len_squared(v) > proj_eps_sq {
                    let mut a = angle_between(v, normal);
                    if a > std::f32::consts::FRAC_PI_2 {
                        a = std::f32::consts::PI - a;
                    }
                    if (is_first && (ang < 0.0 || a < ang)) || (!is_first && a < ang) {
                        ang = a;
                        u = uu;
                    }
                } else {
                    return uu;
                }
            }
            u1 -= du;
            u2 += du;
        }
        u
    }

    /// `BKE_mask_calc_tangent_polyline`.
    pub fn tangent_polyline(&self, index: usize) -> Vec2 {
        let points = self.active_points();
        let Some(point) = points.get(index) else {
            return [0.0, 0.0];
        };
        let tvec_a = match self.prev_index(index) {
            Some(prev) => normalize(sub(point.bezt.co(), points[prev].bezt.co())),
            None => [0.0, 0.0],
        };
        let tvec_b = match self.next_index(index) {
            Some(next) => normalize(sub(points[next].bezt.co(), point.bezt.co())),
            None => [0.0, 0.0],
        };
        normalize(add(tvec_a, tvec_b))
    }
}

// Small 2D vector helpers (BLI math equivalents).
pub fn add(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn sub(a: Vec2, b: Vec2) -> Vec2 {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn dot(a: Vec2, b: Vec2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
pub fn len_squared(a: Vec2) -> f32 {
    dot(a, a)
}
pub fn len(a: Vec2) -> f32 {
    len_squared(a).sqrt()
}
pub fn normalize(a: Vec2) -> Vec2 {
    let l = len(a);
    if l > 0.0 {
        [a[0] / l, a[1] / l]
    } else {
        [0.0, 0.0]
    }
}
pub fn orthogonal(vec: Vec2) -> Vec2 {
    normalize([-vec[1], vec[0]])
}
pub fn angle_between(a: Vec2, b: Vec2) -> f32 {
    let denom = len(a) * len(b);
    if denom == 0.0 {
        return 0.0;
    }
    (dot(a, b) / denom).clamp(-1.0, 1.0).acos()
}
pub fn cubic_bezier(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, u: f32) -> Vec2 {
    let v = 1.0 - u;
    let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
    [
        a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
        a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
    ]
}
/// Move `point` so its distance from `center` becomes `dist`
/// (`dist_ensure_v2_v2fl`); a coincident point is left alone.
pub fn dist_ensure(point: Vec2, center: Vec2, dist: f32) -> Vec2 {
    let dir = sub(point, center);
    let l = len(dir);
    if l == 0.0 {
        return point;
    }
    [center[0] + dir[0] / l * dist, center[1] + dir[1] / l * dist]
}

// ---------------------------------------------------------------------
// Point handles
// ---------------------------------------------------------------------

/// `BKE_mask_point_handle`.
pub fn point_handle(point: &MaskSplinePoint, which: WhichHandle) -> Vec2 {
    let bezt = &point.bezt;
    match which {
        WhichHandle::Stick => {
            let vec = sub([bezt.vec[0][0], bezt.vec[0][1]], bezt.co());
            [bezt.vec[1][0] + vec[1], bezt.vec[1][1] - vec[0]]
        }
        WhichHandle::Left => [bezt.vec[0][0], bezt.vec[0][1]],
        WhichHandle::Right => [bezt.vec[2][0], bezt.vec[2][1]],
        _ => [0.0, 0.0],
    }
}

/// `BKE_mask_point_set_handle`.
pub fn point_set_handle(
    point: &mut MaskSplinePoint,
    which: WhichHandle,
    loc: Vec2,
    keep_direction: bool,
    orig_point: Option<&MaskSplinePoint>,
) {
    let bezt = &mut point.bezt;
    match which {
        WhichHandle::Stick => {
            let center = bezt.co();
            if keep_direction {
                let orig = orig_point.expect("keep_direction needs the original point");
                let orig_bezt = &orig.bezt;
                let orig_handle = point_handle(orig, WhichHandle::Stick);
                let handle_dir = sub(orig_handle, orig_bezt.co());
                let loc_dir = sub(loc, center);
                let fac = if len(handle_dir) > 0.0 {
                    dot(loc_dir, handle_dir) / len_squared(handle_dir)
                } else {
                    0.0
                };
                let orig_left_dir = sub(
                    [orig_bezt.vec[0][0], orig_bezt.vec[0][1]],
                    orig_bezt.co(),
                );
                let new_left = [
                    center[0] + orig_left_dir[0] * fac,
                    center[1] + orig_left_dir[1] * fac,
                ];
                bezt.vec[0][0] = new_left[0];
                bezt.vec[0][1] = new_left[1];
                bezt.vec[2][0] = 2.0 * center[0] - new_left[0];
                bezt.vec[2][1] = 2.0 * center[1] - new_left[1];
            } else {
                let vec = sub(loc, center);
                bezt.vec[0][0] = center[0] - vec[1];
                bezt.vec[0][1] = center[1] + vec[0];
                bezt.vec[2][0] = center[0] + vec[1];
                bezt.vec[2][1] = center[1] - vec[0];
            }
        }
        WhichHandle::Left => {
            bezt.vec[0][0] = loc[0];
            bezt.vec[0][1] = loc[1];
        }
        WhichHandle::Right => {
            bezt.vec[2][0] = loc[0];
            bezt.vec[2][1] = loc[1];
        }
        _ => {}
    }
}

/// `BKE_mask_point_handle_mode_get`.
pub fn point_handle_mode(point: &MaskSplinePoint) -> HandleMode {
    if point.bezt.h1 == handle_type::HD_ALIGN && point.bezt.h2 == handle_type::HD_ALIGN {
        HandleMode::Stick
    } else {
        HandleMode::IndividualHandles
    }
}

/// `BKE_mask_point_select_set`.
pub fn point_select_set(point: &mut MaskSplinePoint, do_select: bool) {
    let value = if do_select { BEZT_FLAG_SELECT } else { 0 };
    point.bezt.f1 = value;
    point.bezt.f2 = value;
    point.bezt.f3 = value;
    for uw in &mut point.uw {
        uw.flag = if do_select { SELECT } else { 0 };
    }
}

/// `BKE_mask_point_select_set_handle`.
pub fn point_select_set_handle(
    point: &mut MaskSplinePoint,
    which: WhichHandle,
    do_select: bool,
) {
    let value = if do_select { BEZT_FLAG_SELECT } else { 0 };
    match which {
        WhichHandle::Stick | WhichHandle::Both => {
            point.bezt.f1 = value;
            point.bezt.f3 = value;
        }
        WhichHandle::Left => point.bezt.f1 = value,
        WhichHandle::Right => point.bezt.f3 = value,
        WhichHandle::None => {}
    }
}

/// Sort the last UW entry into place (`BKE_mask_point_sort_uw`),
/// returning its new index.
pub fn point_sort_uw(point: &mut MaskSplinePoint) -> usize {
    let mut index = point.uw.len().saturating_sub(1);
    while index > 0 && point.uw[index].u < point.uw[index - 1].u {
        point.uw.swap(index, index - 1);
        index -= 1;
    }
    while index + 1 < point.uw.len() && point.uw[index].u > point.uw[index + 1].u {
        point.uw.swap(index, index + 1);
        index += 1;
    }
    index
}

/// `BKE_mask_point_add_uw`.
pub fn point_add_uw(point: &mut MaskSplinePoint, u: f32, w: f32) -> usize {
    point.uw.push(MaskSplinePointUw { u, w, flag: 0 });
    point_sort_uw(point)
}

/// Reverse a point's direction (`BKE_mask_point_direction_switch`).
pub fn point_direction_switch(point: &mut MaskSplinePoint) {
    let bezt = &mut point.bezt;
    bezt.vec.swap(0, 2);
    std::mem::swap(&mut bezt.f1, &mut bezt.f3);
    std::mem::swap(&mut bezt.h1, &mut bezt.h2);
    point.uw.reverse();
    for uw in &mut point.uw {
        uw.u = 1.0 - uw.u;
    }
}

/// Reverse a whole spline (`BKE_mask_spline_direction_switch`),
/// including the shape-element reversal for its range in each shape.
pub fn spline_direction_switch(
    spline: &mut MaskSpline,
    shapes: &mut [MaskLayerShape],
    shape_offset: usize,
) {
    spline.points.reverse();
    let tot = spline.points.len();
    let mut prev = tot.saturating_sub(1);
    for i in 0..tot {
        point_direction_switch(&mut spline.points[i]);
        if i != prev {
            // Swap the UW arrays with the previous point in the loop,
            // matching upstream's segment ownership change.
            let (a, b) = if prev < i {
                let (left, right) = spline.points.split_at_mut(i);
                (&mut left[prev].uw, &mut right[0].uw)
            } else {
                let (left, right) = spline.points.split_at_mut(prev);
                (&mut right[0].uw, &mut left[i].uw)
            };
            std::mem::swap(a, b);
        }
        prev = i;
    }
    for shape in shapes.iter_mut() {
        if shape.data.len() >= shape_offset + tot {
            shape.data[shape_offset..shape_offset + tot].reverse();
        }
    }
}

// ---------------------------------------------------------------------
// Handle calculation (non-fcurve calchandleNurb_intern)
// ---------------------------------------------------------------------

/// Calculate handles for one point from its neighbours. `prev`/`next`
/// are neighbour centres, or `None` at open ends (reflected).
pub fn calc_handle_point(bezt: &mut BezTriple, prev: Option<Vec2>, next: Option<Vec2>) {
    use handle_type::*;
    if bezt.h1 == HD_FREE && bezt.h2 == HD_FREE {
        return;
    }
    let center = bezt.co();
    let prev_co = prev.unwrap_or([2.0 * center[0] - next.unwrap_or(center)[0],
                                   2.0 * center[1] - next.unwrap_or(center)[1]]);
    let next_co = next.unwrap_or([2.0 * center[0] - prev_co[0], 2.0 * center[1] - prev_co[1]]);
    let dvec_a = sub(center, prev_co);
    let dvec_b = sub(next_co, center);

    if bezt.h1 == HD_AUTO || bezt.h2 == HD_AUTO {
        let tvec = add(normalize(dvec_b), normalize(dvec_a));
        let len_tvec = len(tvec);
        let mut length = len_tvec * 2.5614;
        if length != 0.0 {
            let mut len_a = len(dvec_a);
            let mut len_b = len(dvec_b);
            if len_a > 5.0 * len_b {
                len_a = 5.0 * len_b;
            } else if len_b > 5.0 * len_a {
                len_b = 5.0 * len_a;
            }
            length /= len_tvec;
            if bezt.h1 == HD_AUTO {
                bezt.vec[0][0] = center[0] - tvec[0] * (len_a / length);
                bezt.vec[0][1] = center[1] - tvec[1] * (len_a / length);
            }
            if bezt.h2 == HD_AUTO {
                bezt.vec[2][0] = center[0] + tvec[0] * (len_b / length);
                bezt.vec[2][1] = center[1] + tvec[1] * (len_b / length);
            }
        }
    }
    if bezt.h1 == HD_VECT {
        bezt.vec[0][0] = center[0] - dvec_a[0] / 3.0;
        bezt.vec[0][1] = center[1] - dvec_a[1] / 3.0;
    }
    if bezt.h2 == HD_VECT {
        bezt.vec[2][0] = center[0] + dvec_b[0] / 3.0;
        bezt.vec[2][1] = center[1] + dvec_b[1] / 3.0;
    }
    // Aligned handles: keep them opposite, preserving the length ratio.
    if bezt.h1 == HD_FREE || bezt.h2 == HD_FREE {
        return;
    }
    if bezt.h1 != HD_ALIGN
        && bezt.h2 != HD_ALIGN
        && bezt.h1 != HD_ALIGN_DOUBLESIDE
        && bezt.h2 != HD_ALIGN_DOUBLESIDE
    {
        return;
    }
    let left = [bezt.vec[0][0], bezt.vec[0][1]];
    let right = [bezt.vec[2][0], bezt.vec[2][1]];
    let len_left = len(sub(left, center));
    let len_right = len(sub(right, center));
    if len_left == 0.0 || len_right == 0.0 {
        return;
    }
    if bezt.f1 & BEZT_FLAG_SELECT != 0 {
        // Left is the reference; right mirrors it.
        let dir = normalize(sub(left, center));
        bezt.vec[2][0] = center[0] - dir[0] * len_right;
        bezt.vec[2][1] = center[1] - dir[1] * len_right;
    } else {
        let dir = normalize(sub(right, center));
        bezt.vec[0][0] = center[0] - dir[0] * len_left;
        bezt.vec[0][1] = center[1] - dir[1] * len_left;
    }
}

/// `BKE_mask_calc_handle_adjacent_interp`: handle length and weight
/// interpolated between the neighbouring points.
pub fn calc_handle_adjacent_interp(spline: &mut MaskSpline, index: usize, u: f32) {
    let prev = spline.prev_index(index);
    let next = spline.next_index(index);
    let (mut length_average, mut weight_average, mut length_tot) = (0.0f32, 0.0f32, 0);
    match (prev, next) {
        (Some(prev), Some(next)) => {
            let prev_point = &spline.points[prev];
            let next_point = &spline.points[next];
            length_average = len(sub(
                [prev_point.bezt.vec[0][0], prev_point.bezt.vec[0][1]],
                prev_point.bezt.co(),
            )) * (1.0 - u)
                + len(sub(
                    [next_point.bezt.vec[2][0], next_point.bezt.vec[2][1]],
                    next_point.bezt.co(),
                )) * u;
            weight_average =
                prev_point.bezt.weight * (1.0 - u) + next_point.bezt.weight * u;
            length_tot = 1;
        }
        _ => {
            if let Some(prev) = prev {
                let prev_point = &spline.points[prev];
                length_average += len(sub(
                    [prev_point.bezt.vec[0][0], prev_point.bezt.vec[0][1]],
                    prev_point.bezt.co(),
                ));
                weight_average += prev_point.bezt.weight;
                length_tot += 1;
            }
            if let Some(next) = next {
                let next_point = &spline.points[next];
                length_average += len(sub(
                    [next_point.bezt.vec[2][0], next_point.bezt.vec[2][1]],
                    next_point.bezt.co(),
                ));
                weight_average += next_point.bezt.weight;
                length_tot += 1;
            }
        }
    }
    if length_tot == 0 {
        return;
    }
    length_average /= length_tot as f32;
    weight_average /= length_tot as f32;
    let point = &mut spline.points[index];
    let center = point.bezt.co();
    point.bezt.weight = weight_average;
    let left = dist_ensure([point.bezt.vec[0][0], point.bezt.vec[0][1]], center, length_average);
    let right = dist_ensure([point.bezt.vec[2][0], point.bezt.vec[2][1]], center, length_average);
    point.bezt.vec[0][0] = left[0];
    point.bezt.vec[0][1] = left[1];
    point.bezt.vec[2][0] = right[0];
    point.bezt.vec[2][1] = right[1];
}

/// `BKE_mask_calc_handle_point_auto`: force auto handles, optionally
/// restoring the original average handle length afterwards.
pub fn calc_handle_point_auto(
    spline: &mut MaskSpline,
    index: usize,
    restore_length: bool,
) {
    if index >= spline.points.len() || spline.points.len() == 1 {
        return;
    }
    let (h1, h2, avg_len) = {
        let bezt = &spline.points[index].bezt;
        let center = bezt.co();
        let l = len(sub([bezt.vec[0][0], bezt.vec[0][1]], center));
        let r = len(sub([bezt.vec[2][0], bezt.vec[2][1]], center));
        (bezt.h1, bezt.h2, (l + r) / 2.0)
    };
    spline.points[index].bezt.h1 = handle_type::HD_AUTO;
    spline.points[index].bezt.h2 = handle_type::HD_AUTO;
    let prev = spline.prev_index(index).map(|i| spline.points[i].bezt.co());
    let next = spline.next_index(index).map(|i| spline.points[i].bezt.co());
    calc_handle_point(&mut spline.points[index].bezt, prev, next);
    spline.points[index].bezt.h1 = h1;
    spline.points[index].bezt.h2 = h2;
    if restore_length {
        let bezt = &mut spline.points[index].bezt;
        let center = bezt.co();
        let left = dist_ensure([bezt.vec[0][0], bezt.vec[0][1]], center, avg_len);
        let right = dist_ensure([bezt.vec[2][0], bezt.vec[2][1]], center, avg_len);
        bezt.vec[0][0] = left[0];
        bezt.vec[0][1] = left[1];
        bezt.vec[2][0] = right[0];
        bezt.vec[2][1] = right[1];
    }
}

/// `BKE_mask_layer_calc_handles`.
pub fn layer_calc_handles(layer: &mut MaskLayer) {
    for spline in &mut layer.splines {
        spline_calc_handles(spline);
    }
}

pub fn spline_calc_handles(spline: &mut MaskSpline) {
    let tot = spline.points.len();
    if tot <= 1 {
        return;
    }
    for i in 0..tot {
        let prev = spline.prev_index(i).map(|j| spline.points[j].bezt.co());
        let next = spline.next_index(i).map(|j| spline.points[j].bezt.co());
        calc_handle_point(&mut spline.points[i].bezt, prev, next);
    }
}

// ---------------------------------------------------------------------
// Layers and shapes
// ---------------------------------------------------------------------

/// One shape-key element (`MaskLayerShapeElem`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaskLayerShapeElem {
    pub point: [Vec2; 3],
    pub weight: f32,
    pub radius: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskLayerShape {
    pub data: Vec<MaskLayerShapeElem>,
    pub frame: i32,
    pub flag: i8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskLayer {
    pub name: String,
    pub splines: Vec<MaskSpline>,
    pub shapes: Vec<MaskLayerShape>,
    pub act_spline: Option<usize>,
    pub act_point: Option<(usize, usize)>,
    pub alpha: f32,
    pub blend: i8,
    pub blend_flag: i8,
    pub falloff: f32,
    pub fill_solver: i8,
    pub flag: i8,
    pub visibility_flag: i8,
}

impl MaskLayer {
    /// `BKE_mask_layer_new` with an already-uniquified name.
    pub fn new(name: &str) -> Self {
        MaskLayer {
            name: name.to_string(),
            splines: Vec::new(),
            shapes: Vec::new(),
            act_spline: None,
            act_point: None,
            alpha: 1.0,
            blend: blend_mode::MASK_BLEND_MERGE_ADD,
            blend_flag: 0,
            falloff: 0.0,
            fill_solver: MASK_FILL_SOLVER_CDT,
            flag: layer_flag::MASK_LAYERFLAG_FILL_DISCRETE
                | layer_flag::MASK_LAYERFLAG_FILL_OVERLAP,
            visibility_flag: 0,
        }
    }

    pub fn totvert(&self) -> usize {
        self.splines.iter().map(|s| s.points.len()).sum()
    }

    pub fn is_animated(&self) -> bool {
        self.shapes.len() >= 2
    }

    /// Copy (`BKE_mask_layer_copy`): active spline/point remapped by index.
    pub fn copy(&self) -> Self {
        self.clone()
    }
}

/// `BKE_mask_layer_shape_from_mask` / `to_mask`: element <-> point data.
/// Returns false on vertex-count mismatch.
pub fn layer_shape_from_mask(layer: &MaskLayer, shape: &mut MaskLayerShape) -> bool {
    if shape.data.len() != layer.totvert() {
        return false;
    }
    let mut i = 0;
    for spline in &layer.splines {
        for point in &spline.points {
            let elem = &mut shape.data[i];
            for j in 0..3 {
                elem.point[j] = [point.bezt.vec[j][0], point.bezt.vec[j][1]];
            }
            elem.weight = point.bezt.weight;
            elem.radius = point.bezt.radius;
            i += 1;
        }
    }
    true
}

pub fn layer_shape_to_mask(layer: &mut MaskLayer, shape: &MaskLayerShape) -> bool {
    if shape.data.len() != layer.totvert() {
        return false;
    }
    let mut i = 0;
    for spline in &mut layer.splines {
        for point in &mut spline.points {
            let elem = &shape.data[i];
            for j in 0..3 {
                point.bezt.vec[j][0] = elem.point[j][0];
                point.bezt.vec[j][1] = elem.point[j][1];
            }
            point.bezt.weight = elem.weight;
            point.bezt.radius = elem.radius;
            i += 1;
        }
    }
    true
}

/// `BKE_mask_layer_shape_interp`.
pub fn layer_shape_interp(
    layer: &mut MaskLayer,
    shape_a: &MaskLayerShape,
    shape_b: &MaskLayerShape,
    fac: f32,
) -> bool {
    if shape_a.data.len() != layer.totvert() || shape_b.data.len() != layer.totvert() {
        return false;
    }
    let mut i = 0;
    for spline in &mut layer.splines {
        for point in &mut spline.points {
            let (a, b) = (&shape_a.data[i], &shape_b.data[i]);
            for j in 0..3 {
                for k in 0..2 {
                    point.bezt.vec[j][k] = a.point[j][k] * (1.0 - fac) + b.point[j][k] * fac;
                }
            }
            point.bezt.weight = a.weight * (1.0 - fac) + b.weight * fac;
            point.bezt.radius = a.radius * (1.0 - fac) + b.radius * fac;
            i += 1;
        }
    }
    true
}

/// `BKE_mask_layer_shape_find_frame`.
pub fn layer_shape_find_frame(layer: &MaskLayer, frame: i32) -> Option<usize> {
    for (i, shape) in layer.shapes.iter().enumerate() {
        if shape.frame == frame {
            return Some(i);
        }
        if shape.frame > frame {
            break;
        }
    }
    None
}

/// `BKE_mask_layer_shape_find_frame_range`: (count, index_a, index_b).
pub fn layer_shape_find_frame_range(
    layer: &MaskLayer,
    frame: i32,
) -> (usize, Option<usize>, Option<usize>) {
    if layer.shapes.is_empty() {
        return (0, None, None);
    }
    if let Some(exact) = layer_shape_find_frame(layer, frame) {
        return (1, Some(exact), None);
    }
    if frame < layer.shapes[0].frame {
        return (1, Some(0), None);
    }
    let last = layer.shapes.len() - 1;
    if frame > layer.shapes[last].frame {
        return (1, Some(last), None);
    }
    for i in 0..last {
        if frame > layer.shapes[i].frame && frame < layer.shapes[i + 1].frame {
            return (2, Some(i), Some(i + 1));
        }
    }
    (0, None, None)
}

pub fn layer_shapes_sort(layer: &mut MaskLayer) {
    layer.shapes.sort_by_key(|s| s.frame);
}

/// `BKE_mask_layer_shape_verify_frame`: existing shape or a new sorted
/// one initialised from the current mask.
pub fn layer_shape_verify_frame(layer: &mut MaskLayer, frame: i32) -> usize {
    if let Some(index) = layer_shape_find_frame(layer, frame) {
        return index;
    }
    let mut shape = MaskLayerShape {
        data: vec![MaskLayerShapeElem::default(); layer.totvert()],
        frame,
        flag: 0,
    };
    layer_shape_from_mask(layer, &mut shape);
    layer.shapes.push(shape);
    layer_shapes_sort(layer);
    layer_shape_find_frame(layer, frame).expect("just inserted")
}

pub fn layer_shape_duplicate(layer: &mut MaskLayer, index: usize, frame: i32) -> Option<usize> {
    let mut shape = layer.shapes.get(index)?.clone();
    shape.frame = frame;
    layer.shapes.push(shape);
    layer_shapes_sort(layer);
    layer_shape_find_frame(layer, frame)
}

pub fn layer_shape_unlink(layer: &mut MaskLayer, index: usize) -> bool {
    if index >= layer.shapes.len() {
        return false;
    }
    layer.shapes.remove(index);
    true
}

/// `BKE_mask_layer_shape_spline_from_index`: (spline, offset in shapes).
pub fn layer_shape_spline_from_index(
    layer: &MaskLayer,
    shape_index: usize,
) -> Option<(usize, usize)> {
    let mut offset = 0;
    for (i, spline) in layer.splines.iter().enumerate() {
        if shape_index < offset + spline.points.len() {
            return Some((i, shape_index - offset));
        }
        offset += spline.points.len();
    }
    None
}

/// `BKE_mask_layer_shape_spline_to_index`.
pub fn layer_shape_spline_to_index(layer: &MaskLayer, spline_index: usize) -> usize {
    layer.splines[..spline_index.min(layer.splines.len())]
        .iter()
        .map(|s| s.points.len())
        .sum()
}

/// UV weights of `point` relative to segment `a`-`b`
/// (`interp_weights_uv_v2_calc`): u along, v signed distance / length.
fn interp_weights_uv_calc(point: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let ab = sub(b, a);
    let len_sq = len_squared(ab);
    if len_sq == 0.0 {
        return [0.0, 0.0];
    }
    let ap = sub(point, a);
    let u = dot(ap, ab) / len_sq;
    let closest = [a[0] + ab[0] * u, a[1] + ab[1] * u];
    let offset = sub(point, closest);
    let side = if ab[0] * offset[1] - ab[1] * offset[0] >= 0.0 { 1.0 } else { -1.0 };
    [u, side * len(offset) / len(ab)]
}

fn interp_weights_uv_apply(uv: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let ab = sub(b, a);
    let base = [a[0] + ab[0] * uv[0], a[1] + ab[1] * uv[0]];
    let perp = [-ab[1], ab[0]];
    [base[0] + perp[0] * uv[1], base[1] + perp[1] * uv[1]]
}

/// `BKE_mask_layer_shape_changed_add`: a point was inserted at absolute
/// `index`; grow every shape that still has the old vertex count.
pub fn layer_shape_changed_add(
    layer: &mut MaskLayer,
    index: usize,
    do_init: bool,
    do_init_interpolate: bool,
) {
    let Some((spline_index, point_index)) = layer_shape_spline_from_index(layer, index)
    else {
        return;
    };
    let tot_old = layer.totvert() - 1;
    let spline = &layer.splines[spline_index];
    let tot_point = spline.points.len();
    if tot_point == 0 {
        return;
    }
    let pi_prev = (point_index + tot_point - 1) % tot_point;
    let pi_next = (point_index + 1) % tot_point;
    let index_offset = index - point_index;
    let (pi_prev_abs, pi_next_abs) = (pi_prev + index_offset, pi_next + index_offset);
    let mut uv = [[0.0; 2]; 3];
    if do_init_interpolate {
        for i in 0..3 {
            let curr = spline.points[point_index].bezt.vec[i];
            let prev = spline.points[pi_prev].bezt.vec[i];
            let next = spline.points[pi_next].bezt.vec[i];
            uv[i] = interp_weights_uv_calc(
                [curr[0], curr[1]],
                [prev[0], prev[1]],
                [next[0], next[1]],
            );
        }
    }
    let init_elem = {
        let bezt = &spline.points[point_index].bezt;
        MaskLayerShapeElem {
            point: [
                [bezt.vec[0][0], bezt.vec[0][1]],
                [bezt.vec[1][0], bezt.vec[1][1]],
                [bezt.vec[2][0], bezt.vec[2][1]],
            ],
            weight: bezt.weight,
            radius: bezt.radius,
        }
    };
    for shape in &mut layer.shapes {
        if shape.data.len() != tot_old {
            continue;
        }
        shape.data.insert(index.min(shape.data.len()), MaskLayerShapeElem::default());
        if do_init {
            shape.data[index] = init_elem;
            if do_init_interpolate && tot_point > 2 {
                for i in 0..3 {
                    let prev = shape.data[pi_prev_abs].point[i];
                    let next = shape.data[pi_next_abs].point[i];
                    shape.data[index].point[i] = interp_weights_uv_apply(uv[i], prev, next);
                }
            }
        }
    }
}

/// `BKE_mask_layer_shape_changed_remove`: `count` points were removed at
/// absolute `index`; shrink shapes holding the old count.
pub fn layer_shape_changed_remove(layer: &mut MaskLayer, index: usize, count: usize) {
    let tot_old = layer.totvert() + count;
    for shape in &mut layer.shapes {
        if shape.data.len() != tot_old {
            continue;
        }
        let end = (index + count).min(shape.data.len());
        if index < end {
            shape.data.drain(index..end);
        }
    }
}

// ---------------------------------------------------------------------
// Mask data-block
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Mask {
    pub name: String,
    pub layers: Vec<MaskLayer>,
    pub masklay_act: usize,
    pub masklay_tot: usize,
    pub sfra: i32,
    pub efra: i32,
    pub flag: i16,
    pub fake_user: bool,
}

impl Mask {
    /// `BKE_mask_new`: frame range 1..100, fake user set.
    pub fn new(name: &str) -> Self {
        Mask {
            name: name.to_string(),
            layers: Vec::new(),
            masklay_act: 0,
            masklay_tot: 0,
            sfra: 1,
            efra: 100,
            flag: 0,
            fake_user: true,
        }
    }

    pub fn get_duration(&self) -> i32 {
        (self.efra - self.sfra).max(1)
    }

    fn unique_layer_name(&self, name: &str) -> String {
        if !self.layers.iter().any(|l| l.name == name) {
            return name.to_string();
        }
        for n in 1.. {
            let candidate = format!("{name}.{n:03}");
            if !self.layers.iter().any(|l| l.name == candidate) {
                return candidate;
            }
        }
        unreachable!()
    }

    /// `BKE_mask_layer_add` (default name "MaskLayer", uniquified).
    pub fn layer_add(&mut self, name: Option<&str>) -> usize {
        let unique = self.unique_layer_name(name.unwrap_or("MaskLayer"));
        self.layers.push(MaskLayer::new(&unique));
        self.masklay_tot += 1;
        self.layers.len() - 1
    }

    /// `BKE_mask_layer_active`.
    pub fn layer_active(&self) -> Option<&MaskLayer> {
        self.layers.get(self.masklay_act)
    }

    pub fn layer_by_name(&self, name: &str) -> Option<usize> {
        self.layers.iter().position(|l| l.name == name)
    }

    pub fn layer_active_set(&mut self, index: usize) {
        if index < self.layers.len() {
            self.masklay_act = index;
        }
    }

    /// `BKE_mask_layer_remove`.
    pub fn layer_remove(&mut self, index: usize) -> bool {
        if index >= self.layers.len() {
            return false;
        }
        self.layers.remove(index);
        self.masklay_tot = self.masklay_tot.saturating_sub(1);
        if self.masklay_act >= self.layers.len() && !self.layers.is_empty() {
            self.masklay_act = self.layers.len() - 1;
        }
        true
    }

    /// Rename a layer uniquified; returns the (old, new) pair so the
    /// caller can fix RNA/dynamic-override paths.
    pub fn layer_rename(&mut self, index: usize, name: &str) -> Option<(String, String)> {
        let old = self.layers.get(index)?.name.clone();
        if old == name {
            return Some((old.clone(), old));
        }
        let unique = self.unique_layer_name(name);
        self.layers[index].name = unique.clone();
        Some((old, unique))
    }

    /// `BKE_mask_layer_copy_list` equivalent for the whole mask copy.
    pub fn copy_data(&self) -> Self {
        let mut copy = self.clone();
        copy.fake_user = true;
        copy
    }

    pub fn free_data(&mut self) {
        self.layers.clear();
        self.masklay_tot = 0;
        self.masklay_act = 0;
    }

    /// `mask_foreach_id`: parent IDs of splines and points.
    pub fn foreach_id<F: FnMut(u64)>(&self, mut f: F) {
        for layer in &self.layers {
            for spline in &layer.splines {
                if let Some(id) = spline.parent.id {
                    f(id);
                }
                for point in &spline.points {
                    if let Some(id) = point.parent.id {
                        f(id);
                    }
                }
            }
        }
    }

    /// Add a spline to a layer (`BKE_mask_spline_add`).
    pub fn spline_add(&mut self, layer_index: usize) -> Option<usize> {
        let layer = self.layers.get_mut(layer_index)?;
        layer.splines.push(MaskSpline::new());
        Some(layer.splines.len() - 1)
    }

    /// `BKE_mask_spline_remove` (by index).
    pub fn spline_remove(&mut self, layer_index: usize, spline_index: usize) -> bool {
        let Some(layer) = self.layers.get_mut(layer_index) else {
            return false;
        };
        if spline_index >= layer.splines.len() {
            return false;
        }
        layer.splines.remove(spline_index);
        true
    }

    /// `BKE_mask_spline_move_to_layer`.
    pub fn spline_move_to_layer(
        &mut self,
        from_layer: usize,
        spline_index: usize,
        to_layer: usize,
    ) -> bool {
        if from_layer == to_layer
            || from_layer >= self.layers.len()
            || to_layer >= self.layers.len()
            || spline_index >= self.layers[from_layer].splines.len()
        {
            return false;
        }
        let spline = self.layers[from_layer].splines.remove(spline_index);
        self.layers[to_layer].splines.push(spline);
        true
    }
}

// ---------------------------------------------------------------------
// Coordinate conversion
// ---------------------------------------------------------------------

/// Aspect-correct mask coordinates to/from frame coordinates around the
/// frame centre (`BKE_mask_coord_to_frame` / `from_frame`).
pub fn coord_to_frame(co: Vec2, frame_size: Vec2) -> Vec2 {
    let aspect = if frame_size[1] != 0.0 { frame_size[0] / frame_size[1] } else { 1.0 };
    if aspect >= 1.0 {
        [co[0], (co[1] - 0.5) * aspect + 0.5]
    } else {
        [(co[0] - 0.5) / aspect + 0.5, co[1]]
    }
}

pub fn coord_from_frame(co: Vec2, frame_size: Vec2) -> Vec2 {
    let aspect = if frame_size[1] != 0.0 { frame_size[0] / frame_size[1] } else { 1.0 };
    if aspect >= 1.0 {
        [co[0], (co[1] - 0.5) / aspect + 0.5]
    } else {
        [(co[0] - 0.5) * aspect + 0.5, co[1]]
    }
}

/// Movie-clip variant: frame height scaled by pixel aspect.
pub fn coord_to_movieclip(co: Vec2, frame_size: Vec2, aspx: f32, aspy: f32) -> Vec2 {
    let scaled = [frame_size[0], frame_size[1] * aspy / aspx];
    coord_to_frame(co, scaled)
}

pub fn coord_from_movieclip(co: Vec2, frame_size: Vec2, aspx: f32, aspy: f32) -> Vec2 {
    let scaled = [frame_size[0], frame_size[1] * aspy / aspx];
    coord_from_frame(co, scaled)
}

/// Image variant, same aspect handling as movie clip.
pub fn coord_to_image(co: Vec2, frame_size: Vec2, aspx: f32, aspy: f32) -> Vec2 {
    coord_to_movieclip(co, frame_size, aspx, aspy)
}

pub fn coord_from_image(co: Vec2, frame_size: Vec2, aspx: f32, aspy: f32) -> Vec2 {
    coord_from_movieclip(co, frame_size, aspx, aspy)
}

// ---------------------------------------------------------------------
// Parenting matrices
// ---------------------------------------------------------------------

/// 3x3 matrix in Blender column-major order (`m[col][row]`).
pub type Mat3 = [[f32; 3]; 3];

pub fn mat3_identity() -> Mat3 {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}

pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for col in 0..3 {
        for row in 0..3 {
            out[col][row] = (0..3).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn mat3_transform_point(m: &Mat3, co: Vec2) -> Vec2 {
    [
        m[0][0] * co[0] + m[1][0] * co[1] + m[2][0],
        m[0][1] * co[0] + m[1][1] * co[1] + m[2][1],
    ]
}

/// Tracking data supplied by the caller for a parented point.
#[derive(Clone, Debug, PartialEq)]
pub enum ParentTracking {
    /// Marker position in clip coordinates.
    PointTrack { marker: Vec2 },
    /// Current plane corners in clip coordinates.
    PlaneTrack { corners: [Vec2; 4] },
}

/// `BKE_mask_point_parent_matrix_get`. `frame_size`/`aspect` describe
/// the clip; without tracking data the identity is returned.
pub fn point_parent_matrix_get(
    parent: &MaskParent,
    tracking: Option<&ParentTracking>,
    frame_size: Vec2,
    aspx: f32,
    aspy: f32,
) -> Mat3 {
    let Some(tracking) = tracking else {
        return mat3_identity();
    };
    match (parent.parent_type, tracking) {
        (MASK_PARENT_POINT_TRACK, ParentTracking::PointTrack { marker }) => {
            let marker_mask = coord_from_movieclip(*marker, frame_size, aspx, aspy);
            let mut m = mat3_identity();
            m[2][0] = marker_mask[0] - parent.parent_orig[0];
            m[2][1] = marker_mask[1] - parent.parent_orig[1];
            m
        }
        (MASK_PARENT_PLANE_TRACK, ParentTracking::PlaneTrack { corners }) => {
            // Homography in clip space, conjugated by mask<->clip
            // conversion matrices (aspect correction around centre).
            let to_clip = aspect_matrix(frame_size, aspx, aspy, true);
            let from_clip = aspect_matrix(frame_size, aspx, aspy, false);
            let orig_clip: [Vec2; 4] = parent
                .parent_corners_orig
                .map(|c| coord_to_movieclip(c, frame_size, aspx, aspy));
            match homography(&orig_clip, corners) {
                Some(h) => mat3_mul(&from_clip, &mat3_mul(&h, &to_clip)),
                None => mat3_identity(),
            }
        }
        _ => mat3_identity(),
    }
}

fn aspect_matrix(frame_size: Vec2, aspx: f32, aspy: f32, to_clip: bool) -> Mat3 {
    let scaled_h = frame_size[1] * aspy / aspx;
    let aspect = if scaled_h != 0.0 { frame_size[0] / scaled_h } else { 1.0 };
    let mut m = mat3_identity();
    if aspect >= 1.0 {
        let scale = if to_clip { aspect } else { 1.0 / aspect };
        m[1][1] = scale;
        m[2][1] = 0.5 - 0.5 * scale;
    } else {
        let scale = if to_clip { 1.0 / aspect } else { aspect };
        m[0][0] = scale;
        m[2][0] = 0.5 - 0.5 * scale;
    }
    m
}

/// Homography mapping `src` quad onto `dst` quad (DLT, h33 = 1).
pub fn homography(src: &[Vec2; 4], dst: &[Vec2; 4]) -> Option<Mat3> {
    // Solve A h = b for h = [h11 h12 h13 h21 h22 h23 h31 h32].
    let mut a = [[0.0f64; 8]; 8];
    let mut b = [0.0f64; 8];
    for i in 0..4 {
        let (x, y) = (src[i][0] as f64, src[i][1] as f64);
        let (u, v) = (dst[i][0] as f64, dst[i][1] as f64);
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y];
        b[2 * i] = u;
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y];
        b[2 * i + 1] = v;
    }
    // Gaussian elimination with partial pivoting.
    for col in 0..8 {
        let pivot = (col..8).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap()
        })?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        for row in (col + 1)..8 {
            let factor = a[row][col] / a[col][col];
            for k in col..8 {
                a[row][k] -= factor * a[col][k];
            }
            b[row] -= factor * b[col];
        }
    }
    let mut h = [0.0f64; 8];
    for row in (0..8).rev() {
        let sum: f64 = (row + 1..8).map(|k| a[row][k] * h[k]).sum();
        h[row] = (b[row] - sum) / a[row][row];
    }
    // Column-major Mat3.
    Some([
        [h[0] as f32, h[3] as f32, h[6] as f32],
        [h[1] as f32, h[4] as f32, h[7] as f32],
        [h[2] as f32, h[5] as f32, 1.0],
    ])
}

// ---------------------------------------------------------------------
// Clipboard
// ---------------------------------------------------------------------

/// Spline clipboard (upstream uses a global; here an owned value).
/// Parent IDs are remembered by name for re-resolution on paste.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaskClipboard {
    pub splines: Vec<MaskSpline>,
    pub parent_id_names: Vec<Option<String>>,
}

impl MaskClipboard {
    pub fn is_empty(&self) -> bool {
        self.splines.is_empty()
    }

    pub fn free(&mut self) {
        self.splines.clear();
        self.parent_id_names.clear();
    }

    /// `BKE_mask_clipboard_copy_from_layer`: selected splines only,
    /// nothing when selection is hidden.
    pub fn copy_from_layer(
        &mut self,
        layer: &MaskLayer,
        id_names: &HashMap<u64, String>,
    ) {
        self.free();
        if layer.visibility_flag & visibility_flag::MASK_HIDE_SELECT != 0 {
            return;
        }
        for spline in &layer.splines {
            if spline.flag & spline_flag::MASK_SPLINE_SELECT == 0 {
                continue;
            }
            self.parent_id_names.push(
                spline.parent.id.and_then(|id| id_names.get(&id).cloned()),
            );
            let mut copy = spline.clone();
            copy.points_deform.clear();
            self.splines.push(copy);
        }
    }

    /// `BKE_mask_clipboard_paste_to_layer`: append copies, resolving
    /// parent IDs by name in the target main.
    pub fn paste_to_layer(
        &self,
        layer: &mut MaskLayer,
        ids_by_name: &HashMap<String, u64>,
    ) -> usize {
        let mut pasted = 0;
        for (i, spline) in self.splines.iter().enumerate() {
            let mut copy = spline.clone();
            copy.parent.id = self
                .parent_id_names
                .get(i)
                .cloned()
                .flatten()
                .and_then(|name| ids_by_name.get(&name).copied());
            layer.splines.push(copy);
            pasted += 1;
        }
        pasted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spline_with(points: &[(f32, f32)], cyclic: bool) -> MaskSpline {
        let mut spline = MaskSpline::default();
        spline.weight_interp = MASK_SPLINE_INTERP_EASE;
        if cyclic {
            spline.flag |= spline_flag::MASK_SPLINE_CYCLIC;
        }
        spline.points = points
            .iter()
            .map(|&(x, y)| {
                let mut point = MaskSplinePoint::new([x, y]);
                point.bezt.weight = 0.1;
                point
            })
            .collect();
        spline
    }

    #[test]
    fn mask_and_layer_defaults() {
        let mut mask = Mask::new("Mask");
        assert_eq!((mask.sfra, mask.efra, mask.get_duration()), (1, 100, 99));
        assert!(mask.fake_user);
        let a = mask.layer_add(None);
        let b = mask.layer_add(None);
        assert_eq!(mask.layers[a].name, "MaskLayer");
        assert_eq!(mask.layers[b].name, "MaskLayer.001");
        assert_eq!(mask.layers[a].blend, blend_mode::MASK_BLEND_MERGE_ADD);
        assert_eq!(mask.masklay_tot, 2);
        mask.layer_active_set(b);
        assert!(mask.layer_remove(b));
        assert_eq!(mask.masklay_act, 0);
        assert_eq!(mask.masklay_tot, 1);
    }

    #[test]
    fn segment_co_and_weight() {
        let mut spline = spline_with(&[(0.0, 0.0), (1.0, 0.0)], false);
        spline.points[0].bezt.vec[2] = [0.25, 0.5, 0.0];
        spline.points[1].bezt.vec[0] = [0.75, 0.5, 0.0];
        let mid = spline.segment_co(0, 0.5);
        assert!((mid[0] - 0.5).abs() < 1e-6);
        assert!((mid[1] - 0.375).abs() < 1e-6);
        assert_eq!(spline.segment_co(1, 0.5), [1.0, 0.0]);
        // UW sample doubles the feather weight at u=0.5 (ease midpoint).
        point_add_uw(&mut spline.points[0], 0.5, 2.0);
        assert!((spline.point_weight(0, 0.5) - 0.2).abs() < 1e-6);
        assert!((spline.point_weight_scalar(0, 0.5) - 0.1).abs() < 1e-6);
        let normal = spline.point_normal(0, 0.5);
        assert!(normal[1].abs() > 0.9);
    }

    #[test]
    fn direction_switch_reverses() {
        let mut spline = spline_with(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)], false);
        point_add_uw(&mut spline.points[0], 0.25, 1.5);
        let mut shapes = Vec::new();
        spline_direction_switch(&mut spline, &mut shapes, 0);
        assert_eq!(spline.points[0].bezt.co(), [2.0, 0.0]);
        assert_eq!(spline.points[2].bezt.co(), [0.0, 0.0]);
        // The UW sample moved to the segment now ending at the old start.
        let uw_total: usize = spline.points.iter().map(|p| p.uw.len()).sum();
        assert_eq!(uw_total, 1);
    }

    #[test]
    fn auto_handles_on_line() {
        let mut spline = spline_with(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)], false);
        for point in &mut spline.points {
            point.bezt.h1 = handle_type::HD_AUTO;
            point.bezt.h2 = handle_type::HD_AUTO;
        }
        spline_calc_handles(&mut spline);
        let mid = &spline.points[1].bezt;
        assert!(mid.vec[0][0] < 1.0 && mid.vec[2][0] > 1.0);
        assert!(mid.vec[0][1].abs() < 1e-6 && mid.vec[2][1].abs() < 1e-6);
    }

    #[test]
    fn shapes_roundtrip_and_range() {
        let mut mask = Mask::new("M");
        let layer_index = mask.layer_add(None);
        mask.layers[layer_index].splines.push(spline_with(&[(0.0, 0.0), (1.0, 1.0)], false));
        let layer = &mut mask.layers[layer_index];
        let first = layer_shape_verify_frame(layer, 10);
        layer.splines[0].points[0].bezt.vec[1] = [0.5, 0.5, 0.0];
        let second = layer_shape_verify_frame(layer, 20);
        assert_eq!((first, second), (0, 1));
        assert!(layer.is_animated());
        assert_eq!(layer_shape_find_frame_range(layer, 15), (2, Some(0), Some(1)));
        assert_eq!(layer_shape_find_frame_range(layer, 10), (1, Some(0), None));
        assert_eq!(layer_shape_find_frame_range(layer, 99), (1, Some(1), None));
        let shape = layer.shapes[0].clone();
        assert!(layer_shape_to_mask(layer, &shape));
        assert_eq!(layer.splines[0].points[0].bezt.co(), [0.0, 0.0]);
    }

    #[test]
    fn coord_conversion_roundtrip() {
        let frame = [1920.0, 1080.0];
        let co = [0.25, 0.75];
        let round = coord_from_frame(coord_to_frame(co, frame), frame);
        assert!((round[0] - co[0]).abs() < 1e-6 && (round[1] - co[1]).abs() < 1e-6);
        let portrait = [1080.0, 1920.0];
        let round = coord_from_frame(coord_to_frame(co, portrait), portrait);
        assert!((round[0] - co[0]).abs() < 1e-6 && (round[1] - co[1]).abs() < 1e-6);
    }

    #[test]
    fn parent_matrices() {
        let mut parent = MaskParent::default();
        parent.parent_orig = [0.5, 0.5];
        let m = point_parent_matrix_get(
            &parent,
            Some(&ParentTracking::PointTrack { marker: [0.6, 0.4] }),
            [100.0, 100.0],
            1.0,
            1.0,
        );
        assert!((m[2][0] - 0.1).abs() < 1e-6 && (m[2][1] + 0.1).abs() < 1e-6);
        // Plane track: unit square translated by (0.1, 0.2).
        parent.parent_type = MASK_PARENT_PLANE_TRACK;
        parent.parent_corners_orig = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let corners = [[0.1, 0.2], [1.1, 0.2], [1.1, 1.2], [0.1, 1.2]];
        let m = point_parent_matrix_get(
            &parent,
            Some(&ParentTracking::PlaneTrack { corners }),
            [100.0, 100.0],
            1.0,
            1.0,
        );
        let mapped = mat3_transform_point(&m, [0.5, 0.5]);
        assert!((mapped[0] - 0.6).abs() < 1e-5 && (mapped[1] - 0.7).abs() < 1e-5);
    }

    #[test]
    fn clipboard_copy_paste() {
        let mut layer = MaskLayer::new("L");
        let mut selected = spline_with(&[(0.0, 0.0), (1.0, 0.0)], false);
        selected.flag |= spline_flag::MASK_SPLINE_SELECT;
        selected.parent.id = Some(7);
        layer.splines.push(selected);
        layer.splines.push(spline_with(&[(0.0, 1.0)], false));
        let mut clipboard = MaskClipboard::default();
        let names: HashMap<u64, String> = [(7, "Clip".to_string())].into_iter().collect();
        clipboard.copy_from_layer(&layer, &names);
        assert_eq!(clipboard.splines.len(), 1);
        let mut target = MaskLayer::new("T");
        let ids: HashMap<String, u64> = [("Clip".to_string(), 9)].into_iter().collect();
        assert_eq!(clipboard.paste_to_layer(&mut target, &ids), 1);
        assert_eq!(target.splines[0].parent.id, Some(9));
        layer.visibility_flag |= visibility_flag::MASK_HIDE_SELECT;
        clipboard.copy_from_layer(&layer, &names);
        assert!(clipboard.is_empty());
    }
}
