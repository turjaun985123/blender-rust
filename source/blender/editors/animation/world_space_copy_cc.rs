//! World-space animation copy/paste: bake selected objects/bones'
//! world transforms over a frame range into clipboard F-Curves, then
//! paste onto (possibly different) elements by converting back
//! through their parent space. Depsgraph evaluation and constraint
//! handling are inputs/actions; matrix decomposition, baking,
//! cleaning and paste-offset logic are substantive.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/world_space_copy.cc";
pub const ORIGINAL_LINES: u32 = 1098;
pub const STATUS: &str = "written-partial: depsgraph evaluation, constraint stack and clipboard Action serialization recorded as inputs/actions";

pub type Mat4 = [[f32; 4]; 4]; // row-major, translation in [0..3][3]
pub fn identity4() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat_translation(m: &Mat4) -> [f32; 3] {
    [m[0][3], m[1][3], m[2][3]]
}
/// Inverse of an affine matrix (rotation/scale + translation).
pub fn mat_invert_affine(m: &Mat4) -> Option<Mat4> {
    // Invert 3x3 via adjugate.
    let a = [[m[0][0], m[0][1], m[0][2]],
             [m[1][0], m[1][1], m[1][2]],
             [m[2][0], m[2][1], m[2][2]]];
    let det = a[0][0]*(a[1][1]*a[2][2]-a[1][2]*a[2][1])
        - a[0][1]*(a[1][0]*a[2][2]-a[1][2]*a[2][0])
        + a[0][2]*(a[1][0]*a[2][1]-a[1][1]*a[2][0]);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let inv = [
        [(a[1][1]*a[2][2]-a[1][2]*a[2][1])*inv_det,
         (a[0][2]*a[2][1]-a[0][1]*a[2][2])*inv_det,
         (a[0][1]*a[1][2]-a[0][2]*a[1][1])*inv_det],
        [(a[1][2]*a[2][0]-a[1][0]*a[2][2])*inv_det,
         (a[0][0]*a[2][2]-a[0][2]*a[2][0])*inv_det,
         (a[0][2]*a[1][0]-a[0][0]*a[1][2])*inv_det],
        [(a[1][0]*a[2][1]-a[1][1]*a[2][0])*inv_det,
         (a[0][1]*a[2][0]-a[0][0]*a[2][1])*inv_det,
         (a[0][0]*a[1][1]-a[0][1]*a[1][0])*inv_det],
    ];
    let t = mat_translation(m);
    let mut out = identity4();
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = inv[i][j];
        }
        out[i][3] = -(inv[i][0]*t[0] + inv[i][1]*t[1] + inv[i][2]*t[2]);
    }
    Some(out)
}

