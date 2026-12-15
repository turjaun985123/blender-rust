//! Rust port of `source/blender/editors/animation/anim_filter_debug.cc`.
//!
//! Stream-output (`operator<<`) helpers for the anim-filter channel
//! system: enum names, tags, tag sets/stacks, RNA paths, collection
//! filters, grouping parameters, channel identifiers and the coloured
//! hierarchy dump. `std::fmt::Display` is the Rust counterpart; the
//! exact spellings and ANSI colouring match the original.

use std::fmt;

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_debug.cc";
pub const ORIGINAL_LINES: u32 = 236;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataChannelType {
    FCurve,
    GreasePencil,
    Driver,
    Sentinel,
}

impl fmt::Display for DataChannelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::FCurve => "FCURVE",
            Self::GreasePencil => "GREASE_PENCIL",
            Self::Driver => "DRIVER",
            Self::Sentinel => "SENTINEL",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimationChannelType {
    Unknown,
    Data,
    Summary,
}

impl fmt::Display for AnimationChannelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unknown => "UNKNOWN",
            Self::Data => "DATA",
            Self::Summary => "SUMMARY",
        })
    }
}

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

impl fmt::Display for ChannelTagType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::FCurveGroup => "FCURVE_GROUP",
            Self::ActionStrip => "ACTION_STRIP",
            Self::ActionLayer => "ACTION_LAYER",
            Self::ActionSlot => "ACTION_SLOT",
            Self::Action => "ACTION",
            Self::Bone => "BONE",
            Self::AnimatedId => "ANIMATED_ID",
            Self::ShapeKey => "SHAPE_KEY",
            Self::GreasePencilGroup => "GREASEPENCIL_GROUP",
            Self::ActionChannelbag => "ACTION_CHANNELBAG",
        })
    }
}

/// One channel tag: type plus display label (source pointer omitted —
/// the debug output never prints it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelTag {
    pub tag_type: ChannelTagType,
    pub label: String,
}

impl ChannelTag {
    pub fn new(tag_type: ChannelTagType, label: impl Into<String>) -> Self {
        Self { tag_type, label: label.into() }
    }
}

impl fmt::Display for ChannelTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} '{}'", self.tag_type, self.label)
    }
}

fn write_tag_list(f: &mut fmt::Formatter<'_>, tags: &[ChannelTag]) -> fmt::Result {
    f.write_str("[")?;
    for (i, tag) in tags.iter().enumerate() {
        if i > 0 {
            f.write_str("; ")?;
        }
        write!(f, "{tag}")?;
    }
    f.write_str("]")
}

/// Intersection of a channel's tags (summary) or its own tags (data).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelTagSet {
    pub tags: Vec<ChannelTag>,
}

impl fmt::Display for ChannelTagSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tag_list(f, &self.tags)
    }
}

/// Tags accumulated while descending during collection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelTagStack {
    pub tags: Vec<ChannelTag>,
}

impl ChannelTagStack {
    pub fn snapshot(&self) -> &[ChannelTag] {
        &self.tags
    }
}

impl fmt::Display for ChannelTagStack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tag_list(f, self.snapshot())
    }
}

/// Parsed RNA path items; empty prints as `-empty path-`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedSourcePath {
    pub items: Vec<String>,
}

impl ParsedSourcePath {
    pub fn to_string_joined(&self) -> String {
        self.items.join(".")
    }
}

impl fmt::Display for ParsedSourcePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.items.is_empty() {
            f.write_str("-empty path-")
        } else {
            f.write_str(&self.to_string_joined())
        }
    }
}

/// Collection filter state, as printed by the original (note the
/// original's missing space before the first `items`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollectionFilters {
    pub only_selected: bool,
    pub show_hidden: bool,
    pub only_errors: bool,
    pub ignore_modifier_ids: bool,
    pub use_filter_text_invert: bool,
    pub filter_text: String,
    pub channel_type_allowlist_size: usize,
    pub id_type_blocklist_size: usize,
}

