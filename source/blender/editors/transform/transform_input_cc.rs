//! Rust equivalent of Blender `transform_input.cc`: mouse-input modes that
//! turn cursor motion into transform values (vector, spring, angle,
//! trackball, horizontal/vertical ratio/absolute, custom ratio), precision
//! scaling, virtual mouse accumulation and help-line selection.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_input.cc";
pub const ORIGINAL_LINES: u32 = 553;
pub const STATUS: &str = "written-partial: sequencer slide cursor helpers reduced to frame math on stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum MouseInputMode {
    #[default]
    None = 0,
    Vector,
    Spring,
    SpringFlip,
    SpringDelta,
    Angle,
    AngleSpring,
    Trackball,
    HorizontalRatio,
    HorizontalAbsolute,
    VerticalRatio,
    VerticalAbsolute,
    CustomRatio,
    CustomRatioFlip,
    Error,
    ErrorDash,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Helpline {
    #[default]
    None = 0,
    Spring = 1,
    Angle = 2,
    HArrow = 3,
    VArrow = 4,
    CArrow = 5,
    Trackball = 6,
    Error = 7,
    ErrorDash = 8,
}

#[derive(Clone, Copy, Debug)]
pub struct MouseInput {
    pub mode: MouseInputMode,
    pub imval: [f64; 2],
    pub center: [f64; 2],
    pub factor: f64,
    pub precision_factor: f64,
    pub precision: bool,
    pub angle: f64,
    pub angle_mval_prev: [f64; 2],
    /// Custom points: [x1, y1, x2, y2] defining the ratio axis.
    pub custom_points: [i32; 4],
    pub use_custom_points: bool,
    pub use_virtual_mval: bool,
    pub virtual_prev: [f64; 2],
    pub virtual_accum: [f64; 2],
}
impl Default for MouseInput {
    fn default() -> Self {
        Self {
            mode: MouseInputMode::None,
            imval: [0.0; 2],
            center: [0.0; 2],
            factor: 1.0,
            precision_factor: 0.1,
            precision: false,
            angle: 0.0,
            angle_mval_prev: [0.0; 2],
            custom_points: [0; 4],
            use_custom_points: false,
            use_virtual_mval: false,
            virtual_prev: [0.0; 2],
            virtual_accum: [0.0; 2],
        }
    }
}

fn len2(v: [f64; 2]) -> f64 { (v[0] * v[0] + v[1] * v[1]).sqrt() }
fn sub2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] { [a[0] - b[0], a[1] - b[1]] }

/// Signed smallest angle from direction `a` to `b`, in (-pi, pi].
pub fn angle_normalized(a: [f64; 2], b: [f64; 2]) -> f64 {
    let cross = a[0] * b[1] - a[1] * b[0];
    let dot = a[0] * b[0] + a[1] * b[1];
    cross.atan2(dot)
}

pub fn input_vector(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    let d = sub2(mval, mi.imval);
    output[0] = d[0] * mi.factor;
    output[1] = d[1] * mi.factor;
}
pub fn input_spring(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    let d = sub2(mval, mi.center);
    output[0] = len2(d) / mi.factor;
}
pub fn input_spring_flip(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    // Sign flips when the cursor crosses to the opposite side of center
    // relative to the initial mouse position.
    let d = sub2(mval, mi.center);
    let di = sub2(mi.imval, mi.center);
    let sign = if d[0] * di[0] + d[1] * di[1] < 0.0 { -1.0 } else { 1.0 };
    output[0] = sign * len2(d) / mi.factor;
}
pub fn input_spring_delta(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    output[0] = (len2(sub2(mval, mi.center)) - len2(sub2(mi.imval, mi.center))) / mi.factor;
}
pub fn input_trackball(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    let d = sub2(mval, mi.imval);
    output[0] = d[0] * mi.factor;
    output[1] = d[1] * mi.factor;
}
pub fn input_horizontal_ratio(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    let denom = mi.imval[0] - mi.center[0];
    output[0] = if denom.abs() > f64::EPSILON {
        (mval[0] - mi.center[0]) / denom
    } else {
        1.0
    };
}
pub fn input_horizontal_absolute(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    output[0] = (mval[0] - mi.imval[0]) * mi.factor;
}
pub fn input_vertical_ratio(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    let denom = mi.imval[1] - mi.center[1];
    output[0] = if denom.abs() > f64::EPSILON {
        (mval[1] - mi.center[1]) / denom
    } else {
        1.0
    };
}
pub fn input_vertical_absolute(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    output[0] = (mval[1] - mi.imval[1]) * mi.factor;
}

