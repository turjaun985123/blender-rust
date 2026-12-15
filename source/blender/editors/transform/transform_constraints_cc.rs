//! Rust conversion of `transform_constraints.cc`.
//!
//! Axis/plane constraints for transform: projection matrices, numeric-input
//! remapping, view-aware axis projection, snapping an axis to edges/faces,
//! applying constraints to vectors/sizes/rotations, constraint setup
//! (global/local/user/axis-matrix), nearest-axis picking and draw geometry.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_constraints.cc";
pub const ORIGINAL_LINES: u32 = 1271;
pub const STATUS: &str = "written-partial: GPU line drawing returned as geometry; orientation lookup is a caller hook";

pub mod con {
    pub const APPLY: i32 = 1 << 0;
    pub const AXIS0: i32 = 1 << 1;
    pub const AXIS1: i32 = 1 << 2;
    pub const AXIS2: i32 = 1 << 3;
    pub const SELECT: i32 = 1 << 4;
    pub const USER: i32 = 1 << 5;
}
pub const T_NULL_ONE: i32 = 1 << 3;
pub const T_2D_EDIT: i32 = 1 << 8;
pub const DRAWLIGHT: i32 = 1;
pub const CONSTRAIN_EPSILON: f32 = 0.0001;

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const UNIT_M3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn len(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}
pub fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l > 0.0 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        a
    }
}
pub fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// Matrix columns are basis vectors (Blender convention).
pub fn mul_m3_v3(m: Mat3, v: Vec3) -> Vec3 {
    add(add(scale(m[0], v[0]), scale(m[1], v[1])), scale(m[2], v[2]))
}
pub fn mul_m3_m3(a: Mat3, b: Mat3) -> Mat3 {
    [mul_m3_v3(a, b[0]), mul_m3_v3(a, b[1]), mul_m3_v3(a, b[2])]
}
pub fn transpose_m3(m: Mat3) -> Mat3 {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}
pub fn project_v3(a: Vec3, onto: Vec3) -> Vec3 {
    let d = dot(onto, onto);
    if d == 0.0 {
        [0.0; 3]
    } else {
        scale(onto, dot(a, onto) / d)
    }
}

#[derive(Clone, Debug)]
pub struct TransCon {
    pub mode: i32,
    pub mtx: Mat3,
    pub imtx: Mat3,
    pub center: Vec3,
}

impl Default for TransCon {
    fn default() -> Self {
        Self { mode: 0, mtx: UNIT_M3, imtx: UNIT_M3, center: [0.0; 3] }
    }
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub con: TransCon,
    pub spacemtx: Mat3,
    pub spacemtx_inv: Mat3,
    pub center_global: Vec3,
    pub viewinv: [Vec3; 4],
    pub is_view3d: bool,
    pub is_2d: bool,
    pub text: String,
    pub prop_size: f32,
    pub draw_constraint: bool,
    pub orientation_name: String,
    pub orientation_mtx: Mat3,
    pub local_mtx: Mat3,
    pub axis_mtx: Mat3,
    pub mouse_dir: Vec3,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            flag: 0,
            con: TransCon::default(),
            spacemtx: UNIT_M3,
            spacemtx_inv: UNIT_M3,
            center_global: [0.0; 3],
            viewinv: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 10.0]],
            is_view3d: true,
            is_2d: false,
            text: String::new(),
            prop_size: 1.0,
            draw_constraint: false,
            orientation_name: "Global".into(),
            orientation_mtx: UNIT_M3,
            local_mtx: UNIT_M3,
            axis_mtx: UNIT_M3,
            mouse_dir: [1.0, 0.0, 0.0],
        }
    }
}

pub fn get_constraint_space_dimension(t: &TransInfo) -> i32 {
    if t.con.mode & con::APPLY == 0 {
        return if t.is_2d { 2 } else { 3 };
    }
    [con::AXIS0, con::AXIS1, con::AXIS2]
        .iter()
        .filter(|b| t.con.mode & **b != 0)
        .count() as i32
}

pub fn constraint_mode_to_index(t: &TransInfo) -> i32 {
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) != 0 {
            return i;
        }
    }
    -1
}

pub fn constraint_mode_to_char(t: &TransInfo) -> char {
    match constraint_mode_to_index(t) {
        0 => 'X',
        1 => 'Y',
        2 => 'Z',
        _ => ' ',
    }
}

