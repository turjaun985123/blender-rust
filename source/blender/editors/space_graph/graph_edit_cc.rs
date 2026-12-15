//! Graph editor keyframe editing operators over stand-in curves.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_edit.cc";
pub const ORIGINAL_LINES: u32 = 3427;
pub const STATUS: &str = "written-partial: RNA/DNA, global clipboard, audio FFT bake, driver RNA paths and transform modal omitted; logic over stand-ins";

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const UNDO_GROUPED: u32 = 1 << 2;
}
const REG_UNDO: u32 = optype::REGISTER | optype::UNDO;
#[derive(Clone, Copy, Debug)]
pub struct PropDef { pub name: &'static str, pub kind: &'static str,
    pub label: &'static str, pub default: &'static str }
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32, pub poll: &'static str,
    pub props: &'static [PropDef] }
const fn p(n: &'static str, k: &'static str, l: &'static str, d: &'static str) -> PropDef {
    PropDef { name: n, kind: k, label: l, default: d }
}
const TYPE_ENUM: &[PropDef] = &[p("type", "enum", "Type", "")];
const EDITABLE: &str = "graphop_editable_keyframes_poll";
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Insert Keyframes", idname: "GRAPH_OT_keyframe_insert",
        description: "Insert keyframes for the specified channels",
        flag: REG_UNDO, poll: EDITABLE, props: TYPE_ENUM },
    OperatorDef { name: "Click-Insert Keyframes", idname: "GRAPH_OT_click_insert",
        description: "Insert new keyframe at the cursor position for the active F-Curve",
        flag: REG_UNDO, poll: "graphop_active_fcurve_poll",
        props: &[p("frame", "float", "Frame Number", "1"),
                 p("value", "float", "Value", "1"),
                 p("extend", "bool", "Extend", "false")] },
    OperatorDef { name: "Copy Keyframes", idname: "GRAPH_OT_copy",
        description: "Copy selected keyframes to the internal clipboard",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Paste Keyframes", idname: "GRAPH_OT_paste",
        description: "Paste keyframes from the internal clipboard",
        flag: REG_UNDO, poll: EDITABLE,
        props: &[p("offset", "enum", "Frame Offset", "CFRA_START"),
                 p("value_offset", "enum", "Value Offset", "NONE"),
                 p("merge", "enum", "Type", "MIX"),
                 p("flipped", "bool", "Flipped", "false")] },
    OperatorDef { name: "Duplicate Keyframes", idname: "GRAPH_OT_duplicate",
        description: "Make a copy of all selected keyframes",
        flag: REG_UNDO, poll: EDITABLE,
        props: &[p("mode", "enum", "Mode", "TRANSLATION")] },
    OperatorDef { name: "Delete Keyframes", idname: "GRAPH_OT_delete",
        description: "Remove all selected keyframes",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Clean Keyframes", idname: "GRAPH_OT_clean",
        description: "Simplify F-Curves by removing closely spaced keyframes",
        flag: REG_UNDO, poll: EDITABLE,
        props: &[p("threshold", "float", "Threshold", "0.001"),
                 p("channels", "bool", "Channels", "false")] },
    OperatorDef { name: "Keys to Samples", idname: "GRAPH_OT_keys_to_samples",
        description: "Convert selected channels from keyframes to samples",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Samples to Keys", idname: "GRAPH_OT_samples_to_keys",
        description: "Convert selected channels from samples to keyframes",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Sound to Samples", idname: "GRAPH_OT_sound_to_samples",
        description: "Bakes a sound wave to samples on selected channels",
        flag: REG_UNDO, poll: EDITABLE,
        props: &[p("low", "float", "Lowest Frequency", "0"),
                 p("high", "float", "Highest Frequency", "100000"),
                 p("attack", "float", "Attack Time", "0.005"),
                 p("release", "float", "Release Time", "0.2"),
                 p("threshold", "float", "Threshold", "0"),
                 p("use_accumulate", "bool", "Accumulate", "false"),
                 p("use_additive", "bool", "Additive", "false"),
                 p("use_square", "bool", "Square", "false"),
                 p("sthreshold", "float", "Square Threshold", "0.1")] },
    OperatorDef { name: "Bake Keyframes", idname: "GRAPH_OT_bake_keys",
        description: "Add keyframes on every frame between the selected keyframes",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Set F-Curve Extrapolation",
        idname: "GRAPH_OT_extrapolation_type",
        description: "Set extrapolation mode for selected F-Curves",
        flag: REG_UNDO, poll: EDITABLE, props: TYPE_ENUM },
    OperatorDef { name: "Set Keyframe Interpolation",
        idname: "GRAPH_OT_interpolation_type",
        description: "Set interpolation mode for selected keyframes",
        flag: REG_UNDO, poll: EDITABLE, props: TYPE_ENUM },
    OperatorDef { name: "Set Keyframe Easing Type", idname: "GRAPH_OT_easing_type",
        description: "Set easing type for selected keyframes",
        flag: REG_UNDO, poll: EDITABLE, props: TYPE_ENUM },
    OperatorDef { name: "Set Keyframe Handle Type", idname: "GRAPH_OT_handle_type",
        description: "Set type of handle for selected keyframes",
        flag: REG_UNDO, poll: EDITABLE, props: TYPE_ENUM },
    OperatorDef { name: "Euler Discontinuity Filter",
        idname: "GRAPH_OT_euler_filter",
        description: "Make Euler rotation curves continuous by removing jumps",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Jump to Keyframes", idname: "GRAPH_OT_frame_jump",
        description: "Place the cursor on the midpoint of selected keyframes",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Jump to Keyframe", idname: "GRAPH_OT_keyframe_jump",
        description: "Jump to previous/next keyframe",
        flag: optype::UNDO_GROUPED, poll: EDITABLE,
        props: &[p("next", "bool", "Next Keyframe", "true")] },
    OperatorDef { name: "Snap Cursor Value to Selected",
        idname: "GRAPH_OT_snap_cursor_value",
        description: "Place the cursor value on the average value of selected keyframes",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Snap Keys", idname: "GRAPH_OT_snap",
        description: "Snap selected keyframes to the chosen times/values",
        flag: REG_UNDO, poll: EDITABLE, props: TYPE_ENUM },
    OperatorDef { name: "Equalize Handles", idname: "GRAPH_OT_equalize_handles",
        description: "Make selected keyframe handles the same length",
        flag: REG_UNDO, poll: EDITABLE,
        props: &[p("side", "enum", "Side", "LEFT"),
                 p("handle_length", "float", "Handle Length", "5"),
                 p("flatten", "bool", "Flatten", "false")] },
    OperatorDef { name: "Mirror Keys", idname: "GRAPH_OT_mirror",
        description: "Flip selected keyframes over the selected mirror line",
        flag: REG_UNDO, poll: EDITABLE, props: TYPE_ENUM },
    OperatorDef { name: "Smooth Keys", idname: "GRAPH_OT_smooth",
        description: "Apply weighted moving means to make selected F-Curves less bumpy",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
    OperatorDef { name: "Add F-Curve Modifier", idname: "GRAPH_OT_fmodifier_add",
        description: "Add F-Modifier to the active/selected F-Curves",
        flag: REG_UNDO, poll: "graphop_selected_fcurve_poll",
        props: &[p("type", "enum", "Type", "GENERATOR"),
                 p("only_active", "bool", "Only Active", "false")] },
    OperatorDef { name: "Delete F-Curve Modifiers",
        idname: "GRAPH_OT_fmodifier_delete",
        description: "Remove Modifier(s) from the selected F-Curves",
        flag: REG_UNDO, poll: "graphop_selected_fcurve_poll",
        props: &[p("mode", "enum", "Mode", "ALL"),
                 p("type", "enum", "Type", "GENERATOR")] },
    OperatorDef { name: "Copy F-Modifiers", idname: "GRAPH_OT_fmodifier_copy",
        description: "Copy the F-Modifier(s) of the active F-Curve",
        flag: REG_UNDO, poll: "graphop_active_fcurve_poll",
        props: &[p("all", "bool", "All F-Modifiers", "true")] },
    OperatorDef { name: "Paste F-Modifiers", idname: "GRAPH_OT_fmodifier_paste",
        description: "Add copied F-Modifiers to the selected F-Curves",
        flag: REG_UNDO, poll: "graphop_selected_fcurve_poll",
        props: &[p("only_active", "bool", "Only Active", "false"),
                 p("replace", "bool", "Replace Existing", "false")] },
    OperatorDef { name: "Copy Driver Variables",
        idname: "GRAPH_OT_driver_variables_copy",
        description: "Copy the driver variables of the active driver",
        flag: REG_UNDO, poll: "graphop_active_fcurve_poll", props: &[] },
    OperatorDef { name: "Paste Driver Variables",
        idname: "GRAPH_OT_driver_variables_paste",
        description: "Add copied driver variables to the active driver",
        flag: REG_UNDO, poll: "graphop_active_fcurve_poll",
        props: &[p("replace", "bool", "Replace Existing", "false")] },
    OperatorDef { name: "Delete Invalid Drivers",
        idname: "GRAPH_OT_driver_delete_invalid",
        description: "Delete all visible drivers considered invalid",
        flag: REG_UNDO, poll: EDITABLE, props: &[] },
];