fn custom_axis(mi: &MouseInput) -> ([f64; 2], [f64; 2]) {
    let p1 = [mi.custom_points[0] as f64, mi.custom_points[1] as f64];
    let p2 = [mi.custom_points[2] as f64, mi.custom_points[3] as f64];
    (p1, sub2(p2, p1))
}
pub fn input_custom_ratio(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    let (p1, axis) = custom_axis(mi);
    let axis_len2 = axis[0] * axis[0] + axis[1] * axis[1];
    if axis_len2 <= f64::EPSILON {
        output[0] = 1.0;
        return;
    }
    let proj = |p: [f64; 2]| ((p[0] - p1[0]) * axis[0] + (p[1] - p1[1]) * axis[1]) / axis_len2;
    let denom = proj(mi.imval);
    output[0] = if denom.abs() > f64::EPSILON { proj(mval) / denom } else { 1.0 };
}
pub fn input_custom_ratio_flip(mi: &MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    input_custom_ratio(mi, mval, output);
    if output[0] < 0.0 {
        output[0] = -output[0];
    }
}

pub fn input_angle(mi: &mut MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    let dir_prev = sub2(mi.angle_mval_prev, mi.center);
    let dir_curr = sub2(mval, mi.center);
    if len2(dir_prev) > f64::EPSILON && len2(dir_curr) > f64::EPSILON {
        let dphi = angle_normalized(dir_prev, dir_curr);
        mi.angle += dphi * if mi.precision { mi.precision_factor } else { 1.0 };
    }
    mi.angle_mval_prev = mval;
    output[0] = mi.angle;
}
pub fn input_angle_spring(mi: &mut MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    input_angle(mi, mval, output);
    output[1] = len2(sub2(mval, mi.center)) / mi.factor.max(f64::EPSILON);
}

pub fn set_custom_points(mi: &mut MouseInput, points: [i32; 4]) {
    mi.custom_points = points;
    mi.use_custom_points = true;
}
pub fn set_custom_points_from_direction(mi: &mut MouseInput, center: [f64; 2], dir: [f64; 2]) {
    let len = len2(dir).max(1.0);
    let end = [center[0] + dir[0] / len * 100.0, center[1] + dir[1] / len * 100.0];
    set_custom_points(mi, [center[0] as i32, center[1] as i32, end[0] as i32, end[1] as i32]);
}

pub fn transform_input_reset(mi: &mut MouseInput, mval: [f64; 2]) {
    mi.imval = mval;
    mi.angle = 0.0;
    mi.angle_mval_prev = mval;
    mi.virtual_prev = mval;
    mi.virtual_accum = [0.0; 2];
}

/// Initialize mouse input: factor is the initial distance from center
/// (guarded against zero), precision state recorded.
pub fn init_mouse_input(mi: &mut MouseInput, center: [f64; 2], mval: [f64; 2], precision: bool) {
    mi.center = center;
    mi.imval = mval;
    mi.precision = precision;
    mi.factor = len2(sub2(mval, center));
    if mi.factor == 0.0 {
        mi.factor = 1.0;
    }
    mi.angle = 0.0;
    mi.angle_mval_prev = mval;
}