pub fn is_lock_constraint(t: &TransInfo) -> bool {
    // A plane constraint (two axes) locks the remaining axis.
    t.con.mode & con::APPLY != 0 && get_constraint_space_dimension(t) == 2
}

pub fn projection_matrix_calc(t: &TransInfo) -> Mat3 {
    let mut pmtx = UNIT_M3;
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) == 0 {
            pmtx[i] = [0.0; 3];
        }
    }
    mul_m3_m3(t.spacemtx, mul_m3_m3(pmtx, t.spacemtx_inv))
}

pub fn constraint_plane_normal_calc(t: &TransInfo) -> Vec3 {
    let mut vecs: Vec<Vec3> = Vec::new();
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) != 0 {
            vecs.push(t.spacemtx[i]);
            if vecs.len() == 2 {
                break;
            }
        }
    }
    if vecs.len() == 2 {
        normalize(cross(vecs[0], vecs[1]))
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// Remap typed numeric values onto the constrained axes.
pub fn constraint_num_input(t: &TransInfo, vec: &mut Vec3) {
    let mode = t.con.mode;
    if mode & con::APPLY == 0 {
        return;
    }
    let nval = if t.flag & T_NULL_ONE != 0 { 1.0 } else { 0.0 };
    let dims = get_constraint_space_dimension(t);
    if dims == 2 {
        let axis = mode & (con::AXIS0 | con::AXIS1 | con::AXIS2);
        if axis == con::AXIS0 | con::AXIS1 {
            vec[2] = nval;
        } else if axis == con::AXIS1 | con::AXIS2 {
            vec[2] = vec[1];
            vec[1] = vec[0];
            vec[0] = nval;
        } else if axis == con::AXIS0 | con::AXIS2 {
            vec[2] = vec[1];
            vec[1] = nval;
        }
    } else if dims == 1 {
        if mode & con::AXIS0 != 0 {
            vec[1] = nval;
            vec[2] = nval;
        } else if mode & con::AXIS1 != 0 {
            vec[1] = vec[0];
            vec[0] = nval;
            vec[2] = nval;
        } else if mode & con::AXIS2 != 0 {
            vec[2] = vec[0];
            vec[0] = nval;
            vec[1] = nval;
        }
    }
}

pub fn view_axis_correct_center(t: &TransInfo, center: &mut Vec3) {
    if !t.is_view3d {
        return;
    }
    let min_dist = 1.0f32;
    let mut dir = sub(*center, t.viewinv[3]);
    if dot(dir, t.viewinv[2]) < 0.0 {
        dir = scale(dir, -1.0);
    }
    dir = project_v3(dir, t.viewinv[2]);
    let l = len(dir);
    if l < min_dist {
        let diff = scale(normalize(t.viewinv[2]), min_dist - l);
        *center = sub(*center, diff);
    }
}

fn angle_v3v3(a: Vec3, b: Vec3) -> f32 {
    let d = (dot(normalize(a), normalize(b))).clamp(-1.0, 1.0);
    d.acos()
}

/// Project mouse motion `input` onto a constraint axis, view-aware.
pub fn axis_projection(t: &TransInfo, axis: Vec3, input: Vec3) -> Vec3 {
    if len(input) == 0.0 {
        return [0.0; 3];
    }
    let mut center = t.center_global;
    view_axis_correct_center(t, &mut center);
    let mut angle = angle_v3v3(axis, t.viewinv[2]).abs();
    if angle > std::f32::consts::FRAC_PI_2 {
        angle = std::f32::consts::PI - angle;
    }
    if angle < 5.0f32.to_radians() {
        // View-parallel axis: vertical motion drives it, quadratically.
        let vec = project_v3(input, t.viewinv[1]);
        let mut factor = dot(t.viewinv[1], vec) * 2.0;
        factor = if factor < 0.0 { -factor * factor } else { factor * factor };
        return scale(normalize(axis), -factor);
    }
    // General case: closest point parameter along the axis line for the
    // mouse ray through center+input.
    let norm_center = normalize(sub(t.viewinv[3], center));
    let plane = cross(norm_center, axis);
    let vec = sub(input, project_v3(input, plane));
    let v = add(vec, center);
    let norm = normalize(sub(t.viewinv[3], v));
    let factor = dot(normalize(axis), norm);
    if 1.0 - factor.abs() < 0.0002 {
        return scale(axis, if factor > 0.0 { 1e9 } else { -1e9 });
    }
    // Ray-ray closest parameter (axis line vs view ray).
    let (p1, d1, p2, d2) = (center, normalize(axis), v, norm);
    let r = sub(p1, p2);
    let a = dot(d1, d1);
    let b = dot(d1, d2);
    let c = dot(d2, d2);
    let d = dot(d1, r);
    let e = dot(d2, r);
    let denom = a * c - b * b;
    if denom.abs() < 1e-12 {
        return project_v3(input, axis);
    }
    let mul = (b * e - c * d) / denom;
    scale(normalize(axis), mul)
}

pub fn is_plane_projection_view_aligned(t: &TransInfo, plane_no: Vec3) -> bool {
    angle_v3v3(plane_no, t.viewinv[2]).abs() < 5.0f32.to_radians()
        || angle_v3v3(plane_no, t.viewinv[2]).abs() > std::f32::consts::PI - 5.0f32.to_radians()
}

pub fn plane_projection(t: &TransInfo, plane_no: Vec3, input: Vec3) -> Vec3 {
    if is_plane_projection_view_aligned(t, plane_no) {
        // Looking along the plane normal: motion maps directly.
        return sub(input, project_v3(input, plane_no));
    }
    sub(input, project_v3(input, plane_no))
}

/// Snap point on `axis` line (through center) nearest to an edge segment.
pub fn transform_constraint_snap_axis_to_edge(
    t: &TransInfo,
    axis: Vec3,
    edge: (Vec3, Vec3),
) -> Vec3 {
    let dir = normalize(axis);
    // Closest parameter between axis line and edge segment.
    let (p1, d1) = (t.center_global, dir);
    let (p2, d2raw) = (edge.0, sub(edge.1, edge.0));
    let seg_len = len(d2raw);
    let d2 = if seg_len > 0.0 { scale(d2raw, 1.0 / seg_len) } else { [0.0; 3] };
    let r = sub(p1, p2);
    let a = dot(d1, d1);
    let b = dot(d1, d2);
    let c = dot(d2, d2);
    let d = dot(d1, r);
    let e = dot(d2, r);
    let denom = a * c - b * b;
    let mul = if denom.abs() < 1e-12 {
        dot(sub(edge.0, p1), d1)
    } else {
        (b * e - c * d) / denom
    };
    add(p1, scale(d1, mul))
}

/// Intersection of the axis line with a face plane.
pub fn transform_constraint_snap_axis_to_face(
    t: &TransInfo,
    axis: Vec3,
    face_point: Vec3,
    face_normal: Vec3,
) -> Vec3 {
    let dir = normalize(axis);
    let denom = dot(dir, face_normal);
    if denom.abs() < CONSTRAIN_EPSILON {
        return t.center_global;
    }
    let mul = dot(sub(face_point, t.center_global), face_normal) / denom;
    add(t.center_global, scale(dir, mul))
}

fn transform_orientation_or_default(t: &TransInfo) -> Mat3 {
    if t.con.mode & con::USER != 0 {
        t.orientation_mtx
    } else {
        t.spacemtx
    }
}

/// Nearest point to `vec` inside the constraint space.
pub fn transform_constraint_get_nearest(t: &TransInfo, vec: Vec3) -> Vec3 {
    if t.con.mode & con::APPLY == 0 {
        return vec;
    }
    let mtx = transform_orientation_or_default(t);
    let inv = transpose_m3(mtx);
    let local = mul_m3_v3(inv, sub(vec, t.center_global));
    let mut clamped = [0.0; 3];
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) != 0 {
            clamped[i] = local[i];
        }
    }
    add(t.center_global, mul_m3_v3(mtx, clamped))
}

