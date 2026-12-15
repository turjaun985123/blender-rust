//! Rust port of `source/blender/editors/animation/anim_filter_grouping.cc`.
//!
//! Groups flat data channels into a summary-channel hierarchy by
//! successively splitting groups on channel tags, in the order given
//! by `GroupingParameters::tag_order`. The algorithm is the original:
//! sort a group's channels by the nth tag of a type, find group
//! borders, recurse for repeated tags of the same type, honour
//! minimal grouping, then gather tag intersections, drop sentinels,
//! sort children and finalise collapse state.
//!
//! Channels are stand-ins in an arena (indices instead of pointers);
//! the splitting logic operates on index spans exactly like the
//! original operates on `MutableSpan<DataChannel *>`.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_grouping.cc";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChannelTagType {
    FCurveGroup,
    ActionStrip,
    ActionLayer,
    ActionSlot,
    Action,
    Bone,
    AnimatedId,
    ShapeKey,
    GreasePencilGroup,
    ActionChannelbag,
}

/// A tag: type, label and source identity. Ordering matches the
/// original `operator<` (type, then label, then source identity), and
/// equality uses all three, keeping sort and grouping consistent.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChannelTag {
    pub tag_type: ChannelTagType,
    pub label: String,
    pub source_id: u32,
}

impl ChannelTag {
    pub fn new(tag_type: ChannelTagType, label: impl Into<String>, source_id: u32) -> Self {
        Self { tag_type, label: label.into(), source_id }
    }
}

/// Ordered tag list with the queries grouping needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelTagSet {
    pub tags: Vec<ChannelTag>,
}

impl ChannelTagSet {
    pub fn nth_by_type(&self, tag_type: ChannelTagType, n: usize) -> Option<&ChannelTag> {
        self.tags.iter().filter(|t| t.tag_type == tag_type).nth(n)
    }
    pub fn first_by_type(&self, tag_type: ChannelTagType) -> Option<&ChannelTag> {
        self.nth_by_type(tag_type, 0)
    }
    /// True when another tag of the same type follows `tag`.
    pub fn has_another_of_type(&self, tag: &ChannelTag) -> bool {
        let mut seen = false;
        for t in &self.tags {
            if seen && t.tag_type == tag.tag_type {
                return true;
            }
            if t == tag {
                seen = true;
            }
        }
        false
    }
    /// Keep only tags also present in `other` (intersection).
    pub fn update_intersect(&mut self, other: &ChannelTagSet) {
        self.tags.retain(|t| other.tags.contains(t));
    }
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataChannelType {
    FCurve,
    GreasePencil,
    Driver,
    Sentinel,
}

#[derive(Clone, Debug)]
pub struct DataChannel {
    pub label: String,
    pub data_type: DataChannelType,
    pub tags: ChannelTagSet,
    pub sorting_priority: i32,
}

impl DataChannel {
    pub fn new(label: impl Into<String>, tags: Vec<ChannelTag>) -> Self {
        Self {
            label: label.into(),
            data_type: DataChannelType::FCurve,
            tags: ChannelTagSet { tags },
            sorting_priority: 0,
        }
    }
    pub fn sentinel(tags: Vec<ChannelTag>) -> Self {
        Self {
            label: "__SENTINEL__".into(),
            data_type: DataChannelType::Sentinel,
            tags: ChannelTagSet { tags },
            sorting_priority: 0,
        }
    }
    pub fn is_sentinel(&self) -> bool {
        self.data_type == DataChannelType::Sentinel
    }
}

/// A summary node in the arena. Children are arena indices into
/// either `summaries` or `data_channels`, distinguished by kind.
#[derive(Clone, Debug)]
pub struct SummaryChannel {
    pub label: String,
    pub tag: Option<ChannelTag>,
    pub tags: ChannelTagSet,
    pub children: Vec<ChannelRef>,
    pub collapsed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelRef {
    Summary(usize),
    Data(usize),
}

#[derive(Clone, Debug, Default)]
pub struct GroupingParameters {
    pub tag_order: Vec<ChannelTagType>,
    pub use_minimal_grouping: bool,
    pub collapse_leaf_summaries: bool,
}

/// Arena owning data and summary channels, as `ChannelArena` does.
#[derive(Clone, Debug, Default)]
pub struct ChannelArena {
    pub data_channels: Vec<DataChannel>,
    pub summary_channels: Vec<SummaryChannel>,
    pub grouping_params: GroupingParameters,
    pub root: Option<usize>,
}

impl ChannelArena {
    pub fn allocate_summary_channel(&mut self, tag: Option<&ChannelTag>, label: &str) -> usize {
        self.summary_channels.push(SummaryChannel {
            label: tag.map(|t| t.label.clone()).unwrap_or_else(|| label.to_string()),
            tag: tag.cloned(),
            tags: ChannelTagSet::default(),
            children: Vec::new(),
            collapsed: false,
        });
        self.summary_channels.len() - 1
    }

