//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/action_mirror.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Flipping an action across the armature X axis using the rest pose:
//! per pose channel, transform F-Curves are evaluated (modifiers off) at
//! every rounded keyed frame, composed into a matrix, conjugated by the
//! X-flip in pose space, decomposed back into the (possibly mirrored) bone's
//! space, and written back as a delta on existing keyframes only. Afterwards
//! `pose.bones["..."]` RNA paths and tagged group names swap sides.
//! Omissions: F-Curve evaluation is linear between keys (upstream evaluates
//! the full Bezier curve); Euler orders other than XYZ decompose through
//! XYZ; handle recalculation after the flip is a no-op on the linear model;
//! slot auto-assignment is the caller's slot index.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/action_mirror.cc";
pub const ORIGINAL_LINES: u32 = 488;
pub const STATUS: &str = "written-partial";

pub const ROT_MODE_AXISANGLE: i32 = -1;
pub const ROT_MODE_QUAT: i32 = 0;
pub const ROT_MODE_XYZ: i32 = 1;

/// Column-major 4x4, Blender convention: `m[col][row]`, translation in
/// `m[3][0..3]`.
pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

/// General 4x4 inverse (adjugate); `None` when singular. Upstream
/// `invert_m4_m4` assumes a valid rest-pose matrix.
fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    // Work in row-major scratch for readability.
    let a: [[f32; 4]; 4] = std::array::from_fn(|row| std::array::from_fn(|col| m[col][row]));
    let det3 = |x: [[f32; 3]; 3]| {
        x[0][0] * (x[1][1] * x[2][2] - x[1][2] * x[2][1])
            - x[0][1] * (x[1][0] * x[2][2] - x[1][2] * x[2][0])
            + x[0][2] * (x[1][0] * x[2][1] - x[1][1] * x[2][0])
    };
    let minor = |skip_row: usize, skip_col: usize| {
        let mut x = [[0.0f32; 3]; 3];
        let (mut r, mut c) = (0, 0);
        for row in 0..4 {
            if row == skip_row {
                continue;
            }
            for col in 0..4 {
                if col == skip_col {
                    continue;
                }
                x[r][c] = a[row][col];
                c += 1;
            }
            r += 1;
            c = 0;
        }
        det3(x)
    };
    let mut cofactors = [[0.0f32; 4]; 4];
    for row in 0..4 {
        for col in 0..4 {
            let sign = if (row + col) % 2 == 0 { 1.0 } else { -1.0 };
            cofactors[row][col] = sign * minor(row, col);
        }
    }
    let det: f32 = (0..4).map(|col| a[0][col] * cofactors[0][col]).sum();
    if det.abs() < 1e-12 {
        return None;
    }
    // Inverse = transposed cofactors / det, back to column-major.
    Some(std::array::from_fn(|col| {
        std::array::from_fn(|row| cofactors[col][row] / det)
    }))
}

/// One keyframe: left handle, key, right handle as (frame, value) pairs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 2]; 3],
}

impl BezTriple {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { vec: [[frame - 1.0, value], [frame, value], [frame + 1.0, value]] }
    }
    pub fn frame(&self) -> f32 {
        self.vec[1][0]
    }
    pub fn value(&self) -> f32 {
        self.vec[1][1]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub keys: Vec<BezTriple>,
    pub group: Option<String>,
}

impl FCurve {
    pub fn new(rna_path: impl Into<String>, array_index: i32, keys: Vec<BezTriple>) -> Self {
        Self { rna_path: rna_path.into(), array_index, keys, group: None }
    }

    /// Curve value at `frame`, modifiers ignored (upstream forces
    /// `FCURVE_MOD_OFF`); linear between keys in this port.
    pub fn evaluate(&self, frame: f32) -> f32 {
        let Some(first) = self.keys.first() else { return 0.0 };
        if frame <= first.frame() {
            return first.value();
        }
        for pair in self.keys.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if frame <= b.frame() {
                let span = b.frame() - a.frame();
                if span == 0.0 {
                    return b.value();
                }
                return a.value() + (b.value() - a.value()) * (frame - a.frame()) / span;
            }
        }
        self.keys.last().map_or(0.0, BezTriple::value)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActionGroup {
    pub name: String,
    pub flag: i32,
}

pub const AGRP_TEMP: i32 = 1 << 30;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub fcurves: Vec<FCurve>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    pub slots: Vec<Slot>,
    pub groups: Vec<ActionGroup>,
}