// DNA-verified enum values.
pub mod dna {
    pub const FCURVE_EXTRAPOLATE_CONSTANT: i32 = 0;
    pub const FCURVE_EXTRAPOLATE_LINEAR: i32 = 1;
    pub const BEZT_IPO_CONST: i32 = 0;
    pub const BEZT_IPO_LIN: i32 = 1;
    pub const BEZT_IPO_BEZ: i32 = 2;
    pub const BEZT_IPO_BACK: i32 = 3;
    pub const BEZT_IPO_BOUNCE: i32 = 4;
    pub const BEZT_IPO_CIRC: i32 = 5;
    pub const BEZT_IPO_CUBIC: i32 = 6;
    pub const BEZT_IPO_ELASTIC: i32 = 7;
    pub const BEZT_IPO_EXPO: i32 = 8;
    pub const BEZT_IPO_QUAD: i32 = 9;
    pub const BEZT_IPO_QUART: i32 = 10;
    pub const BEZT_IPO_QUINT: i32 = 11;
    pub const BEZT_IPO_SINE: i32 = 12;
    pub const BEZT_IPO_EASE_AUTO: i32 = 0;
    pub const BEZT_IPO_EASE_IN: i32 = 1;
    pub const BEZT_IPO_EASE_OUT: i32 = 2;
    pub const BEZT_IPO_EASE_IN_OUT: i32 = 3;
    pub const HD_FREE: i32 = 0;
    pub const FMODIFIER_TYPE_GENERATOR: i32 = 1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum InsertKeyType { All = 0, Selected = 1, Active = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalMode { All, First, Type }

#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub frame: f32, pub value: f32,
    pub left: [f32; 2], pub right: [f32; 2],
    pub selected: bool, pub interpolation: i32, pub easing: i32,
    pub handle_type: i32,
}
impl Key {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { frame, value, left: [frame - 1.0, value],
               right: [frame + 1.0, value], selected: false,
               interpolation: dna::BEZT_IPO_BEZ,
               easing: dna::BEZT_IPO_EASE_AUTO, handle_type: dna::HD_FREE }
    }
}
#[derive(Clone, Debug, Default)]
pub struct FModifier { pub kind: i32, pub active: bool }
#[derive(Clone, Debug, Default)]
pub struct DriverVariable { pub name: String, pub target_valid: bool }
#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub keys: Vec<Key>, pub samples: Vec<[f32; 2]>,
    pub selected: bool, pub active: bool, pub visible: bool,
    pub editable: bool, pub extrapolation: i32,
    pub modifiers: Vec<FModifier>, pub driver_variables: Vec<DriverVariable>,
    pub is_driver: bool, pub driver_valid: bool,
    pub rna_path: String,
}
impl FCurve {
    pub fn new(keys: Vec<Key>) -> Self {
        Self { keys, visible: true, editable: true, driver_valid: true,
               ..Default::default() }
    }
    pub fn eval(&self, frame: f32) -> f32 {
        if !self.samples.is_empty() && self.keys.is_empty() {
            return eval_points(&self.samples, frame, self.extrapolation);
        }
        if self.keys.is_empty() { return 0.0; }
        if frame <= self.keys[0].frame {
            if self.extrapolation == dna::FCURVE_EXTRAPOLATE_LINEAR
                && self.keys.len() > 1 {
                let (a, b) = (self.keys[0], self.keys[1]);
                let slope = (b.value - a.value) / (b.frame - a.frame).max(1e-6);
                return a.value + slope * (frame - a.frame);
            }
            return self.keys[0].value;
        }
        for w in self.keys.windows(2) {
            if frame <= w[1].frame {
                if w[0].interpolation == dna::BEZT_IPO_CONST { return w[0].value; }
                let t = (frame - w[0].frame) / (w[1].frame - w[0].frame).max(1e-6);
                return w[0].value + t * (w[1].value - w[0].value);
            }
        }
        let last = self.keys.last().unwrap();
        if self.extrapolation == dna::FCURVE_EXTRAPOLATE_LINEAR
            && self.keys.len() > 1 {
            let prev = self.keys[self.keys.len() - 2];
            let slope = (last.value - prev.value)
                / (last.frame - prev.frame).max(1e-6);
            return last.value + slope * (frame - last.frame);
        }
        last.value
    }
    fn sort_keys(&mut self) {
        self.keys.sort_by(|a, b| a.frame.total_cmp(&b.frame));
    }
    fn insert_or_replace(&mut self, mut key: Key) {
        if let Some(existing) = self.keys.iter_mut()
            .find(|k| (k.frame - key.frame).abs() < 0.001) {
            key.selected = existing.selected || key.selected;
            *existing = key;
        } else {
            self.keys.push(key);
            self.sort_keys();
        }
    }
}
fn eval_points(points: &[[f32; 2]], frame: f32, _extrapolation: i32) -> f32 {
    if points.is_empty() { return 0.0; }
    if frame <= points[0][0] { return points[0][1]; }
    for w in points.windows(2) {
        if frame <= w[1][0] {
            let t = (frame - w[0][0]) / (w[1][0] - w[0][0]).max(1e-6);
            return w[0][1] + t * (w[1][1] - w[0][1]);
        }
    }
    points.last().unwrap()[1]
}