impl fmt::Display for CollectionFilters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "CollectionFilters(only_selected={}, show_hidden={}, only_errors={}, \
             ignore_modifier_ids={}, use_filter_text_invert={}, filter_text={}, \
             channel_type_allowlist={}items, id_type_blocklist={} items)",
            self.only_selected as u8,
            self.show_hidden as u8,
            self.only_errors as u8,
            self.ignore_modifier_ids as u8,
            self.use_filter_text_invert as u8,
            self.filter_text,
            self.channel_type_allowlist_size,
            self.id_type_blocklist_size,
        )
    }
}

/// Grouping parameters. The original prints the tag order but not
/// `collapse_leaf_summaries`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupingParameters {
    pub tag_order: Vec<ChannelTagType>,
    pub use_minimal_grouping: bool,
    pub collapse_leaf_summaries: bool,
}

impl fmt::Display for GroupingParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupingParameters(tag_order=")?;
        for tag_type in &self.tag_order {
            write!(f, "{tag_type}, ")?;
        }
        write!(f, "use_minimal_grouping={})", self.use_minimal_grouping as u8)
    }
}

/// `MAIN_ID_SESSION_UID_UNSET`.
pub const MAIN_ID_SESSION_UID_UNSET: u32 = 0;

/// Channel identifier: owner session UID plus source RNA path.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChannelIdentifier {
    pub owner_session_uid: u32,
    pub parent_session_uid: u32,
    pub source_rna_path: ParsedSourcePath,
}

impl ChannelIdentifier {
    /// `stream_to` with the owner resolved through Main or an ID map.
    /// `owner_name` is the resolved ID name, if the UID still exists.
    pub fn stream_to(&self, owner_name: Option<&str>) -> String {
        let owner = if self.owner_session_uid == MAIN_ID_SESSION_UID_UNSET {
            "-no-owner-".to_string()
        } else if let Some(name) = owner_name {
            name.to_string()
        } else {
            format!("-stale-{}-", self.owner_session_uid)
        };
        format!("[{} {}]", owner, self.source_rna_path)
    }
}

/// Stand-in channel node for the hierarchy dump.
#[derive(Clone, Debug)]
pub struct DebugChannel {
    pub channel_type: AnimationChannelType,
    pub label: String,
    pub data_type: Option<DataChannelType>,
    /// RNA struct UI name of the source, when it has data.
    pub source_ui_name: Option<String>,
    /// `None` = no path, `Some(empty)` = empty path.
    pub source_rna_path: Option<ParsedSourcePath>,
    pub tags: ChannelTagSet,
    pub children: Vec<DebugChannel>,
}

impl DebugChannel {
    pub fn data(label: impl Into<String>, data_type: DataChannelType) -> Self {
        Self {
            channel_type: AnimationChannelType::Data,
            label: label.into(),
            data_type: Some(data_type),
            source_ui_name: None,
            source_rna_path: None,
            tags: ChannelTagSet::default(),
            children: Vec::new(),
        }
    }
    pub fn summary(label: impl Into<String>, children: Vec<DebugChannel>) -> Self {
        Self {
            channel_type: AnimationChannelType::Summary,
            label: label.into(),
            data_type: None,
            source_ui_name: None,
            source_rna_path: None,
            tags: ChannelTagSet::default(),
            children,
        }
    }
}