pub fn calc_spring_factor(mi: &MouseInput, mval: [f64; 2]) -> f64 {
    len2(sub2(mval, mi.center)) / mi.factor.max(f64::EPSILON)
}

/// Sequencer slide: cursor frame from mouse x through the view mapping.
pub fn transform_seq_slide_cursor_get(mouse_x: f64, x_to_frame: impl Fn(f64) -> f64) -> f64 {
    x_to_frame(mouse_x)
}
pub fn transform_seq_slide_strip_cursor_get(strip_start: f64, strip_end: f64, cursor_frame: f64) -> f64 {
    cursor_frame.clamp(strip_start, strip_end)
}

/// Select mode: sets help-line and per-mode precision factor / factor scale.
pub fn init_mouse_input_mode(mi: &mut MouseInput, mode: MouseInputMode) -> Helpline {
    mi.mode = mode;
    mi.precision_factor = 1.0 / 10.0;
    match mode {
        MouseInputMode::None => Helpline::None,
        MouseInputMode::Vector => Helpline::None,
        MouseInputMode::Spring | MouseInputMode::SpringFlip | MouseInputMode::SpringDelta => Helpline::Spring,
        MouseInputMode::Angle => {
            mi.precision_factor = 1.0 / 30.0;
            mi.angle = 0.0;
            mi.angle_mval_prev = mi.imval;
            Helpline::Angle
        }
        MouseInputMode::AngleSpring => {
            mi.precision_factor = 1.0 / 30.0;
            Helpline::Angle
        }
        MouseInputMode::Trackball => {
            mi.precision_factor = 1.0 / 30.0;
            mi.factor = 0.01;
            Helpline::Trackball
        }
        MouseInputMode::HorizontalRatio | MouseInputMode::HorizontalAbsolute => Helpline::HArrow,
        MouseInputMode::VerticalRatio | MouseInputMode::VerticalAbsolute => Helpline::VArrow,
        MouseInputMode::CustomRatio | MouseInputMode::CustomRatioFlip => Helpline::CArrow,
        MouseInputMode::Error => Helpline::Error,
        MouseInputMode::ErrorDash => Helpline::ErrorDash,
    }
}

/// Whether the OS cursor is hidden because the help-line replaces it.
pub fn cursor_hidden_for_helpline(h: Helpline) -> bool {
    matches!(h, Helpline::Spring | Helpline::Angle | Helpline::Trackball)
}

pub type InputPostFn = fn(&mut [f64; 4]);
pub fn set_input_post_fct(slot: &mut Option<InputPostFn>, f: Option<InputPostFn>) {
    *slot = f;
}

pub fn apply_mouse_input(mi: &mut MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    match mi.mode {
        MouseInputMode::None | MouseInputMode::Error | MouseInputMode::ErrorDash => {}
        MouseInputMode::Vector => input_vector(mi, mval, output),
        MouseInputMode::Spring => input_spring(mi, mval, output),
        MouseInputMode::SpringFlip => input_spring_flip(mi, mval, output),
        MouseInputMode::SpringDelta => input_spring_delta(mi, mval, output),
        MouseInputMode::Angle => input_angle(mi, mval, output),
        MouseInputMode::AngleSpring => input_angle_spring(mi, mval, output),
        MouseInputMode::Trackball => input_trackball(mi, mval, output),
        MouseInputMode::HorizontalRatio => input_horizontal_ratio(mi, mval, output),
        MouseInputMode::HorizontalAbsolute => input_horizontal_absolute(mi, mval, output),
        MouseInputMode::VerticalRatio => input_vertical_ratio(mi, mval, output),
        MouseInputMode::VerticalAbsolute => input_vertical_absolute(mi, mval, output),
        MouseInputMode::CustomRatio => input_custom_ratio(mi, mval, output),
        MouseInputMode::CustomRatioFlip => input_custom_ratio_flip(mi, mval, output),
    }
}

