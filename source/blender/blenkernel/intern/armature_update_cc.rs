//! Rust port of upstream Blender `source/blender/blenkernel/intern/armature_update.cc`.
//!
//! Upstream commit: 7d892b4e. Spline-IK solver and depsgraph pose
//! evaluation callbacks. Ported: chain discovery/binding (even splits or
//! length-proportional joint parameters), curve-length scaling modes,
//! tail placement by sphere/polyline intersection with secant refinement,
//! shortest-arc bone re-aiming with influence and roll-off blending, Y/XZ
//! scale modes including volumetric bulge with soft min/max clamps, curve
//! radius scaling, root/no-root location handling, and the pose-eval
//! callback sequence (init, init-IK, bone, constraints, bone-done with
//! deform dual quaternion, B-Bone segments, IK/spline-IK execute, cleanup)
//! over plain channel structs.
//!
//! Omissions (written-partial): depsgraph/scene/object plumbing and the
//! standard IK solver (`BIK_*`) are caller hooks; curve data is a
//! tessellated polyline with per-point radius instead of CurveCache/BevList;
//! B-Bone cache computation itself lives in the armature port and is a hook.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/armature_update.cc";
pub const ORIGINAL_LINES: u32 = 1067;
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const POSE_DONE: i32 = 1 << 2;
pub const POSE_CHAIN: i32 = 1 << 3;
pub const POSE_IKTREE: i32 = 1 << 4;
pub const POSE_IKSPLINE: i32 = 1 << 5;
pub const PCHAN_HAS_SPLINEIK: i32 = 1 << 2;
pub const BONE_NO_DEFORM: i32 = 1 << 12;

pub const CONSTRAINT_SPLINEIK_BOUND: i32 = 1 << 0;
pub const CONSTRAINT_SPLINEIK_EVENSPLITS: i32 = 1 << 1;
pub const CONSTRAINT_SPLINEIK_NO_ROOT: i32 = 1 << 2;
pub const CONSTRAINT_SPLINEIK_NO_CURVERAD: i32 = 1 << 3;
pub const CONSTRAINT_SPLINEIK_USE_ORIGINAL_SCALE: i32 = 1 << 4;
pub const CONSTRAINT_SPLINEIK_USE_BULGE_MAX: i32 = 1 << 5;
pub const CONSTRAINT_SPLINEIK_USE_BULGE_MIN: i32 = 1 << 6;

pub const YS_FIT_CURVE: i32 = 0;
pub const YS_ORIGINAL: i32 = 1;
pub const YS_NONE: i32 = 2;
pub const XZS_NONE: i32 = 0;
pub const XZS_ORIGINAL: i32 = 1;
pub const XZS_INVERSE: i32 = 2;
pub const XZS_VOLUMETRIC: i32 = 3;

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l == 0.0 { a } else { scale(a, 1.0 / l) }
}
fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn mat4_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat4_mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for c in 0..4 {
        for r in 0..4 {
            out[c][r] = a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2] + a[3][r] * b[c][3];
        }
    }
    out
}
pub fn mat4_transform_point(m: Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}
fn mat4_transform_direction(m: Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2],
    ]
}
pub fn mat4_inverse(m: Mat4) -> Mat4 {
    let mut a = [[0.0f32; 8]; 4];
    for r in 0..4 {
        for c in 0..4 {
            a[r][c] = m[c][r];
        }
        a[r][4 + r] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
            .unwrap();
        if a[pivot][col].abs() < 1e-12 {
            return mat4_identity();
        }
        a.swap(col, pivot);
        let div = a[col][col];
        for j in 0..8 {
            a[col][j] /= div;
        }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for j in 0..8 {
                    a[row][j] -= factor * a[col][j];
                }
            }
        }
    }
    let mut out = mat4_identity();
    for r in 0..4 {
        for c in 0..4 {
            out[c][r] = a[r][4 + c];
        }
    }
    out
}
fn mat3_from_mat4(m: Mat4) -> Mat3 {
    [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]]
}
fn mat3_mul(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for c in 0..3 {
        for r in 0..3 {
            out[c][r] = a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2];
        }
    }
    out
}
fn mat3_normalize(m: Mat3) -> Mat3 {
    let mut out = m;
    for c in 0..3 {
        out[c] = normalize(out[c]);
    }
    out
}
fn axis_angle_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    let axis = normalize(axis);
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    let [x, y, z] = axis;
    // Rows of the rotation, stored column-major.
    [
        [t * x * x + c, t * x * y + s * z, t * x * z - s * y],
        [t * x * y - s * z, t * y * y + c, t * y * z + s * x],
        [t * x * z + s * y, t * y * z - s * x, t * z * z + c],
    ]
}

// ---- curve (tessellated) ---------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct CurvePoint {
    pub co: Vec3,
    pub radius: f32,
}

#[derive(Clone, Debug, Default)]
pub struct CurveCache {
    pub points: Vec<CurvePoint>,
    pub cyclic: bool,
    /// Cumulative segment lengths; `anim_path_accum_length` upstream.
    pub accum_length: Vec<f32>,
}