    pub fn num_channels(&self) -> usize {
        self.data_channels.len() + self.summary_channels.len()
    }
}

/// A summary plus the data channels it still owns (indices into the
/// arena, referencing a section of the working order array).
#[derive(Clone, Debug)]
struct SummaryContainer {
    summary: usize,
    /// Range into the shared working order of data-channel indices.
    start: usize,
    len: usize,
}

struct NewGroupInfo {
    tag: ChannelTag,
    start: usize,
    len: usize,
    can_be_split: bool,
}

/// Split one group into subgroups for `tag_type` (nth occurrence).
/// `order` is the working permutation of data-channel indices; the
/// container's span inside it is sorted and shrunk in place.
/// Returns containers that can be split further by another tag type.
fn split_group_for_tag(
    arena: &mut ChannelArena,
    order: &mut [usize],
    container: &mut SummaryContainer,
    tag_type: ChannelTagType,
    tag_index: usize,
    use_minimal_grouping: bool,
) -> Vec<SummaryContainer> {
    if container.len == 0 {
        return Vec::new();
    }
    let span = &mut order[container.start..container.start + container.len];
    // Channels with the tag sort before those without; tagged ones
    // order by the tag itself.
    span.sort_by(|&a, &b| {
        let tag_a = arena.data_channels[a].tags.nth_by_type(tag_type, tag_index);
        let tag_b = arena.data_channels[b].tags.nth_by_type(tag_type, tag_index);
        match (tag_a, tag_b) {
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (Some(_), None) => std::cmp::Ordering::Less,
            (Some(x), Some(y)) => x.cmp(y),
        }
    });

    let first = order[container.start];
    let Some(mut group_tag) = arena.data_channels[first]
        .tags
        .nth_by_type(tag_type, tag_index)
        .cloned()
    else {
        // This summary cannot be split with the given tag.
        return Vec::new();
    };

    let mut new_groups: Vec<NewGroupInfo> = Vec::new();
    let mut group_start = 0usize;
    let mut group_length = 0usize;
    let mut has_more_tags = false;
    for i in 0..container.len {
        let channel = &arena.data_channels[order[container.start + i]];
        let Some(tag) = channel.tags.nth_by_type(tag_type, tag_index) else {
            break; // Untagged channels sit at the end, ungrouped.
        };
        if *tag != group_tag {
            debug_assert!(group_length > 0);
            new_groups.push(NewGroupInfo {
                tag: group_tag.clone(),
                start: container.start + group_start,
                len: group_length,
                can_be_split: has_more_tags,
            });
            group_start += group_length;
            has_more_tags = false;
            group_length = 0;
            group_tag = tag.clone();
        }
        group_length += 1;
        has_more_tags |= channel.tags.has_another_of_type(tag);
    }
    if group_length > 0 {
        new_groups.push(NewGroupInfo {
            tag: group_tag,
            start: container.start + group_start,
            len: group_length,
            can_be_split: has_more_tags,
        });
        group_start += group_length;
    }

    if use_minimal_grouping && new_groups.len() == 1 {
        if has_more_tags {
            return split_group_for_tag(
                arena, order, container, tag_type, tag_index + 1, use_minimal_grouping,
            );
        }
        return Vec::new();
    }

    // Shrink the container to the channels that got no new group.
    container.start += group_start;
    container.len -= group_start;

    let mut splitable = Vec::new();
    for group in new_groups {
        let summary = arena.allocate_summary_channel(Some(&group.tag), "");
        arena.summary_channels[container.summary]
            .children
            .push(ChannelRef::Summary(summary));
        let mut sub = SummaryContainer { summary, start: group.start, len: group.len };
        if group.can_be_split {
            let sub_splits = split_group_for_tag(
                arena, order, &mut sub, tag_type, tag_index + 1, use_minimal_grouping,
            );
            splitable.extend(sub_splits);
        }
        if sub.len > 0 {
            splitable.push(sub);
        }
    }
    splitable
}

/// Propagate tag intersections from children to summaries, bottom-up.
fn gather_tags(arena: &mut ChannelArena, summary: usize) {
    let children = arena.summary_channels[summary].children.clone();
    let mut gathered: Option<ChannelTagSet> = None;
    for child in children {
        let child_tags = match child {
            ChannelRef::Summary(s) => {
                gather_tags(arena, s);
                arena.summary_channels[s].tags.clone()
            }
            ChannelRef::Data(d) => arena.data_channels[d].tags.clone(),
        };
        match &mut gathered {
            None => gathered = Some(child_tags),
            Some(set) => set.update_intersect(&child_tags),
        }
    }
    if let Some(set) = gathered {
        arena.summary_channels[summary].tags = set;
    }
}

fn remove_sentinel_children(arena: &mut ChannelArena, summary: usize) {
    arena.summary_channels[summary].children.retain(|child| match child {
        ChannelRef::Data(d) => !arena.data_channels[*d].is_sentinel(),
        ChannelRef::Summary(_) => true,
    });
}

fn sort_children(arena: &mut ChannelArena, summary: usize) {
    // Higher sorting priority first; summaries (priority 0) above
    // F-Curve data channels (negative base priority in the original).
    let mut children = arena.summary_channels[summary].children.clone();
    children.sort_by_key(|child| match child {
        ChannelRef::Summary(_) => 0,
        ChannelRef::Data(d) => -arena.data_channels[*d].sorting_priority,
    });
    arena.summary_channels[summary].children = children;
}

/// Collapse summaries whose children are all data channels, when
/// `collapse_leaf_summaries` is set; expand everything otherwise.
fn finalize_after_grouping(arena: &mut ChannelArena, summary: usize, collapse_leaf: bool) {
    let children = arena.summary_channels[summary].children.clone();
    let all_data = !children.is_empty()
        && children.iter().all(|c| matches!(c, ChannelRef::Data(_)));
    arena.summary_channels[summary].collapsed = collapse_leaf && all_data;
    for child in children {
        if let ChannelRef::Summary(s) = child {
            finalize_after_grouping(arena, s, collapse_leaf);
        }
    }
}

/// `group_channels`: build the summary hierarchy in the arena.
/// Returns the root summary index.
pub fn group_channels(arena: &mut ChannelArena) -> usize {
    let root = arena.allocate_summary_channel(None, "Summary");
    arena.root = Some(root);
    let mut order: Vec<usize> = (0..arena.data_channels.len()).collect();
    let mut splitable = vec![SummaryContainer { summary: root, start: 0, len: order.len() }];
    let use_minimal = arena.grouping_params.use_minimal_grouping;
    let tag_order = arena.grouping_params.tag_order.clone();

    for tag_type in tag_order {
        let mut new_summaries = Vec::new();
        let mut remaining = Vec::new();
        for mut container in splitable {
            let split_off = split_group_for_tag(
                arena, &mut order, &mut container, tag_type, 0, use_minimal,
            );
            new_summaries.extend(split_off);
            if container.len > 0 {
                remaining.push(container);
            }
        }
        splitable = remaining;
        splitable.extend(new_summaries);
    }

    // Remaining containers adopt their data channels as children.
    for container in &splitable {
        for i in 0..container.len {
            let data = order[container.start + i];
            arena.summary_channels[container.summary].children.push(ChannelRef::Data(data));
        }
    }

    // Gather tags before removing sentinels so sentinel tags still
    // propagate to their parents.
    gather_tags(arena, root);
    for s in 0..arena.summary_channels.len() {
        remove_sentinel_children(arena, s);
        sort_children(arena, s);
    }
    let collapse_leaf = arena.grouping_params.collapse_leaf_summaries;
    finalize_after_grouping(arena, root, collapse_leaf);
    root
}

#[cfg(test)]
mod tests {
    use super::ChannelTagType::*;
    use super::*;

