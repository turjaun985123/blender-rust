//! Rust port of upstream Blender file `source/blender/sequencer/intern/iterator.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/iterator.cc";
pub const ORIGINAL_LINES: u32 = 280;
pub const STATUS: &str = "written";

//! Strip iteration and rendered-strip queries over stand-in strips.

pub const STRIP_TYPE_META: u32 = 1;
pub const STRIP_TYPE_SOUND: u32 = 4;
pub const STRIP_TYPE_CROSS: u32 = 8;
pub const STRIP_TYPE_COMPOSITOR: u32 = 16;
pub const STRIP_TYPE_WIPE: u32 = 25;
pub const STRIP_TYPE_ADJUSTMENT: u32 = 31;
pub const STRIP_TYPE_GAUSSIAN_BLUR: u32 = 40;
pub const STRIP_TYPE_COLORMIX: u32 = 42;
pub const STRIP_BLEND_REPLACE: u32 = 0;
pub const SEQ_SELECT: u32 = 1 << 0;
pub const SEQ_MUTE: u32 = 1 << 5;
pub const SEQ_CHANNEL_MUTE: u32 = 1 << 1;

#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub channel: i32,
    pub flag: u32,
    pub blend_mode: u32,
    /// Displayed range [start, end); intersects_frame tests this.
    pub startdisp: i32,
    pub enddisp: i32,
    pub input1: Option<String>,
    pub input2: Option<String>,
    pub children: Vec<Strip>,
}
impl Strip {
    pub fn is_effect(&self) -> bool {
        (STRIP_TYPE_CROSS..=STRIP_TYPE_COMPOSITOR).contains(&self.strip_type)
            || (STRIP_TYPE_WIPE..=STRIP_TYPE_ADJUSTMENT).contains(&self.strip_type)
            || (STRIP_TYPE_GAUSSIAN_BLUR..=STRIP_TYPE_COLORMIX).contains(&self.strip_type)
    }
    pub fn is_effect_with_inputs(&self) -> bool {
        self.is_effect() && (self.input1.is_some() || self.input2.is_some())
    }
    pub fn intersects_frame(&self, frame: i32) -> bool {
        frame >= self.startdisp && frame < self.enddisp
    }
}

#[derive(Clone, Debug, Default)]
pub struct SeqTimelineChannel {
    pub index: i32,
    pub flag: u32,
}

/// Relation flags for `expand_strips`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StripRelation(pub u32);
impl StripRelation {
    pub const EFFECTS: Self = Self(1 << 0);
    pub const INPUTS: Self = Self(1 << 1);
    pub const META_CONTENTS: Self = Self(1 << 2);
    pub const CONNECTED: Self = Self(1 << 3);
    pub const SELECTED_CONNECTED: Self = Self(1 << 4);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl std::ops::BitOr for StripRelation {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

/// External relations the original resolves through Editing lookups.
#[derive(Clone, Debug, Default)]
pub struct Relations {
    /// effect strip name -> input strip names it consumes (reverse lookup source)
    pub effects_of: Vec<(String, String)>,
    pub connected: Vec<(String, String)>,
}

fn find<'a>(strips: &'a [Strip], name: &str) -> Option<&'a Strip> {
    for s in strips {
        if s.name == name { return Some(s); }
        if let Some(f) = find(&s.children, name) { return Some(f); }
    }
    None
}

fn strip_for_each_recursive<F: FnMut(&Strip) -> bool>(seqbase: &[Strip], cb: &mut F) -> bool {
    for strip in seqbase {
        if !cb(strip) { return false; }
        if strip.strip_type == STRIP_TYPE_META
            && !strip_for_each_recursive(&strip.children, cb) {
            return false;
        }
    }
    true
}

/// Visit every strip, recursing into meta strips; callback returning
/// false stops the walk.
pub fn foreach_strip<F: FnMut(&Strip) -> bool>(seqbase: &[Strip], mut cb: F) {
    strip_for_each_recursive(seqbase, &mut cb);
}

fn push_unique(out: &mut Vec<String>, name: &str) {
    if !out.iter().any(|n| n == name) { out.push(name.to_owned()); }
}