impl CurveCache {
    pub fn new(points: Vec<CurvePoint>, cyclic: bool) -> Self {
        let mut cache = Self { points, cyclic, accum_length: Vec::new() };
        cache.rebuild_lengths();
        cache
    }
    pub fn rebuild_lengths(&mut self) {
        self.accum_length.clear();
        let mut total = 0.0;
        let segments = self.segment_count();
        for i in 0..segments {
            let a = self.points[i].co;
            let b = self.points[(i + 1) % self.points.len()].co;
            total += len(sub(b, a));
            self.accum_length.push(total);
        }
    }
    pub fn segment_count(&self) -> usize {
        if self.points.len() < 2 {
            0
        } else if self.cyclic {
            self.points.len()
        } else {
            self.points.len() - 1
        }
    }
    pub fn total_length(&self) -> f32 {
        self.accum_length.last().copied().unwrap_or(0.0)
    }
    /// Upstream `BKE_where_on_path`: position/radius at parameter 0..1
    /// (values outside extrapolate along the end segments).
    pub fn where_on_path(&self, param: f32) -> Option<(Vec3, f32)> {
        if self.points.is_empty() {
            return None;
        }
        if self.points.len() == 1 || self.total_length() == 0.0 {
            return Some((self.points[0].co, self.points[0].radius));
        }
        let target = param * self.total_length();
        let segments = self.segment_count();
        let mut seg = segments - 1;
        for i in 0..segments {
            if target <= self.accum_length[i] {
                seg = i;
                break;
            }
        }
        let seg_start = if seg == 0 { 0.0 } else { self.accum_length[seg - 1] };
        let seg_len = self.accum_length[seg] - seg_start;
        let frac = if seg_len != 0.0 { (target - seg_start) / seg_len } else { 0.0 };
        let a = &self.points[seg];
        let b = &self.points[(seg + 1) % self.points.len()];
        Some((lerp3(a.co, b.co, frac), a.radius + (b.radius - a.radius) * frac))
    }
}

// ---- spline IK data ----------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct SplineIkConstraint {
    pub chainlen: i32,
    pub flag: i32,
    pub y_scale_mode: i32,
    pub xz_scale_mode: i32,
    pub bulge: f32,
    pub bulge_max: f32,
    pub bulge_min: f32,
    pub bulge_smooth: f32,
    pub points: Vec<f32>,
    pub enforce: f32,
    /// Target curve present and of curve type.
    pub has_curve_target: bool,
}

