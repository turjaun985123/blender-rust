//! Rust port of upstream Blender file `source/blender/blenlib/intern/radial_tiling_shared.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Radial tiling node math, shared upstream between geometry nodes, SVM,
//! OSL and GLSL via macro adaptation; here plain Rust f32. Output float4:
//! (distance to angle bisector, r-gon parameter, max unit parameter,
//! angle of the segment's angle bisector). Omissions: the macro-adaptation
//! layers themselves; repeated spline/parameter formulas are factored into
//! helpers, so branch-by-branch equivalence is by construction, not proof.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/radial_tiling_shared.hh";
pub const ORIGINAL_LINES: u32 = 1189;
pub const STATUS: &str = "written-partial";

use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 {
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
impl Float4 {
    fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
}

fn sqr(v: f32) -> f32 { v * v }
fn mix(a: f32, b: f32, t: f32) -> f32 { a * (1.0 - t) + b * t }
/// Counterclockwise angle from +X axis, in [0, TAU].
fn angle_from_x(coord: Float2) -> f32 {
    coord.y.atan2(coord.x) + if coord.y < 0.0 { TAU } else { 0.0 }
}

/// Segment geometry for a given side count and coordinate.
struct Segment {
    /// Angle from a segment divider to its angle bisector.
    divider_a_bisector: f32,
    /// Angle between consecutive segment dividers.
    divider_a_next: f32,
    id: f32,
    /// Angle from this segment's divider to the coordinate.
    divider_a_coord: f32,
    x_a_coord: f32,
}
impl Segment {
    fn new(sides: f32, coord: Float2) -> Self {
        let x_a_coord = angle_from_x(coord);
        let divider_a_bisector = PI / sides;
        let divider_a_next = 2.0 * divider_a_bisector;
        let id = (x_a_coord / divider_a_next).floor();
        Self {
            divider_a_bisector,
            divider_a_next,
            id,
            divider_a_coord: x_a_coord - id * divider_a_next,
            x_a_coord,
        }
    }
    fn bisector_angle(&self) -> f32 {
        self.id * self.divider_a_next + self.divider_a_bisector
    }
}

/// Straight-part r-gon parameter: signed tangential offset, optionally
/// normalised by `normalize_by` (0 = no normalisation).
fn straight_parameter(l_bisector: f32, bisector_a_coord: f32, sign_negative: bool,
                      normalize_by: f32) -> f32 {
    let mut r = l_bisector * bisector_a_coord.abs().tan();
    if sign_negative { r = -r; }
    if normalize_by != 0.0 { r /= normalize_by; }
    r
}

/// Rounded-part parameter with the spline blend near the bevel start.
/// `bevel_a_bisector`: bevel start to bisector angle; `coord_a_bevel`:
/// coordinate to bevel start; `spline_start`: spline blend width;
/// `roundness`: corner roundness (or effective roundness).
#[allow(clippy::too_many_arguments)]
fn rounded_parameter(l_coord: f32, l_bisector: f32, bevel_a_bisector: f32,
                     coord_a_bevel: f32, spline_start: f32, roundness: f32,
                     bevel_start_angle: f32, sign_negative: bool,
                     normalize: bool) -> f32 {
    let mut r = l_coord * bevel_a_bisector.sin();
    if coord_a_bevel < spline_start {
        r += l_coord * bevel_a_bisector.cos() * coord_a_bevel
            + 0.5 * (1.0 - l_coord * bevel_a_bisector.cos())
                * sqr(coord_a_bevel) / spline_start;
    } else {
        r += spline_start * (0.5 * l_coord * bevel_a_bisector.cos() - 0.5)
            + coord_a_bevel;
    }
    if sign_negative { r = -r; }
    if normalize {
        let norm_bisector = l_bisector * bevel_a_bisector.tan()
            + spline_start * (0.5 * l_bisector + 0.5)
            + roundness * bevel_start_angle;
        let norm_coord = l_coord * bevel_a_bisector.sin()
            + spline_start * (0.5 * l_coord * bevel_a_bisector.cos() + 0.5)
            + roundness * bevel_start_angle;
        r /= mix(norm_bisector, norm_coord, coord_a_bevel / bevel_start_angle);
    }
    r
}

/// Last (irregular) segment geometry for non-integer side counts.
struct LastSegment {
    /// Angle from +X axis to the last angle bisector (mirrored).
    bisector_a_x: f32,
    /// Angle from last segment divider to +X axis.
    divider_a_x: f32,
    circle_radius: f32,
    circle_center: Float2,
    x_a_outer_bevel_start: f32,
    outer_bevel_start_a_bisector: f32,
}
impl LastSegment {
    fn new(seg: &Segment, sides: f32, roundness: f32, inner_bevel_start_a_x: f32) -> Self {
        let bisector_a_x = PI - sides.floor() * seg.divider_a_bisector;
        let divider_a_x = 2.0 * bisector_a_x;
        let circle_radius = roundness * bisector_a_x.tan()
            / (0.5 * (seg.divider_a_bisector + bisector_a_x)).tan();
        let circle_center = Float2 {
            x: (inner_bevel_start_a_x.cos()
                / (bisector_a_x - inner_bevel_start_a_x).cos())
                - circle_radius * bisector_a_x.cos(),
            y: circle_radius * bisector_a_x.sin()
                - (inner_bevel_start_a_x.sin()
                    / (bisector_a_x - inner_bevel_start_a_x).cos()),
        };
        let outer_bevel_start = Float2 {
            x: circle_center.x + circle_radius * seg.divider_a_bisector.cos(),
            y: circle_center.y + circle_radius * seg.divider_a_bisector.sin(),
        };
        let x_a_outer = (outer_bevel_start.y / outer_bevel_start.x).atan();
        Self {
            bisector_a_x,
            divider_a_x,
            circle_radius,
            circle_center,
            x_a_outer_bevel_start: x_a_outer,
            outer_bevel_start_a_bisector: seg.divider_a_bisector - x_a_outer,
        }
    }
    /// Mirrored signed angle to the nearest segment divider.
    fn nearest_divider_msa(&self, seg: &Segment, coord: Float2) -> f32 {
        let mut msa = coord.y.atan2(coord.x);
        if seg.x_a_coord >= TAU - self.divider_a_x - self.x_a_outer_bevel_start
            && seg.x_a_coord < TAU - self.bisector_a_x
        {
            msa = -(msa + self.divider_a_x);
        }
        msa
    }
    /// Ratio l_coord / l_last_bisector along the last circle.
    fn l_coord_ratio(&self, msa: f32) -> f32 {
        let proj = msa.sin() * self.circle_center.y + msa.cos() * self.circle_center.x;
        proj + (sqr(proj) + sqr(self.circle_radius)
            - sqr(self.circle_center.x) - sqr(self.circle_center.y)).sqrt()
    }
}

/// Full-roundness irregular case (geometry-nodes specialised path upstream).
fn out_full_roundness_irregular(calculate_param: bool, normalize: bool,
                                sides: f32, coord: Float2, l_coord: f32) -> Float4 {
    let seg = Segment::new(sides, coord);
    let last = LastSegment::new(&seg, sides, 1.0, 0.0);
    // With roundness 1 the inner bevel start is the bisector itself; the
    // upstream specialised circle centre differs from the general one.
    let l_last_radius = last.bisector_a_x.tan()
        / (0.5 * (seg.divider_a_bisector + last.bisector_a_x)).tan();
    let center = Float2 {
        x: last.bisector_a_x.cos() - l_last_radius * last.bisector_a_x.cos(),
        y: l_last_radius * last.bisector_a_x.sin() - last.bisector_a_x.sin(),
    };
    let outer = Float2 {
        x: center.x + l_last_radius * seg.divider_a_bisector.cos(),
        y: center.y + l_last_radius * seg.divider_a_bisector.sin(),
    };
    let x_a_outer = (outer.y / outer.x).atan();
    let outer_a_bisector = seg.divider_a_bisector - x_a_outer;

    if seg.x_a_coord >= x_a_outer
        && seg.x_a_coord < TAU - last.divider_a_x - x_a_outer
    {
        if seg.x_a_coord >= TAU - last.divider_a_x - seg.divider_a_bisector
            || seg.x_a_coord < seg.divider_a_bisector
        {
            // Regular straight part.
            let l_bisector =
                l_coord * (seg.divider_a_bisector - seg.divider_a_coord).cos();
            let effective_roundness = 1.0
                - (seg.divider_a_bisector - x_a_outer).tan()
                    / seg.divider_a_bisector.tan();
            let spline_start = (1.0 - effective_roundness) * x_a_outer;
            let mut r = 0.0;
            if calculate_param {
                let normalize_by = if normalize {
                    l_bisector * outer_a_bisector.tan()
                        + spline_start * (0.5 * l_bisector + 0.5)
                        + effective_roundness * x_a_outer
                } else {
                    0.0
                };
                r = straight_parameter(
                    l_bisector,
                    seg.divider_a_bisector - seg.divider_a_coord,
                    seg.divider_a_coord < seg.divider_a_bisector,
                    normalize_by,
                );
            }
            Float4::new(l_bisector, r, seg.divider_a_bisector, seg.bisector_angle())
        } else {
            // Regular rounded part.
            let mut r = 0.0;
            if calculate_param {
                r = (seg.divider_a_bisector - seg.divider_a_coord).abs();
                if seg.divider_a_coord < seg.divider_a_bisector { r = -r; }
                if normalize { r /= seg.divider_a_bisector; }
            }
            Float4::new(l_coord, r, seg.divider_a_bisector, seg.bisector_angle())
        }
    } else {
        // Irregular rounded part.
        let mut msa = coord.y.atan2(coord.x);
        if seg.x_a_coord >= TAU - last.divider_a_x - x_a_outer
            && seg.x_a_coord < TAU - last.bisector_a_x
        {
            msa = -(msa + last.divider_a_x);
        }
        let proj = msa.sin() * center.y + msa.cos() * center.x;
        let l_coord_ratio = proj
            + (sqr(proj) + sqr(l_last_radius) - sqr(center.x) - sqr(center.y)).sqrt();
        let l_bisector_ratio =
            seg.divider_a_bisector.cos() / last.bisector_a_x.cos();
        let l_bisector = l_bisector_ratio * l_coord / l_coord_ratio;
        if msa < 0.0 {
            // Irregular rounded inner part.
            let mut r = 0.0;
            if calculate_param {
                r = l_bisector_ratio * (last.bisector_a_x + msa);
                if seg.divider_a_coord < last.bisector_a_x { r = -r; }
                if normalize {
                    r /= l_bisector_ratio * last.bisector_a_x;
                }
            }
            Float4::new(
                l_bisector,
                r,
                l_bisector_ratio * last.bisector_a_x,
                seg.id * seg.divider_a_next + last.bisector_a_x,
            )
        } else {
            // Irregular rounded outer part.
            let effective_roundness = 1.0
                - (seg.divider_a_bisector - x_a_outer).tan()
                    / seg.divider_a_bisector.tan();
            let spline_start = (1.0 - effective_roundness) * x_a_outer;
            let mut r = 0.0;
            if calculate_param {
                r = rounded_parameter(
                    l_coord,
                    l_bisector,
                    outer_a_bisector,
                    x_a_outer - msa.abs(),
                    spline_start,
                    effective_roundness,
                    x_a_outer,
                    seg.divider_a_coord < seg.divider_a_bisector,
                    normalize,
                );
            }
            Float4::new(l_bisector, r, seg.divider_a_bisector, seg.bisector_angle())
        }
    }
}

/// Irregular (non-integer sides) circular case, general roundness.
fn out_irregular_circular(calculate_param: bool, calculate_max: bool, normalize: bool,
                          sides: f32, roundness: f32, coord: Float2,
                          l_coord: f32) -> Float4 {
    let seg = Segment::new(sides, coord);
    let bevel_start = seg.divider_a_bisector
        - ((1.0 - roundness) * seg.divider_a_bisector.tan()).atan();
    let bisector_a_x = PI - sides.floor() * seg.divider_a_bisector;
    let inner_bevel_start_a_x = bisector_a_x
        - ((1.0 - roundness) * bisector_a_x.tan()).atan();
    let last = LastSegment::new(&seg, sides, roundness, inner_bevel_start_a_x);
    let bevel_a_bisector = seg.divider_a_bisector - bevel_start;
    let spline_start = (1.0 - roundness) * bevel_start;
    let max_unit = |calculate_max: bool| {
        if calculate_max {
            bevel_a_bisector.tan() + spline_start + roundness * bevel_start
        } else {
            0.0
        }
    };

    if seg.x_a_coord >= last.x_a_outer_bevel_start
        && seg.x_a_coord < TAU - last.divider_a_x - last.x_a_outer_bevel_start
    {
        let in_straight = (seg.divider_a_coord >= bevel_start
            && seg.divider_a_coord < seg.divider_a_next - bevel_start)
            || seg.x_a_coord >= TAU - last.divider_a_x - bevel_start
            || seg.x_a_coord < bevel_start;
        if in_straight {
            // Regular straight part (outer irregular edge uses effective
            // roundness for normalisation).
            let l_bisector =
                l_coord * (seg.divider_a_bisector - seg.divider_a_coord).cos();
            let mut r = 0.0;
            if calculate_param {
                let normalize_by = if !normalize {
                    0.0
                } else if seg.x_a_coord
                    >= TAU - last.divider_a_x - seg.divider_a_bisector
                    || seg.x_a_coord < seg.divider_a_bisector
                {
                    let effective_roundness = 1.0
                        - (seg.divider_a_bisector - last.x_a_outer_bevel_start).tan()
                            / seg.divider_a_bisector.tan();
                    let spline = (1.0 - effective_roundness)
                        * last.x_a_outer_bevel_start;
                    l_bisector * last.outer_bevel_start_a_bisector.tan()
                        + spline * (0.5 * l_bisector + 0.5)
                        + effective_roundness * last.x_a_outer_bevel_start
                } else {
                    l_bisector * bevel_a_bisector.tan()
                        + spline_start * (0.5 * l_bisector + 0.5)
                        + roundness * bevel_start
                };
                r = straight_parameter(
                    l_bisector,
                    seg.divider_a_bisector - seg.divider_a_coord,
                    seg.divider_a_coord < seg.divider_a_bisector,
                    normalize_by,
                );
            }
            Float4::new(l_bisector, r, max_unit(calculate_max), seg.bisector_angle())
        } else {
            // Regular rounded part.
            let nearest_sa = seg.divider_a_coord
                - if seg.divider_a_coord > seg.divider_a_bisector {
                    seg.divider_a_next
                } else {
                    0.0
                };
            let l_circle_center = (1.0 - roundness) / seg.divider_a_bisector.cos();
            let l_coord_ratio = nearest_sa.cos() * l_circle_center
                + (sqr(nearest_sa.cos() * l_circle_center) + sqr(roundness)
                    - sqr(l_circle_center))
                    .sqrt();
            let l_bisector = l_coord / l_coord_ratio;
            let mut r = 0.0;
            if calculate_param {
                r = rounded_parameter(
                    l_coord,
                    l_bisector,
                    bevel_a_bisector,
                    bevel_start - nearest_sa.abs(),
                    spline_start,
                    roundness,
                    bevel_start,
                    seg.divider_a_coord < seg.divider_a_bisector,
                    normalize,
                );
            }
            Float4::new(l_bisector, r, max_unit(calculate_max), seg.bisector_angle())
        }
    } else {
        let inner_bevel_a_bisector = last.bisector_a_x - inner_bevel_start_a_x;
        if seg.x_a_coord >= TAU - last.divider_a_x + inner_bevel_start_a_x
            && seg.x_a_coord < TAU - inner_bevel_start_a_x
        {
            // Irregular straight part.
            let l_bisector_ratio =
                seg.divider_a_bisector.cos() / last.bisector_a_x.cos();
            let l_last_bisector = l_coord
                * (last.bisector_a_x - seg.divider_a_coord).cos();
            let l_bisector = l_bisector_ratio * l_last_bisector;
            let spline = (1.0 - roundness) * inner_bevel_start_a_x;
            let mut r = 0.0;
            if calculate_param {
                let normalize_by = if normalize {
                    l_bisector_ratio
                        * (l_last_bisector * inner_bevel_a_bisector.tan()
                            + spline * (0.5 * l_last_bisector + 0.5)
                            + roundness * inner_bevel_start_a_x)
                } else {
                    0.0
                };
                r = straight_parameter(
                    l_bisector_ratio * l_last_bisector,
                    last.bisector_a_x - seg.divider_a_coord,
                    seg.divider_a_coord < last.bisector_a_x,
                    normalize_by,
                );
            }
            let max = if calculate_max {
                inner_bevel_a_bisector.tan()
                    + l_bisector_ratio
                        * (spline * ((0.5 / l_bisector_ratio) + 0.5)
                            + roundness * inner_bevel_start_a_x)
            } else {
                0.0
            };
            Float4::new(
                l_bisector,
                r,
                max,
                seg.id * seg.divider_a_next + last.bisector_a_x,
            )
        } else {
            // Irregular rounded part.
            let msa = last.nearest_divider_msa(&seg, coord);
            let l_bisector_ratio =
                seg.divider_a_bisector.cos() / last.bisector_a_x.cos();
            let l_last_bisector = l_coord / last.l_coord_ratio(msa);
            let l_bisector = l_bisector_ratio * l_last_bisector;
            if msa < 0.0 {
                // Inner part: parameter scaled by the bisector ratio.
                let spline = (1.0 - roundness) * inner_bevel_start_a_x;
                let mut r = 0.0;
                if calculate_param {
                    let coord_a_bevel = inner_bevel_start_a_x - msa.abs();
                    // Unscaled rounded parameter, then scale (upstream
                    // multiplies each term by the ratio).
                    let unscaled = rounded_parameter(
                        l_coord,
                        l_last_bisector,
                        inner_bevel_a_bisector,
                        coord_a_bevel,
                        spline,
                        roundness,
                        inner_bevel_start_a_x,
                        seg.divider_a_coord < last.bisector_a_x,
                        false,
                    );
                    r = l_bisector_ratio * unscaled;
                    if normalize {
                        let norm_bisector = l_last_bisector
                            * inner_bevel_a_bisector.tan()
                            + spline * (0.5 * l_last_bisector + 0.5)
                            + roundness * inner_bevel_start_a_x;
                        let norm_coord = l_coord * inner_bevel_a_bisector.sin()
                            + spline
                                * (0.5 * l_coord * inner_bevel_a_bisector.cos() + 0.5)
                            + roundness * inner_bevel_start_a_x;
                        r /= l_bisector_ratio
                            * mix(norm_bisector, norm_coord,
                                  coord_a_bevel / inner_bevel_start_a_x);
                    }
                }
                let max = if calculate_max {
                    inner_bevel_a_bisector.tan()
                        + l_bisector_ratio
                            * (spline * ((0.5 / l_bisector_ratio) + 0.5)
                                + roundness * inner_bevel_start_a_x)
                } else {
                    0.0
                };
                Float4::new(
                    l_bisector,
                    r,
                    max,
                    seg.id * seg.divider_a_next + last.bisector_a_x,
                )
            } else {
                // Outer part.
                let effective_roundness = 1.0
                    - (seg.divider_a_bisector - last.x_a_outer_bevel_start).tan()
                        / seg.divider_a_bisector.tan();
                let spline =
                    (1.0 - effective_roundness) * last.x_a_outer_bevel_start;
                let mut r = 0.0;
                if calculate_param {
                    r = rounded_parameter(
                        l_coord,
                        l_bisector,
                        last.outer_bevel_start_a_bisector,
                        last.x_a_outer_bevel_start - msa.abs(),
                        spline,
                        effective_roundness,
                        last.x_a_outer_bevel_start,
                        seg.divider_a_coord < seg.divider_a_bisector,
                        normalize,
                    );
                }
                Float4::new(l_bisector, r, max_unit(calculate_max),
                            seg.bisector_angle())
            }
        }
    }
}

/// Main entry: out variables for a coordinate in radial-tiling space.
pub fn calculate_out_variables(calculate_param: bool, calculate_max: bool,
                               normalize: bool, sides: f32, roundness: f32,
                               coord: Float2) -> Float4 {
    let l_coord = (sqr(coord.x) + sqr(coord.y)).sqrt();
    let mut out;
    if sides.fract() == 0.0 {
        let seg = Segment::new(sides, coord);
        if roundness == 0.0 {
            let l_bisector =
                l_coord * (seg.divider_a_bisector - seg.divider_a_coord).cos();
            let mut r = 0.0;
            if calculate_param {
                let normalize_by = if normalize && sides != 2.0 && l_bisector != 0.0 {
                    l_bisector * seg.divider_a_bisector.tan()
                } else {
                    0.0
                };
                r = straight_parameter(
                    l_bisector,
                    seg.divider_a_bisector - seg.divider_a_coord,
                    seg.divider_a_coord < seg.divider_a_bisector,
                    normalize_by,
                );
            }
            let max = if calculate_max {
                if sides != 2.0 { seg.divider_a_bisector.tan() } else { 0.0 }
            } else {
                0.0
            };
            out = Float4::new(l_bisector, r, max, seg.bisector_angle());
        } else if roundness == 1.0 {
            let mut r = 0.0;
            if calculate_param {
                r = (seg.divider_a_bisector - seg.divider_a_coord).abs();
                if seg.divider_a_coord < seg.divider_a_bisector { r = -r; }
                if normalize { r /= seg.divider_a_bisector; }
            }
            out = Float4::new(l_coord, r, seg.divider_a_bisector,
                              seg.bisector_angle());
        } else {
            let bevel_start = seg.divider_a_bisector
                - ((1.0 - roundness) * seg.divider_a_bisector.tan()).atan();
            let bevel_a_bisector = seg.divider_a_bisector - bevel_start;
            let spline_start = (1.0 - roundness) * bevel_start;
            let max = if calculate_max {
                bevel_a_bisector.tan() + spline_start + roundness * bevel_start
            } else {
                0.0
            };
            if seg.divider_a_coord >= seg.divider_a_next - bevel_start
                || seg.divider_a_coord < bevel_start
            {
                // Rounded part.
                let nearest_sa = seg.divider_a_coord
                    - if seg.divider_a_coord > seg.divider_a_bisector {
                        seg.divider_a_next
                    } else {
                        0.0
                    };
                let l_circle_center =
                    (1.0 - roundness) / seg.divider_a_bisector.cos();
                let l_coord_ratio = nearest_sa.cos() * l_circle_center
                    + (sqr(nearest_sa.cos() * l_circle_center) + sqr(roundness)
                        - sqr(l_circle_center))
                        .sqrt();
                let l_bisector = l_coord / l_coord_ratio;
                let mut r = 0.0;
                if calculate_param {
                    r = rounded_parameter(
                        l_coord,
                        l_bisector,
                        bevel_a_bisector,
                        bevel_start - nearest_sa.abs(),
                        spline_start,
                        roundness,
                        bevel_start,
                        seg.divider_a_coord < seg.divider_a_bisector,
                        normalize,
                    );
                }
                out = Float4::new(l_bisector, r, max, seg.bisector_angle());
            } else {
                // Straight part.
                let l_bisector =
                    l_coord * (seg.divider_a_bisector - seg.divider_a_coord).cos();
                let mut r = 0.0;
                if calculate_param {
                    let normalize_by = if normalize {
                        l_bisector * bevel_a_bisector.tan()
                            + spline_start * (0.5 * l_bisector + 0.5)
                            + roundness * bevel_start
                    } else {
                        0.0
                    };
                    r = straight_parameter(
                        l_bisector,
                        seg.divider_a_bisector - seg.divider_a_coord,
                        seg.divider_a_coord < seg.divider_a_bisector,
                        normalize_by,
                    );
                }
                out = Float4::new(l_bisector, r, max, seg.bisector_angle());
            }
        }
    } else if roundness == 0.0 {
        // Non-integer sides, sharp corners: regular or irregular straight.
        let seg = Segment::new(sides, coord);
        let bisector_a_x = PI - sides.floor() * seg.divider_a_bisector;
        let divider_a_x = 2.0 * bisector_a_x;
        if seg.x_a_coord < TAU - divider_a_x {
            let l_bisector =
                l_coord * (seg.divider_a_bisector - seg.divider_a_coord).cos();
            let mut r = 0.0;
            if calculate_param {
                let normalize_by = if normalize && l_bisector != 0.0 {
                    l_bisector * seg.divider_a_bisector.tan()
                } else {
                    0.0
                };
                r = straight_parameter(
                    l_bisector,
                    seg.divider_a_bisector - seg.divider_a_coord,
                    seg.divider_a_coord < seg.divider_a_bisector,
                    normalize_by,
                );
            }
            let max = if calculate_max { seg.divider_a_bisector.tan() } else { 0.0 };
            out = Float4::new(l_bisector, r, max, seg.bisector_angle());
        } else {
            let ratio = seg.divider_a_bisector.cos() / bisector_a_x.cos();
            let l_last = l_coord * (bisector_a_x - seg.divider_a_coord).cos();
            let l_bisector = ratio * l_last;
            let mut r = 0.0;
            if calculate_param {
                let normalize_by = if normalize {
                    ratio * l_last * bisector_a_x.tan()
                } else {
                    0.0
                };
                r = straight_parameter(
                    ratio * l_last,
                    bisector_a_x - seg.divider_a_coord,
                    seg.divider_a_coord < bisector_a_x,
                    normalize_by,
                );
            }
            let max = if calculate_max { bisector_a_x.tan() } else { 0.0 };
            out = Float4::new(l_bisector, r, max,
                              seg.id * seg.divider_a_next + bisector_a_x);
        }
    } else if roundness == 1.0 {
        out = out_full_roundness_irregular(calculate_param, normalize, sides,
                                           coord, l_coord);
    } else {
        out = out_irregular_circular(calculate_param, calculate_max, normalize,
                                     sides, roundness, coord, l_coord);
    }

    if coord.x == 0.0 && coord.y == 0.0 {
        out.y = 0.0;
    }
    if normalize {
        out.y = 0.5 * out.y + 0.5;
    } else {
        out.x -= 1.0;
    }
    out
}

pub fn calculate_out_segment_id(sides: f32, coord: Float2) -> f32 {
    (sides * ((coord.y.atan2(coord.x) / TAU) + if coord.y < 0.0 { 1.0 } else { 0.0 }))
        .floor()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn segment_ids() {
        assert_eq!(calculate_out_segment_id(4.0, Float2 { x: 1.0, y: 0.1 }), 0.0);
        assert_eq!(calculate_out_segment_id(4.0, Float2 { x: -0.1, y: 1.0 }), 1.0);
        assert_eq!(calculate_out_segment_id(4.0, Float2 { x: 0.1, y: -1.0 }), 3.0);
    }
    #[test]
    fn square_sharp() {
        // On +X axis, 4 sides, no roundness, unnormalised: l_bisector is
        // cos(45deg) for unit coord, parameter at segment edge.
        let out = calculate_out_variables(true, true, false, 4.0, 0.0,
                                          Float2 { x: 1.0, y: 0.0 });
        assert!((out.x - ((PI / 4.0).cos() - 1.0)).abs() < 1e-6);
        assert!((out.z - 1.0).abs() < 1e-6); // tan(45deg)
        // Normalised parameter lies in [0, 1].
        let out = calculate_out_variables(true, true, true, 6.0, 0.5,
                                          Float2 { x: 0.3, y: 0.4 });
        assert!((0.0..=1.0).contains(&out.y));
        // Origin: parameter defined as 0 (0.5 normalised).
        let out = calculate_out_variables(true, true, true, 5.5, 0.5,
                                          Float2 { x: 0.0, y: 0.0 });
        assert_eq!(out.y, 0.5);
    }
    #[test]
    fn irregular_runs() {
        for roundness in [0.0, 0.25, 0.5, 1.0] {
            for angle in [0.0f32, 1.0, 3.0, 5.5] {
                let coord = Float2 { x: angle.cos(), y: angle.sin() };
                let out = calculate_out_variables(true, true, true, 5.5,
                                                  roundness, coord);
                assert!(out.x.is_finite() && out.y.is_finite()
                    && out.z.is_finite() && out.w.is_finite(),
                    "roundness {roundness} angle {angle}: {out:?}");
            }
        }
    }
}