/// Pose channel transform state plus its bone's rest matrix.
#[derive(Clone, Debug, PartialEq)]
pub struct PoseChannel {
    pub name: String,
    pub loc: [f32; 3],
    pub eul: [f32; 3],
    /// w-first.
    pub quat: [f32; 4],
    pub rot_axis: [f32; 3],
    pub rot_angle: f32,
    pub scale: [f32; 3],
    pub rotmode: i32,
    /// Bone rest matrix in armature space (`Bone::arm_mat`).
    pub arm_mat: Mat4,
}

impl PoseChannel {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            loc: [0.0; 3],
            eul: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            rot_axis: [0.0, 1.0, 0.0],
            rot_angle: 0.0,
            scale: [1.0; 3],
            rotmode: ROT_MODE_QUAT,
            arm_mat: MAT4_IDENTITY,
        }
    }
}

fn quat_to_mat3(q: [f32; 4]) -> [[f32; 3]; 3] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    let [w, x, y, z] = if len == 0.0 { [1.0, 0.0, 0.0, 0.0] } else {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    };
    // Columns of the rotation matrix.
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

fn mat3_to_quat(m: &[[f32; 3]; 3]) -> [f32; 4] {
    // m[col][row]; trace uses the diagonal.
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m[1][2] - m[2][1]) / s, (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [(m[1][2] - m[2][1]) / s, s / 4.0, (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[2][0] - m[0][2]) / s, (m[1][0] + m[0][1]) / s, s / 4.0, (m[2][1] + m[1][2]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[0][1] - m[1][0]) / s, (m[2][0] + m[0][2]) / s, (m[2][1] + m[1][2]) / s, s / 4.0]
    };
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { [q[0] / len, q[1] / len, q[2] / len, q[3] / len] }
}

fn euler_xyz_to_quat(eul: [f32; 3]) -> [f32; 4] {
    let (sx, cx) = ((eul[0] / 2.0).sin(), (eul[0] / 2.0).cos());
    let (sy, cy) = ((eul[1] / 2.0).sin(), (eul[1] / 2.0).cos());
    let (sz, cz) = ((eul[2] / 2.0).sin(), (eul[2] / 2.0).cos());
    // R = Rz * Ry * Rx (Blender XYZ intrinsic order).
    [
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ]
}

fn quat_to_euler_xyz(q: [f32; 4]) -> [f32; 3] {
    let m = quat_to_mat3(q);
    // m[col][row]; R[row][col] = m[col][row].
    let sy = (-m[2][0]).clamp(-1.0, 1.0);
    let y = sy.asin();
    if y.cos().abs() > 1e-6 {
        [m[2][1].atan2(m[2][2]), y, m[1][0].atan2(m[0][0])]
    } else {
        [(-m[1][2]).atan2(m[1][1]), y, 0.0]
    }
}

fn axis_angle_to_quat(axis: [f32; 3], angle: f32) -> [f32; 4] {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let s = (angle / 2.0).sin() / len;
    [(angle / 2.0).cos(), axis[0] * s, axis[1] * s, axis[2] * s]
}

fn channel_quat(pchan: &PoseChannel) -> [f32; 4] {
    match pchan.rotmode {
        ROT_MODE_QUAT => pchan.quat,
        ROT_MODE_AXISANGLE => axis_angle_to_quat(pchan.rot_axis, pchan.rot_angle),
        _ => euler_xyz_to_quat(pchan.eul),
    }
}

/// `BKE_pchan_to_mat4` (without bone-length scaling): loc * rot * scale.
fn pchan_to_mat4(pchan: &PoseChannel) -> Mat4 {
    let rot = quat_to_mat3(channel_quat(pchan));
    let mut out = MAT4_IDENTITY;
    for col in 0..3 {
        for row in 0..3 {
            out[col][row] = rot[col][row] * pchan.scale[col];
        }
    }
    out[3][0] = pchan.loc[0];
    out[3][1] = pchan.loc[1];
    out[3][2] = pchan.loc[2];
    out
}

