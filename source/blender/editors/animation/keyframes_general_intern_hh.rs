//! Internal declarations for the keyframe copy/paste buffer:
//! `KeyframeCopyBuffer`, bone-name flipping, and the four paste-buffer
//! RNA-path matching predicates (strictest to loosest).
//!
//! Stand-ins: F-Curves are (rna_path, array_index, key frames); the
//! animated-ID pointer per slot is an ID name string, since its only
//! use upstream is resolving RNA paths for property names.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/keyframes_general_intern.hh";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet};

pub type SlotHandle = i32;

/// Minimal F-Curve stand-in for the declarations in this header.
#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    /// (frame, value) keys, sorted by frame.
    pub keys: Vec<(f32, f32)>,
}
impl FCurve {
    pub fn new(rna_path: &str, array_index: i32) -> Self {
        Self { rna_path: rna_path.into(), array_index, keys: Vec::new() }
    }
}

/// One slot's copied channel bag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelBag {
    pub fcurves: Vec<FCurve>,
}

/// Global copy/paste buffer for multi-slotted keyframe data. All data
/// is owned by the buffer; slot handles are arbitrary and need not
/// match the handles of the slots the curves were copied from, so
/// copies from different Actions stay distinguishable.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyframeCopyBuffer {
    pub keyframe_data: BTreeMap<SlotHandle, ChannelBag>,
    /// Slot identifier used for slotless keyframes (drivers, NLA).
    pub slot_identifiers: BTreeMap<SlotHandle, String>,
    /// ID name copied from, per slot (arbitrary one if several).
    pub slot_animated_ids: BTreeMap<SlotHandle, String>,
    /// RNA paths of copied curves that animate bones (flip targets).
    pub bone_fcurve_paths: BTreeSet<String>,
    pub first_frame: f32,
    pub last_frame: f32,
    /// Scene frame at copy time; used by the 'relative' paste method.
    pub current_frame: f32,
    pub last_used_slot_handle: SlotHandle,
}

impl KeyframeCopyBuffer {
    pub const SLOTLESS_SLOT_IDENTIFIER: &'static str = "";
    /// Distinct from DNA's default last slot handle, to spot bugs.
    pub const DEFAULT_LAST_USED_SLOT_HANDLE: SlotHandle = 0x1acca;