/// Grow `strips` (names, insertion-ordered set) by the requested relations.
/// Newly added strips are themselves visited, as upstream.
pub fn expand_strips(
    seqbase: &[Strip],
    relations: &Relations,
    strips: &mut Vec<String>,
    include: StripRelation,
) {
    debug_assert!(!(include.contains(StripRelation::CONNECTED)
        && include.contains(StripRelation::SELECTED_CONNECTED)));
    let mut i = 0;
    while i < strips.len() {
        let name = strips[i].clone();
        i += 1;
        let Some(strip) = find(seqbase, &name) else { continue };
        if include.contains(StripRelation::EFFECTS) {
            for (effect, input) in &relations.effects_of {
                if input == &name { push_unique(strips, effect); }
            }
        }
        if include.contains(StripRelation::INPUTS) && strip.is_effect() {
            if let Some(n) = &strip.input1 { push_unique(strips, n); }
            if let Some(n) = &strip.input2 { push_unique(strips, n); }
        }
        if include.contains(StripRelation::META_CONTENTS) && strip.strip_type == STRIP_TYPE_META {
            for child in &strip.children { push_unique(strips, &child.name); }
        }
        if include.contains(StripRelation::CONNECTED) {
            for (a, b) in &relations.connected {
                if a == &name { push_unique(strips, b); }
                if b == &name { push_unique(strips, a); }
            }
        }
        if include.contains(StripRelation::SELECTED_CONNECTED) {
            for (a, b) in &relations.connected {
                let other = if a == &name { Some(b) } else if b == &name { Some(a) } else { None };
                if let Some(o) = other {
                    if find(seqbase, o).is_some_and(|s| s.flag & SEQ_SELECT != 0) {
                        push_unique(strips, o);
                    }
                }
            }
        }
    }
}

fn query_all_recursive(seqbase: &[Strip], out: &mut Vec<String>) {
    for strip in seqbase {
        if strip.strip_type == STRIP_TYPE_META {
            query_all_recursive(&strip.children, out);
        }
        push_unique(out, &strip.name);
    }
}
/// All strips including meta contents (children before their meta strip).
pub fn query_all_strips_recursive(seqbase: &[Strip]) -> Vec<String> {
    let mut out = Vec::new();
    query_all_recursive(seqbase, &mut out);
    out
}

fn query_at_frame_recursive(seqbase: &[Strip], frame: i32, out: &mut Vec<String>) {
    for strip in seqbase {
        if !strip.intersects_frame(frame) { continue; }
        if strip.strip_type == STRIP_TYPE_META {
            query_at_frame_recursive(&strip.children, frame, out);
        }
        push_unique(out, &strip.name);
    }
}
pub fn query_strips_recursive_at_frame(seqbase: &[Strip], frame: i32) -> Vec<String> {
    let mut out = Vec::new();
    query_at_frame_recursive(seqbase, frame, &mut out);
    out
}

pub fn query_all_strips(seqbase: &[Strip]) -> Vec<String> {
    seqbase.iter().map(|s| s.name.clone()).collect()
}
pub fn query_selected_strips(seqbase: &[Strip]) -> Vec<String> {
    seqbase.iter().filter(|s| s.flag & SEQ_SELECT != 0).map(|s| s.name.clone()).collect()
}
pub fn query_unselected_strips(seqbase: &[Strip]) -> Vec<String> {
    seqbase.iter().filter(|s| s.flag & SEQ_SELECT == 0).map(|s| s.name.clone()).collect()
}
fn query_strips_at_frame(seqbase: &[Strip], frame: i32) -> Vec<String> {
    seqbase.iter().filter(|s| s.intersects_frame(frame)).map(|s| s.name.clone()).collect()
}

fn collection_filter_channel_up_to_incl(
    seqbase: &[Strip], stack: &mut Vec<String>, channel: i32,
) {
    stack.retain(|n| find(seqbase, n).is_some_and(|s| s.channel <= channel));
}