pub fn apply_axis_constraint_vec(t: &TransInfo, input: Vec3) -> Vec3 {
    if t.con.mode & con::APPLY == 0 {
        return input;
    }
    let dims = get_constraint_space_dimension(t);
    if dims == 1 {
        let axis = t.spacemtx[constraint_mode_to_index(t).max(0) as usize];
        axis_projection(t, axis, input)
    } else if dims == 2 {
        let plane_no = constraint_plane_normal_calc(t);
        plane_projection(t, plane_no, input)
    } else {
        input
    }
}

pub fn apply_object_constraint_vec(t: &TransInfo, input: Vec3) -> Vec3 {
    // Object-space variant: project in constraint matrix space.
    if t.con.mode & con::APPLY == 0 {
        return input;
    }
    let local = mul_m3_v3(t.con.imtx, input);
    let mut out = [0.0; 3];
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) != 0 {
            out[i] = local[i];
        }
    }
    mul_m3_v3(t.con.mtx, out)
}

pub fn apply_axis_constraint_size(t: &TransInfo, size: Vec3) -> Vec3 {
    if t.con.mode & con::APPLY == 0 {
        return size;
    }
    let mut out = [1.0; 3];
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) != 0 {
            out[i] = size[i];
        }
    }
    out
}

pub fn apply_object_constraint_size(t: &TransInfo, size: Vec3) -> Vec3 {
    apply_axis_constraint_size(t, size)
}

