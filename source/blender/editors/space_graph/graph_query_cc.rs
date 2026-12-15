//! Graph editor channel queries over local stand-in channels.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_query.cc";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial: real animfilter collection/grouping and UI-state arena omitted; local channel stand-ins used";

pub const SIPO_MODE_ANIMATION: i32 = 0;
pub const SIPO_MODE_DRIVERS: i32 = 1;
pub const ADS_FLAG_MINIMAL_GROUPING: u32 = 1 << 5;

pub mod filter {
    pub const DATA_VISIBLE: u32 = 1 << 0;
    pub const CURVE_VISIBLE: u32 = 1 << 1;
    pub const FCURVES_ONLY: u32 = 1 << 2;
    pub const NO_DUPLIS: u32 = 1 << 3;
    pub const SEL: u32 = 1 << 4;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataChannelType { FCurve, Driver }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelTagType { Action, AnimatedId, FCurveGroup }

pub fn get_tag_order() -> [ChannelTagType; 3] {
    [ChannelTagType::Action, ChannelTagType::AnimatedId, ChannelTagType::FCurveGroup]
}

#[derive(Clone, Debug, PartialEq)]
pub struct DataChannel {
    pub name: String,
    pub kind: DataChannelType,
    pub data_visible: bool,
    pub curve_visible: bool,
    pub selected: bool,
    pub action: Option<String>,
    pub animated_id: Option<String>,
    pub group: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelFilters { pub channel_type_allowlist: Vec<DataChannelType> }
#[derive(Clone, Debug, PartialEq)]
pub struct SummaryChannel {
    pub tag: ChannelTagType,
    pub label: String,
    pub channel_indices: Vec<usize>,
    pub ui_state_key: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelArena {
    pub filters: ChannelFilters,
    pub channels: Vec<DataChannel>,
    pub summary_channels: Vec<SummaryChannel>,
    pub use_minimal_grouping: bool,
    pub tag_order: [ChannelTagType; 3],
    pub datachannel_hash: u64,
}
impl ChannelArena {
    fn compute_hash(&mut self) {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |bytes: &[u8]| {
            for &b in bytes { h ^= u64::from(b); h = h.wrapping_mul(0x100_0000_01b3); }
        };
        for ch in &self.channels {
            mix(ch.name.as_bytes());
            mix(&[ch.kind as u8, ch.selected as u8, ch.curve_visible as u8]);
            mix(ch.action.as_deref().unwrap_or("").as_bytes());
            mix(ch.animated_id.as_deref().unwrap_or("").as_bytes());
            mix(ch.group.as_deref().unwrap_or("").as_bytes());
        }
        mix(&[self.use_minimal_grouping as u8]);
        self.datachannel_hash = h;
    }
    pub fn is_same_as(&self, other: &ChannelArena) -> bool {
        self.datachannel_hash == other.datachannel_hash
            && self.filters == other.filters
            && self.use_minimal_grouping == other.use_minimal_grouping
    }
}

pub fn editable_fcurve_filter(only_selected: bool) -> u32 {
    let mut f = filter::DATA_VISIBLE | filter::CURVE_VISIBLE
        | filter::FCURVES_ONLY | filter::NO_DUPLIS;
    if only_selected { f |= filter::SEL; }
    f
}
pub fn get_editable_fcurves(channels: &[DataChannel], only_selected: bool)
    -> Vec<DataChannel>
{
    let f = editable_fcurve_filter(only_selected);
    let mut seen: Vec<String> = Vec::new();
    channels.iter().filter(|ch| {
        if f & filter::DATA_VISIBLE != 0 && !ch.data_visible { return false; }
        if f & filter::CURVE_VISIBLE != 0 && !ch.curve_visible { return false; }
        if ch.kind != DataChannelType::FCurve { return false; }
        if f & filter::SEL != 0 && !ch.selected { return false; }
        if seen.contains(&ch.name) { return false; }
        seen.push(ch.name.clone());
        true
    }).cloned().collect()
}

fn group_channels(arena: &mut ChannelArena) {
    arena.summary_channels.clear();
    if arena.use_minimal_grouping {
        if !arena.channels.is_empty() {
            arena.summary_channels.push(SummaryChannel {
                tag: ChannelTagType::Action, label: "Summary".into(),
                channel_indices: (0..arena.channels.len()).collect(),
                ui_state_key: "summary".into(),
            });
        }
        return;
    }
    for tag in arena.tag_order {
        for (i, ch) in arena.channels.iter().enumerate() {
            let label = match tag {
                ChannelTagType::Action => ch.action.clone(),
                ChannelTagType::AnimatedId => ch.animated_id.clone(),
                ChannelTagType::FCurveGroup => ch.group.clone(),
            };
            if let Some(label) = label {
                let key = format!("{tag:?}:{label}");
                match arena.summary_channels.iter_mut().find(|s| s.ui_state_key == key) {
                    Some(s) => s.channel_indices.push(i),
                    None => arena.summary_channels.push(SummaryChannel {
                        tag, label, channel_indices: vec![i], ui_state_key: key }),
                }
            }
        }
    }
}

/// Fresh arena, or `None` when the cached one is still valid.
pub fn build_summary_tree(mode: i32, ads_flag: u32, all: Vec<DataChannel>,
                          cached: Option<&ChannelArena>, last_used: &mut u64)
    -> Option<ChannelArena>
{
    let allow = match mode {
        SIPO_MODE_ANIMATION => vec![DataChannelType::FCurve],
        SIPO_MODE_DRIVERS => vec![DataChannelType::Driver],
        _ => Vec::new(),
    };
    let channels: Vec<_> = all.into_iter().filter(|c| allow.contains(&c.kind)).collect();
    let mut arena = ChannelArena {
        filters: ChannelFilters { channel_type_allowlist: allow },
        channels, summary_channels: Vec::new(),
        use_minimal_grouping: ads_flag & ADS_FLAG_MINIMAL_GROUPING != 0,
        tag_order: get_tag_order(), datachannel_hash: 0,
    };
    arena.compute_hash();
    if cached.is_some_and(|c| arena.is_same_as(c)) { return None; }
    group_channels(&mut arena);
    *last_used += 1;
    Some(arena)
}

#[derive(Default)]
pub struct AnimfilterSpaceRuntime {
    pub cached: Option<ChannelArena>,
    pub last_used: u64,
}
impl AnimfilterSpaceRuntime {
    pub fn get_summary_tree(&mut self, mode: i32, ads_flag: u32,
                            channels: Vec<DataChannel>) -> &ChannelArena {
        if let Some(arena) = build_summary_tree(mode, ads_flag, channels,
                                                self.cached.as_ref(), &mut self.last_used) {
            self.cached = Some(arena);
        }
        self.cached.as_ref().expect("arena built on first call")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ch(name: &str, kind: DataChannelType, sel: bool) -> DataChannel {
        DataChannel { name: name.into(), kind, data_visible: true, curve_visible: true,
            selected: sel, action: Some("Act".into()),
            animated_id: Some("Cube".into()), group: Some("Loc".into()) }
    }
    #[test] fn editable() {
        let chans = vec![ch("a", DataChannelType::FCurve, true),
                         ch("a", DataChannelType::FCurve, true),
                         ch("d", DataChannelType::Driver, true),
                         ch("b", DataChannelType::FCurve, false)];
        assert_eq!(get_editable_fcurves(&chans, true).len(), 1);
        assert_eq!(get_editable_fcurves(&chans, false).len(), 2);
    }
    #[test] fn cache() {
        let mut rt = AnimfilterSpaceRuntime::default();
        let chans = vec![ch("a", DataChannelType::FCurve, true)];
        assert_eq!(rt.get_summary_tree(SIPO_MODE_ANIMATION, 0, chans.clone())
                     .summary_channels.len(), 3);
        let used = rt.last_used;
        rt.get_summary_tree(SIPO_MODE_ANIMATION, 0, chans);
        assert_eq!(rt.last_used, used);
    }
    #[test] fn drivers() {
        let mut used = 0;
        let arena = build_summary_tree(SIPO_MODE_DRIVERS, ADS_FLAG_MINIMAL_GROUPING,
            vec![ch("a", DataChannelType::FCurve, true),
                 ch("d", DataChannelType::Driver, true)], None, &mut used).unwrap();
        assert_eq!(arena.channels.len(), 1);
        assert!(arena.use_minimal_grouping);
    }
}