pub fn insert_graph_keys(curves: &mut [FCurve], kind: InsertKeyType,
                         frame: f32) -> usize {
    let mut inserted = 0;
    for fcu in curves.iter_mut() {
        if !fcu.visible || !fcu.editable { continue; }
        let wanted = match kind {
            InsertKeyType::All => true,
            InsertKeyType::Selected => fcu.selected,
            InsertKeyType::Active => fcu.active,
        };
        if wanted {
            let value = fcu.eval(frame);
            let mut key = Key::new(frame, value);
            key.selected = true;
            fcu.insert_or_replace(key);
            inserted += 1;
        }
    }
    inserted
}
pub fn graphkeys_click_insert_exec(curves: &mut [FCurve], frame: f32,
                                   value: f32, extend: bool) -> bool {
    let Some(fcu) = curves.iter_mut().find(|c| c.active && c.editable) else {
        return false;
    };
    if !extend {
        for key in &mut fcu.keys { key.selected = false; }
    }
    let mut key = Key::new(frame, value);
    key.selected = true;
    fcu.insert_or_replace(key);
    true
}

#[derive(Clone, Debug, Default)]
pub struct KeyClipboard {
    pub curves: Vec<(String, Vec<Key>)>,
    pub first_frame: f32, pub last_frame: f32,
}
pub fn copy_graph_keys(curves: &[FCurve]) -> KeyClipboard {
    let mut clip = KeyClipboard {
        first_frame: f32::INFINITY, last_frame: f32::NEG_INFINITY,
        ..Default::default() };
    for fcu in curves {
        let keys: Vec<Key> = fcu.keys.iter().copied()
            .filter(|k| k.selected).collect();
        for key in &keys {
            clip.first_frame = clip.first_frame.min(key.frame);
            clip.last_frame = clip.last_frame.max(key.frame);
        }
        if !keys.is_empty() { clip.curves.push((fcu.rna_path.clone(), keys)); }
    }
    if clip.curves.is_empty() { clip.first_frame = 0.0; clip.last_frame = 0.0; }
    clip
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteOffset { CurrentStart, CurrentEnd, Relative, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteValueOffset { None, Cursor, Relative }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteMerge { Mix, OverwriteAll, OverwriteRange }
pub fn paste_graph_keys(curves: &mut [FCurve], clip: &KeyClipboard,
                        offset: PasteOffset, current_frame: f32,
                        value_offset: PasteValueOffset, cursor_value: f32,
                        merge: PasteMerge, flipped: bool) -> usize {
    if clip.curves.is_empty() { return 0; }
    let time_shift = match offset {
        PasteOffset::CurrentStart => current_frame - clip.first_frame,
        PasteOffset::CurrentEnd => current_frame - clip.last_frame,
        PasteOffset::Relative | PasteOffset::None => 0.0,
    };
    let mut pasted = 0;
    for (i, fcu) in curves.iter_mut().enumerate() {
        if !fcu.editable || !fcu.selected && !fcu.active { continue; }
        // Match by RNA path when possible, else by position; flipped
        // pasting swaps .L/.R path suffixes.
        let source = clip.curves.iter().find(|(path, _)| {
            if flipped {
                let swapped = path.replace(".L", ".R").replace(".R.tmp", ".L");
                swapped == fcu.rna_path
            } else { *path == fcu.rna_path }
        }).or_else(|| clip.curves.get(i));
        let Some((_, keys)) = source else { continue };
        let value_shift = match value_offset {
            PasteValueOffset::None => 0.0,
            PasteValueOffset::Cursor => cursor_value,
            PasteValueOffset::Relative => fcu.eval(current_frame),
        };
        match merge {
            PasteMerge::OverwriteAll => fcu.keys.clear(),
            PasteMerge::OverwriteRange => {
                let lo = clip.first_frame + time_shift;
                let hi = clip.last_frame + time_shift;
                fcu.keys.retain(|k| k.frame < lo || k.frame > hi);
            }
            PasteMerge::Mix => {}
        }
        for key in &mut fcu.keys { key.selected = false; }
        for key in keys {
            let mut new_key = *key;
            new_key.frame += time_shift;
            new_key.value += value_shift;
            new_key.left[0] += time_shift; new_key.left[1] += value_shift;
            new_key.right[0] += time_shift; new_key.right[1] += value_shift;
            new_key.selected = true;
            fcu.insert_or_replace(new_key);
            pasted += 1;
        }
    }
    pasted
}
pub fn graphkeys_paste_get_description(clip_empty: bool) -> &'static str {
    if clip_empty { "Paste keyframes (clipboard is empty)" }
    else { "Paste keyframes from the internal clipboard" }
}

pub fn duplicate_graph_keys(curves: &mut [FCurve]) -> usize {
    let mut count = 0;
    for fcu in curves.iter_mut() {
        let copies: Vec<Key> = fcu.keys.iter().copied()
            .filter(|k| k.selected).collect();
        for key in &mut fcu.keys { key.selected = false; }
        count += copies.len();
        // Duplicates land on the same frames; the transform modal then
        // moves them. Keep them as the new selection.
        for copy in copies { fcu.insert_or_replace(copy); }
    }
    count
}
pub fn delete_graph_keys(curves: &mut [FCurve]) -> usize {
    let mut removed = 0;
    for fcu in curves.iter_mut() {
        if !fcu.editable { continue; }
        let before = fcu.keys.len();
        fcu.keys.retain(|k| !k.selected);
        removed += before - fcu.keys.len();
    }
    removed
}
/// Remove selected keys whose value is within threshold of neighbours.
pub fn clean_graph_keys(curves: &mut [FCurve], threshold: f32,
                        channels: bool) -> usize {
    let mut removed = 0;
    for fcu in curves.iter_mut() {
        if !fcu.editable { continue; }
        if channels && !fcu.selected { continue; }
        let mut keep = vec![true; fcu.keys.len()];
        let mut anchor = 0usize;
        for i in 1..fcu.keys.len().saturating_sub(1) {
            if !fcu.keys[i].selected { anchor = i; continue; }
            let a = fcu.keys[anchor];
            let b = fcu.keys[i + 1];
            let t = (fcu.keys[i].frame - a.frame) / (b.frame - a.frame).max(1e-6);
            let approx = a.value + t * (b.value - a.value);
            if (approx - fcu.keys[i].value).abs() <= threshold {
                keep[i] = false;
            } else { anchor = i; }
        }
        let before = fcu.keys.len();
        let mut idx = 0;
        fcu.keys.retain(|_| { let k = keep[idx]; idx += 1; k });
        removed += before - fcu.keys.len();
    }
    removed
}
pub fn graphkeys_clean_get_description(threshold: f32) -> String {
    format!("Simplify F-Curves by removing keyframes within {threshold} of the curve")
}

pub fn convert_keys_to_samples(curves: &mut [FCurve]) -> usize {
    let mut converted = 0;
    for fcu in curves.iter_mut() {
        if !fcu.selected || fcu.keys.is_empty() { continue; }
        let start = fcu.keys.first().unwrap().frame.floor() as i32;
        let end = fcu.keys.last().unwrap().frame.ceil() as i32;
        fcu.samples = (start..=end)
            .map(|f| [f as f32, fcu.eval(f as f32)]).collect();
        fcu.keys.clear();
        converted += 1;
    }
    converted
}
pub fn convert_samples_to_keys(curves: &mut [FCurve]) -> usize {
    let mut converted = 0;
    for fcu in curves.iter_mut() {
        if !fcu.selected || fcu.samples.is_empty() { continue; }
        fcu.keys = fcu.samples.iter()
            .map(|s| { let mut k = Key::new(s[0], s[1]); k.selected = true; k })
            .collect();
        fcu.samples.clear();
        converted += 1;
    }
    converted
}
pub fn bake_graph_keys(curves: &mut [FCurve]) -> usize {
    let mut added = 0;
    for fcu in curves.iter_mut() {
        let selected: Vec<Key> = fcu.keys.iter().copied()
            .filter(|k| k.selected).collect();
        if selected.len() < 2 { continue; }
        let start = selected.first().unwrap().frame.ceil() as i32;
        let end = selected.last().unwrap().frame.floor() as i32;
        for frame in start..=end {
            if fcu.keys.iter().any(|k| (k.frame - frame as f32).abs() < 0.001) {
                continue;
            }
            let mut key = Key::new(frame as f32, fcu.eval(frame as f32));
            key.selected = true;
            fcu.keys.push(key);
            added += 1;
        }
        fcu.sort_keys();
    }
    added
}

#[derive(Clone, Copy, Debug)]
pub struct SoundBakeInfo {
    pub low: f32, pub high: f32, pub attack: f32, pub release: f32,
    pub threshold: f32, pub use_accumulate: bool,
    pub use_additive: bool, pub use_square: bool, pub square_threshold: f32,
}
impl Default for SoundBakeInfo {
    fn default() -> Self {
        Self { low: 0.0, high: 100_000.0, attack: 0.005, release: 0.2,
               threshold: 0.0, use_accumulate: false, use_additive: false,
               use_square: false, square_threshold: 0.1 }
    }
}
/// Envelope-follow amplitudes into samples (FFT band filtering omitted).
pub fn sound_to_samples(curves: &mut [FCurve], amplitudes: &[f32],
                        start_frame: f32, info: &SoundBakeInfo) -> usize {
    let mut envelope = 0.0f32;
    let mut accumulated = 0.0f32;
    let mut values = Vec::with_capacity(amplitudes.len());
    for &amp in amplitudes {
        let target = if amp.abs() < info.threshold { 0.0 } else { amp.abs() };
        let rate = if target > envelope {
            1.0 - (-1.0 / info.attack.max(0.0001)).exp()
        } else {
            1.0 - (-1.0 / info.release.max(0.0001)).exp()
        };
        let prev = envelope;
        envelope += (target - envelope) * rate.clamp(0.0, 1.0);
        let mut value = envelope;
        if info.use_accumulate {
            let diff = envelope - prev;
            if diff > 0.0 || info.use_additive { accumulated += diff; }
            value = accumulated;
        } else if info.use_additive {
            value = envelope + prev;
        }
        if info.use_square {
            value = if value.abs() < info.square_threshold { 0.0 }
                    else { value.signum() };
        }
        values.push(value);
    }
    let mut baked = 0;
    for fcu in curves.iter_mut() {
        if !fcu.selected { continue; }
        fcu.samples = values.iter().enumerate()
            .map(|(i, v)| [start_frame + i as f32, *v]).collect();
        fcu.keys.clear();
        baked += 1;
    }
    baked
}

pub fn set_extrapolation(curves: &mut [FCurve], extrapolation: i32,
                         make_cyclic: bool) {
    for fcu in curves.iter_mut() {
        if fcu.selected {
            fcu.extrapolation = extrapolation;
            if make_cyclic && fcu.modifiers.iter().all(|m| m.kind != 2) {
                // Cycles modifier kind stand-in.
                fcu.modifiers.push(FModifier { kind: 2, active: true });
            }
        }
    }
}
pub fn set_interpolation(curves: &mut [FCurve], interpolation: i32) {
    for fcu in curves.iter_mut() {
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            key.interpolation = interpolation;
        }
    }
}
pub fn set_easing(curves: &mut [FCurve], easing: i32) {
    for fcu in curves.iter_mut() {
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            key.easing = easing;
        }
    }
}
pub fn set_handle_type(curves: &mut [FCurve], handle_type: i32) {
    for fcu in curves.iter_mut() {
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            key.handle_type = handle_type;
            if handle_type == 1 {
                // Vector handles point at neighbouring keys.
                key.left = [key.frame - 1.0, key.value];
                key.right = [key.frame + 1.0, key.value];
            }
        }
    }
}