/// Rotation constraint: keep only the component around constrained axes.
pub fn constraints_rotation_impl(t: &TransInfo, axis_angle: Vec3) -> Vec3 {
    if t.con.mode & con::APPLY == 0 {
        return axis_angle;
    }
    let local = mul_m3_v3(transpose_m3(t.spacemtx), axis_angle);
    let mut out = [0.0; 3];
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) != 0 {
            out[i] = local[i];
        }
    }
    mul_m3_v3(t.spacemtx, out)
}

pub fn apply_axis_constraint_rot(t: &TransInfo, axis_angle: Vec3) -> Vec3 {
    constraints_rotation_impl(t, axis_angle)
}

pub fn apply_object_constraint_rot(t: &TransInfo, axis_angle: Vec3) -> Vec3 {
    if t.con.mode & con::APPLY == 0 {
        return axis_angle;
    }
    let local = mul_m3_v3(t.con.imtx, axis_angle);
    let mut out = [0.0; 3];
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) != 0 {
            out[i] = local[i];
        }
    }
    mul_m3_v3(t.con.mtx, out)
}

fn set_constraint_common(t: &mut TransInfo, mode: i32, text: &str, mtx: Mat3) {
    t.con.mode = mode | con::APPLY;
    t.con.mtx = mtx;
    t.con.imtx = transpose_m3(mtx);
    t.spacemtx = mtx;
    t.spacemtx_inv = transpose_m3(mtx);
    t.text = text.to_string();
    t.draw_constraint = true;
}

pub fn set_constraint(t: &mut TransInfo, mode: i32, text: &str) {
    set_constraint_common(t, mode, text, UNIT_M3);
}

pub fn set_axis_matrix_constraint(t: &mut TransInfo, mode: i32, text: &str) {
    let mtx = t.axis_mtx;
    set_constraint_common(t, mode, text, mtx);
}

pub fn set_local_constraint(t: &mut TransInfo, mode: i32, text: &str) {
    let mtx = t.local_mtx;
    set_constraint_common(t, mode, text, mtx);
}