    fn tag(t: ChannelTagType, label: &str, id: u32) -> ChannelTag {
        ChannelTag::new(t, label, id)
    }

    fn arena(channels: Vec<DataChannel>, params: GroupingParameters) -> ChannelArena {
        ChannelArena { data_channels: channels, grouping_params: params, ..Default::default() }
    }

    #[test]
    fn groups_by_animated_id_then_bone() {
        let cube = tag(AnimatedId, "Cube", 1);
        let suz = tag(AnimatedId, "Suzanne", 2);
        let arm = tag(Bone, "Arm", 3);
        let mut a = arena(
            vec![
                DataChannel::new("cube loc", vec![cube.clone()]),
                DataChannel::new("suz loc", vec![suz.clone()]),
                DataChannel::new("arm rot", vec![cube.clone(), arm.clone()]),
            ],
            GroupingParameters {
                tag_order: vec![AnimatedId, Bone],
                use_minimal_grouping: false,
                collapse_leaf_summaries: false,
            },
        );
        let root = group_channels(&mut a);
        let top: Vec<&str> = a.summary_channels[root]
            .children
            .iter()
            .map(|c| match c {
                ChannelRef::Summary(s) => a.summary_channels[*s].label.as_str(),
                ChannelRef::Data(d) => a.data_channels[*d].label.as_str(),
            })
            .collect();
        assert_eq!(top, vec!["Cube", "Suzanne"]);
        // Root tag intersection is empty (different animated IDs).
        assert!(a.summary_channels[root].tags.is_empty());
    }