fn relation_is_effect_of_strip(effect: &Strip, target: &Strip) -> bool {
    effect.input1.as_deref() == Some(&target.name)
        || effect.input2.as_deref() == Some(&target.name)
}

/// Whether `target` must be rendered given the other strips in the stack.
pub fn must_render_strip(seqbase: &[Strip], stack: &[String], target: &Strip) -> bool {
    let mut has_effect_in_stack = false;
    for name in stack {
        let Some(strip) = find(seqbase, name) else { continue };
        if strip.blend_mode == STRIP_BLEND_REPLACE && target.channel < strip.channel {
            return false;
        }
        if strip.is_effect() && relation_is_effect_of_strip(strip, target) {
            if target.channel >= strip.channel { return true; }
            has_effect_in_stack = true;
        }
    }
    if target.is_effect_with_inputs() { return true; }
    !has_effect_in_stack
}

fn render_is_muted(channels: &[SeqTimelineChannel], strip: &Strip) -> bool {
    if strip.flag & SEQ_MUTE != 0 { return true; }
    channels.iter().any(|c| c.index == strip.channel && c.flag & SEQ_CHANNEL_MUTE != 0)
}

fn collection_filter_rendered_strips(
    seqbase: &[Strip], stack: &mut Vec<String>, channels: &[SeqTimelineChannel],
) {
    stack.retain(|n| {
        find(seqbase, n).is_some_and(|s| {
            s.strip_type != STRIP_TYPE_SOUND && !render_is_muted(channels, s)
        })
    });
    let snapshot = stack.clone();
    stack.retain(|n| {
        find(seqbase, n).is_some_and(|s| must_render_strip(seqbase, &snapshot, s))
    });
}

pub fn query_rendered_strips(
    seqbase: &[Strip],
    channels: &[SeqTimelineChannel],
    frame: i32,
    displayed_channel: i32,
) -> Vec<String> {
    let mut strips = query_strips_at_frame(seqbase, frame);
    if displayed_channel != 0 {
        collection_filter_channel_up_to_incl(seqbase, &mut strips, displayed_channel);
    }
    collection_filter_rendered_strips(seqbase, &mut strips, channels);
    strips
}

pub fn query_rendered_strips_sorted(
    seqbase: &[Strip],
    channels: &[SeqTimelineChannel],
    frame: i32,
    chanshown: i32,
) -> Vec<String> {
    let mut strips = query_rendered_strips(seqbase, channels, frame, chanshown);
    strips.sort_by_key(|n| find(seqbase, n).map_or(0, |s| s.channel));
    strips
}

#[cfg(test)]
mod tests {
    use super::*;
    fn strip(name: &str, ty: u32, ch: i32) -> Strip {
        Strip { name: name.into(), strip_type: ty, channel: ch,
                startdisp: 1, enddisp: 100, ..Default::default() }
    }
    #[test]
    fn recursive_queries_children_first() {
        let mut meta = strip("meta", STRIP_TYPE_META, 2);
        meta.children.push(strip("inner", 0, 1));
        let base = vec![strip("a", 0, 1), meta];
        assert_eq!(query_all_strips_recursive(&base), ["a", "inner", "meta"]);
        let mut seen = Vec::new();
        foreach_strip(&base, |s| { seen.push(s.name.clone()); true });
        assert_eq!(seen, ["a", "meta", "inner"]);
    }
    #[test]
    fn replace_blend_hides_lower_strips() {
        let base = vec![strip("low", 0, 1), strip("top", 0, 2)];
        let stack = query_rendered_strips_sorted(&base, &[], 10, 0);
        assert_eq!(stack, ["top"]);
    }
    #[test]
    fn expand_inputs_and_effects() {
        let mut fx = strip("fx", STRIP_TYPE_CROSS, 3);
        fx.input1 = Some("a".into());
        let base = vec![strip("a", 0, 1), fx];
        let rel = Relations { effects_of: vec![("fx".into(), "a".into())], connected: vec![] };
        let mut set = vec!["a".to_string()];
        expand_strips(&base, &rel, &mut set, StripRelation::EFFECTS);
        assert_eq!(set, ["a", "fx"]);
    }
}
