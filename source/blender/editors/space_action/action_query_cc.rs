//! Channel queries for the Dope Sheet / Action editor.
//! Original: `source/blender/editors/space_action/action_query.cc` (163 lines).
//! STATUS: written-partial — collection dispatch, tag ordering and summary-tree
//! caching logic modelled over stand-ins; omitted: live animfilter arena,
//! depsgraph/context access, profiling scopes.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/action_query.cc";
pub const ORIGINAL_LINES: u32 = 163;
pub const STATUS: &str = "written-partial";
// Verified DNA_action_types.h eAnimEdit_Context values.
pub const SACTCONT_ACTION: i32 = 0;
pub const SACTCONT_SHAPEKEY: i32 = 1;
pub const SACTCONT_GPENCIL: i32 = 2;
pub const SACTCONT_DOPESHEET: i32 = 3;
pub const SACTCONT_MASK: i32 = 4;
pub const SACTCONT_CACHEFILE: i32 = 5;
pub const SACTCONT_TIMELINE: i32 = 6;
pub const ADS_FLAG_MINIMAL_GROUPING: u32 = 1 << 12; // ads flag bit (grouping toggle)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DopeSheetMode { Action=0, ShapeKey=1, GreasePencil=2, DopeSheet=3, Mask=4, CacheFile=5, Timeline=6 }
impl DopeSheetMode {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0=>Some(Self::Action),1=>Some(Self::ShapeKey),2=>Some(Self::GreasePencil),
                  3=>Some(Self::DopeSheet),4=>Some(Self::Mask),5=>Some(Self::CacheFile),
                  6=>Some(Self::Timeline),_=>None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelTag { Action, ActionSlot, AnimatedId, GreasePencilGroup, FCurveGroup, ShapeKey }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataChannelType { FCurve, GreasePencil, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collector { ActionEditor, ShapeKeyEditor, Animation }

/// collect_data_channels dispatch.
pub fn collector_for(mode: DopeSheetMode) -> Collector {
    match mode {
        DopeSheetMode::Action => Collector::ActionEditor,
        DopeSheetMode::ShapeKey => Collector::ShapeKeyEditor,
        _ => Collector::Animation,
    }
}

/// tag_order_for_dope_sheet_mode, including the default fall-through.
pub fn tag_order(mode: DopeSheetMode) -> &'static [ChannelTag] {
    use ChannelTag::*;
    match mode {
        DopeSheetMode::DopeSheet | DopeSheetMode::Timeline =>
            &[Action, AnimatedId, GreasePencilGroup, FCurveGroup],
        DopeSheetMode::Action =>
            &[ActionSlot, GreasePencilGroup, FCurveGroup],
        DopeSheetMode::GreasePencil =>
            &[AnimatedId, GreasePencilGroup, Action, FCurveGroup],
        DopeSheetMode::ShapeKey => &[ShapeKey],
        DopeSheetMode::Mask | DopeSheetMode::CacheFile =>
            &[Action, AnimatedId, GreasePencilGroup, FCurveGroup],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Channel { pub name: String, pub kind: DataChannelType, pub tag: ChannelTag, pub summary: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filters { pub minimal_grouping: bool, pub allowlist: Vec<DataChannelType> }
#[derive(Clone, Debug, Default)]
pub struct ChannelArena {
    pub channels: Vec<Channel>, pub filters: Filters,
    pub mode: Option<DopeSheetMode>, pub hash: u64, pub grouped: bool,
}
impl ChannelArena {
    pub fn compute_hash(&mut self) {
        // FNV-1a over names/kinds/tags: stands in for compute_datachannel_hash.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for c in &self.channels {
            for b in c.name.bytes() { h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3); }
            h = (h ^ c.kind as u64).wrapping_mul(0x100_0000_01b3);
            h = (h ^ c.tag as u64).wrapping_mul(0x100_0000_01b3);
        }
        self.hash = h;
    }
    pub fn is_same_as(&self, other: &ChannelArena) -> bool {
        self.hash == other.hash && self.channels.len() == other.channels.len()
            && self.mode == other.mode
    }
    /// group_channels stand-in: sort by tag order, mark group heads as summaries.
    pub fn group_channels(&mut self) {
        let Some(mode) = self.mode else { return };
        let order = tag_order(mode);
        let rank = |t: ChannelTag| order.iter().position(|x| *x == t).unwrap_or(usize::MAX);
        self.channels.sort_by_key(|c| rank(c.tag));
        let mut prev: Option<ChannelTag> = None;
        for c in &mut self.channels {
            c.summary = prev != Some(c.tag);
            prev = Some(c.tag);
        }
        self.grouped = true;
    }
}

#[derive(Clone, Debug, Default)]
pub struct SpaceActionStandIn {
    pub mode: DopeSheetMode, pub ads_flag: u32,
    pub source_channels: Vec<Channel>,
    pub cached_summary: Option<ChannelArena>, pub last_used: u64,
}
impl Default for DopeSheetMode { fn default() -> Self { Self::DopeSheet } }

/// get_data_channels: data channels only, no grouping. None = no space (upstream asserts).
pub fn get_data_channels(space: Option<&SpaceActionStandIn>) -> Option<ChannelArena> {
    let space = space?;
    let mut arena = ChannelArena { channels: space.source_channels.clone(),
        filters: Filters { minimal_grouping: space.ads_flag & ADS_FLAG_MINIMAL_GROUPING != 0,
                           allowlist: vec![] },
        mode: Some(space.mode), hash: 0, grouped: false };
    arena.compute_hash();
    Some(arena)
}

/// build_summary_tree: returns None when the cached arena is unchanged
/// (upstream returns an empty optional to skip regrouping/UI resync).
pub fn build_summary_tree(space: &SpaceActionStandIn) -> Option<ChannelArena> {
    let mut arena = ChannelArena {
        channels: space.source_channels.iter()
            .filter(|c| matches!(c.kind, DataChannelType::FCurve | DataChannelType::GreasePencil))
            .cloned().collect(),
        filters: Filters { minimal_grouping: space.ads_flag & ADS_FLAG_MINIMAL_GROUPING != 0,
                           allowlist: vec![DataChannelType::FCurve, DataChannelType::GreasePencil] },
        mode: Some(space.mode), hash: 0, grouped: false };
    arena.compute_hash();
    if let Some(cached) = &space.cached_summary {
        if arena.is_same_as(cached) { return None; }
    }
    arena.group_channels();
    Some(arena)
}

/// get_summary_tree: rebuild only when changed; bumps the runtime use counter.
pub fn get_summary_tree(space: &mut SpaceActionStandIn) -> &ChannelArena {
    if let Some(fresh) = build_summary_tree(space) {
        space.last_used += 1;
        space.cached_summary = Some(fresh);
    }
    space.cached_summary.as_ref().expect("summary built on first call")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ch(n:&str,k:DataChannelType,t:ChannelTag)->Channel{Channel{name:n.into(),kind:k,tag:t,summary:false}}
    #[test] fn dispatch_and_tag_order() {
        assert_eq!(collector_for(DopeSheetMode::Action), Collector::ActionEditor);
        assert_eq!(collector_for(DopeSheetMode::Mask), Collector::Animation);
        assert_eq!(tag_order(DopeSheetMode::ShapeKey), &[ChannelTag::ShapeKey]);
        assert_eq!(tag_order(DopeSheetMode::Action)[0], ChannelTag::ActionSlot);
        assert_eq!(DopeSheetMode::from_i32(6), Some(DopeSheetMode::Timeline));
    }
    #[test] fn summary_cache_skips_unchanged() {
        let mut s = SpaceActionStandIn { mode: DopeSheetMode::DopeSheet, ads_flag: 0,
            source_channels: vec![ch("loc",DataChannelType::FCurve,ChannelTag::FCurveGroup),
                                  ch("other",DataChannelType::Other,ChannelTag::Action)],
            cached_summary: None, last_used: 0 };
        assert_eq!(get_summary_tree(&mut s).channels.len(), 1); // allowlist filters Other
        assert_eq!(s.last_used, 1);
        let _ = get_summary_tree(&mut s);
        assert_eq!(s.last_used, 1); // unchanged: no rebuild
        s.source_channels.push(ch("rot",DataChannelType::FCurve,ChannelTag::FCurveGroup));
        assert_eq!(get_summary_tree(&mut s).channels.len(), 2);
        assert_eq!(s.last_used, 2);
    }
    #[test] fn no_space_no_channels() { assert!(get_data_channels(None).is_none()); }
}