    #[test]
    fn minimal_grouping_skips_single_group() {
        let cube = tag(AnimatedId, "Cube", 1);
        let mut a = arena(
            vec![
                DataChannel::new("x", vec![cube.clone()]),
                DataChannel::new("y", vec![cube.clone()]),
            ],
            GroupingParameters {
                tag_order: vec![AnimatedId],
                use_minimal_grouping: true,
                collapse_leaf_summaries: true,
            },
        );
        let root = group_channels(&mut a);
        // No subgroup created; both channels hang directly off root,
        // and the leaf summary is collapsed.
        assert_eq!(a.summary_channels.len(), 1);
        assert_eq!(a.summary_channels[root].children.len(), 2);
        assert!(a.summary_channels[root].collapsed);
        assert_eq!(
            a.summary_channels[root].tags.first_by_type(AnimatedId).unwrap().label,
            "Cube"
        );
    }

    #[test]
    fn untagged_channels_stay_ungrouped_and_sentinels_vanish() {
        let cube = tag(AnimatedId, "Cube", 1);
        let mut a = arena(
            vec![
                DataChannel::new("tagged", vec![cube.clone()]),
                DataChannel::new("free", vec![]),
                DataChannel::sentinel(vec![cube.clone()]),
            ],
            GroupingParameters {
                tag_order: vec![AnimatedId],
                use_minimal_grouping: false,
                collapse_leaf_summaries: false,
            },
        );
        let root = group_channels(&mut a);
        let labels: Vec<String> = a.summary_channels[root]
            .children
            .iter()
            .map(|c| match c {
                ChannelRef::Summary(s) => a.summary_channels[*s].label.clone(),
                ChannelRef::Data(d) => a.data_channels[*d].label.clone(),
            })
            .collect();
        assert!(labels.iter().any(|l| l == "Cube"));
        assert!(labels.iter().any(|l| l == "free"));
        // Sentinel removed from its summary after tag gathering.
        for s in &a.summary_channels {
            for c in &s.children {
                if let ChannelRef::Data(d) = c {
                    assert!(!a.data_channels[*d].is_sentinel());
                }
            }
        }
    }

    #[test]
    fn empty_arena_groups_to_bare_root() {
        let mut a = arena(vec![], GroupingParameters {
            tag_order: vec![AnimatedId],
            ..Default::default()
        });
        let root = group_channels(&mut a);
        assert!(a.summary_channels[root].children.is_empty());
    }
}
