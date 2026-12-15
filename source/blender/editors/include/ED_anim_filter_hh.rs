//! Animation channel filtering: channel tags, settings, keypoint summaries and the summary/data channel tree used by Dope Sheet and Graph Editor.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_anim_filter.hh";
pub const ORIGINAL_LINES: u32 = 1377;
pub const STATUS: &str = "written-partial: channel tree/filter logic over stand-ins; RNA datapoint and UI tree execution recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelTagType {
    FCURVE_GROUP,
    ACTION_STRIP,
    ACTION_LAYER,
    ACTION_SLOT,
    ACTION,
    BONE,
    ANIMATED_ID,
    SHAPE_KEY,
    GREASEPENCIL_GROUP,
    ACTION_CHANNELBAG,
}
impl ChannelTagType {
    pub const ALL: &[ChannelTagType] = &[
        ChannelTagType::FCURVE_GROUP,
        ChannelTagType::ACTION_STRIP,
        ChannelTagType::ACTION_LAYER,
        ChannelTagType::ACTION_SLOT,
        ChannelTagType::ACTION,
        ChannelTagType::BONE,
        ChannelTagType::ANIMATED_ID,
        ChannelTagType::SHAPE_KEY,
        ChannelTagType::GREASEPENCIL_GROUP,
        ChannelTagType::ACTION_CHANNELBAG,
    ];
    pub fn name(self) -> &'static str { match self {
        ChannelTagType::FCURVE_GROUP => "FCURVE_GROUP",
        ChannelTagType::ACTION_STRIP => "ACTION_STRIP",
        ChannelTagType::ACTION_LAYER => "ACTION_LAYER",
        ChannelTagType::ACTION_SLOT => "ACTION_SLOT",
        ChannelTagType::ACTION => "ACTION",
        ChannelTagType::BONE => "BONE",
        ChannelTagType::ANIMATED_ID => "ANIMATED_ID",
        ChannelTagType::SHAPE_KEY => "SHAPE_KEY",
        ChannelTagType::GREASEPENCIL_GROUP => "GREASEPENCIL_GROUP",
        ChannelTagType::ACTION_CHANNELBAG => "ACTION_CHANNELBAG",
    } }
    pub fn from_name(name: &str) -> Option<ChannelTagType> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InterpolationSummary {
    NONE,
    MIXED,
    LINEAR,
    CONSTANT,
    BEZIER,
}
impl InterpolationSummary {
    pub const ALL: &[InterpolationSummary] = &[
        InterpolationSummary::NONE,
        InterpolationSummary::MIXED,
        InterpolationSummary::LINEAR,
        InterpolationSummary::CONSTANT,
        InterpolationSummary::BEZIER,
    ];
    pub fn name(self) -> &'static str { match self {
        InterpolationSummary::NONE => "NONE",
        InterpolationSummary::MIXED => "MIXED",
        InterpolationSummary::LINEAR => "LINEAR",
        InterpolationSummary::CONSTANT => "CONSTANT",
        InterpolationSummary::BEZIER => "BEZIER",
    } }
    pub fn from_name(name: &str) -> Option<InterpolationSummary> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyframeHandleSummary {
    UNSPECIFIED,
    AUTO_CLAMP,
    AUTO,
    VECTOR,
    ALIGNED,
    FREE,
}
impl KeyframeHandleSummary {
    pub const ALL: &[KeyframeHandleSummary] = &[
        KeyframeHandleSummary::UNSPECIFIED,
        KeyframeHandleSummary::AUTO_CLAMP,
        KeyframeHandleSummary::AUTO,
        KeyframeHandleSummary::VECTOR,
        KeyframeHandleSummary::ALIGNED,
        KeyframeHandleSummary::FREE,
    ];
    pub fn name(self) -> &'static str { match self {
        KeyframeHandleSummary::UNSPECIFIED => "UNSPECIFIED",
        KeyframeHandleSummary::AUTO_CLAMP => "AUTO_CLAMP",
        KeyframeHandleSummary::AUTO => "AUTO",
        KeyframeHandleSummary::VECTOR => "VECTOR",
        KeyframeHandleSummary::ALIGNED => "ALIGNED",
        KeyframeHandleSummary::FREE => "FREE",
    } }
    pub fn from_name(name: &str) -> Option<KeyframeHandleSummary> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyframeExtremeSummary {
    MIXED,
    MAXIMUM,
    MINIMUM,
}
impl KeyframeExtremeSummary {
    pub const ALL: &[KeyframeExtremeSummary] = &[
        KeyframeExtremeSummary::MIXED,
        KeyframeExtremeSummary::MAXIMUM,
        KeyframeExtremeSummary::MINIMUM,
    ];
    pub fn name(self) -> &'static str { match self {
        KeyframeExtremeSummary::MIXED => "MIXED",
        KeyframeExtremeSummary::MAXIMUM => "MAXIMUM",
        KeyframeExtremeSummary::MINIMUM => "MINIMUM",
    } }
    pub fn from_name(name: &str) -> Option<KeyframeExtremeSummary> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelSettingKey {
    MODIFIERS_ENABLED,
    VISIBLE_ANIM_EDITOR,
    VISIBLE_V3D,
    LOCKED,
    EVALUATE,
    _MAX,
}
impl ChannelSettingKey {
    pub const ALL: &[ChannelSettingKey] = &[
        ChannelSettingKey::MODIFIERS_ENABLED,
        ChannelSettingKey::VISIBLE_ANIM_EDITOR,
        ChannelSettingKey::VISIBLE_V3D,
        ChannelSettingKey::LOCKED,
        ChannelSettingKey::EVALUATE,
        ChannelSettingKey::_MAX,
    ];
    pub fn name(self) -> &'static str { match self {
        ChannelSettingKey::MODIFIERS_ENABLED => "MODIFIERS_ENABLED",
        ChannelSettingKey::VISIBLE_ANIM_EDITOR => "VISIBLE_ANIM_EDITOR",
        ChannelSettingKey::VISIBLE_V3D => "VISIBLE_V3D",
        ChannelSettingKey::LOCKED => "LOCKED",
        ChannelSettingKey::EVALUATE => "EVALUATE",
        ChannelSettingKey::_MAX => "_MAX",
    } }
    pub fn from_name(name: &str) -> Option<ChannelSettingKey> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelSettingValue {
    OFF,
    ON,
    MIXED,
    UNDEFINED,
}
impl ChannelSettingValue {
    pub const ALL: &[ChannelSettingValue] = &[
        ChannelSettingValue::OFF,
        ChannelSettingValue::ON,
        ChannelSettingValue::MIXED,
        ChannelSettingValue::UNDEFINED,
    ];
    pub fn name(self) -> &'static str { match self {
        ChannelSettingValue::OFF => "OFF",
        ChannelSettingValue::ON => "ON",
        ChannelSettingValue::MIXED => "MIXED",
        ChannelSettingValue::UNDEFINED => "UNDEFINED",
    } }
    pub fn from_name(name: &str) -> Option<ChannelSettingValue> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectionMode {
    ADD = 0,
    SUBTRACT = 1,
    INVERT = 2,
}
impl SelectionMode {
    pub const ALL: &[SelectionMode] = &[
        SelectionMode::ADD,
        SelectionMode::SUBTRACT,
        SelectionMode::INVERT,
    ];
    pub fn name(self) -> &'static str { match self {
        SelectionMode::ADD => "ADD",
        SelectionMode::SUBTRACT => "SUBTRACT",
        SelectionMode::INVERT => "INVERT",
    } }
    pub fn from_name(name: &str) -> Option<SelectionMode> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataChannelFlags {
    DATACHANNEL_FLAG_PINNED = 1 << 0,
}
impl DataChannelFlags {
    pub const ALL: &[DataChannelFlags] = &[
        DataChannelFlags::DATACHANNEL_FLAG_PINNED,
    ];
    pub fn name(self) -> &'static str { match self {
        DataChannelFlags::DATACHANNEL_FLAG_PINNED => "DATACHANNEL_FLAG_PINNED",
    } }
    pub fn from_name(name: &str) -> Option<DataChannelFlags> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataChannelType {
    FCURVE,
    GREASE_PENCIL,
    DRIVER,
    SENTINEL,
}
impl DataChannelType {
    pub const ALL: &[DataChannelType] = &[
        DataChannelType::FCURVE,
        DataChannelType::GREASE_PENCIL,
        DataChannelType::DRIVER,
        DataChannelType::SENTINEL,
    ];
    pub fn name(self) -> &'static str { match self {
        DataChannelType::FCURVE => "FCURVE",
        DataChannelType::GREASE_PENCIL => "GREASE_PENCIL",
        DataChannelType::DRIVER => "DRIVER",
        DataChannelType::SENTINEL => "SENTINEL",
    } }
    pub fn from_name(name: &str) -> Option<DataChannelType> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bContext"),
    ("struct", "FCurve"),
    ("struct", "GreasePencil"),
    ("struct", "GreasePencilLayer"),
    ("struct", "IDNameLib_Map"),
    ("struct", "Panel"),
    ("class", "AbstractTreeView"),
    ("class", "AnimationChannel"),
    ("struct", "AnimationChannelUIState"),
    ("class", "ChannelTag"),
    ("class", "ChannelTagStack"),
    ("struct", "KeyPoint"),
    ("struct", "ChannelSettingState"),
    ("class", "ChannelSettings"),
    ("class", "ChannelTagSet"),
    ("class", "ChannelIdentifier"),
    ("class", "AbstractChannelAPI"),
    ("class", "SummaryChannel"),
    ("class", "DataChannel"),
    ("class", "FCurveChannel"),
    ("class", "DriverChannel"),
    ("class", "GreasePencilChannel"),
    ("class", "SentinelChannel"),
    ("struct", "CollectionFilters"),
    ("struct", "GroupingParameters"),
    ("class", "ChannelArena"),
    ("struct", "ChannelTreeSettings"),
    ("struct", "AnimfilterSpaceRuntime"),
    ("class", "ChannelArenaMaybeOwner"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ChannelTag", signature: "public: ChannelTag(ChannelTagType type, StringRef label, const PointerRNA &source_data, std::optional<ParsedSourcePath> source_rna_path, int sort_priority_ = 0)", category: "editor" },
    FunctionSpec { name: "tag_type", signature: "ChannelTagType tag_type()", category: "editor" },
    FunctionSpec { name: "label", signature: "StringRefNull label()", category: "editor" },
    FunctionSpec { name: "source_data", signature: "const PointerRNA & source_data()", category: "editor" },
    FunctionSpec { name: "source_rna_path", signature: "std::optional<ParsedRNAPathRef> source_rna_path()", category: "editor" },
    FunctionSpec { name: "sort_priority", signature: "int sort_priority()", category: "editor" },
    FunctionSpec { name: "set_sort_priority", signature: "int set_sort_priority(int priority)", category: "editor" },
    FunctionSpec { name: "hash", signature: "uint64_t hash()", category: "editor" },
    FunctionSpec { name: "push", signature: "public: void push(const ChannelTag &tag)", category: "editor" },
    FunctionSpec { name: "pop", signature: "void pop()", category: "editor" },
    FunctionSpec { name: "is_empty", signature: "bool is_empty()", category: "editor" },
    FunctionSpec { name: "size", signature: "int64_t size()", category: "editor" },
    FunctionSpec { name: "find_type", signature: "const ChannelTag * find_type(const ChannelTagType t)", category: "editor" },
    FunctionSpec { name: "snapshot", signature: "Span<ChannelTag> snapshot()", category: "editor" },
    FunctionSpec { name: "infinity", signature: "std::numeric_limits<float>:: infinity()", category: "editor" },
    FunctionSpec { name: "KeyPoint", signature: "constexpr KeyPoint()", category: "editor" },
    FunctionSpec { name: "merge", signature: "void merge(const KeyPoint &other)", category: "editor" },
    FunctionSpec { name: "is_defined", signature: "bool is_defined()", category: "editor" },
    FunctionSpec { name: "merge", signature: "void merge(const ChannelSettingState &other)", category: "editor" },
    FunctionSpec { name: "ChannelSettings", signature: "public: ChannelSettings()", category: "editor" },
    FunctionSpec { name: "merge", signature: "void merge(const ChannelSettings &other)", category: "editor" },
    FunctionSpec { name: "get_state", signature: "ChannelSettingState get_state(ChannelSettingKey key)", category: "editor" },
    FunctionSpec { name: "set_state", signature: "void set_state(ChannelSettingKey key, bool value)", category: "editor" },
    FunctionSpec { name: "set_enabled", signature: "void set_enabled(ChannelSettingKey key, bool value)", category: "editor" },
    FunctionSpec { name: "ChannelTagSet", signature: "public: ChannelTagSet()", category: "editor" },
    FunctionSpec { name: "set", signature: "void set(const Span<ChannelTag> tags)", category: "editor" },
    FunctionSpec { name: "update_intersect", signature: "void update_intersect(const ChannelTagSet &other)", category: "editor" },
    FunctionSpec { name: "all", signature: "Span<ChannelTag> all()", category: "editor" },
    FunctionSpec { name: "first_by_type", signature: "const ChannelTag * first_by_type(ChannelTagType tag_type)", category: "editor" },
    FunctionSpec { name: "first_by_type", signature: "ChannelTag * first_by_type(ChannelTagType tag_type)", category: "editor" },
    FunctionSpec { name: "nth_by_type", signature: "const ChannelTag * nth_by_type(ChannelTagType tag_type, int n)", category: "editor" },
    FunctionSpec { name: "has_another_of_type", signature: "bool has_another_of_type(const ChannelTag *tag)", category: "editor" },
    FunctionSpec { name: "by_type", signature: "Span<const ChannelTag> by_type(ChannelTagType tag_type)", category: "editor" },
    FunctionSpec { name: "by_type", signature: "Span<ChannelTag> by_type(ChannelTagType tag_type)", category: "editor" },
    FunctionSpec { name: "source_of_first_tag", signature: "PointerRNA source_of_first_tag(const ChannelTagType tag_type)", category: "editor" },
    FunctionSpec { name: "data_of_first_tag", signature: "template<typename T> T * data_of_first_tag(const ChannelTagType tag_type)", category: "editor" },
    FunctionSpec { name: "const_this", signature: "private: const ChannelTagSet & const_this()", category: "editor" },
    FunctionSpec { name: "stream_to", signature: "void stream_to(std::ostream &stream, Main *bmain)", category: "editor" },
    FunctionSpec { name: "stream_to", signature: "void stream_to(std::ostream &stream, IDNameLib_Map *idmap)", category: "editor" },
    FunctionSpec { name: "set_selected", signature: "virtual void set_selected(const bContext &C, bool is_selected, bool do_sync_to_secondary)", category: "selection" },
    FunctionSpec { name: "is_selected", signature: "virtual bool is_selected()", category: "selection" },
    FunctionSpec { name: "set_active", signature: "virtual void set_active(const bContext &C, bool do_sync_to_secondary)", category: "editor" },
    FunctionSpec { name: "create_channel_api", signature: "std::unique_ptr<AbstractChannelAPI> create_channel_api(const AnimationChannel &channel)", category: "editor" },
    FunctionSpec { name: "lowest", signature: "std::numeric_limits<int>:: lowest()", category: "editor" },
    FunctionSpec { name: "AnimationChannel", signature: "public: AnimationChannel(AnimationChannelType type, StringRef label)", category: "editor" },
    FunctionSpec { name: "hash", signature: "virtual uint64_t hash()", category: "editor" },
    FunctionSpec { name: "identifier", signature: "const ChannelIdentifier & identifier()", category: "editor" },
    FunctionSpec { name: "parent_identifier_set", signature: "void parent_identifier_set(const ChannelIdentifier &ident)", category: "editor" },
    FunctionSpec { name: "type", signature: "AnimationChannelType type()", category: "editor" },
    FunctionSpec { name: "label", signature: "virtual StringRefNull label()", category: "editor" },
    FunctionSpec { name: "source", signature: "PointerRNA source()", category: "editor" },
    FunctionSpec { name: "source_ptr", signature: "PointerRNA * source_ptr()", category: "editor" },
    FunctionSpec { name: "source_is_id", signature: "bool source_is_id()", category: "editor" },
    FunctionSpec { name: "source_id_type", signature: "ID_Type source_id_type()", category: "editor" },
    FunctionSpec { name: "source_is_type", signature: "bool source_is_type(const StructRNA *rna_type)", category: "editor" },
    FunctionSpec { name: "is_source_editable", signature: "bool is_source_editable()", category: "editor" },
    FunctionSpec { name: "animated_property_icon", signature: "virtual int animated_property_icon()", category: "editor" },
    FunctionSpec { name: "flags", signature: "AnimationChannelFlags & flags()", category: "editor" },
    FunctionSpec { name: "datapoints", signature: "Span<KeyPoint> datapoints()", category: "editor" },
    FunctionSpec { name: "channel_settings", signature: "const ChannelSettings & channel_settings()", category: "editor" },
    FunctionSpec { name: "sorting_priority", signature: "int sorting_priority()", category: "editor" },
    FunctionSpec { name: "tags", signature: "const ChannelTagSet & tags()", category: "editor" },
    FunctionSpec { name: "tags", signature: "ChannelTagSet & tags()", category: "editor" },
    FunctionSpec { name: "sorting_rna_path", signature: "virtual std::optional<ParsedSourcePath> sorting_rna_path()", category: "editor" },
    FunctionSpec { name: "is_selected", signature: "bool is_selected()", category: "selection" },
    FunctionSpec { name: "is_setting_on", signature: "bool is_setting_on(ChannelSettingKey setting)", category: "editor" },
    FunctionSpec { name: "set_selected", signature: "void set_selected(const bContext &C, const bool is_selected, const bool do_sync_to_secondary)", category: "selection" },
    FunctionSpec { name: "set_setting", signature: "virtual void set_setting(ChannelSettingKey setting, bool value)", category: "editor" },
    FunctionSpec { name: "change_datapoint_selection", signature: "virtual void change_datapoint_selection(SelectionMode mode, Bounds<float> range = {-INFINITY, INFINITY})", category: "selection" },
    FunctionSpec { name: "closest_datapoint", signature: "const KeyPoint * closest_datapoint(float frame, Bounds<float> range = {-INFINITY, INFINITY})", category: "editor" },
    FunctionSpec { name: "gather_channel_data", signature: "protected: virtual void gather_channel_data()", category: "editor" },
    FunctionSpec { name: "gather_channel_settings", signature: "virtual void gather_channel_settings()", category: "editor" },
    FunctionSpec { name: "source_set", signature: "void source_set(const PointerRNA &source_ptr)", category: "editor" },
    FunctionSpec { name: "source_set", signature: "void source_set(PointerRNA &&source_ptr)", category: "editor" },
    FunctionSpec { name: "SummaryChannel", signature: "public: SummaryChannel(StringRef label)", category: "editor" },
    FunctionSpec { name: "children", signature: "Span<AnimationChannel *> children()", category: "editor" },
    FunctionSpec { name: "add_child", signature: "void add_child(AnimationChannel &child)", category: "editor" },
    FunctionSpec { name: "finalize_after_grouping", signature: "void finalize_after_grouping(bool collapse_leaf_summaries)", category: "editor" },
    FunctionSpec { name: "remove_sentinel_children", signature: "void remove_sentinel_children()", category: "editor" },
    FunctionSpec { name: "sort_children", signature: "void sort_children()", category: "editor" },
    FunctionSpec { name: "set_setting", signature: "void set_setting(ChannelSettingKey setting, bool value)", category: "editor" },
    FunctionSpec { name: "change_datapoint_selection", signature: "void change_datapoint_selection(SelectionMode mode, Bounds<float> range = {-INFINITY, INFINITY})", category: "selection" },
    FunctionSpec { name: "ui_state_map_set", signature: "void ui_state_map_set(ChannelUIStateMap *ui_state_map)", category: "editor" },
    FunctionSpec { name: "is_collapsed", signature: "bool is_collapsed()", category: "editor" },
    FunctionSpec { name: "set_collapsed", signature: "void set_collapsed(bool is_collapsed)", category: "editor" },
    FunctionSpec { name: "tag_type", signature: "std::optional<ChannelTagType> tag_type()", category: "editor" },
    FunctionSpec { name: "gather_channel_data", signature: "protected: void gather_channel_data()", category: "editor" },
    FunctionSpec { name: "gather_channel_settings", signature: "void gather_channel_settings()", category: "editor" },
    FunctionSpec { name: "ui_state_ensure", signature: "void ui_state_ensure()", category: "editor" },
    FunctionSpec { name: "DataChannel", signature: "public: DataChannel(StringRef label, DataChannelType data_type, const ParsedSourcePath &source_rna_path)", category: "editor" },
    FunctionSpec { name: "datachannel_hash", signature: "void datachannel_hash(UniqueHashBytes &hash)", category: "editor" },
    FunctionSpec { name: "data_type", signature: "DataChannelType data_type()", category: "editor" },
    FunctionSpec { name: "get_source", signature: "template<typename T> T * get_source()", category: "editor" },
    FunctionSpec { name: "FCurveChannel", signature: "public: FCurveChannel(const PointerRNA &fcurve_ptr, ParsedSourcePath source_rna_path)", category: "editor" },
    FunctionSpec { name: "animated_property_icon", signature: "int animated_property_icon()", category: "editor" },
    FunctionSpec { name: "sorting_rna_path", signature: "std::optional<ParsedSourcePath> sorting_rna_path()", category: "editor" },
    FunctionSpec { name: "set_time_mapping", signature: "void set_time_mapping(const TimeMapping &time_mapping)", category: "editor" },
    FunctionSpec { name: "get_time_mapping", signature: "TimeMapping get_time_mapping()", category: "editor" },
    FunctionSpec { name: "DriverChannel", signature: "public: DriverChannel(const PointerRNA &driver_fcurve_ptr, const ParsedSourcePath source_rna_path)", category: "editor" },
    FunctionSpec { name: "GreasePencilChannel", signature: "public: GreasePencilChannel(const PointerRNA &gp_layer_ptr, ParsedSourcePath source_rna_path, int sorting_priority)", category: "editor" },
    FunctionSpec { name: "set_setting", signature: "void set_setting(ChannelSettingKey , bool)", category: "editor" },
    FunctionSpec { name: "change_datapoint_selection", signature: "void change_datapoint_selection(SelectionMode , Bounds<float> = {-INFINITY, INFINITY})", category: "selection" },
    FunctionSpec { name: "text_matches_filter", signature: "bool text_matches_filter(StringRefNull text)", category: "editor" },
    FunctionSpec { name: "is_data_channel_allowed", signature: "bool is_data_channel_allowed(DataChannelType channel_type)", category: "editor" },
    FunctionSpec { name: "do_sync_channel_selection_to_secondary", signature: "bool do_sync_channel_selection_to_secondary(const CollectionFilters &filters)", category: "selection" },
    FunctionSpec { name: "allocate_data_channel", signature: "ConstructorArgs> ChannelType * allocate_data_channel(ConstructorArgs &&...args)", category: "editor" },
    FunctionSpec { name: "discard_last_data_channel", signature: "void discard_last_data_channel()", category: "editor" },
    FunctionSpec { name: "allocate_summary_channel", signature: "ConstructorArgs> SummaryChannel * allocate_summary_channel(ConstructorArgs &&...args)", category: "editor" },
    FunctionSpec { name: "num_channels", signature: "int64_t num_channels()", category: "editor" },
    FunctionSpec { name: "root", signature: "SummaryChannel * root()", category: "editor" },
    FunctionSpec { name: "mark_channel_data_dirty", signature: "void mark_channel_data_dirty()", category: "editor" },
    FunctionSpec { name: "compute_datachannel_hash", signature: "void compute_datachannel_hash()", category: "editor" },
    FunctionSpec { name: "is_same_as", signature: "bool is_same_as(const ChannelArena &other)", category: "editor" },
    FunctionSpec { name: "active_channel_identifier", signature: "std::optional<ChannelIdentifier> active_channel_identifier()", category: "editor" },
    FunctionSpec { name: "active_channel_identifier_set", signature: "void active_channel_identifier_set(std::optional<ChannelIdentifier> channel_identifier)", category: "editor" },
    FunctionSpec { name: "channel_for_identifier", signature: "AnimationChannel * channel_for_identifier(const ChannelIdentifier &identifier)", category: "editor" },
    FunctionSpec { name: "active_channel", signature: "AnimationChannel * active_channel()", category: "editor" },
    FunctionSpec { name: "collect_action_editor_channels", signature: "void collect_action_editor_channels(const bContext &C, ChannelArena &arena)", category: "editor" },
    FunctionSpec { name: "collect_shape_key_editor_channels", signature: "void collect_shape_key_editor_channels(const bContext &C, ChannelArena &arena)", category: "editor" },
    FunctionSpec { name: "collect_animation_channels", signature: "void collect_animation_channels(const bContext &C, ChannelArena &arena)", category: "editor" },
    FunctionSpec { name: "get_filters", signature: "CollectionFilters get_filters(const bDopeSheet &ads)", category: "editor" },
    FunctionSpec { name: "group_channels", signature: "void group_channels(ChannelArena &arena)", category: "editor" },
    FunctionSpec { name: "build_channel_tree_view", signature: "std::unique_ptr<ui::AbstractTreeView> build_channel_tree_view(ChannelArena &arena, const ChannelTreeSettings &tree_settings)", category: "editor" },
    FunctionSpec { name: "get_channel_by_index", signature: "AnimationChannel * get_channel_by_index(const SummaryChannel *root, bool visit_root, int search_index)", category: "editor" },
    FunctionSpec { name: "copy_ui_state_from", signature: "void copy_ui_state_from(const AnimfilterSpaceRuntime &other)", category: "editor" },
    FunctionSpec { name: "channel_state_for_update", signature: "AnimationChannelUIState & channel_state_for_update(const ChannelIdentifier &channel_key)", category: "editor" },
    FunctionSpec { name: "get_summary_tree", signature: "ed::animfilter::ChannelArena & get_summary_tree(const bContext &C, build_tree_fn build_summary_tree_fn)", category: "editor" },
    FunctionSpec { name: "channel_state_trim", signature: "void channel_state_trim(ChannelUIStateMap &channel_states)", category: "editor" },
    FunctionSpec { name: "get_ptr", signature: "static ChannelArena * get_ptr(variant &variant)", category: "editor" },
    FunctionSpec { name: "from_cached", signature: "public: static ChannelArenaMaybeOwner from_cached(ChannelArena &arena)", category: "editor" },
    FunctionSpec { name: "from_temporary", signature: "static ChannelArenaMaybeOwner from_temporary(ChannelArena &&arena)", category: "editor" },
    FunctionSpec { name: "has_value", signature: "bool has_value()", category: "editor" },
    FunctionSpec { name: "is_borrowed", signature: "bool is_borrowed()", category: "editor" },
    FunctionSpec { name: "get_summary_tree_for_context", signature: "ChannelArenaMaybeOwner get_summary_tree_for_context(const bContext &C)", category: "editor" },
    FunctionSpec { name: "sync_dopesheet", signature: "void sync_dopesheet(const bDopeSheet &from, bDopeSheet &to)", category: "editor" },
    FunctionSpec { name: "sync_runtime", signature: "void sync_runtime(const AnimfilterSpaceRuntime &from, AnimfilterSpaceRuntime &to)", category: "editor" },
    FunctionSpec { name: "sync_region_sizes", signature: "void sync_region_sizes(const ListBaseT<ARegion> &from, ListBaseT<ARegion> &to)", category: "editor" },
    FunctionSpec { name: "delete_datachannel_source", signature: "void delete_datachannel_source(DataChannel &data_channel, Set<void *> &deleted_data)", category: "editor" },
    FunctionSpec { name: "tag_id_for_update", signature: "void tag_id_for_update(AnimationChannel &channel)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyPoint { pub frame: f32, pub selected: bool, pub interpolation: InterpolationSummary,
    pub handle: KeyframeHandleSummary, pub extreme: KeyframeExtremeSummary }
impl KeyPoint {
    pub fn new(frame: f32) -> Self { Self { frame, selected: false,
        interpolation: InterpolationSummary::NONE, handle: KeyframeHandleSummary::UNSPECIFIED,
        extreme: KeyframeExtremeSummary::MIXED } }
    /// Merge another keypoint summary into this one (mixed wins on disagreement).
    pub fn merge(&mut self, other: &KeyPoint) {
        if other.frame < self.frame { self.frame = other.frame; }
        self.selected |= other.selected;
        if self.interpolation != other.interpolation { self.interpolation = InterpolationSummary::MIXED; }
        if self.handle != other.handle { self.handle = KeyframeHandleSummary::UNSPECIFIED; }
        if self.extreme != other.extreme { self.extreme = KeyframeExtremeSummary::MIXED; }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelSettingState { pub value: ChannelSettingValue, pub enabled: bool }
impl ChannelSettingState {
    pub fn merge(&mut self, other: ChannelSettingState) {
        if self.value != other.value { self.value = ChannelSettingValue::MIXED; }
        self.enabled &= other.enabled;
    }
    pub fn is_on(self) -> bool { self.enabled && self.value == ChannelSettingValue::ON }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelTag { pub tag_type: ChannelTagType, pub owner: String, pub data: String }
#[derive(Clone, Debug, Default)]
pub struct ChannelTagStack { tags: Vec<ChannelTag> }
impl ChannelTagStack {
    pub fn push(&mut self, tag: ChannelTag) { self.tags.push(tag); }
    pub fn pop(&mut self) -> Option<ChannelTag> { self.tags.pop() }
    pub fn is_empty(&self) -> bool { self.tags.is_empty() }
    pub fn size(&self) -> i64 { self.tags.len() as i64 }
    pub fn find_type(&self, t: ChannelTagType) -> Option<&ChannelTag> {
        self.tags.iter().rev().find(|tag| tag.tag_type == t)
    }
    pub fn snapshot(&self) -> &[ChannelTag] { &self.tags }
    /// Intersection of two tag sets, preserving this stack's order.
    pub fn intersect(&self, other: &ChannelTagStack) -> Vec<ChannelTag> {
        self.tags.iter().filter(|t| other.tags.contains(t)).cloned().collect()
    }
}
#[derive(Clone, Debug)]
pub struct AnimChannel { pub name: String, pub kind: DataChannelType, pub selected: bool,
    pub pinned: bool, pub keys: Vec<KeyPoint>, pub children: Vec<AnimChannel> }
impl AnimChannel {
    pub fn text_matches_filter(&self, filter: &str) -> bool {
        filter.is_empty() || self.name.to_lowercase().contains(&filter.to_lowercase())
            || self.children.iter().any(|c| c.text_matches_filter(filter))
    }
    pub fn key_summary(&self) -> Option<KeyPoint> {
        let mut iter = self.keys.iter().cloned();
        let mut acc = iter.next()?;
        for k in iter { acc.merge(&k); }
        Some(acc)
    }
    pub fn apply_selection(&mut self, mode: SelectionMode, matches: bool) {
        if matches {
            self.selected = match mode { SelectionMode::ADD => true,
                SelectionMode::SUBTRACT => false, SelectionMode::INVERT => !self.selected };
        }
        for c in &mut self.children { c.apply_selection(mode, matches); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ChannelTag").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(ChannelTagType::ALL.len(), 10);
        for v in ChannelTagType::ALL { assert_eq!(ChannelTagType::from_name(v.name()), Some(*v)); }
        assert_eq!(InterpolationSummary::ALL.len(), 5);
        for v in InterpolationSummary::ALL { assert_eq!(InterpolationSummary::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