pub type Quat = [f32; 4]; // w, x, y, z
pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
    if len < f32::EPSILON { [1.0,0.0,0.0,0.0] }
    else { [q[0]/len, q[1]/len, q[2]/len, q[3]/len] }
}
pub fn quat_from_matrix3(m: &[[f32; 3]; 3]) -> Quat {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m[2][1]-m[1][2])/s, (m[0][2]-m[2][0])/s, (m[1][0]-m[0][1])/s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [(m[2][1]-m[1][2])/s, s/4.0, (m[0][1]+m[1][0])/s, (m[0][2]+m[2][0])/s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[0][2]-m[2][0])/s, (m[0][1]+m[1][0])/s, s/4.0, (m[1][2]+m[2][1])/s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[1][0]-m[0][1])/s, (m[0][2]+m[2][0])/s, (m[1][2]+m[2][1])/s, s/4.0]
    };
    quat_normalize(q)
}
pub fn quat_to_matrix3(q: Quat) -> [[f32; 3]; 3] {
    let [w, x, y, z] = quat_normalize(q);
    [[1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w), 2.0*(x*z+y*w)],
     [2.0*(x*y+z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
     [2.0*(x*z-y*w), 2.0*(y*z+x*w), 1.0-2.0*(x*x+y*y)]]
}

/// Decomposed transform: location, quaternion rotation, scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub location: [f32; 3],
    pub rotation: Quat,
    pub scale: [f32; 3],
}
impl Transform {
    pub fn identity() -> Self {
        Self { location: [0.0; 3], rotation: [1.0,0.0,0.0,0.0], scale: [1.0; 3] }
    }
    pub fn from_matrix(m: &Mat4) -> Self {
        let mut scale = [0.0; 3];
        let mut rot = [[0.0; 3]; 3];
        for col in 0..3 {
            scale[col] = (m[0][col]*m[0][col] + m[1][col]*m[1][col]
                + m[2][col]*m[2][col]).sqrt();
            let inv = if scale[col] > f32::EPSILON { 1.0 / scale[col] } else { 0.0 };
            for row in 0..3 {
                rot[row][col] = m[row][col] * inv;
            }
        }
        // Negative determinant: flip one scale axis to keep rotation proper.
        let det = rot[0][0]*(rot[1][1]*rot[2][2]-rot[1][2]*rot[2][1])
            - rot[0][1]*(rot[1][0]*rot[2][2]-rot[1][2]*rot[2][0])
            + rot[0][2]*(rot[1][0]*rot[2][1]-rot[1][1]*rot[2][0]);
        if det < 0.0 {
            scale[0] = -scale[0];
            for row in 0..3 { rot[row][0] = -rot[row][0]; }
        }
        Self {
            location: mat_translation(m),
            rotation: quat_from_matrix3(&rot),
            scale,
        }
    }
    pub fn to_matrix(&self) -> Mat4 {
        let rot = quat_to_matrix3(self.rotation);
        let mut out = identity4();
        for row in 0..3 {
            for col in 0..3 {
                out[row][col] = rot[row][col] * self.scale[col];
            }
            out[row][3] = self.location[row];
        }
        out
    }
    /// Channel values in clipboard order: loc xyz, quat wxyz, scale xyz.
    pub fn channel_values(&self) -> [f32; 10] {
        [self.location[0], self.location[1], self.location[2],
         self.rotation[0], self.rotation[1], self.rotation[2], self.rotation[3],
         self.scale[0], self.scale[1], self.scale[2]]
    }
    pub fn from_channel_values(values: &[f32; 10]) -> Self {
        Self {
            location: [values[0], values[1], values[2]],
            rotation: quat_normalize([values[3], values[4], values[5], values[6]]),
            scale: [values[7], values[8], values[9]],
        }
    }
}

pub const CHANNEL_PATHS: [(&str, i32); 10] = [
    ("location", 0), ("location", 1), ("location", 2),
    ("rotation_quaternion", 0), ("rotation_quaternion", 1),
    ("rotation_quaternion", 2), ("rotation_quaternion", 3),
    ("scale", 0), ("scale", 1), ("scale", 2),
];

#[derive(Clone, Debug, PartialEq)]
pub struct PasteFCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub keys: Vec<(f32, f32)>, // (frame, value)
}
impl PasteFCurve {
    pub fn is_flat(&self, epsilon: f32) -> bool {
        match self.keys.first() {
            None => true,
            Some((_, first)) => self.keys.iter().all(|(_, v)| (v - first).abs() <= epsilon),
        }
    }
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        if frame <= self.keys[0].0 { return self.keys[0].1; }
        let last = self.keys[self.keys.len() - 1];
        if frame >= last.0 { return last.1; }
        for window in self.keys.windows(2) {
            let (a, b) = (window[0], window[1]);
            if frame >= a.0 && frame <= b.0 {
                let span = b.0 - a.0;
                return if span.abs() < f32::EPSILON { b.1 }
                       else { a.1 + (b.1 - a.1) * (frame - a.0) / span };
            }
        }
        last.1
    }
}

