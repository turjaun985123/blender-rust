//! `AnimKeylist`: columns of keys sharing a frame, plus key-blocks
//! (held ranges), built from F-Curves / summaries / grease-pencil cels
//! / mask shapes / sequencer strips, with exact/next/prev/closest
//! lookup for dope-sheet drawing and navigation.
//!
//! Source traversal over Scene/Object/Action/GPencil/Mask/Sequencer
//! DNA is modelled by feeding already-collected [`KeySource`] entries;
//! the column/block computation and lookup logic is substantive.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/keyframes_keylist.cc";
pub const ORIGINAL_LINES: u32 = 1504;
pub const STATUS: &str = "written-partial: Scene/Object/Action/GreasePencil/Mask/Sequencer DNA traversal replaced by collected KeySource entries";

/// Frame equality tolerance (`is_cfra_eq` uses a small epsilon so
/// sub-frame keys from different curves share a column).
pub const CFRA_EPSILON: f32 = 0.01;
pub fn is_cfra_eq(a: f32, b: f32) -> bool { (a - b).abs() <= CFRA_EPSILON }
pub fn is_cfra_lt(a: f32, b: f32) -> bool { a < b - CFRA_EPSILON }

pub mod actkey_flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const MOVING: u32 = 1 << 1;
    pub const KEYBLOCK: u32 = 1 << 2;
    pub const EXTREME: u32 = 1 << 3;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Aligned, Vector, Auto, AutoClamped }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtremeType { None, Max, Min, Mixed }

/// One key feeding the keylist, from any source type.
#[derive(Clone, Debug, PartialEq)]
pub struct KeySource {
    pub frame: f32,
    pub value: f32,
    pub selected: bool,
    pub handle_type: HandleType,
    /// Held until this frame (grease-pencil cel / constant key), if any.
    pub hold_until: Option<f32>,
    pub source_name: String,
}
impl KeySource {
    pub fn bezt(frame: f32, value: f32, selected: bool) -> Self {
        Self { frame, value, selected, handle_type: HandleType::AutoClamped,
               hold_until: None, source_name: String::new() }
    }
    pub fn cel(frame: f32, hold_until: f32, selected: bool) -> Self {
        Self { frame, value: 0.0, selected, handle_type: HandleType::Free,
               hold_until: Some(hold_until), source_name: String::new() }
    }
}

/// `ActKeyColumn`: all keys at (approximately) one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct ActKeyColumn {
    pub cfra: f32,
    pub totkey: usize,
    pub selkey: usize,
    pub flag: u32,
    pub handle_type: HandleType,
    pub extreme_type: ExtremeType,
}
impl ActKeyColumn {
    pub fn new(cfra: f32) -> Self {
        Self { cfra, totkey: 0, selkey: 0, flag: 0,
               handle_type: HandleType::Free, extreme_type: ExtremeType::None }
    }
    pub fn selected(&self) -> bool { self.selkey > 0 }
    pub fn all_selected(&self) -> bool { self.totkey > 0 && self.selkey == self.totkey }
}

/// `ActKeyBlock`: a held range between two columns.
#[derive(Clone, Debug, PartialEq)]
pub struct ActKeyBlock {
    pub start_frame: f32,
    pub end_frame: f32,
    pub flag: u32,
    pub totkey: usize,
    pub selkey: usize,
}
impl ActKeyBlock {
    pub fn is_valid(&self) -> bool {
        self.end_frame > self.start_frame && self.totkey > 0
    }
    pub fn selected(&self) -> bool { self.selkey > 0 }
}