impl Default for SplineIkConstraint {
    fn default() -> Self {
        Self {
            chainlen: 1,
            flag: 0,
            y_scale_mode: YS_FIT_CURVE,
            xz_scale_mode: XZS_NONE,
            bulge: 1.0,
            bulge_max: 1.0,
            bulge_min: 0.0,
            bulge_smooth: 0.0,
            points: Vec::new(),
            enforce: 1.0,
            has_curve_target: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PoseChannel {
    pub name: String,
    pub parent: Option<usize>,
    pub flag: i32,
    pub constflag: i32,
    pub bone_length: f32,
    pub bone_flag: i32,
    pub bone_segments: i32,
    pub arm_mat: Mat4,
    pub pose_mat: Mat4,
    pub chan_mat: Mat4,
    pub constinv: Mat4,
    pub pose_head: Vec3,
    pub pose_tail: Vec3,
    pub has_constraints: bool,
    pub splineik: Option<SplineIkConstraint>,
    pub deform_dual_quat: [f32; 8],
    pub bbone_cache_valid: bool,
}

impl Default for PoseChannel {
    fn default() -> Self {
        Self {
            name: String::new(),
            parent: None,
            flag: 0,
            constflag: 0,
            bone_length: 1.0,
            bone_flag: 0,
            bone_segments: 1,
            arm_mat: mat4_identity(),
            pose_mat: mat4_identity(),
            chan_mat: mat4_identity(),
            constinv: mat4_identity(),
            pose_head: [0.0; 3],
            pose_tail: [0.0, 1.0, 0.0],
            has_constraints: false,
            splineik: None,
            deform_dual_quat: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            bbone_cache_valid: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SplineIkTree {
    pub chainlen: i32,
    pub totlength: f32,
    /// Joint parameters, tip-first (points[0] = 1 at the tip).
    pub points: Vec<f32>,
    /// Channel indices ordered tip -> root.
    pub chain: Vec<usize>,
    pub root: usize,
    pub constraint_channel: usize,
}

/// Upstream `splineik_init_tree_from_pchan`. Binds joint parameters when
/// not already bound; returns the tree and marks the root POSE_IKSPLINE.
pub fn splineik_init_tree_from_pchan(
    channels: &mut [PoseChannel],
    tip: usize,
) -> Option<SplineIkTree> {
    let constraint = channels[tip].splineik.clone()?;
    if !constraint.has_curve_target || constraint.enforce == 0.0 {
        return None;
    }
    let mut chain = Vec::new();
    let mut bone_lengths = Vec::new();
    let mut totlength = 0.0f32;
    let mut current = Some(tip);
    while let Some(index) = current {
        if chain.len() >= constraint.chainlen.max(0) as usize {
            break;
        }
        chain.push(index);
        bone_lengths.push(channels[index].bone_length);
        totlength += channels[index].bone_length;
        current = channels[index].parent;
    }
    let segcount = chain.len();
    if segcount == 0 {
        return None;
    }
    let root = chain[segcount - 1];
    let mut points = constraint.points.clone();
    if constraint.flag & CONSTRAINT_SPLINEIK_BOUND == 0 {
        points = vec![0.0; constraint.chainlen.max(0) as usize + 1];
        if !points.is_empty() {
            points[0] = 1.0;
            let segment_len = 1.0 / segcount as f32;
            for i in 0..segcount {
                if constraint.flag & CONSTRAINT_SPLINEIK_EVENSPLITS != 0 || totlength == 0.0 {
                    points[i + 1] = points[i] - segment_len;
                } else {
                    points[i + 1] = points[i] - bone_lengths[i] / totlength;
                }
            }
        }
        if let Some(stored) = channels[tip].splineik.as_mut() {
            stored.points = points.clone();
            stored.flag |= CONSTRAINT_SPLINEIK_BOUND;
        }
    }
    if points.len() > segcount {
        points[segcount] = points[segcount].max(0.0);
    }
    channels[root].flag |= POSE_IKSPLINE;
    Some(SplineIkTree {
        chainlen: segcount as i32,
        totlength,
        points,
        chain,
        root,
        constraint_channel: tip,
    })
}

/// Upstream `splineik_init_tree` / `BKE_pose_splineik_init_tree`.
pub fn bke_pose_splineik_init_tree(channels: &mut [PoseChannel]) -> Vec<SplineIkTree> {
    let tips: Vec<usize> = channels
        .iter()
        .enumerate()
        .filter(|(_, c)| c.constflag & PCHAN_HAS_SPLINEIK != 0)
        .map(|(i, _)| i)
        .collect();
    tips.into_iter()
        .filter_map(|tip| splineik_init_tree_from_pchan(channels, tip))
        .collect()
}

#[derive(Clone, Debug)]
pub struct SplineIkEvalState {
    pub curve_position: f32,
    pub curve_scale: f32,
    pub locrot_offset: Mat4,
    pub prev_tail_loc: Vec3,
    pub prev_tail_radius: f32,
    pub prev_tail_seg_idx: i32,
}

impl Default for SplineIkEvalState {
    fn default() -> Self {
        Self {
            curve_position: 0.0,
            curve_scale: 1.0,
            locrot_offset: mat4_identity(),
            prev_tail_loc: [0.0; 3],
            prev_tail_radius: 1.0,
            prev_tail_seg_idx: 0,
        }
    }
}

fn splineik_evaluate_init(
    tree: &SplineIkTree,
    constraint: &SplineIkConstraint,
    curve: Option<&CurveCache>,
) -> Option<SplineIkEvalState> {
    let curve = curve?;
    if curve.accum_length.is_empty() {
        return None;
    }
    let mut state = SplineIkEvalState::default();
    if constraint.y_scale_mode != YS_FIT_CURVE && tree.totlength != 0.0 {
        let spline_len = curve.total_length();
        if spline_len != 0.0 {
            state.curve_scale = tree.totlength / spline_len;
        }
    }
    Some(state)
}

fn apply_curve_transform(
    constraint: &SplineIkConstraint,
    curve_object_to_world: Mat4,
    world_to_object: Mat4,
    radius: f32,
    vec: &mut Vec3,
    r_radius: &mut f32,
) {
    if constraint.flag & CONSTRAINT_SPLINEIK_NO_ROOT == 0 {
        *vec = mat4_transform_point(curve_object_to_world, *vec);
    }
    *vec = mat4_transform_point(world_to_object, *vec);
    *r_radius = (radius + *r_radius) / 2.0;
}

fn dist_to_sphere_shell(sphere_origin: Vec3, sphere_radius: f32, point: Vec3) -> f32 {
    sphere_radius - len(sub(sphere_origin, point))
}

/// Upstream `position_tail_on_spline`: walk the polyline to the first point
/// outside the sphere, then secant-refine the intersection. Returns
/// (segment index, tail position, new curve parameter, radius).
pub fn position_tail_on_spline(
    curve: &CurveCache,
    head_pos: Vec3,
    sphere_radius: f32,
    prev_seg_idx: i32,
    guessed_curve_pos: f32,
) -> (i32, Vec3, f32, f32) {
    let spline_len = curve.total_length();
    let max_seg_idx = curve.segment_count() as i32 - 1;
    let guessed_len = guessed_curve_pos * spline_len;
    let mut cur_seg_idx = prev_seg_idx.max(0);
    while cur_seg_idx < max_seg_idx
        && guessed_len > curve.accum_length[cur_seg_idx as usize]
    {
        cur_seg_idx += 1;
    }
    let mut bp_idx = cur_seg_idx + 1;
    let point_at = |idx: i32| -> &CurvePoint {
        if curve.cyclic && idx > max_seg_idx {
            &curve.points[0]
        } else {
            &curve.points[(idx.max(0) as usize).min(curve.points.len() - 1)]
        }
    };
    let mut bp = point_at(bp_idx).clone();
    let mut prev_bp = point_at(bp_idx - 1).clone();
    while len(sub(bp.co, head_pos)) < sphere_radius {
        if bp_idx > max_seg_idx {
            break;
        }
        prev_bp = bp.clone();
        bp_idx += 1;
        bp = point_at(bp_idx).clone();
    }
    let start_p = if prev_seg_idx == bp_idx - 1 { head_pos } else { prev_bp.co };
    let epsilon = len(head_pos).max(len(bp.co)).max(1.0) * f32::EPSILON;
    let (mut x0, mut x1) = (0.0f32, 1.0f32);
    let mut x1_point = bp.co;
    for _ in 0..10 {
        let x0_point = lerp3(start_p, bp.co, x0);
        x1_point = lerp3(start_p, bp.co, x1);
        let f_x0 = dist_to_sphere_shell(head_pos, sphere_radius, x0_point);
        let f_x1 = dist_to_sphere_shell(head_pos, sphere_radius, x1_point);
        if f_x1.abs() <= epsilon || f_x0 == f_x1 {
            break;
        }
        let x2 = x1 - f_x1 * (x1 - x0) / (f_x1 - f_x0);
        x0 = x1;
        x1 = x2;
    }
    let tail_pos = x1_point;
    let prev_seg = bp_idx - 2;
    let prev_seg_len = if prev_seg < 0 {
        0.0
    } else {
        curve.accum_length[prev_seg as usize]
    };
    let isect_seg_len = len(sub(tail_pos, prev_bp.co));
    let seg_len = len(sub(bp.co, prev_bp.co));
    let frac = if seg_len != 0.0 { isect_seg_len / seg_len } else { 0.0 };
    let new_curve_pos = if spline_len != 0.0 {
        (prev_seg_len + isect_seg_len) / spline_len
    } else {
        0.0
    };
    let radius = if new_curve_pos > 1.0 {
        bp.radius
    } else {
        (1.0 - frac) * prev_bp.radius + frac * bp.radius
    };
    (bp_idx - 1, tail_pos, new_curve_pos, radius)
}

fn pose_where_is_bone_tail(channel: &mut PoseChannel) {
    let y_axis = [channel.pose_mat[1][0], channel.pose_mat[1][1], channel.pose_mat[1][2]];
    channel.pose_tail = add(channel.pose_head, scale(y_axis, channel.bone_length));
}

/// Upstream `splineik_evaluate_bone`. `index` is the tip-first chain index.
#[allow(clippy::too_many_arguments)]
pub fn splineik_evaluate_bone(
    tree: &SplineIkTree,
    constraint: &SplineIkConstraint,
    curve: &CurveCache,
    curve_object_to_world: Mat4,
    world_to_object: Mat4,
    channel: &mut PoseChannel,
    index: usize,
    state: &mut SplineIkEvalState,
) {
    if channel.bone_length < f32::EPSILON {
        if let Some((mut pos, rad)) = curve.where_on_path(state.curve_position) {
            let mut radius = rad;
            apply_curve_transform(constraint, curve_object_to_world, world_to_object, rad, &mut pos, &mut radius);
            channel.pose_mat[3] = [pos[0], pos[1], pos[2], 1.0];
            channel.pose_head = pos;
            channel.pose_tail = pos;
        }
        channel.flag |= POSE_DONE;
        return;
    }
    let mut pose_head = mat4_transform_point(state.locrot_offset, channel.pose_head);
    let mut pose_tail = mat4_transform_point(state.locrot_offset, channel.pose_tail);
    let orig_head = pose_head;

    let curve_len = tree.points[index] - tree.points[index + 1];
    let bone_len = len(sub(pose_tail, pose_head));
    let point_start = state.curve_position;
    let pose_scale = bone_len / channel.bone_length;
    let base_scale = if constraint.y_scale_mode == YS_ORIGINAL { pose_scale } else { 1.0 };
    let mut point_end = point_start + curve_len * base_scale * state.curve_scale;
    state.curve_position = point_end;

    let mut radius = 1.0f32;
    let mut tail_blend_fac = 0.0f32;
    if point_start < 1.0 {
        radius = 0.0;
        let (mut head_vec, head_rad) = if point_start == 0.0 {
            curve.where_on_path(point_start).unwrap_or(([0.0; 3], 1.0))
        } else {
            (state.prev_tail_loc, state.prev_tail_radius)
        };
        radius = head_rad;
        pose_head = head_vec;
        apply_curve_transform(
            constraint, curve_object_to_world, world_to_object, head_rad, &mut pose_head, &mut radius,
        );
        head_vec = pose_head;
        let _ = head_vec;
        if constraint.y_scale_mode != YS_FIT_CURVE {
            let sphere_radius = if constraint.y_scale_mode == YS_ORIGINAL {
                bone_len
            } else {
                channel.bone_length
            };
            // Intersection is computed in curve space from the raw head.
            let raw_head = if point_start == 0.0 {
                curve.where_on_path(point_start).map(|(p, _)| p).unwrap_or([0.0; 3])
            } else {
                state.prev_tail_loc
            };
            let (seg_idx, tail, new_pos, rad) = position_tail_on_spline(
                curve,
                raw_head,
                sphere_radius,
                state.prev_tail_seg_idx,
                point_end,
            );
            state.prev_tail_seg_idx = seg_idx;
            state.prev_tail_radius = rad;
            state.prev_tail_loc = tail;
            pose_tail = tail;
            apply_curve_transform(
                constraint, curve_object_to_world, world_to_object, rad, &mut pose_tail, &mut radius,
            );
            point_end = new_pos;
            state.curve_position = point_end;
        } else if let Some((vec, rad)) = curve.where_on_path(point_end) {
            state.prev_tail_radius = rad;
            state.prev_tail_loc = vec;
            pose_tail = vec;
            apply_curve_transform(
                constraint, curve_object_to_world, world_to_object, rad, &mut pose_tail, &mut radius,
            );
        }
        tail_blend_fac = if point_end >= 1.0 {
            if point_end != point_start {
                (1.0 - point_start) / (point_end - point_start)
            } else {
                0.0
            }
        } else {
            1.0
        };
    }

    let mut spline_vec = sub(pose_tail, pose_head);
    let mut scale_fac = len(spline_vec) / channel.bone_length;

    // Shortest-arc rotation from current Y axis to the spline direction.
    let offset3 = mat3_from_mat4(state.locrot_offset);
    let mut base_pose_mat = mat3_mul(offset3, mat3_from_mat4(channel.pose_mat));
    let rmat = mat3_normalize(base_pose_mat);
    spline_vec = normalize(spline_vec);
    let mut raxis = cross(rmat[1], spline_vec);
    let norm = len(raxis);
    if norm < f32::EPSILON {
        // Second-largest axis of spline_vec as the basis.
        let mut order = [0usize, 1, 2];
        order.sort_by(|&a, &b| spline_vec[a].abs().partial_cmp(&spline_vec[b].abs()).unwrap());
        let mut tmp_axis = [0.0; 3];
        tmp_axis[order[1]] = 1.0;
        raxis = cross(tmp_axis, spline_vec);
    }
    let mut rangle = dot(rmat[1], spline_vec).clamp(-1.0, 1.0).acos();
    rangle *= constraint.enforce * tail_blend_fac;
    let dmat = axis_angle_to_mat3(raxis, rangle);
    let mut pose_mat = mat3_normalize(mat3_mul(dmat, rmat));
    base_pose_mat = mat3_mul(dmat, base_pose_mat);
    // Accumulate rotation into the parent offset.
    let mut dmat4 = mat4_identity();
    for c in 0..3 {
        for r in 0..3 {
            dmat4[c][r] = dmat[c][r];
        }
    }
    state.locrot_offset = mat4_mul(dmat4, state.locrot_offset);

    // Scaling.
    pose_mat[1] = scale(pose_mat[1], scale_fac);
    if constraint.xz_scale_mode != XZS_NONE {
        if constraint.xz_scale_mode == XZS_ORIGINAL
            || constraint.flag & CONSTRAINT_SPLINEIK_USE_ORIGINAL_SCALE != 0
        {
            let sx = len([channel.pose_mat[0][0], channel.pose_mat[0][1], channel.pose_mat[0][2]]);
            let sz = len([channel.pose_mat[2][0], channel.pose_mat[2][1], channel.pose_mat[2][2]]);
            pose_mat[0] = scale(pose_mat[0], sx);
            pose_mat[2] = scale(pose_mat[2], sz);
            if pose_scale != 0.0 {
                scale_fac /= pose_scale;
            }
        }
        match constraint.xz_scale_mode {
            XZS_INVERSE => {
                let s = if scale_fac != 0.0 {
                    (1.0 / scale_fac.abs()).clamp(0.0001, 100000.0)
                } else {
                    1.0
                };
                pose_mat[0] = scale(pose_mat[0], s);
                pose_mat[2] = scale(pose_mat[2], s);
            }
            XZS_VOLUMETRIC => {
                let final_scale = if scale_fac != 0.0 {
                    let mut bulge = (1.0 / scale_fac.abs()).powf(constraint.bulge);
                    if bulge > 1.0 && constraint.flag & CONSTRAINT_SPLINEIK_USE_BULGE_MAX != 0 {
                        let bulge_max = constraint.bulge_max.max(1.0);
                        let hard = bulge.min(bulge_max);
                        let range = bulge_max - 1.0;
                        let s = if range > 0.0 { 1.0 / range } else { 0.0 };
                        let soft = 1.0
                            + range * ((bulge - 1.0) * s).atan() / std::f32::consts::FRAC_PI_2;
                        bulge = hard + (soft - hard) * constraint.bulge_smooth;
                    }
                    if bulge < 1.0 && constraint.flag & CONSTRAINT_SPLINEIK_USE_BULGE_MIN != 0 {
                        let bulge_min = constraint.bulge_min.clamp(0.0, 1.0);
                        let hard = bulge.max(bulge_min);
                        let range = 1.0 - bulge_min;
                        let s = if range > 0.0 { 1.0 / range } else { 0.0 };
                        let soft = 1.0
                            - range * ((1.0 - bulge) * s).atan() / std::f32::consts::FRAC_PI_2;
                        bulge = hard + (soft - hard) * constraint.bulge_smooth;
                    }
                    bulge.sqrt()
                } else {
                    1.0
                };
                pose_mat[0] = scale(pose_mat[0], final_scale);
                pose_mat[2] = scale(pose_mat[2], final_scale);
            }
            _ => {}
        }
    }
    if constraint.flag & CONSTRAINT_SPLINEIK_NO_CURVERAD == 0 {
        pose_mat[0] = scale(pose_mat[0], radius);
        pose_mat[2] = scale(pose_mat[2], radius);
    }
    // Blend scaling by influence.
    let blend = constraint.enforce * tail_blend_fac;
    for c in 0..3 {
        for r in 0..3 {
            pose_mat[c][r] = base_pose_mat[c][r] + (pose_mat[c][r] - base_pose_mat[c][r]) * blend;
        }
    }
    // Location.
    if constraint.flag & CONSTRAINT_SPLINEIK_NO_ROOT != 0 {
        pose_head = orig_head;
    } else if constraint.enforce < 1.0 {
        if (index as i32) < tree.chainlen - 1 {
            pose_head = orig_head;
        } else {
            pose_head = lerp3(orig_head, pose_head, constraint.enforce);
        }
    }
    for c in 0..3 {
        for r in 0..3 {
            channel.pose_mat[c][r] = pose_mat[c][r];
        }
    }
    channel.pose_mat[3] = [pose_head[0], pose_head[1], pose_head[2], 1.0];
    channel.pose_head = pose_head;
    let orig_tail = mat4_transform_direction(state.locrot_offset, channel.pose_tail);
    pose_where_is_bone_tail(channel);
    state.locrot_offset[3] = {
        let d = sub(channel.pose_tail, orig_tail);
        [d[0], d[1], d[2], 1.0]
    };
    channel.flag |= POSE_DONE;
}

/// Upstream `splineik_execute_tree` / `BKE_splineik_execute_tree`.
/// `pose_where_is_bone` hook computes the standard pose first (roll control).
pub fn bke_splineik_execute_tree(
    channels: &mut [PoseChannel],
    tree: &SplineIkTree,
    curve: Option<&CurveCache>,
    curve_object_to_world: Mat4,
    world_to_object: Mat4,
    pose_where_is_bone: &mut dyn FnMut(&mut [PoseChannel], usize),
) {
    for i in (0..tree.chain.len()).rev() {
        pose_where_is_bone(channels, tree.chain[i]);
    }
    let constraint = match channels[tree.constraint_channel].splineik.clone() {
        Some(c) => c,
        None => return,
    };
    if let Some(mut state) = splineik_evaluate_init(tree, &constraint, curve) {
        let curve = curve.unwrap();
        for i in (0..tree.chain.len()).rev() {
            let channel_index = tree.chain[i];
            // Split borrow: evaluate on a cloned channel, write back.
            let mut channel = channels[channel_index].clone();
            splineik_evaluate_bone(
                tree,
                &constraint,
                curve,
                curve_object_to_world,
                world_to_object,
                &mut channel,
                i,
                &mut state,
            );
            channels[channel_index] = channel;
        }
    }
}

// ---- depsgraph pose evaluation callbacks -------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct PoseEval {
    pub channels: Vec<PoseChannel>,
    pub chan_array: Vec<usize>,
    pub rest_position: bool,
    pub has_edit_bones: bool,
    pub object_to_world: Mat4,
    pub world_to_object: Mat4,
}

impl PoseEval {
    pub fn pchan_index_rebuild(&mut self) {
        self.chan_array = (0..self.channels.len()).collect();
    }
    fn channel_indexed(&self, pchan_index: usize) -> usize {
        self.chan_array[pchan_index]
    }

    /// Upstream `BKE_pose_eval_init`.
    pub fn eval_init(&mut self) {
        self.world_to_object = mat4_inverse(self.object_to_world);
        for channel in &mut self.channels {
            channel.flag &= !(POSE_DONE | POSE_CHAIN | POSE_IKTREE | POSE_IKSPLINE);
            if channel.bone_segments <= 1 {
                channel.bbone_cache_valid = false;
            }
        }
    }

    /// Upstream `BKE_pose_eval_init_ik`: returns spline-IK trees; standard
    /// IK tree construction is the caller's hook.
    pub fn eval_init_ik(
        &mut self,
        ik_init_hook: &mut dyn FnMut(&mut [PoseChannel]),
    ) -> Vec<SplineIkTree> {
        if self.rest_position {
            return Vec::new();
        }
        ik_init_hook(&mut self.channels);
        bke_pose_splineik_init_tree(&mut self.channels)
    }

    /// Upstream `BKE_pose_eval_bone`.
    pub fn eval_bone(
        &mut self,
        pchan_index: usize,
        pose_where_is_bone: &mut dyn FnMut(&mut [PoseChannel], usize),
    ) {
        if self.has_edit_bones {
            return;
        }
        let index = self.channel_indexed(pchan_index);
        if self.rest_position {
            let channel = &mut self.channels[index];
            channel.pose_mat = channel.arm_mat;
            channel.pose_head = [channel.arm_mat[3][0], channel.arm_mat[3][1], channel.arm_mat[3][2]];
            pose_where_is_bone_tail(channel);
        } else if !self.channels[index].has_constraints
            && self.channels[index].flag & (POSE_IKTREE | POSE_IKSPLINE) == 0
            && self.channels[index].flag & POSE_DONE == 0
        {
            pose_where_is_bone(&mut self.channels, index);
        }
    }

    /// Upstream `BKE_pose_constraints_evaluate`.
    pub fn constraints_evaluate(
        &mut self,
        pchan_index: usize,
        pose_where_is_bone: &mut dyn FnMut(&mut [PoseChannel], usize),
    ) {
        if self.has_edit_bones || self.rest_position {
            return;
        }
        let index = self.channel_indexed(pchan_index);
        if self.channels[index].flag & (POSE_IKTREE | POSE_IKSPLINE) == 0
            && self.channels[index].flag & POSE_DONE == 0
        {
            pose_where_is_bone(&mut self.channels, index);
        }
    }

    /// Upstream `BKE_pose_bone_done`: chan_mat + deform dual quaternion,
    /// optional flush to the original channel.
    pub fn bone_done(&mut self, pchan_index: usize, orig: Option<&mut PoseChannel>) {
        if self.has_edit_bones {
            return;
        }
        let index = self.channel_indexed(pchan_index);
        let channel = &mut self.channels[index];
        channel.chan_mat = mat4_mul(channel.pose_mat, mat4_inverse(channel.arm_mat));
        if channel.bone_flag & BONE_NO_DEFORM == 0 {
            channel.deform_dual_quat = mat4_to_dquat(channel.arm_mat, channel.chan_mat);
        }
        if let Some(orig) = orig {
            orig.pose_mat = channel.pose_mat;
            orig.chan_mat = channel.chan_mat;
            orig.pose_head = [channel.pose_mat[3][0], channel.pose_mat[3][1], channel.pose_mat[3][2]];
            orig.constinv = channel.constinv;
            orig.pose_tail = channel.pose_tail;
            orig.constflag = channel.constflag;
            if channel.bone_segments <= 1 {
                orig.bbone_cache_valid = false;
            }
        }
    }

    /// Upstream `BKE_pose_eval_bbone_segments` (cache compute is a hook).
    pub fn eval_bbone_segments(
        &mut self,
        pchan_index: usize,
        compute_hook: &mut dyn FnMut(&mut PoseChannel),
    ) {
        if self.has_edit_bones {
            return;
        }
        let index = self.channel_indexed(pchan_index);
        if self.channels[index].bone_segments > 1 {
            compute_hook(&mut self.channels[index]);
            self.channels[index].bbone_cache_valid = true;
        }
    }

    /// Upstream `BKE_pose_iktree_evaluate` (solver is a hook).
    pub fn iktree_evaluate(
        &mut self,
        rootchan_index: usize,
        ik_execute_hook: &mut dyn FnMut(&mut [PoseChannel], usize),
    ) {
        if self.has_edit_bones || self.rest_position {
            return;
        }
        let index = self.channel_indexed(rootchan_index);
        ik_execute_hook(&mut self.channels, index);
    }

    /// Upstream `BKE_pose_splineik_evaluate`.
    pub fn splineik_evaluate(
        &mut self,
        tree: &SplineIkTree,
        curve: Option<&CurveCache>,
        curve_object_to_world: Mat4,
        pose_where_is_bone: &mut dyn FnMut(&mut [PoseChannel], usize),
    ) {
        if self.has_edit_bones || self.rest_position {
            return;
        }
        let world_to_object = self.world_to_object;
        bke_splineik_execute_tree(
            &mut self.channels,
            tree,
            curve,
            curve_object_to_world,
            world_to_object,
            pose_where_is_bone,
        );
    }

    pub fn eval_done(&self) {}
    /// Upstream `BKE_pose_eval_cleanup` (IK release is a hook).
    pub fn eval_cleanup(&mut self, ik_release_hook: &mut dyn FnMut(&mut [PoseChannel])) {
        ik_release_hook(&mut self.channels);
    }
}

/// Dual quaternion from rest + deform matrices (upstream `mat4_to_dquat`).
pub fn mat4_to_dquat(rest_mat: Mat4, deform_mat: Mat4) -> [f32; 8] {
    let full = mat4_mul(deform_mat, rest_mat);
    let mut rot = mat3_from_mat4(full);
    for c in 0..3 {
        rot[c] = normalize(rot[c]);
    }
    let trace = rot[0][0] + rot[1][1] + rot[2][2];
    let qr = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [0.25 * s, (rot[1][2] - rot[2][1]) / s, (rot[2][0] - rot[0][2]) / s, (rot[0][1] - rot[1][0]) / s]
    } else if rot[0][0] > rot[1][1] && rot[0][0] > rot[2][2] {
        let s = (1.0 + rot[0][0] - rot[1][1] - rot[2][2]).max(0.0).sqrt() * 2.0;
        [(rot[1][2] - rot[2][1]) / s, 0.25 * s, (rot[1][0] + rot[0][1]) / s, (rot[2][0] + rot[0][2]) / s]
    } else if rot[1][1] > rot[2][2] {
        let s = (1.0 + rot[1][1] - rot[0][0] - rot[2][2]).max(0.0).sqrt() * 2.0;
        [(rot[2][0] - rot[0][2]) / s, (rot[1][0] + rot[0][1]) / s, 0.25 * s, (rot[2][1] + rot[1][2]) / s]
    } else {
        let s = (1.0 + rot[2][2] - rot[0][0] - rot[1][1]).max(0.0).sqrt() * 2.0;
        [(rot[0][1] - rot[1][0]) / s, (rot[2][0] + rot[0][2]) / s, (rot[2][1] + rot[1][2]) / s, 0.25 * s]
    };
    let qlen = (qr[0] * qr[0] + qr[1] * qr[1] + qr[2] * qr[2] + qr[3] * qr[3]).sqrt();
    let qr = if qlen == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { [qr[0] / qlen, qr[1] / qlen, qr[2] / qlen, qr[3] / qlen] };
    let t = [full[3][0], full[3][1], full[3][2]];
    // qd = 0.5 * (0,t) * qr
    let qd = [
        -0.5 * (t[0] * qr[1] + t[1] * qr[2] + t[2] * qr[3]),
        0.5 * (t[0] * qr[0] + t[1] * qr[3] - t[2] * qr[2]),
        0.5 * (-t[0] * qr[3] + t[1] * qr[0] + t[2] * qr[1]),
        0.5 * (t[0] * qr[2] - t[1] * qr[1] + t[2] * qr[0]),
    ];
    [qr[0], qr[1], qr[2], qr[3], qd[0], qd[1], qd[2], qd[3]]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight_curve() -> CurveCache {
        CurveCache::new(
            (0..=10)
                .map(|i| CurvePoint { co: [0.0, i as f32 * 0.2, 0.0], radius: 1.0 })
                .collect(),
            false,
        )
    }

    #[test]
    fn binding_even_and_proportional() {
        let mut channels = vec![
            PoseChannel { name: "root".into(), bone_length: 1.0, ..Default::default() },
            PoseChannel {
                name: "tip".into(),
                parent: Some(0),
                bone_length: 3.0,
                constflag: PCHAN_HAS_SPLINEIK,
                splineik: Some(SplineIkConstraint { chainlen: 2, ..Default::default() }),
                ..Default::default()
            },
        ];
        let trees = bke_pose_splineik_init_tree(&mut channels);
        assert_eq!(trees.len(), 1);
        // Tip bone is 3/4 of total: points = [1, 0.25, 0].
        assert!((trees[0].points[1] - 0.25).abs() < 1e-6);
        assert!((trees[0].points[2]).abs() < 1e-6);
        assert!(channels[0].flag & POSE_IKSPLINE != 0);
    }

    #[test]
    fn splineik_fits_straight_curve() {
        let curve = straight_curve(); // length 2 along +Y
        let mut channels = vec![
            PoseChannel {
                name: "root".into(),
                bone_length: 1.0,
                pose_head: [0.0, 0.0, 0.0],
                pose_tail: [0.0, 1.0, 0.0],
                ..Default::default()
            },
            PoseChannel {
                name: "tip".into(),
                parent: Some(0),
                bone_length: 1.0,
                pose_head: [0.0, 1.0, 0.0],
                pose_tail: [0.0, 2.0, 0.0],
                constflag: PCHAN_HAS_SPLINEIK,
                splineik: Some(SplineIkConstraint { chainlen: 2, ..Default::default() }),
                ..Default::default()
            },
        ];
        let trees = bke_pose_splineik_init_tree(&mut channels);
        bke_splineik_execute_tree(
            &mut channels,
            &trees[0],
            Some(&curve),
            mat4_identity(),
            mat4_identity(),
            &mut |_, _| {},
        );
        assert!(len(sub(channels[0].pose_head, [0.0, 0.0, 0.0])) < 1e-5);
        assert!(len(sub(channels[1].pose_head, [0.0, 1.0, 0.0])) < 1e-5);
        assert!(len(sub(channels[1].pose_tail, [0.0, 2.0, 0.0])) < 1e-5);
    }

    #[test]
    fn tail_on_spline_preserves_length() {
        let curve = straight_curve();
        let (_, tail, pos, _) = position_tail_on_spline(&curve, [0.0, 0.0, 0.0], 0.5, 0, 0.25);
        assert!((len(tail) - 0.5).abs() < 1e-4, "{tail:?}");
        assert!((pos - 0.25).abs() < 1e-4);
    }

    #[test]
    fn pose_eval_callbacks() {
        let mut eval = PoseEval {
            channels: vec![PoseChannel::default()],
            object_to_world: mat4_identity(),
            world_to_object: mat4_identity(),
            ..Default::default()
        };
        eval.pchan_index_rebuild();
        eval.eval_init();
        let mut called = false;
        eval.eval_bone(0, &mut |channels, i| {
            called = true;
            channels[i].flag |= POSE_DONE;
        });
        assert!(called);
        eval.bone_done(0, None);
        assert!((eval.channels[0].chan_mat[0][0] - 1.0).abs() < 1e-6);
    }
}