/// Update with precision scaling and virtual-mouse accumulation: in
/// precision mode cursor deltas shrink by `precision_factor`; virtual mval
/// accumulates deltas so wrapping/precision do not lose motion.
pub fn transform_input_update(mi: &mut MouseInput, mval: [f64; 2], output: &mut [f64; 4]) {
    let effective = if mi.use_virtual_mval {
        let mut delta = sub2(mval, mi.virtual_prev);
        if mi.precision {
            delta = [delta[0] * mi.precision_factor, delta[1] * mi.precision_factor];
        }
        mi.virtual_accum = [mi.virtual_accum[0] + delta[0], mi.virtual_accum[1] + delta[1]];
        mi.virtual_prev = mval;
        [mi.imval[0] + mi.virtual_accum[0], mi.imval[1] + mi.virtual_accum[1]]
    } else if mi.precision && mi.mode != MouseInputMode::Angle {
        [
            mi.imval[0] + (mval[0] - mi.imval[0]) * mi.precision_factor,
            mi.imval[1] + (mval[1] - mi.imval[1]) * mi.precision_factor,
        ]
    } else {
        mval
    };
    apply_mouse_input(mi, effective, output);
}

pub fn transform_input_virtual_mval_reset(mi: &mut MouseInput, mval: [f64; 2]) {
    mi.virtual_prev = mval;
    mi.virtual_accum = [0.0; 2];
    mi.angle = 0.0;
    mi.angle_mval_prev = mval;
}

/// Scale the spring factor (e.g. after view zoom during modal).
pub fn transform_input_scale_factor(mi: &mut MouseInput, fac: f64) {
    mi.factor *= fac;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spring_ratio_and_flip() {
        let mut mi = MouseInput::default();
        init_mouse_input(&mut mi, [0.0, 0.0], [10.0, 0.0], false);
        init_mouse_input_mode(&mut mi, MouseInputMode::Spring);
        let mut out = [0.0; 4];
        apply_mouse_input(&mut mi, [20.0, 0.0], &mut out);
        assert!((out[0] - 2.0).abs() < 1e-9);
        init_mouse_input_mode(&mut mi, MouseInputMode::SpringFlip);
        apply_mouse_input(&mut mi, [-20.0, 0.0], &mut out);
        assert!((out[0] + 2.0).abs() < 1e-9);
    }
    #[test]
    fn angle_accumulates_quarter_turns() {
        let mut mi = MouseInput::default();
        init_mouse_input(&mut mi, [0.0, 0.0], [1.0, 0.0], false);
        assert_eq!(init_mouse_input_mode(&mut mi, MouseInputMode::Angle), Helpline::Angle);
        let mut out = [0.0; 4];
        apply_mouse_input(&mut mi, [0.0, 1.0], &mut out);
        assert!((out[0] - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        apply_mouse_input(&mut mi, [-1.0, 0.0], &mut out);
        assert!((out[0] - std::f64::consts::PI).abs() < 1e-9);
    }
    #[test]
    fn precision_shrinks_vector() {
        let mut mi = MouseInput::default();
        init_mouse_input(&mut mi, [0.0, 0.0], [0.0, 0.0], true);
        mi.factor = 1.0;
        init_mouse_input_mode(&mut mi, MouseInputMode::Vector);
        let mut out = [0.0; 4];
        transform_input_update(&mut mi, [100.0, 0.0], &mut out);
        assert!((out[0] - 10.0).abs() < 1e-9);
    }
    #[test]
    fn custom_ratio_along_axis() {
        let mut mi = MouseInput::default();
        init_mouse_input(&mut mi, [0.0, 0.0], [10.0, 10.0], false);
        set_custom_points(&mut mi, [0, 0, 10, 10]);
        init_mouse_input_mode(&mut mi, MouseInputMode::CustomRatio);
        let mut out = [0.0; 4];
        apply_mouse_input(&mut mi, [20.0, 20.0], &mut out);
        assert!((out[0] - 2.0).abs() < 1e-9);
    }
}