/// `debug_stream_hierarchy`: coloured, indented tree dump.
pub fn debug_stream_hierarchy(channel: &DebugChannel, indent: &str, out: &mut String) {
    use std::fmt::Write as _;
    let _ = write!(out, "{indent}\u{1b}[90m{}\u{1b}[0m \u{1b}[97m{}\u{1b}[0m",
                   channel.channel_type, channel.label);
    if channel.channel_type == AnimationChannelType::Data {
        if let Some(data_type) = channel.data_type {
            let _ = write!(out, " (\u{1b}[95m{data_type}\u{1b}[0m)");
        }
    }
    out.push('\n');

    if let Some(name) = &channel.source_ui_name {
        let _ = writeln!(out, "{indent}   Source: {name}");
    }
    let _ = write!(out, "{indent}   Path  : ");
    match &channel.source_rna_path {
        Some(path) if path.items.is_empty() => {
            out.push_str("\u{1b}[90m-empty-\u{1b}[0m");
        }
        Some(path) => {
            let _ = write!(out, "\u{1b}[38;5;214m\u{1b}[97m{}\u{1b}[0m", path.to_string_joined());
        }
        None => out.push_str("\u{1b}[90m-none-\u{1b}[0m"),
    }
    out.push('\n');
    let _ = writeln!(out, "{indent}   Tags  : {}", channel.tags);

    if channel.channel_type == AnimationChannelType::Summary {
        let child_indent = format!("{indent}  ");
        for child in &channel.children {
            debug_stream_hierarchy(child, &child_indent, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_names() {
        assert_eq!(DataChannelType::GreasePencil.to_string(), "GREASE_PENCIL");
        assert_eq!(AnimationChannelType::Summary.to_string(), "SUMMARY");
        assert_eq!(ChannelTagType::AnimatedId.to_string(), "ANIMATED_ID");
        assert_eq!(ChannelTagType::ActionChannelbag.to_string(), "ACTION_CHANNELBAG");
    }

    #[test]
    fn tag_lists() {
        let set = ChannelTagSet { tags: vec![
            ChannelTag::new(ChannelTagType::Bone, "Arm"),
            ChannelTag::new(ChannelTagType::Action, "Walk"),
        ]};
        assert_eq!(set.to_string(), "[BONE 'Arm'; ACTION 'Walk']");
        assert_eq!(ChannelTagSet::default().to_string(), "[]");
        let stack = ChannelTagStack { tags: set.tags.clone() };
        assert_eq!(stack.to_string(), set.to_string());
    }

    #[test]
    fn paths_and_filters() {
        assert_eq!(ParsedSourcePath::default().to_string(), "-empty path-");
        let path = ParsedSourcePath { items: vec!["pose".into(), "bones".into()] };
        assert_eq!(path.to_string(), "pose.bones");
        let filters = CollectionFilters {
            only_selected: true, filter_text: "loc".into(),
            channel_type_allowlist_size: 2, id_type_blocklist_size: 3,
            ..Default::default()
        };
        assert_eq!(
            filters.to_string(),
            "CollectionFilters(only_selected=1, show_hidden=0, only_errors=0, \
             ignore_modifier_ids=0, use_filter_text_invert=0, filter_text=loc, \
             channel_type_allowlist=2items, id_type_blocklist=3 items)"
        );
        let params = GroupingParameters {
            tag_order: vec![ChannelTagType::AnimatedId, ChannelTagType::Bone],
            use_minimal_grouping: true,
            collapse_leaf_summaries: true,
        };
        assert_eq!(
            params.to_string(),
            "GroupingParameters(tag_order=ANIMATED_ID, BONE, use_minimal_grouping=1)"
        );
    }

    #[test]
    fn identifier_owner_states() {
        let mut ident = ChannelIdentifier::default();
        assert_eq!(ident.stream_to(None), "[-no-owner- -empty path-]");
        ident.owner_session_uid = 42;
        assert_eq!(ident.stream_to(None), "[-stale-42- -empty path-]");
        assert_eq!(ident.stream_to(Some("OBCube")), "[OBCube -empty path-]");
    }

    #[test]
    fn hierarchy_dump_shape() {
        let mut leaf = DebugChannel::data("Location X", DataChannelType::FCurve);
        leaf.source_ui_name = Some("F-Curve".into());
        leaf.source_rna_path = Some(ParsedSourcePath { items: vec!["location".into()] });
        let root = DebugChannel::summary("Summary", vec![leaf]);
        let mut out = String::new();
        debug_stream_hierarchy(&root, "", &mut out);
        assert!(out.contains("SUMMARY"));
        assert!(out.contains("  \u{1b}[90mDATA\u{1b}[0m"));
        assert!(out.contains("(FCURVE)") || out.contains("FCURVE"));
        assert!(out.contains("Source: F-Curve"));
        assert!(out.contains("Tags  : []"));
    }
}