/// `BKE_pchan_apply_mat4`: decompose into loc/scale and the rotation
/// representation selected by `rotmode`; other representations keep their
/// previous values (their write-back delta is then ~0 at keyed frames).
fn pchan_apply_mat4(pchan: &mut PoseChannel, mat: &Mat4) {
    pchan.loc = [mat[3][0], mat[3][1], mat[3][2]];
    let mut rot = [[0.0f32; 3]; 3];
    for col in 0..3 {
        let len = (mat[col][0] * mat[col][0]
            + mat[col][1] * mat[col][1]
            + mat[col][2] * mat[col][2])
            .sqrt();
        pchan.scale[col] = len;
        let inv = if len == 0.0 { 0.0 } else { 1.0 / len };
        for row in 0..3 {
            rot[col][row] = mat[col][row] * inv;
        }
    }
    let quat = mat3_to_quat(&rot);
    match pchan.rotmode {
        ROT_MODE_QUAT => pchan.quat = quat,
        ROT_MODE_AXISANGLE => {
            let angle = 2.0 * quat[0].clamp(-1.0, 1.0).acos();
            let s = (angle / 2.0).sin();
            pchan.rot_angle = angle;
            if s.abs() > 1e-6 {
                pchan.rot_axis = [quat[1] / s, quat[2] / s, quat[3] / s];
            }
        }
        _ => pchan.eul = quat_to_euler_xyz(quat),
    }
}

/// `BLI_string_flip_side_name(name, strip_number=false)`: swap L/R markers —
/// separator+letter suffix, letter+separator prefix, or a leading/trailing
/// left/right word (case pattern preserved); a trailing `.###` number is
/// kept. Names shorter than 3 chars never flip.
pub fn flip_side_name(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() < 3 {
        return name.to_owned();
    }
    let is_sep = |c: char| matches!(c, '.' | ' ' | '-' | '_');
    // Split off a trailing .### number extension.
    let (mut body, number) = if chars[chars.len() - 1].is_ascii_digit() {
        match name.rfind('.') {
            Some(dot) if name[dot + 1..].chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                (name[..dot].to_owned(), name[dot..].to_owned())
            }
            _ => (name.to_owned(), String::new()),
        }
    } else {
        (name.to_owned(), String::new())
    };
    let body_chars: Vec<char> = body.chars().collect();
    let len = body_chars.len();

    // Separator + l/r/L/R suffix.
    if len > 1 && is_sep(body_chars[len - 2]) {
        let replacement = match body_chars[len - 1] {
            'l' => Some('r'),
            'r' => Some('l'),
            'L' => Some('R'),
            'R' => Some('L'),
            _ => None,
        };
        if let Some(replacement) = replacement {
            body.truncate(body.len() - body_chars[len - 1].len_utf8());
            body.push(replacement);
            return format!("{body}{number}");
        }
    }
    // l/r/L/R + separator prefix.
    if len > 1 && is_sep(body_chars[1]) {
        let replacement = match body_chars[0] {
            'l' => Some('r'),
            'r' => Some('l'),
            'L' => Some('R'),
            'R' => Some('L'),
            _ => None,
        };
        if let Some(replacement) = replacement {
            let rest: String = body_chars[1..].iter().collect();
            return format!("{replacement}{rest}{number}");
        }
    }
    // Leading/trailing left/right word.
    if len > 5 {
        let lower = body.to_ascii_lowercase();
        for (word, swapped_lower, swapped_title, swapped_upper) in [
            ("right", "left", "Left", "LEFT"),
            ("left", "right", "Right", "RIGHT"),
        ] {
            let at_start = lower.starts_with(word);
            let at_end = lower.ends_with(word);
            if at_start || at_end {
                let start = if at_start { 0 } else { body.len() - word.len() };
                let original = &body[start..start + word.len()];
                let mut original_chars = original.chars();
                let first = original_chars.next().unwrap_or(' ');
                let second = original_chars.next().unwrap_or(' ');
                let replacement = if first.is_ascii_lowercase() {
                    swapped_lower
                } else if second.is_ascii_uppercase() {
                    swapped_upper
                } else {
                    swapped_title
                };
                return format!(
                    "{}{}{}{}",
                    &body[..start],
                    replacement,
                    &body[start + word.len()..],
                    number
                );
            }
        }
    }
    format!("{body}{number}")
}