/// Remove 2π jumps between consecutive selected keys (Euler filter).
pub fn euler_filter(curves: &mut [FCurve]) -> usize {
    let tau = std::f32::consts::TAU;
    let mut adjusted = 0;
    for fcu in curves.iter_mut() {
        let mut offset = 0.0f32;
        let mut prev: Option<f32> = None;
        for key in fcu.keys.iter_mut() {
            if key.selected {
                if let Some(prev_value) = prev {
                    let mut value = key.value + offset;
                    while value - prev_value > std::f32::consts::PI {
                        value -= tau; offset -= tau; adjusted += 1;
                    }
                    while prev_value - value > std::f32::consts::PI {
                        value += tau; offset += tau; adjusted += 1;
                    }
                    let delta = value - key.value;
                    key.value = value;
                    key.left[1] += delta;
                    key.right[1] += delta;
                }
                prev = Some(key.value);
            }
        }
    }
    adjusted
}

pub fn frame_jump(curves: &[FCurve]) -> Option<f32> {
    let frames: Vec<f32> = curves.iter().flat_map(|c| &c.keys)
        .filter(|k| k.selected).map(|k| k.frame).collect();
    if frames.is_empty() { return None; }
    let lo = frames.iter().copied().fold(f32::INFINITY, f32::min);
    let hi = frames.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    Some((lo + hi) / 2.0)
}
pub fn keyframe_jump(curves: &[FCurve], current_frame: f32,
                     next: bool) -> Option<i32> {
    let mut frames: Vec<f32> = curves.iter().flat_map(|c| &c.keys)
        .map(|k| k.frame).collect();
    frames.sort_by(|a, b| a.total_cmp(b));
    frames.dedup();
    if next {
        frames.iter().find(|f| **f > current_frame + 0.001)
            .map(|f| f.round() as i32)
    } else {
        frames.iter().rev().find(|f| **f < current_frame - 0.001)
            .map(|f| f.round() as i32)
    }
}
pub fn snap_cursor_value(curves: &[FCurve]) -> Option<f32> {
    let values: Vec<f32> = curves.iter().flat_map(|c| &c.keys)
        .filter(|k| k.selected).map(|k| k.value).collect();
    if values.is_empty() { None }
    else { Some(values.iter().sum::<f32>() / values.len() as f32) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum SnapMode { CurrentFrame = 1, NearestFrame = 2, NearestSecond = 3,
                    NearestMarker = 4, Horizontal = 5, Value = 6 }
pub fn snap_graph_keys(curves: &mut [FCurve], mode: SnapMode,
                       current_frame: f32, cursor_value: f32,
                       fps: f32, marker_frames: &[f32]) {
    for fcu in curves.iter_mut() {
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            let old_frame = key.frame;
            let old_value = key.value;
            match mode {
                SnapMode::CurrentFrame => key.frame = current_frame,
                SnapMode::NearestFrame => key.frame = key.frame.round(),
                SnapMode::NearestSecond => {
                    key.frame = (key.frame / fps.max(1.0)).round() * fps.max(1.0)
                }
                SnapMode::NearestMarker => {
                    if let Some(m) = marker_frames.iter().copied()
                        .min_by(|a, b| (a - key.frame).abs()
                            .total_cmp(&(b - key.frame).abs())) {
                        key.frame = m;
                    }
                }
                SnapMode::Horizontal | SnapMode::Value => key.value = cursor_value,
            }
            let dx = key.frame - old_frame;
            let dy = key.value - old_value;
            key.left[0] += dx; key.right[0] += dx;
            key.left[1] += dy; key.right[1] += dy;
        }
        fcu.sort_keys();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum EqualizeSide { Left = 1, Right = 2, Both = 3 }
pub fn equalize_graph_keys(curves: &mut [FCurve], side: EqualizeSide,
                           handle_length: f32, flatten: bool) {
    for fcu in curves.iter_mut() {
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            let resize = |handle: &mut [f32; 2], key_co: [f32; 2],
                          flatten: bool| {
                let dx = handle[0] - key_co[0];
                let dy = if flatten { 0.0 } else { handle[1] - key_co[1] };
                let len = (dx * dx + dy * dy).sqrt().max(1e-6);
                handle[0] = key_co[0] + dx / len * handle_length;
                handle[1] = key_co[1] + dy / len * handle_length;
            };
            let co = [key.frame, key.value];
            if matches!(side, EqualizeSide::Left | EqualizeSide::Both) {
                resize(&mut key.left, co, flatten);
            }
            if matches!(side, EqualizeSide::Right | EqualizeSide::Both) {
                resize(&mut key.right, co, flatten);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum MirrorMode { CurrentFrame = 1, YAxis = 2, XAxis = 3,
                      Marker = 4, Value = 5 }
pub fn mirror_graph_keys(curves: &mut [FCurve], mode: MirrorMode,
                         current_frame: f32, cursor_value: f32,
                         marker_frame: Option<f32>) {
    for fcu in curves.iter_mut() {
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            match mode {
                MirrorMode::CurrentFrame => {
                    key.frame = 2.0 * current_frame - key.frame;
                    key.left[0] = 2.0 * current_frame - key.left[0];
                    key.right[0] = 2.0 * current_frame - key.right[0];
                    std::mem::swap(&mut key.left, &mut key.right);
                }
                MirrorMode::Marker => {
                    let m = marker_frame.unwrap_or(current_frame);
                    key.frame = 2.0 * m - key.frame;
                    key.left[0] = 2.0 * m - key.left[0];
                    key.right[0] = 2.0 * m - key.right[0];
                    std::mem::swap(&mut key.left, &mut key.right);
                }
                MirrorMode::YAxis => {
                    key.frame = -key.frame;
                    key.left[0] = -key.left[0];
                    key.right[0] = -key.right[0];
                    std::mem::swap(&mut key.left, &mut key.right);
                }
                MirrorMode::XAxis => {
                    key.value = -key.value;
                    key.left[1] = -key.left[1];
                    key.right[1] = -key.right[1];
                }
                MirrorMode::Value => {
                    key.value = 2.0 * cursor_value - key.value;
                    key.left[1] = 2.0 * cursor_value - key.left[1];
                    key.right[1] = 2.0 * cursor_value - key.right[1];
                }
            }
        }
        fcu.sort_keys();
    }
}

/// Weighted moving-average smoothing of selected keys.
pub fn smooth_graph_keys(curves: &mut [FCurve]) {
    for fcu in curves.iter_mut() {
        let original: Vec<f32> = fcu.keys.iter().map(|k| k.value).collect();
        for i in 0..fcu.keys.len() {
            if !fcu.keys[i].selected { continue; }
            let prev = original[i.saturating_sub(1)];
            let next = original[(i + 1).min(original.len() - 1)];
            let smoothed = (prev + 2.0 * original[i] + next) / 4.0;
            let delta = smoothed - fcu.keys[i].value;
            fcu.keys[i].value = smoothed;
            fcu.keys[i].left[1] += delta;
            fcu.keys[i].right[1] += delta;
        }
    }
}

pub fn fmodifier_add(curves: &mut [FCurve], kind: i32, only_active: bool) {
    for fcu in curves.iter_mut() {
        if fcu.selected && (!only_active || fcu.active) {
            for m in &mut fcu.modifiers { m.active = false; }
            fcu.modifiers.push(FModifier { kind, active: true });
        }
    }
}
pub fn fmodifier_delete(curves: &mut [FCurve], mode: RemovalMode, kind: i32) {
    for fcu in curves.iter_mut() {
        if !fcu.selected { continue; }
        match mode {
            RemovalMode::All => fcu.modifiers.clear(),
            RemovalMode::First => { if !fcu.modifiers.is_empty() {
                fcu.modifiers.remove(0);
            } }
            RemovalMode::Type => fcu.modifiers.retain(|m| m.kind != kind),
        }
    }
}
pub fn fmodifier_copy(curves: &[FCurve], all: bool) -> Vec<FModifier> {
    match curves.iter().find(|c| c.active) {
        Some(fcu) if all => fcu.modifiers.clone(),
        Some(fcu) => fcu.modifiers.iter().filter(|m| m.active)
            .cloned().collect(),
        None => Vec::new(),
    }
}
pub fn fmodifier_paste(curves: &mut [FCurve], copied: &[FModifier],
                       only_active: bool, replace: bool) {
    for fcu in curves.iter_mut() {
        if fcu.selected && (!only_active || fcu.active) {
            if replace { fcu.modifiers.clear(); }
            fcu.modifiers.extend(copied.iter().cloned());
        }
    }
}
pub fn driver_variables_copy(curves: &[FCurve]) -> Vec<DriverVariable> {
    curves.iter().find(|c| c.active && c.is_driver)
        .map(|c| c.driver_variables.clone()).unwrap_or_default()
}
pub fn driver_variables_paste(curves: &mut [FCurve],
                              vars: &[DriverVariable], replace: bool) -> bool {
    match curves.iter_mut().find(|c| c.active && c.is_driver) {
        Some(fcu) => {
            if replace { fcu.driver_variables.clear(); }
            fcu.driver_variables.extend(vars.iter().cloned());
            true
        }
        None => false,
    }
}
pub fn driver_delete_invalid(curves: &mut Vec<FCurve>) -> usize {
    let before = curves.len();
    curves.retain(|c| !(c.is_driver && c.visible && !c.driver_valid));
    before - curves.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn curve(sel: bool) -> FCurve {
        let mut keys = vec![Key::new(0.0, 0.0), Key::new(10.0, 1.0),
                            Key::new(20.0, 0.0)];
        for k in &mut keys { k.selected = sel; }
        let mut fcu = FCurve::new(keys);
        fcu.selected = true; fcu.active = true;
        fcu
    }
    #[test] fn insert_click_delete_clean() {
        let mut c = vec![curve(false)];
        assert_eq!(insert_graph_keys(&mut c, InsertKeyType::All, 5.0), 1);
        assert_eq!(c[0].keys.len(), 4);
        assert!(graphkeys_click_insert_exec(&mut c, 15.0, 2.0, false));
        assert_eq!(delete_graph_keys(&mut c), 1);
        let mut c = vec![curve(true)];
        assert_eq!(clean_graph_keys(&mut c, 0.6, false), 1);
    }
    #[test] fn copy_paste_duplicate() {
        let c = vec![curve(true)];
        let clip = copy_graph_keys(&c);
        assert_eq!((clip.first_frame, clip.last_frame), (0.0, 20.0));
        let mut target = vec![curve(false)];
        let pasted = paste_graph_keys(&mut target, &clip,
            PasteOffset::CurrentStart, 100.0, PasteValueOffset::None, 0.0,
            PasteMerge::Mix, false);
        assert_eq!(pasted, 3);
        assert!(target[0].keys.iter().any(|k| k.frame == 120.0));
        let mut c = vec![curve(true)];
        assert_eq!(duplicate_graph_keys(&mut c), 3);
    }
    #[test] fn samples_bake_sound() {
        let mut c = vec![curve(true)];
        assert_eq!(bake_graph_keys(&mut c), 18);
        let mut c = vec![curve(true)];
        convert_keys_to_samples(&mut c);
        assert_eq!(c[0].samples.len(), 21);
        convert_samples_to_keys(&mut c);
        assert_eq!(c[0].keys.len(), 21);
        let mut c = vec![curve(true)];
        sound_to_samples(&mut c, &[0.0, 1.0, 1.0], 1.0, &SoundBakeInfo::default());
        assert!(c[0].samples[2][1] > 0.0);
    }
    #[test] fn types_euler_snap_mirror() {
        let mut c = vec![curve(true)];
        set_interpolation(&mut c, dna::BEZT_IPO_CONST);
        assert_eq!(c[0].eval(5.0), 0.0);
        set_extrapolation(&mut c, dna::FCURVE_EXTRAPOLATE_LINEAR, false);
        let mut c = vec![FCurve::new(vec![
            { let mut k = Key::new(0.0, 3.0); k.selected = true; k },
            { let mut k = Key::new(10.0, -3.0); k.selected = true; k }])];
        euler_filter(&mut c);
        assert!(c[0].keys[1].value > 3.0);
        let mut c = vec![curve(true)];
        snap_graph_keys(&mut c, SnapMode::NearestFrame, 0.0, 0.0, 24.0, &[]);
        mirror_graph_keys(&mut c, MirrorMode::CurrentFrame, 10.0, 0.0, None);
        assert_eq!(c[0].keys[0].frame, 0.0);
        assert_eq!(frame_jump(&c), Some(10.0));
        assert_eq!(keyframe_jump(&c, 10.0, true), Some(20));
        assert!(snap_cursor_value(&c).is_some());
    }
    #[test] fn equalize_smooth_modifiers_drivers() {
        let mut c = vec![curve(true)];
        equalize_graph_keys(&mut c, EqualizeSide::Both, 5.0, true);
        let k = c[0].keys[1];
        assert!((k.right[0] - k.frame - 5.0).abs() < 1e-4);
        smooth_graph_keys(&mut c);
        fmodifier_add(&mut c, dna::FMODIFIER_TYPE_GENERATOR, false);
        let copied = fmodifier_copy(&c, true);
        assert_eq!(copied.len(), 1);
        fmodifier_delete(&mut c, RemovalMode::All, 0);
        assert!(c[0].modifiers.is_empty());
        fmodifier_paste(&mut c, &copied, false, false);
        assert_eq!(c[0].modifiers.len(), 1);
        c[0].is_driver = true;
        c[0].driver_variables.push(DriverVariable {
            name: "var".into(), target_valid: true });
        let vars = driver_variables_copy(&c);
        assert_eq!(vars.len(), 1);
        assert!(driver_variables_paste(&mut c, &vars, true));
        c[0].driver_valid = false;
        assert_eq!(driver_delete_invalid(&mut c), 1);
    }
}