/// Determine a column's extreme type from neighbour values.
pub fn bezt_extreme_type(prev: Option<f32>, value: f32, next: Option<f32>) -> ExtremeType {
    match (prev, next) {
        (Some(p), Some(n)) => {
            if value >= p && value >= n && (value > p || value > n) {
                ExtremeType::Max
            } else if value <= p && value <= n && (value < p || value < n) {
                ExtremeType::Min
            } else {
                ExtremeType::None
            }
        }
        _ => ExtremeType::None,
    }
}
fn merge_extreme(a: ExtremeType, b: ExtremeType) -> ExtremeType {
    match (a, b) {
        (ExtremeType::None, x) | (x, ExtremeType::None) => x,
        (x, y) if x == y => x,
        _ => ExtremeType::Mixed,
    }
}
fn merge_handle(a: HandleType, b: HandleType) -> HandleType {
    // A column shows the "least automatic" handle type present.
    let rank = |h: HandleType| match h {
        HandleType::Free => 0,
        HandleType::Aligned => 1,
        HandleType::Vector => 2,
        HandleType::Auto => 3,
        HandleType::AutoClamped => 4,
    };
    if rank(a) <= rank(b) { a } else { b }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimKeylist {
    pub columns: Vec<ActKeyColumn>,
    pub blocks: Vec<ActKeyBlock>,
    /// Index of last column returned by a find, for O(1) repeat access
    /// (`keylist_reset_last_accessed` / direct-access preparation).
    last_accessed: Option<usize>,
}
impl AnimKeylist {
    pub fn new() -> Self { Self::default() }
    pub fn is_empty(&self) -> bool { self.columns.is_empty() }
    pub fn array_len(&self) -> usize { self.columns.len() }
    pub fn array(&self) -> &[ActKeyColumn] { &self.columns }
    pub fn reset_last_accessed(&mut self) { self.last_accessed = None; }
    /// Sort + merge duplicate frames (`keylist_runtime_init`).
    pub fn prepare_for_direct_access(&mut self) {
        self.columns.sort_by(|a, b| {
            a.cfra.partial_cmp(&b.cfra).unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut merged: Vec<ActKeyColumn> = Vec::with_capacity(self.columns.len());
        for col in std::mem::take(&mut self.columns) {
            if let Some(last) = merged.last_mut() {
                if is_cfra_eq(last.cfra, col.cfra) {
                    last.totkey += col.totkey;
                    last.selkey += col.selkey;
                    last.flag |= col.flag;
                    last.handle_type = merge_handle(last.handle_type, col.handle_type);
                    last.extreme_type = merge_extreme(last.extreme_type, col.extreme_type);
                    continue;
                }
            }
            merged.push(col);
        }
        self.columns = merged;
        for col in &mut self.columns {
            if col.selected() {
                col.flag |= actkey_flag::SELECTED;
            } else {
                col.flag &= !actkey_flag::SELECTED;
            }
            if col.extreme_type != ExtremeType::None {
                col.flag |= actkey_flag::EXTREME;
            }
        }
        self.reset_last_accessed();
    }
    pub fn first_last(&self) -> Option<(f32, f32)> {
        match (self.columns.first(), self.columns.last()) {
            (Some(a), Some(b)) => Some((a.cfra, b.cfra)),
            _ => None,
        }
    }
    pub fn all_keys_frame_range(&self) -> Option<(f32, f32)> { self.first_last() }
    pub fn selected_keys_frame_range(&self) -> Option<(f32, f32)> {
        let mut iter = self.columns.iter().filter(|c| c.selected()).map(|c| c.cfra);
        let first = iter.next()?;
        let last = iter.last().unwrap_or(first);
        Some((first, last))
    }

    fn lower_bound(&self, frame: f32) -> usize {
        self.columns.partition_point(|c| is_cfra_lt(c.cfra, frame))
    }
    fn upper_bound(&self, frame: f32) -> usize {
        self.columns.partition_point(|c| !is_cfra_lt(frame, c.cfra))
    }
    pub fn find_exact(&mut self, frame: f32) -> Option<&ActKeyColumn> {
        if let Some(i) = self.last_accessed {
            if self.columns.get(i).map(|c| is_cfra_eq(c.cfra, frame)).unwrap_or(false) {
                return self.columns.get(i);
            }
        }
        let i = self.lower_bound(frame);
        if self.columns.get(i).map(|c| is_cfra_eq(c.cfra, frame)).unwrap_or(false) {
            self.last_accessed = Some(i);
            self.columns.get(i)
        } else {
            None
        }
    }
    pub fn find_next(&self, frame: f32) -> Option<&ActKeyColumn> {
        self.columns.get(self.upper_bound(frame))
    }
    pub fn find_prev(&self, frame: f32) -> Option<&ActKeyColumn> {
        let i = self.lower_bound(frame);
        if i == 0 { None } else { self.columns.get(i - 1) }
    }
    pub fn find_closest(&self, frame: f32) -> Option<&ActKeyColumn> {
        let next = self.find_next(frame);
        let prev = self.find_prev(frame);
        match (prev, next) {
            (Some(p), Some(n)) => {
                if (frame - p.cfra).abs() <= (n.cfra - frame).abs() { Some(p) } else { Some(n) }
            }
            (Some(p), None) => Some(p),
            (None, n) => n,
        }
    }
    pub fn find_any_between(&self, start: f32, end: f32) -> Option<&ActKeyColumn> {
        let i = self.lower_bound(start);
        self.columns.get(i).filter(|c| !is_cfra_lt(end, c.cfra))
    }
    pub fn columns_in_range(&self, start: f32, end: f32) -> &[ActKeyColumn] {
        let lo = self.lower_bound(start);
        let hi = self.upper_bound(end);
        if lo >= hi { &[] } else { &self.columns[lo..hi] }
    }
}

/// Add/update one column from a key (`keylist_add_or_update_column`).
pub fn keylist_add_or_update_column(keylist: &mut AnimKeylist, key: &KeySource,
                                    extreme: ExtremeType) {
    if let Some(col) = keylist.columns.iter_mut().find(|c| is_cfra_eq(c.cfra, key.frame)) {
        col.totkey += 1;
        if key.selected { col.selkey += 1; }
        col.handle_type = merge_handle(col.handle_type, key.handle_type);
        col.extreme_type = merge_extreme(col.extreme_type, extreme);
    } else {
        let mut col = ActKeyColumn::new(key.frame);
        col.totkey = 1;
        col.selkey = usize::from(key.selected);
        col.handle_type = key.handle_type;
        col.extreme_type = extreme;
        keylist.columns.push(col);
    }
}

/// Build columns + held blocks from collected keys of any source.
pub fn keylist_from_sources(sources: &[KeySource]) -> AnimKeylist {
    let mut keylist = AnimKeylist::new();
    // Extremes need per-source neighbour values; group by source name.
    let mut by_source: Vec<(&str, Vec<&KeySource>)> = Vec::new();
    for key in sources {
        if let Some((_, group)) = by_source.iter_mut().find(|(n, _)| *n == key.source_name) {
            group.push(key);
        } else {
            by_source.push((&key.source_name, vec![key]));
        }
    }
    for (_, mut group) in by_source {
        group.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap_or(std::cmp::Ordering::Equal));
        for (i, key) in group.iter().enumerate() {
            let prev = i.checked_sub(1).map(|j| group[j].value);
            let next = group.get(i + 1).map(|k| k.value);
            let extreme = bezt_extreme_type(prev, key.value, next);
            keylist_add_or_update_column(&mut keylist, key, extreme);
        }
    }
    // Held ranges become key-blocks.
    for key in sources {
        if let Some(until) = key.hold_until {
            if until > key.frame {
                if let Some(block) = keylist.blocks.iter_mut().find(|b| {
                    is_cfra_eq(b.start_frame, key.frame) && is_cfra_eq(b.end_frame, until)
                }) {
                    block.totkey += 1;
                    if key.selected { block.selkey += 1; }
                } else {
                    keylist.blocks.push(ActKeyBlock {
                        start_frame: key.frame,
                        end_frame: until,
                        flag: actkey_flag::KEYBLOCK
                            | if key.selected { actkey_flag::SELECTED } else { 0 },
                        totkey: 1,
                        selkey: usize::from(key.selected),
                    });
                }
            }
        }
    }
    keylist.blocks.sort_by(|a, b| {
        a.start_frame.partial_cmp(&b.start_frame).unwrap_or(std::cmp::Ordering::Equal)
    });
    keylist.prepare_for_direct_access();
    keylist
}

/// Summary keylist: one column per frame across all given curves,
/// optionally only counting selected keys (`summary_to_keylist`).
pub fn summary_to_keylist(curves: &[Vec<KeySource>], only_selected: bool) -> AnimKeylist {
    let sources: Vec<KeySource> = curves
        .iter()
        .flat_map(|c| c.iter().cloned())
        .filter(|k| !only_selected || k.selected)
        .collect();
    keylist_from_sources(&sources)
}

/// Action-slot summary with bone-selection filtering: keys from
/// unselected bones are dropped when `bone_selection_only` is set.
pub fn action_slot_summary_to_keylist(
    entries: &[(String, bool, Vec<KeySource>)], // (bone name, bone selected, keys)
    bone_selection_only: bool,
) -> AnimKeylist {
    let mut sources = Vec::new();
    for (bone, bone_selected, keys) in entries {
        if bone_selection_only && !bone.is_empty() && !bone_selected {
            continue;
        }
        for key in keys {
            let mut key = key.clone();
            if key.source_name.is_empty() {
                key.source_name = bone.clone();
            }
            sources.push(key);
        }
    }
    keylist_from_sources(&sources)
}

/// Valid hold block containing `frame`, if any
/// (`actkeyblock_get_valid_hold`).
pub fn actkeyblock_get_valid_hold(keylist: &AnimKeylist, frame: f32) -> Option<&ActKeyBlock> {
    keylist
        .blocks
        .iter()
        .find(|b| b.is_valid() && frame >= b.start_frame && frame < b.end_frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn keys(frames: &[f32]) -> Vec<KeySource> {
        frames.iter().map(|&f| KeySource::bezt(f, f, false)).collect()
    }
    #[test]
    fn columns_merge_near_frames() {
        let mut sources = keys(&[1.0, 10.0, 20.0]);
        sources.push(KeySource::bezt(10.005, 5.0, true));
        let list = keylist_from_sources(&sources);
        assert_eq!(list.array_len(), 3);
        assert_eq!(list.columns[1].totkey, 2);
        assert_eq!(list.columns[1].selkey, 1);
        assert_eq!(list.all_keys_frame_range(), Some((1.0, 20.0)));
        assert_eq!(list.selected_keys_frame_range(), Some((10.0, 10.0)));
    }
    #[test]
    fn find_exact_next_prev_closest() {
        let mut list = keylist_from_sources(&keys(&[1.0, 10.0, 20.0, 30.0]));
        assert_eq!(list.find_exact(10.0).map(|c| c.cfra), Some(10.0));
        assert_eq!(list.find_exact(11.0), None);
        assert_eq!(list.find_next(10.0).map(|c| c.cfra), Some(20.0));
        assert_eq!(list.find_next(30.0), None);
        assert_eq!(list.find_prev(10.0).map(|c| c.cfra), Some(1.0));
        assert_eq!(list.find_prev(1.0), None);
        assert_eq!(list.find_closest(14.0).map(|c| c.cfra), Some(10.0));
        assert_eq!(list.find_closest(16.0).map(|c| c.cfra), Some(20.0));
        assert_eq!(list.find_any_between(5.0, 15.0).map(|c| c.cfra), Some(10.0));
        assert_eq!(list.find_any_between(11.0, 19.0), None);
        assert_eq!(list.columns_in_range(10.0, 20.0).len(), 2);
    }
    #[test]
    fn extremes_and_blocks() {
        let mut sources = vec![
            KeySource::bezt(1.0, 0.0, false),
            KeySource::bezt(10.0, 5.0, false),
            KeySource::bezt(20.0, 0.0, false),
            KeySource::cel(30.0, 40.0, true),
        ];
        for s in &mut sources { s.source_name = "curve".into(); }
        let list = keylist_from_sources(&sources);
        assert_eq!(list.columns[1].extreme_type, ExtremeType::Max);
        assert_eq!(list.blocks.len(), 1);
        assert!(actkeyblock_get_valid_hold(&list, 35.0).is_some());
        assert!(actkeyblock_get_valid_hold(&list, 40.0).is_none());
    }
    #[test]
    fn summary_and_bone_selection() {
        let curves = vec![keys(&[1.0, 10.0]), keys(&[10.0, 20.0])];
        let list = summary_to_keylist(&curves, false);
        assert_eq!(list.array_len(), 3);
        assert_eq!(list.columns[1].totkey, 2);
        let entries = vec![
            ("Arm.L".to_string(), true, keys(&[1.0])),
            ("Arm.R".to_string(), false, keys(&[5.0])),
            (String::new(), false, keys(&[9.0])),
        ];
        let filtered = action_slot_summary_to_keylist(&entries, true);
        assert_eq!(filtered.array_len(), 2);
        assert!(filtered.columns.iter().all(|c| c.cfra != 5.0));
    }
    #[test]
    fn empty_keylist() {
        let mut list = AnimKeylist::new();
        assert!(list.is_empty());
        assert_eq!(list.find_exact(1.0), None);
        assert_eq!(list.find_closest(1.0), None);
        assert_eq!(list.all_keys_frame_range(), None);
    }
}