/// Escape a bone name for embedding in `pose.bones["..."]` (`BLI_str_escape`).
pub fn escape_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Inverse of [`escape_name`]; `None` when the escaped form is incomplete
/// (trailing backslash), matching `BLI_str_unescape_ex` reporting.
pub fn unescape_name(escaped: &str) -> Option<String> {
    let mut out = String::with_capacity(escaped.len());
    let mut chars = escaped.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            out.push(chars.next()?);
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// Sorted, de-duplicated rounded keyed frames over `fcurves`
/// (`BKE_fcurves_calc_keyed_frames`).
fn keyed_frames(fcurves: &[&FCurve]) -> Vec<f32> {
    let mut frames: Vec<f32> = fcurves
        .iter()
        .flat_map(|fcu| fcu.keys.iter().map(|key| key.frame().round()))
        .collect();
    frames.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    frames.dedup();
    frames
}

/// Which transform component an F-Curve slot feeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Channel {
    Loc(usize),
    Eul(usize),
    Quat(usize),
    RotAxis(usize),
    RotAngle,
    Scale(usize),
    RotMode,
}

fn channel_value(pchan: &PoseChannel, channel: Channel) -> f32 {
    match channel {
        Channel::Loc(i) => pchan.loc[i],
        Channel::Eul(i) => pchan.eul[i],
        Channel::Quat(i) => pchan.quat[i],
        Channel::RotAxis(i) => pchan.rot_axis[i],
        Channel::RotAngle => pchan.rot_angle,
        Channel::Scale(i) => pchan.scale[i],
        Channel::RotMode => pchan.rotmode as f32,
    }
}

fn set_channel_value(pchan: &mut PoseChannel, channel: Channel, value: f32) {
    match channel {
        Channel::Loc(i) => pchan.loc[i] = value,
        Channel::Eul(i) => pchan.eul[i] = value,
        Channel::Quat(i) => pchan.quat[i] = value,
        Channel::RotAxis(i) => pchan.rot_axis[i] = value,
        Channel::RotAngle => pchan.rot_angle = value,
        Channel::Scale(i) => pchan.scale[i] = value,
        Channel::RotMode => pchan.rotmode = (value + 0.5).floor() as i32,
    }
}

/// The (path suffix, array index) -> channel table `action_flip_pchan`
/// looks up for every pose channel.
fn transform_channels() -> Vec<(&'static str, i32, Channel)> {
    let mut table = Vec::new();
    for i in 0..3 {
        table.push((".location", i as i32, Channel::Loc(i)));
    }
    for i in 0..3 {
        table.push((".rotation_euler", i as i32, Channel::Eul(i)));
    }
    for i in 0..4 {
        table.push((".rotation_quaternion", i as i32, Channel::Quat(i)));
    }
    for i in 0..3 {
        table.push((".rotation_axis_angle", i as i32, Channel::RotAxis(i)));
    }
    table.push((".rotation_axis_angle", 3, Channel::RotAngle));
    for i in 0..3 {
        table.push((".scale", i as i32, Channel::Scale(i)));
    }
    table.push((".rotation_mode", 0, Channel::RotMode));
    table
}

