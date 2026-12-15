//! Tests for keyframe paste matching: `flip_names`,
//! `pastebuf_match_path_full`, `pastebuf_match_path_property`
//! (+ component-length variant) and `pastebuf_match_index_only`.
//!
//! The matching predicates are re-implemented over stand-in F-Curves
//! with the upstream single/many semantics:
//! - `from_single`: copied from one channel, array index ignored.
//! - `to_single`: pasting onto one channel, only array index matters.
//! - both single: nothing matters, always a match.
//! - flipping only applies to curves registered as bone curves.
//! The armature/RNA fixture of the original is replaced by explicit
//! property-name extraction from the RNA path.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/keyframes_general_test.cc";
pub const ORIGINAL_LINES: u32 = 785;
pub const STATUS: &str = "written-partial: armature/RNA fixture replaced by path-string property extraction; deleted-ID resilience case modelled as missing owner flag";

use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub rna_path: Option<String>,
    pub array_index: i32,
}
impl FCurve {
    pub fn new(rna_path: Option<&str>, array_index: i32) -> Self {
        Self { rna_path: rna_path.map(|s| s.to_string()), array_index }
    }
}

/// Stand-in for the global copy buffer registration the fixture uses:
/// which buffer curves count as bone curves, and whether the ID they
/// were copied from still exists.
#[derive(Clone, Debug, Default)]
pub struct CopyBuffer {
    pub bone_paths: BTreeSet<String>,
    pub owner_alive: bool,
}
impl CopyBuffer {
    pub fn reset(&mut self) {
        self.bone_paths.clear();
        self.owner_alive = true;
    }
    pub fn is_bone(&self, fcurve: &FCurve) -> bool {
        fcurve
            .rna_path
            .as_ref()
            .map(|p| self.bone_paths.contains(p))
            .unwrap_or(false)
    }
}

/// `fake_fcurve`: a target curve not in the buffer.
pub fn fake_fcurve(rna_path: Option<&str>, array_index: i32) -> FCurve {
    FCurve::new(rna_path, array_index)
}
/// `fake_fcurve_in_buffer`: also registers bone-ness in the buffer.
pub fn fake_fcurve_in_buffer(
    buffer: &mut CopyBuffer,
    rna_path: Option<&str>,
    array_index: i32,
    is_bone: bool,
) -> FCurve {
    let curve = FCurve::new(rna_path, array_index);
    if is_bone {
        if let Some(path) = &curve.rna_path {
            buffer.bone_paths.insert(path.clone());
        }
    }
    curve
}