/// The 10 clipboard curves for one copied element.
#[derive(Clone, Debug, PartialEq)]
pub struct TransformFCurves {
    pub element_name: String,
    pub curves: Vec<PasteFCurve>,
}
impl TransformFCurves {
    pub fn transform_at(&self, frame: f32) -> Transform {
        let mut values = [0.0; 10];
        for (i, curve) in self.curves.iter().take(10).enumerate() {
            values[i] = curve.evaluate(frame);
        }
        Transform::from_channel_values(&values)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CopyRange {
    pub start_frame: i32,
    pub end_frame: i32,
    pub step: i32,
}
impl CopyRange {
    pub fn frames(&self) -> Vec<f32> {
        let step = self.step.max(1);
        let mut frames = Vec::new();
        let mut frame = self.start_frame;
        while frame <= self.end_frame {
            frames.push(frame as f32);
            frame += step;
        }
        if frames.last().map(|f| *f as i32) != Some(self.end_frame) {
            frames.push(self.end_frame as f32);
        }
        frames
    }
}

/// `matrix_to_fcurves` + `bake_fcurves`: sample world matrices over
/// the range. Quaternion sign continuity is enforced so interpolation
/// does not flip between neighbouring keys.
pub fn bake_fcurves(element_name: &str, range: CopyRange,
                    world_matrix_at: impl Fn(f32) -> Mat4) -> TransformFCurves {
    let mut curves: Vec<PasteFCurve> = CHANNEL_PATHS.iter().map(|(path, index)| {
        PasteFCurve { rna_path: path.to_string(), array_index: *index, keys: Vec::new() }
    }).collect();
    let mut prev_quat: Option<Quat> = None;
    for frame in range.frames() {
        let mut transform = Transform::from_matrix(&world_matrix_at(frame));
        if let Some(prev) = prev_quat {
            let dot = prev[0]*transform.rotation[0] + prev[1]*transform.rotation[1]
                + prev[2]*transform.rotation[2] + prev[3]*transform.rotation[3];
            if dot < 0.0 {
                transform.rotation = [-transform.rotation[0], -transform.rotation[1],
                                      -transform.rotation[2], -transform.rotation[3]];
            }
        }
        prev_quat = Some(transform.rotation);
        for (curve, value) in curves.iter_mut().zip(transform.channel_values()) {
            curve.keys.push((frame, value));
        }
    }
    TransformFCurves { element_name: element_name.to_string(), curves }
}

/// `clean_baked_fcurves`: drop interior keys on flat/linear stretches,
/// always keeping range endpoints.
pub fn clean_baked_fcurves(baked: &mut TransformFCurves, epsilon: f32) -> usize {
    let mut removed = 0;
    for curve in &mut baked.curves {
        if curve.keys.len() < 3 { continue; }
        let mut keep = vec![true; curve.keys.len()];
        for i in 1..curve.keys.len() - 1 {
            let (a, b, c) = (curve.keys[i-1], curve.keys[i], curve.keys[i+1]);
            let span = c.0 - a.0;
            let expected = if span.abs() < f32::EPSILON { a.1 }
                else { a.1 + (c.1 - a.1) * (b.0 - a.0) / span };
            if (b.1 - expected).abs() <= epsilon {
                keep[i] = false;
            }
        }
        let before = curve.keys.len();
        let mut idx = 0;
        curve.keys.retain(|_| { let k = keep[idx]; idx += 1; k });
        removed += before - curve.keys.len();
    }
    removed
}
pub fn is_fcurve_flat(curve: &PasteFCurve) -> bool {
    curve.is_flat(1e-6)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationPasteOffset {
    /// Paste at the copied frames.
    None,
    /// Paste so the first copied frame lands on the current frame.
    CurrentFrame,
    /// Offset by current frame minus copy-time current frame.
    Relative,
}
pub fn paste_frame_offset(offset: AnimationPasteOffset, first_copied: f32,
                          copy_current: f32, paste_current: f32) -> f32 {
    match offset {
        AnimationPasteOffset::None => 0.0,
        AnimationPasteOffset::CurrentFrame => paste_current - first_copied,
        AnimationPasteOffset::Relative => paste_current - copy_current,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WorldSpaceAction {
    EvaluateDepsgraphAtFrame { frame: f32 },
    WriteClipboardAction { elements: usize },
    ReadClipboardAction,
    TagDepsgraph { element: String },
    NotifyKeyframesChanged,
    Report { message: String },
}

/// Clipboard stand-in: baked curves per element plus copy metadata.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldSpaceClipboard {
    pub elements: Vec<TransformFCurves>,
    pub copy_current_frame: f32,
    pub first_frame: f32,
}
impl WorldSpaceClipboard {
    pub fn is_empty(&self) -> bool { self.elements.is_empty() }
}

/// `copy_world_space`: bake each selected element's world matrices.
pub fn copy_world_space(
    selected: &[String],
    range: CopyRange,
    current_frame: f32,
    world_matrix_at: impl Fn(&str, f32) -> Mat4,
) -> (WorldSpaceClipboard, Vec<WorldSpaceAction>) {
    let mut actions: Vec<WorldSpaceAction> = range.frames().into_iter()
        .map(|frame| WorldSpaceAction::EvaluateDepsgraphAtFrame { frame })
        .collect();
    let elements = selected.iter()
        .map(|name| bake_fcurves(name, range, |frame| world_matrix_at(name, frame)))
        .collect::<Vec<_>>();
    actions.push(WorldSpaceAction::WriteClipboardAction { elements: elements.len() });
    (WorldSpaceClipboard {
        elements,
        copy_current_frame: current_frame,
        first_frame: range.start_frame as f32,
    }, actions)
}

/// Parent/relation info needed to convert world -> local on paste.
#[derive(Clone, Debug, PartialEq)]
pub struct TransformableRelations {
    pub element_name: String,
    pub parent_name: Option<String>,
    pub has_constraints: bool,
    /// Parent world matrix at paste frames (identity if no parent).
    pub parent_world_at: Vec<(f32, Mat4)>,
    /// Rest/inverse-bind offset for bones (identity for objects).
    pub offset_matrix: Mat4,
}
impl TransformableRelations {
    pub fn parent_world(&self, frame: f32) -> Mat4 {
        self.parent_world_at.iter()
            .min_by(|a, b| (a.0 - frame).abs().partial_cmp(&(b.0 - frame).abs())
                .unwrap_or(std::cmp::Ordering::Equal))
            .map(|(_, m)| *m)
            .unwrap_or_else(identity4)
    }
}

/// `paste_world_space`: for each target, convert baked world
/// transforms into local loc/rot/scale keys. Targets map to clipboard
/// elements by order (selection order), as upstream.
pub fn paste_world_space(
    clipboard: &WorldSpaceClipboard,
    targets: &[TransformableRelations],
    offset: AnimationPasteOffset,
    current_frame: f32,
) -> (Vec<TransformFCurves>, Vec<WorldSpaceAction>) {
    let mut actions = vec![WorldSpaceAction::ReadClipboardAction];
    let shift = paste_frame_offset(offset, clipboard.first_frame,
                                   clipboard.copy_current_frame, current_frame);
    let mut result = Vec::new();
    for (target, source) in targets.iter().zip(clipboard.elements.iter()) {
        if target.has_constraints {
            actions.push(WorldSpaceAction::Report {
                message: format!("{} has constraints; world-space paste may not hold",
                                 target.element_name),
            });
        }
        // Collect the union of source key frames.
        let mut frames: Vec<f32> = source.curves.iter()
            .flat_map(|c| c.keys.iter().map(|k| k.0)).collect();
        frames.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        frames.dedup_by(|a, b| (*a - *b).abs() <= 0.001);
        let local = bake_fcurves(&target.element_name,
            CopyRange {
                start_frame: frames.first().copied().unwrap_or(0.0) as i32,
                end_frame: frames.last().copied().unwrap_or(0.0) as i32,
                step: 1,
            },
            |frame| {
                let world = source.transform_at(frame).to_matrix();
                let parent_inv = mat_invert_affine(&target.parent_world(frame))
                    .unwrap_or_else(identity4);
                let offset_inv = mat_invert_affine(&target.offset_matrix)
                    .unwrap_or_else(identity4);
                mat_mul(&offset_inv, &mat_mul(&parent_inv, &world))
            });
        // Shift keys by the paste offset.
        let mut local = local;
        if shift != 0.0 {
            for curve in &mut local.curves {
                for key in &mut curve.keys {
                    key.0 += shift;
                }
            }
        }
        clean_baked_fcurves(&mut local, 1e-6);
        actions.push(WorldSpaceAction::TagDepsgraph {
            element: target.element_name.clone(),
        });
        result.push(local);
    }
    if !result.is_empty() {
        actions.push(WorldSpaceAction::NotifyKeyframesChanged);
    }
    (result, actions)
}

/// Unique owner IDs among selected elements (`get_unique_ids`).
pub fn get_unique_ids(elements: &[(String, String)]) -> Vec<String> {
    // (element name, owner id name)
    let mut owners: Vec<String> = Vec::new();
    for (_, owner) in elements {
        if !owners.contains(owner) {
            owners.push(owner.clone());
        }
    }
    owners
}
/// Topological order: parents before children, for depsgraph-sorted
/// baking (`depsgraph_sorted_transformables`).
pub fn depsgraph_sorted_transformables(relations: &[TransformableRelations])
    -> Vec<String> {
    let mut sorted: Vec<String> = Vec::new();
    let mut remaining: Vec<&TransformableRelations> = relations.iter().collect();
    while !remaining.is_empty() {
        let mut progressed = false;
        remaining.retain(|rel| {
            let parent_done = match &rel.parent_name {
                None => true,
                Some(parent) => sorted.contains(parent)
                    || !relations.iter().any(|r| &r.element_name == parent),
            };
            if parent_done {
                sorted.push(rel.element_name.clone());
                progressed = true;
                false
            } else {
                true
            }
        });
        if !progressed {
            // Cycle: append the rest in given order.
            for rel in remaining.drain(..) {
                sorted.push(rel.element_name.clone());
            }
        }
    }
    sorted
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub register: bool,
    pub undo: bool,
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Copy World Space Range", idname: "ANIM_OT_world_space_copy",
        description: "Copy animation from selected elements to the clipboard",
        register: true, undo: false },
    OperatorDef { name: "Paste World Space", idname: "ANIM_OT_world_space_paste",
        description: "Paste the animation from the clipboard to selected elements",
        register: true, undo: true },
];
#[derive(Clone, Copy, Debug, Default)]
pub struct WorldSpaceContext {
    pub has_selection: bool,
    pub clipboard_has_animation: bool,
    pub pose_or_object_mode: bool,
}
pub fn world_space_copy_poll(ctx: &WorldSpaceContext) -> bool {
    ctx.has_selection && ctx.pose_or_object_mode
}
pub fn world_space_paste_poll(ctx: &WorldSpaceContext) -> bool {
    ctx.has_selection && ctx.clipboard_has_animation && ctx.pose_or_object_mode
}

#[cfg(test)]
mod tests {
    use super::*;
    fn translation_matrix(x: f32, y: f32, z: f32) -> Mat4 {
        let mut m = identity4();
        m[0][3] = x; m[1][3] = y; m[2][3] = z;
        m
    }
    #[test]
    fn matrix_transform_roundtrip() {
        let transform = Transform {
            location: [1.0, 2.0, 3.0],
            rotation: quat_normalize([0.7071, 0.0, 0.0, 0.7071]),
            scale: [2.0, 1.0, 1.0],
        };
        let back = Transform::from_matrix(&transform.to_matrix());
        for axis in 0..3 {
            assert!((back.location[axis] - transform.location[axis]).abs() < 1e-5);
            assert!((back.scale[axis] - transform.scale[axis]).abs() < 1e-4);
        }
        let dot: f32 = back.rotation.iter().zip(transform.rotation)
            .map(|(a, b)| a * b).sum();
        assert!(dot.abs() > 0.9999);
        let inv = mat_invert_affine(&transform.to_matrix()).unwrap();
        let product = mat_mul(&inv, &transform.to_matrix());
        for i in 0..4 {
            assert!((product[i][i] - 1.0).abs() < 1e-4);
        }
    }
    #[test]
    fn bake_and_clean() {
        let range = CopyRange { start_frame: 1, end_frame: 11, step: 1 };
        let mut baked = bake_fcurves("Cube", range, |frame| {
            translation_matrix(frame, 0.0, 0.0)
        });
        assert_eq!(baked.curves.len(), 10);
        assert_eq!(baked.curves[0].keys.len(), 11);
        let removed = clean_baked_fcurves(&mut baked, 1e-6);
        assert!(removed > 0);
        // Linear X motion cleans to endpoints; flat Y too.
        assert_eq!(baked.curves[0].keys.len(), 2);
        assert!(is_fcurve_flat(&baked.curves[1]));
        assert_eq!(baked.transform_at(6.0).location[0], 6.0);
    }
    #[test]
    fn copy_paste_with_parent_and_offset() {
        let range = CopyRange { start_frame: 1, end_frame: 3, step: 1 };
        let (clipboard, _) = copy_world_space(
            &["Cube".to_string()], range, 1.0,
            |_, frame| translation_matrix(frame * 2.0, 0.0, 0.0));
        assert!(!clipboard.is_empty());
        // Target parented under an object at x=10: local x = world - 10.
        let target = TransformableRelations {
            element_name: "Sphere".into(),
            parent_name: Some("Parent".into()),
            has_constraints: false,
            parent_world_at: vec![(1.0, translation_matrix(10.0, 0.0, 0.0))],
            offset_matrix: identity4(),
        };
        let (pasted, actions) = paste_world_space(
            &clipboard, &[target], AnimationPasteOffset::CurrentFrame, 11.0);
        assert_eq!(pasted.len(), 1);
        // First key shifted to frame 11, local location 2-10 = -8.
        let first = pasted[0].curves[0].keys[0];
        assert_eq!(first.0, 11.0);
        assert!((first.1 - -8.0).abs() < 1e-5);
        assert!(!actions.is_empty());
    }
    #[test]
    fn sorted_and_unique_and_polls() {
        let rel = |name: &str, parent: Option<&str>| TransformableRelations {
            element_name: name.into(),
            parent_name: parent.map(|p| p.to_string()),
            has_constraints: false,
            parent_world_at: Vec::new(),
            offset_matrix: identity4(),
        };
        let sorted = depsgraph_sorted_transformables(
            &[rel("child", Some("parent")), rel("parent", None), rel("solo", None)]);
        assert!(sorted.iter().position(|n| n == "parent")
            < sorted.iter().position(|n| n == "child"));
        assert_eq!(get_unique_ids(&[("a".into(), "Ob1".into()),
                                     ("b".into(), "Ob1".into()),
                                     ("c".into(), "Ob2".into())]),
                   vec!["Ob1".to_string(), "Ob2".to_string()]);
        let ctx = WorldSpaceContext { has_selection: true,
            clipboard_has_animation: false, pose_or_object_mode: true };
        assert!(world_space_copy_poll(&ctx));
        assert!(!world_space_paste_poll(&ctx));
        assert_eq!(OPERATORS.len(), 2);
    }
}