pub fn set_user_constraint(t: &mut TransInfo, mode: i32, text: &str) {
    let mtx = t.orientation_mtx;
    let label = text.replace("%s", &t.orientation_name.clone());
    set_constraint_common(t, mode | con::USER, &label, mtx);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawLine {
    pub from: Vec3,
    pub to: Vec3,
    pub flags: i32,
}

pub fn draw_line(from: Vec3, to: Vec3, flags: i32) -> DrawLine {
    DrawLine { from, to, flags }
}

/// Constraint axis lines through the center (long lines both ways).
pub fn draw_constraint(t: &TransInfo) -> Vec<DrawLine> {
    if t.con.mode & con::APPLY == 0 {
        return Vec::new();
    }
    let extent = 1000.0;
    let mut lines = Vec::new();
    for i in 0..3 {
        if t.con.mode & (con::AXIS0 << i) != 0 {
            let dir = normalize(t.spacemtx[i]);
            lines.push(draw_line(
                sub(t.center_global, scale(dir, extent)),
                add(t.center_global, scale(dir, extent)),
                DRAWLIGHT,
            ));
        }
    }
    lines
}

pub fn draw_object_constraint(t: &TransInfo) -> Vec<DrawLine> {
    draw_constraint(t)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropCircle {
    pub center: Vec3,
    pub radius: f32,
}

pub fn draw_prop_circle(t: &TransInfo) -> Option<PropCircle> {
    if t.prop_size > 0.0 {
        Some(PropCircle { center: t.center_global, radius: t.prop_size })
    } else {
        None
    }
}

/// Two lines marking a 1D proportional range.
pub fn draw_prop_range(t: &TransInfo) -> Vec<DrawLine> {
    if get_constraint_space_dimension(t) != 1 {
        return Vec::new();
    }
    let axis = normalize(t.spacemtx[constraint_mode_to_index(t).max(0) as usize]);
    let offset = scale(axis, t.prop_size);
    vec![
        draw_line(sub(t.center_global, offset), t.center_global, 0),
        draw_line(t.center_global, add(t.center_global, offset), 0),
    ]
}

pub fn start_constraint(t: &mut TransInfo) {
    t.draw_constraint = t.con.mode & con::APPLY != 0;
}

pub fn stop_constraint(t: &mut TransInfo) {
    t.con.mode &= !con::APPLY;
    t.draw_constraint = false;
}

pub fn init_select_constraint(t: &mut TransInfo) {
    t.con.mode |= con::SELECT;
}

pub fn select_constraint(t: &mut TransInfo) {
    set_nearest_axis(t);
}

pub fn post_select_constraint(t: &mut TransInfo) {
    t.con.mode &= !con::SELECT;
}

fn set_nearest_axis_2d(t: &mut TransInfo) {
    let dir = t.mouse_dir;
    let axis = if dir[0].abs() >= dir[1].abs() { con::AXIS0 } else { con::AXIS1 };
    t.con.mode = (t.con.mode & !(con::AXIS0 | con::AXIS1 | con::AXIS2)) | axis | con::APPLY;
}

fn set_nearest_axis_3d(t: &mut TransInfo) {
    let dir = normalize(t.mouse_dir);
    let mut best = 0usize;
    let mut best_dot = -1.0f32;
    for i in 0..3 {
        let d = dot(dir, normalize(t.spacemtx[i])).abs();
        if d > best_dot {
            best_dot = d;
            best = i;
        }
    }
    t.con.mode =
        (t.con.mode & !(con::AXIS0 | con::AXIS1 | con::AXIS2)) | (con::AXIS0 << best) | con::APPLY;
}

pub fn set_nearest_axis(t: &mut TransInfo) {
    if t.is_2d || t.flag & T_2D_EDIT != 0 {
        set_nearest_axis_2d(t);
    } else {
        set_nearest_axis_3d(t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn num_input_remap() {
        let mut t = TransInfo::default();
        set_constraint(&mut t, con::AXIS1, "along Y");
        let mut v = [5.0, 9.0, 9.0];
        constraint_num_input(&t, &mut v);
        assert_eq!(v, [0.0, 5.0, 0.0]);
        assert_eq!(constraint_mode_to_char(&t), 'Y');
        assert_eq!(get_constraint_space_dimension(&t), 1);
    }

    #[test]
    fn plane_constraint_locks_and_nearest() {
        let mut t = TransInfo::default();
        set_constraint(&mut t, con::AXIS0 | con::AXIS1, "XY plane");
        assert!(is_lock_constraint(&t));
        assert_eq!(constraint_plane_normal_calc(&t), [0.0, 0.0, 1.0]);
        assert_eq!(
            transform_constraint_get_nearest(&t, [1.0, 2.0, 3.0]),
            [1.0, 2.0, 0.0]
        );
        let p = projection_matrix_calc(&t);
        assert_eq!(mul_m3_v3(p, [1.0, 2.0, 3.0]), [1.0, 2.0, 0.0]);
    }

    #[test]
    fn snap_axis_to_face_and_edge() {
        let t = TransInfo::default();
        let hit = transform_constraint_snap_axis_to_face(
            &t,
            [1.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        );
        assert_eq!(hit, [4.0, 0.0, 0.0]);
        let near = transform_constraint_snap_axis_to_edge(
            &t,
            [1.0, 0.0, 0.0],
            ([2.0, 1.0, 0.0], [2.0, -1.0, 0.0]),
        );
        assert!((near[0] - 2.0).abs() < 1e-5);
    }

    #[test]
    fn nearest_axis_pick_and_size() {
        let mut t = TransInfo { mouse_dir: [0.1, 0.9, 0.2], ..Default::default() };
        set_nearest_axis(&mut t);
        assert_eq!(constraint_mode_to_index(&t), 1);
        assert_eq!(apply_axis_constraint_size(&t, [2.0, 3.0, 4.0]), [1.0, 3.0, 1.0]);
        stop_constraint(&mut t);
        assert_eq!(t.con.mode & con::APPLY, 0);
    }
}