pub fn flip_names(rna_path: &str) -> Option<String> {
    if !rna_path.starts_with("pose.bones[\"") {
        return None;
    }
    let pairs = [
        ("Left\"", "Right\""), ("Right\"", "Left\""),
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

#[derive(Clone, Copy, Debug)]
pub struct MatchContext {
    pub from_single: bool,
    pub to_single: bool,
    pub flip: bool,
}
impl MatchContext {
    pub fn new(from_single: bool, to_single: bool, flip: bool) -> Self {
        Self { from_single, to_single, flip }
    }
    fn index_matches(&self, target: &FCurve, source: &FCurve) -> bool {
        self.from_single || target.array_index == source.array_index
    }
    fn effective_source_path(&self, buffer: &CopyBuffer, source: &FCurve) -> Option<String> {
        let path = source.rna_path.clone()?;
        if self.flip && buffer.is_bone(source) {
            flip_names(&path).or(Some(path))
        } else {
            Some(path)
        }
    }
}

pub fn pastebuf_match_path_full(
    buffer: &CopyBuffer,
    target: &FCurve,
    source: &FCurve,
    ctx: MatchContext,
) -> bool {
    if ctx.from_single && ctx.to_single {
        return true;
    }
    if ctx.to_single {
        return target.array_index == source.array_index;
    }
    if !ctx.index_matches(target, source) {
        return false;
    }
    match (&target.rna_path, ctx.effective_source_path(buffer, source)) {
        (Some(t), Some(s)) => *t == s,
        _ => false,
    }
}

fn property_name(rna_path: &str) -> Option<&str> {
    // Malformed paths (empty, trailing dot, unclosed bracket) yield
    // no property instead of matching or crashing.
    if rna_path.is_empty() || rna_path.ends_with('.') {
        return None;
    }
    if rna_path.matches('[').count() != rna_path.matches(']').count() {
        return None;
    }
    let tail = rna_path.rsplit('.').next()?;
    let name = tail.split('[').next()?;
    if name.is_empty() { None } else { Some(name) }
}
fn component_count(rna_path: &str) -> usize {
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

pub fn pastebuf_match_path_property(
    buffer: &CopyBuffer,
    target: &FCurve,
    source: &FCurve,
    ctx: MatchContext,
) -> bool {
    if !buffer.owner_alive {
        // Deleted owner ID: property cannot be resolved, no match.
        return false;
    }
    if !ctx.index_matches(target, source) {
        return false;
    }
    let (Some(t), Some(s)) = (&target.rna_path, ctx.effective_source_path(buffer, source))
    else {
        return false;
    };
    match (property_name(t), property_name(&s)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}
pub fn pastebuf_match_path_property_and_component_length(
    buffer: &CopyBuffer,
    target: &FCurve,
    source: &FCurve,
    ctx: MatchContext,
) -> bool {
    if !pastebuf_match_path_property(buffer, target, source, ctx) {
        return false;
    }
    match (&target.rna_path, ctx.effective_source_path(buffer, source)) {
        (Some(t), Some(s)) => component_count(t) == component_count(&s),
        _ => false,
    }
}
pub fn pastebuf_match_index_only(target: &FCurve, source: &FCurve) -> bool {
    target.array_index == source.array_index
}

#[cfg(test)]
mod tests {
    use super::*;
    const HAND_L: &str = "pose.bones[\"hand.L\"].location";
    const HAND_R: &str = "pose.bones[\"hand.R\"].location";

    #[test]
    fn flip_names_cases() {
        assert_eq!(flip_names("whatever"), None);
        assert_eq!(flip_names("pose.bones[\"head\"]").as_deref(),
                   Some("pose.bones[\"head\"]"));
        assert_eq!(flip_names("pose.bones[\"Arm_R\"]").as_deref(),
                   Some("pose.bones[\"Arm_L\"]"));
        assert_eq!(flip_names("pose.bones[\"Arm_R\"].rotation_euler").as_deref(),
                   Some("pose.bones[\"Arm_L\"].rotation_euler"));
    }

    #[test]
    fn match_full_null_paths_only_to_single() {
        let mut buffer = CopyBuffer::default();
        buffer.reset();
        let target = fake_fcurve(None, 0);
        let source = fake_fcurve_in_buffer(&mut buffer, None, 0, false);
        for from_single in [false, true] {
            for flip in [false, true] {
                assert!(!pastebuf_match_path_full(
                    &buffer, &target, &source, MatchContext::new(from_single, false, flip)));
                assert!(pastebuf_match_path_full(
                    &buffer, &target, &source, MatchContext::new(from_single, true, flip)));
            }
        }
    }

    #[test]
    fn match_full_many_to_many_no_flip() {
        let mut buffer = CopyBuffer::default();
        let target = fake_fcurve(Some("location"), 0);
        let ctx = MatchContext::new(false, false, false);
        let same = fake_fcurve_in_buffer(&mut buffer, Some("location"), 0, false);
        assert!(pastebuf_match_path_full(&buffer, &target, &same, ctx));
        let index = fake_fcurve_in_buffer(&mut buffer, Some("location"), 1, false);
        assert!(!pastebuf_match_path_full(&buffer, &target, &index, ctx));
        let path = fake_fcurve_in_buffer(&mut buffer, Some("rotation_euler"), 0, false);
        assert!(!pastebuf_match_path_full(&buffer, &target, &path, ctx));
    }

    #[test]
    fn match_full_many_to_many_flipping() {
        let mut buffer = CopyBuffer::default();
        let target = fake_fcurve(Some(HAND_L), 0);
        let ctx = MatchContext::new(false, false, true);
        // (source path, index, is_bone, expected)
        let cases = [
            (HAND_L, 0, true, false),  // original path, is bone: flipped away
            (HAND_R, 0, true, true),   // flipped path, is bone
            (HAND_R, 0, false, false), // flipped path, NOT bone: no flip applied
            (HAND_L, 0, false, true),  // original path, NOT bone
            ("location", 0, false, false),
            (HAND_R, 1, true, false),  // array index mismatch
        ];
        for (path, index, is_bone, expected) in cases {
            buffer.reset();
            let source = fake_fcurve_in_buffer(&mut buffer, Some(path), index, is_bone);
            assert_eq!(pastebuf_match_path_full(&buffer, &target, &source, ctx), expected,
                       "{path}[{index}] bone={is_bone}");
        }
    }

    #[test]
    fn match_full_many_to_single_only_index() {
        let mut buffer = CopyBuffer::default();
        let target = fake_fcurve(Some(HAND_L), 0);
        let ctx = MatchContext::new(false, true, true);
        for (path, index, expected) in [
            (HAND_L, 0, true),
            (HAND_R, 0, true),
            ("location", 0, true),
            ("pose.bones[\"nose\"].rotation_euler", 0, true),
            (HAND_L, 1, false),
            (HAND_R, 1, false),
        ] {
            buffer.reset();
            let source = fake_fcurve_in_buffer(&mut buffer, Some(path), index, true);
            assert_eq!(pastebuf_match_path_full(&buffer, &target, &source, ctx), expected);
        }
    }

    #[test]
    fn match_full_single_to_many_index_ignored() {
        let mut buffer = CopyBuffer::default();
        let target = fake_fcurve(Some(HAND_L), 0);
        // Flipping requested.
        let ctx = MatchContext::new(true, false, true);
        for (path, index, expected) in [
            (HAND_L, 0, false),
            (HAND_R, 0, true),
            ("location", 0, false),
            ("pose.bones[\"nose\"].rotation_euler", 0, false),
            (HAND_L, 1, false),
            (HAND_R, 1, true), // index ignored: from single
        ] {
            buffer.reset();
            let source = fake_fcurve_in_buffer(&mut buffer, Some(path), index, true);
            assert_eq!(pastebuf_match_path_full(&buffer, &target, &source, ctx), expected);
        }
        // Not flipping.
        let ctx = MatchContext::new(true, false, false);
        for (path, index, expected) in [
            (HAND_L, 0, true),
            (HAND_R, 0, false),
            ("location", 0, false),
            (HAND_L, 1, true),
            (HAND_R, 1, false),
        ] {
            buffer.reset();
            let source = fake_fcurve_in_buffer(&mut buffer, Some(path), index, true);
            assert_eq!(pastebuf_match_path_full(&buffer, &target, &source, ctx), expected);
        }
    }

    #[test]
    fn match_full_single_to_single_always() {
        let mut buffer = CopyBuffer::default();
        let target = fake_fcurve(Some(HAND_L), 0);
        let ctx = MatchContext::new(true, true, true);
        for (path, index) in [(HAND_L, 0), (HAND_R, 0), ("location", 0),
                              ("pose.bones[\"nose\"].rotation_euler", 0),
                              (HAND_R, 1), (HAND_L, 1)] {
            buffer.reset();
            let source = fake_fcurve_in_buffer(&mut buffer, Some(path), index, true);
            assert!(pastebuf_match_path_full(&buffer, &target, &source, ctx));
        }
    }

    #[test]
    fn match_property_from_single_ignores_index() {
        let mut buffer = CopyBuffer::default();
        buffer.reset();
        let target = fake_fcurve(Some(HAND_L), 0);
        let ctx = MatchContext::new(true, false, false);
        for (path, index, expected) in [
            (HAND_L, 0, true),
            (HAND_R, 0, true), // same property name
            ("location", 0, true),
            ("location", 2, true), // index ignored
            ("rotation_euler", 0, false),
            ("pose.bones[\"nose\"].rotation_euler", 0, false),
        ] {
            let source = fake_fcurve_in_buffer(&mut buffer, Some(path), index, true);
            assert_eq!(pastebuf_match_path_property(&buffer, &target, &source, ctx), expected,
                       "{path}");
        }
        // Component-length variant rejects the shallow path.
        let shallow = fake_fcurve_in_buffer(&mut buffer, Some("location"), 0, false);
        assert!(!pastebuf_match_path_property_and_component_length(
            &buffer, &target, &shallow, ctx));
        let deep = fake_fcurve_in_buffer(&mut buffer, Some(HAND_R), 0, true);
        assert!(pastebuf_match_path_property_and_component_length(
            &buffer, &target, &deep, ctx));
    }

    #[test]
    fn match_property_from_multiple_index_matters() {
        let mut buffer = CopyBuffer::default();
        buffer.reset();
        let target = fake_fcurve(Some(HAND_L), 0);
        let ctx = MatchContext::new(false, false, false);
        for (path, index, expected) in [
            (HAND_L, 0, true),
            ("location", 0, true),
            ("location", 1, false),
            ("rotation_euler", 0, false),
            ("a.b.c.d.location", 0, true),
        ] {
            let source = fake_fcurve_in_buffer(&mut buffer, Some(path), index, false);
            assert_eq!(pastebuf_match_path_property(&buffer, &target, &source, ctx), expected);
        }
    }

    #[test]
    fn match_property_malformed_and_deleted_owner() {
        let mut buffer = CopyBuffer::default();
        buffer.reset();
        let target = fake_fcurve(Some(HAND_L), 0);
        let ctx = MatchContext::new(false, false, false);
        for bad in ["", "pose.bones[\"hand.L\"", "location.", "."] {
            let source = fake_fcurve_in_buffer(&mut buffer, Some(bad), 0, false);
            assert!(!pastebuf_match_path_property(&buffer, &target, &source, ctx), "{bad:?}");
        }
        let source = fake_fcurve_in_buffer(&mut buffer, Some(HAND_L), 0, true);
        buffer.owner_alive = false;
        assert!(!pastebuf_match_path_property(&buffer, &target, &source, ctx));
    }

    #[test]
    fn match_index_only_cases() {
        let target = fake_fcurve(Some("location"), 1);
        assert!(pastebuf_match_index_only(&target, &fake_fcurve(Some("scale"), 1)));
        assert!(!pastebuf_match_index_only(&target, &fake_fcurve(Some("location"), 0)));
    }
}