    pub fn new() -> Self {
        Self {
            keyframe_data: BTreeMap::new(),
            slot_identifiers: BTreeMap::new(),
            slot_animated_ids: BTreeMap::new(),
            bone_fcurve_paths: BTreeSet::new(),
            first_frame: f32::INFINITY,
            last_frame: f32::NEG_INFINITY,
            current_frame: 0.0,
            last_used_slot_handle: Self::DEFAULT_LAST_USED_SLOT_HANDLE,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.keyframe_data.values().all(|bag| bag.fcurves.is_empty())
    }
    pub fn num_slots(&self) -> usize {
        self.keyframe_data.len()
    }
    pub fn is_single_fcurve(&self) -> bool {
        self.keyframe_data.values().map(|b| b.fcurves.len()).sum::<usize>() == 1
    }
    pub fn is_bone(&self, fcurve: &FCurve) -> bool {
        self.bone_fcurve_paths.contains(&fcurve.rna_path)
    }
    /// Existing bag for `identifier`, or a fresh slot handle for it.
    pub fn channelbag_for_slot(&mut self, identifier: &str) -> &mut ChannelBag {
        let handle = match self
            .slot_identifiers
            .iter()
            .find(|(_, id)| id.as_str() == identifier)
            .map(|(h, _)| *h)
        {
            Some(h) => h,
            None => {
                self.last_used_slot_handle += 1;
                let h = self.last_used_slot_handle;
                self.slot_identifiers.insert(h, identifier.to_string());
                h
            }
        };
        self.keyframe_data.entry(handle).or_default()
    }
    pub fn slot_handle_for_identifier(&self, identifier: &str) -> Option<SlotHandle> {
        self.slot_identifiers
            .iter()
            .find(|(_, id)| id.as_str() == identifier)
            .map(|(h, _)| *h)
    }
    /// Record a copied curve, updating frame range and bone set.
    pub fn add_copied_fcurve(&mut self, identifier: &str, id_name: &str, fcurve: FCurve) {
        for (frame, _) in &fcurve.keys {
            self.first_frame = self.first_frame.min(*frame);
            self.last_frame = self.last_frame.max(*frame);
        }
        if fcurve.rna_path.starts_with("pose.bones[\"") {
            self.bone_fcurve_paths.insert(fcurve.rna_path.clone());
        }
        let handle = {
            self.channelbag_for_slot(identifier);
            self.slot_handle_for_identifier(identifier).unwrap_or_default()
        };
        if !id_name.is_empty() {
            self.slot_animated_ids.entry(handle).or_insert_with(|| id_name.to_string());
        }
        self.keyframe_data.entry(handle).or_default().fcurves.push(fcurve);
    }
    pub fn debug_print(&self) -> String {
        let mut out = format!(
            "KeyframeCopyBuffer: {} slot(s), frames {}..{}, current {}\n",
            self.num_slots(), self.first_frame, self.last_frame, self.current_frame
        );
        for (handle, bag) in &self.keyframe_data {
            out.push_str(&format!(
                "  slot {handle} id={:?} from={:?}\n",
                self.slot_identifiers.get(handle),
                self.slot_animated_ids.get(handle)
            ));
            for c in &bag.fcurves {
                out.push_str(&format!(
                    "    {}[{}] {} keys{}\n",
                    c.rna_path,
                    c.array_index,
                    c.keys.len(),
                    if self.is_bone(c) { " (bone)" } else { "" }
                ));
            }
        }
        out
    }
}
impl Default for KeyframeCopyBuffer {
    fn default() -> Self { Self::new() }
}

/// Flip bone names in an RNA path. `None` if the path does not animate
/// a bone (no `pose.bones["` prefix); unchanged path if no side
/// suffix is present.
pub fn flip_names(rna_path: &str) -> Option<String> {
    if !rna_path.starts_with("pose.bones[\"") {
        return None;
    }
    // Longest suffixes first so "Left" wins over any shorter overlap.
    let pairs: [(&str, &str); 12] = [
        ("Left\"", "Right\""), ("Right\"", "Left\""),
        ("left\"", "right\""), ("right\"", "left\""),
        (".L\"", ".R\""), (".R\"", ".L\""),
        ("_L\"", "_R\""), ("_R\"", "_L\""),
        ("-L\"", "-R\""), ("-R\"", "-L\""),
        (".l\"", ".r\""), (".r\"", ".l\""),
    ];
    for (from, to) in pairs {
        if let Some(pos) = rna_path.find(from) {
            let mut out = rna_path.to_string();
            out.replace_range(pos..pos + from.len(), to);
            return Some(out);
        }
    }
    Some(rna_path.to_string())
}

fn property_name(rna_path: &str) -> &str {
    let tail = rna_path.rsplit('.').next().unwrap_or(rna_path);
    tail.split('[').next().unwrap_or(tail)
}
fn component_count(rna_path: &str) -> usize {
    // Dots inside ["..."] bone names are not path components.
    let mut count = 1usize;
    let mut in_bracket = false;
    for ch in rna_path.chars() {
        match ch {
            '[' => in_bracket = true,
            ']' => in_bracket = false,
            '.' if !in_bracket => count += 1,
            _ => {}
        }
    }
    count
}
fn source_path(source: &FCurve, flip: bool) -> String {
    if flip {
        flip_names(&source.rna_path).unwrap_or_else(|| source.rna_path.clone())
    } else {
        source.rna_path.clone()
    }
}

/// Most strict: exact RNA path and array index.
pub fn pastebuf_match_path_full(target: &FCurve, source: &FCurve, flip: bool) -> bool {
    target.array_index == source.array_index && target.rna_path == source_path(source, flip)
}
/// Medium: same property name and array index, and the same number of
/// path components (`a.b.c` matches `d.e.c`, not `a.c`).
pub fn pastebuf_match_path_property_and_component_length(
    target: &FCurve, source: &FCurve, flip: bool,
) -> bool {
    let src = source_path(source, flip);
    target.array_index == source.array_index
        && property_name(&target.rna_path) == property_name(&src)
        && component_count(&target.rna_path) == component_count(&src)
}
/// Medium-loose: same property name and array index, any depth. For
/// paths ending in a lookup index the preceding property must match.
pub fn pastebuf_match_path_property(target: &FCurve, source: &FCurve, flip: bool) -> bool {
    let src = source_path(source, flip);
    target.array_index == source.array_index
        && property_name(&target.rna_path) == property_name(&src)
}
/// Least strict: array index only.
pub fn pastebuf_match_index_only(target: &FCurve, source: &FCurve) -> bool {
    target.array_index == source.array_index
}

/// Full upstream matching context: `from_single` ignores the array
/// index, `to_single` matches on array index only, both together
/// always match, and flipping applies only to bone-registered curves.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatchContext {
    pub from_single: bool,
    pub to_single: bool,
    pub flip: bool,
}
impl MatchContext {
    fn index_matches(&self, target: &FCurve, source: &FCurve) -> bool {
        self.from_single || target.array_index == source.array_index
    }
    fn effective_source_path(&self, buffer: &KeyframeCopyBuffer, source: &FCurve) -> String {
        if self.flip && buffer.is_bone(source) {
            flip_names(&source.rna_path).unwrap_or_else(|| source.rna_path.clone())
        } else {
            source.rna_path.clone()
        }
    }
}
pub fn pastebuf_match_path_full_ctx(
    buffer: &KeyframeCopyBuffer, target: &FCurve, source: &FCurve, ctx: MatchContext,
) -> bool {
    if ctx.from_single && ctx.to_single {
        return true;
    }
    if ctx.to_single {
        return target.array_index == source.array_index;
    }
    ctx.index_matches(target, source)
        && target.rna_path == ctx.effective_source_path(buffer, source)
}
pub fn pastebuf_match_path_property_ctx(
    buffer: &KeyframeCopyBuffer, target: &FCurve, source: &FCurve, ctx: MatchContext,
) -> bool {
    let src = ctx.effective_source_path(buffer, source);
    ctx.index_matches(target, source)
        && property_name(&target.rna_path) == property_name(&src)
}
pub fn pastebuf_match_path_property_and_component_length_ctx(
    buffer: &KeyframeCopyBuffer, target: &FCurve, source: &FCurve, ctx: MatchContext,
) -> bool {
    let src = ctx.effective_source_path(buffer, source);
    pastebuf_match_path_property_ctx(buffer, target, source, ctx)
        && component_count(&target.rna_path) == component_count(&src)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buffer_slots_and_range() {
        let mut buf = KeyframeCopyBuffer::new();
        assert!(buf.is_empty());
        let mut c = FCurve::new("pose.bones[\"Arm.L\"].location", 0);
        c.keys = vec![(1.0, 0.0), (10.0, 2.0)];
        buf.add_copied_fcurve("OBCube", "Cube", c);
        buf.add_copied_fcurve(KeyframeCopyBuffer::SLOTLESS_SLOT_IDENTIFIER, "",
                              FCurve::new("location", 1));
        assert_eq!(buf.num_slots(), 2);
        assert_eq!(buf.first_frame, 1.0);
        assert_eq!(buf.last_frame, 10.0);
        assert!(!buf.is_single_fcurve());
        assert!(buf.debug_print().contains("Arm.L"));
        // Same identifier reuses the slot.
        buf.add_copied_fcurve("OBCube", "Cube", FCurve::new("scale", 0));
        assert_eq!(buf.num_slots(), 2);
    }
    #[test]
    fn flip_variants() {
        for (input, expected) in [
            ("pose.bones[\"Arm.L\"].location", "pose.bones[\"Arm.R\"].location"),
            ("pose.bones[\"Arm_R\"].rotation_euler", "pose.bones[\"Arm_L\"].rotation_euler"),
            ("pose.bones[\"HandLeft\"].scale", "pose.bones[\"HandRight\"].scale"),
            ("pose.bones[\"Spine\"].location", "pose.bones[\"Spine\"].location"),
        ] {
            assert_eq!(flip_names(input).as_deref(), Some(expected));
        }
        assert_eq!(flip_names("location"), None);
    }
    #[test]
    fn match_strictness_ladder() {
        let src = FCurve::new("pose.bones[\"Arm.L\"].location", 0);
        let flipped = FCurve::new("pose.bones[\"Arm.R\"].location", 0);
        let shallow = FCurve::new("location", 0);
        let other_axis = FCurve::new("location", 1);
        assert!(pastebuf_match_path_full(&flipped, &src, true));
        assert!(!pastebuf_match_path_full(&shallow, &src, false));
        assert!(pastebuf_match_path_property(&shallow, &src, false));
        assert!(!pastebuf_match_path_property_and_component_length(&shallow, &src, false));
        assert!(pastebuf_match_index_only(&shallow, &src));
        assert!(!pastebuf_match_index_only(&other_axis, &src));
    }
}