/// Flip one pose channel's keyframes within `fcurves` (the slot's curves).
/// `pose` supplies rest matrices and fallback values for unkeyed components.
fn flip_pchan(fcurves: &mut [FCurve], pose: &[PoseChannel], pchan: &PoseChannel) {
    let prefix = format!("pose.bones[\"{}\"]", escape_name(&pchan.name));
    // (channel, fcurve index) pairs that exist and have keys.
    let mut assigned: Vec<(Channel, usize)> = Vec::new();
    for (suffix, array_index, channel) in transform_channels() {
        let path = format!("{prefix}{suffix}");
        if let Some(index) = fcurves
            .iter()
            .position(|fcu| fcu.rna_path == path && fcu.array_index == array_index)
        {
            if !fcurves[index].keys.is_empty() {
                assigned.push((channel, index));
            }
        }
    }
    if assigned.is_empty() {
        return;
    }

    let curve_refs: Vec<&FCurve> = assigned.iter().map(|&(_, i)| &fcurves[i]).collect();
    let frames = keyed_frames(&curve_refs);

    // Evaluated values and keyframe index per channel per frame.
    let mut evals: HashMap<Channel, Vec<f32>> = HashMap::new();
    let mut key_at: HashMap<Channel, Vec<Option<usize>>> = HashMap::new();
    for &(channel, index) in &assigned {
        let fcu = &fcurves[index];
        evals.insert(channel, frames.iter().map(|&f| fcu.evaluate(f)).collect());
        key_at.insert(
            channel,
            frames
                .iter()
                .map(|&f| fcu.keys.iter().position(|key| key.frame().round() == f))
                .collect(),
        );
    }

    let mut flip_mtx = MAT4_IDENTITY;
    flip_mtx[0][0] = -1.0;

    let flipped_name = flip_side_name(&pchan.name);
    let pchan_flip = if flipped_name != pchan.name {
        pose.iter().find(|other| other.name == flipped_name)
    } else {
        None
    };
    let target_arm = pchan_flip.map_or(&pchan.arm_mat, |other| &other.arm_mat);
    let Some(arm_mat_inv) = mat4_invert(target_arm) else { return };

    // Deltas to apply per (fcurve index, key index), gathered first so the
    // evaluation above is not disturbed.
    let mut deltas: Vec<(usize, usize, f32)> = Vec::new();
    for (frame_index, _frame) in frames.iter().enumerate() {
        let mut temp = pchan.clone();
        for &(channel, _) in &assigned {
            let value = evals[&channel][frame_index];
            set_channel_value(&mut temp, channel, value);
        }
        let mut chan_mat = pchan_to_mat4(&temp);
        chan_mat = mat4_mul(&pchan.arm_mat, &chan_mat);
        chan_mat = mat4_mul(&chan_mat, &flip_mtx);
        chan_mat = mat4_mul(&flip_mtx, &chan_mat);
        chan_mat = mat4_mul(&arm_mat_inv, &chan_mat);

        // Rest X axis orthogonal to world X and no mirrored bone: the flip
        // degenerates to a 180-degree Y rotation; flip Z as well.
        let dot_x = pchan.arm_mat[0][0];
        if pchan_flip.is_none() && dot_x.abs() <= 1e-6 {
            let extra: Mat4 = [
                [-1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, -1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            chan_mat = mat4_mul(&extra, &chan_mat);
        }

        pchan_apply_mat4(&mut temp, &chan_mat);

        for &(channel, index) in &assigned {
            if channel == Channel::RotMode {
                continue; // Not transformable, never written back.
            }
            if let Some(key_index) = key_at[&channel][frame_index] {
                let old = fcurves[index].keys[key_index].value();
                deltas.push((index, key_index, channel_value(&temp, channel) - old));
            }
        }
    }

    for (index, key_index, delta) in deltas {
        let key = &mut fcurves[index].keys[key_index];
        key.vec[0][1] += delta;
        key.vec[1][1] += delta;
        key.vec[2][1] += delta;
    }
}

/// `action_flip_pchan_rna_paths`: swap sides in every `pose.bones["..."]`
/// path, then rename the groups those curves belong to.
fn flip_rna_paths(action: &mut Action) {
    const PREFIX: &str = "pose.bones[\"";
    for group in &mut action.groups {
        group.flag &= !AGRP_TEMP;
    }
    let mut tagged_groups: HashSet<String> = HashSet::new();
    for slot in &mut action.slots {
        for fcu in &mut slot.fcurves {
            let Some(rest) = fcu.rna_path.strip_prefix(PREFIX) else { continue };
            // Find the closing unescaped quote.
            let mut escaped_name = String::new();
            let mut chars = rest.chars().peekable();
            let mut closed = false;
            while let Some(c) = chars.next() {
                if c == '\\' {
                    escaped_name.push(c);
                    if let Some(next) = chars.next() {
                        escaped_name.push(next);
                    }
                } else if c == '"' {
                    closed = true;
                    break;
                } else {
                    escaped_name.push(c);
                }
            }
            if !closed {
                continue; // Malformed path, upstream skips it too.
            }
            let Some(name) = unescape_name(&escaped_name) else { continue };
            let flipped = flip_side_name(&name);
            if flipped != name {
                let suffix: String = chars.collect();
                fcu.rna_path = format!("{PREFIX}{}\"{suffix}", escape_name(&flipped));
                if let Some(group) = &fcu.group {
                    tagged_groups.insert(group.clone());
                }
            }
        }
    }
    for group in &mut action.groups {
        if tagged_groups.contains(&group.name) {
            let flipped = flip_side_name(&group.name);
            if flipped != group.name {
                group.name = flipped;
            }
        }
        group.flag &= !AGRP_TEMP;
    }
}

/// `BKE_action_flip_with_pose`: flip each distinct slot once (objects sharing
/// a slot do not flip it twice), then swap RNA path sides. `objects` pairs a
/// slot index with that object's pose channels. Empty actions do nothing.
pub fn action_flip_with_pose(action: &mut Action, objects: &[(usize, &[PoseChannel])]) {
    if action.slots.is_empty() {
        return;
    }
    let mut flipped_slots: HashSet<usize> = HashSet::new();
    for &(slot_index, pose) in objects {
        if slot_index >= action.slots.len() || !flipped_slots.insert(slot_index) {
            continue;
        }
        // Clone the pose list so channel lookup by flipped name is stable
        // while curves mutate.
        let pose_owned: Vec<PoseChannel> = pose.to_vec();
        for pchan in &pose_owned {
            flip_pchan(&mut action.slots[slot_index].fcurves, &pose_owned, pchan);
        }
    }
    flip_rna_paths(action);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flip_side_name_rules() {
        assert_eq!(flip_side_name("Arm.L"), "Arm.R");
        assert_eq!(flip_side_name("Arm_R.001"), "Arm_L.001");
        assert_eq!(flip_side_name("L_Arm"), "R_Arm");
        assert_eq!(flip_side_name("LeftArm"), "RightArm");
        assert_eq!(flip_side_name("armRIGHT"), "armLEFT");
        assert_eq!(flip_side_name("Spine"), "Spine");
        assert_eq!(flip_side_name(".L"), ".L"); // Too short upstream.
    }

    #[test]
    fn flip_mirrors_location_and_swaps_paths() {
        let mut action = Action {
            slots: vec![Slot {
                fcurves: vec![
                    FCurve::new(
                        "pose.bones[\"Arm.L\"].location",
                        0,
                        vec![BezTriple::new(1.0, 2.0), BezTriple::new(10.0, 4.0)],
                    ),
                    FCurve::new(
                        "pose.bones[\"Arm.R\"].location",
                        0,
                        vec![BezTriple::new(1.0, -2.0), BezTriple::new(10.0, -4.0)],
                    ),
                ],
            }],
            groups: vec![ActionGroup { name: "Arm.L".to_owned(), flag: 0 }],
        };
        action.slots[0].fcurves[0].group = Some("Arm.L".to_owned());
        let pose = vec![PoseChannel::new("Arm.L"), PoseChannel::new("Arm.R")];
        action_flip_with_pose(&mut action, &[(0, &pose)]);
        // Identity rest pose: x location negates, then paths swap sides, so
        // the curve now named Arm.R carries the flipped Arm.L values.
        let curves = &action.slots[0].fcurves;
        assert_eq!(curves[0].rna_path, "pose.bones[\"Arm.R\"].location");
        assert!((curves[0].keys[0].value() - -2.0).abs() < 1e-5);
        assert!((curves[0].keys[1].value() - -4.0).abs() < 1e-5);
        assert_eq!(curves[1].rna_path, "pose.bones[\"Arm.L\"].location");
        assert!((curves[1].keys[0].value() - 2.0).abs() < 1e-5);
        assert_eq!(action.groups[0].name, "Arm.R");
    }

    #[test]
    fn shared_slot_flips_once_and_empty_action_is_noop() {
        let mut action = Action {
            slots: vec![Slot {
                fcurves: vec![FCurve::new(
                    "pose.bones[\"Arm.L\"].location",
                    0,
                    vec![BezTriple::new(1.0, 3.0)],
                )],
            }],
            groups: Vec::new(),
        };
        let pose = vec![PoseChannel::new("Arm.L")];
        action_flip_with_pose(&mut action, &[(0, &pose), (0, &pose)]);
        assert!((action.slots[0].fcurves[0].keys[0].value() - -3.0).abs() < 1e-5);

        let mut empty = Action::default();
        action_flip_with_pose(&mut empty, &[(0, &pose)]);
        assert!(empty.slots.is_empty());
    }
}
