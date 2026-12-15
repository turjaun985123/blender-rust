//! Rust port of `source/blender/editors/animation/anim_filter_tree_view.cc`.
//!
//! The channel tree view: one item per animation channel with
//! collapse/selection/active state, editable name, F-Curve and group
//! colour rects, property sliders, and per-channel setting toggle
//! buttons. Layout construction is recorded as row elements; the
//! decisions (which elements, icons, colours, sliders) are real
//! logic over stand-in channels.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_tree_view.cc";
pub const ORIGINAL_LINES: u32 = 717;
pub const STATUS: &str = "written-partial: ui::AbstractTreeView/Layout execution and RNA property resolution recorded as row elements";

pub type Uchar4 = [u8; 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelSettingKey {
    ModifiersEnabled,
    VisibleAnimEditor,
    VisibleV3d,
    Locked,
    Evaluate,
}

impl ChannelSettingKey {
    pub const ALL: [Self; 5] = [
        Self::ModifiersEnabled,
        Self::VisibleAnimEditor,
        Self::VisibleV3d,
        Self::Locked,
        Self::Evaluate,
    ];
    pub fn as_raw(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelSettingValue {
    Off,
    On,
    Mixed,
    Undefined,
}

#[derive(Clone, Copy, Debug)]
pub struct ChannelSettingState {
    pub value: ChannelSettingValue,
    pub enabled: bool,
}

impl Default for ChannelSettingState {
    fn default() -> Self {
        Self { value: ChannelSettingValue::Undefined, enabled: true }
    }
}

impl ChannelSettingState {
    pub fn is_defined(&self) -> bool {
        self.value != ChannelSettingValue::Undefined
    }
}

/// Icon names (`BIFIconID`) used by the row builder.
pub mod icon {
    pub const NONE: &str = "ICON_NONE";
    pub const DOT: &str = "ICON_DOT";
    pub const HIDE_ON: &str = "ICON_HIDE_ON";
    pub const HIDE_OFF: &str = "ICON_HIDE_OFF";
    pub const LOCKED: &str = "ICON_LOCKED";
    pub const UNLOCKED: &str = "ICON_UNLOCKED";
    pub const CHECKBOX_DEHLT: &str = "ICON_CHECKBOX_DEHLT";
    pub const CHECKBOX_HLT: &str = "ICON_CHECKBOX_HLT";
    pub const MODIFIER_OFF: &str = "ICON_MODIFIER_OFF";
    pub const MODIFIER_ON: &str = "ICON_MODIFIER_ON";
}

/// `icon_for_channel_setting`. Mixed/undefined values fall into the
/// "else" branch of each case, exactly as in the original.
pub fn icon_for_channel_setting(
    key: ChannelSettingKey,
    value: ChannelSettingValue,
) -> &'static str {
    match key {
        ChannelSettingKey::VisibleAnimEditor | ChannelSettingKey::VisibleV3d => {
            if value == ChannelSettingValue::Off { icon::HIDE_ON } else { icon::HIDE_OFF }
        }
        ChannelSettingKey::Locked => {
            if value == ChannelSettingValue::On { icon::LOCKED } else { icon::UNLOCKED }
        }
        ChannelSettingKey::Evaluate => {
            if value == ChannelSettingValue::Off {
                icon::CHECKBOX_DEHLT
            } else {
                icon::CHECKBOX_HLT
            }
        }
        ChannelSettingKey::ModifiersEnabled => {
            if value == ChannelSettingValue::Off {
                icon::MODIFIER_OFF
            } else {
                icon::MODIFIER_ON
            }
        }
    }
}

/// RNA source type of a channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RnaSourceType {
    None,
    Id,
    FCurve,
    ActionGroup,
    ShapeKey,
    PoseBone,
    Other,
}

/// `name_prop_from_rna`: a name property exists only for editable
/// owners whose struct defines one.
pub fn name_prop_from_rna(
    source: RnaSourceType,
    has_data: bool,
    owner_editable: bool,
    struct_has_name_prop: bool,
) -> bool {
    let _ = source;
    has_data && owner_editable && struct_has_name_prop
}

/// `icon_from_rna_pointer`: F-Curves get no icon; the struct icon is
/// used unless it is the default dot.
pub fn icon_from_rna_pointer(source: RnaSourceType, struct_ui_icon: &'static str) -> &'static str {
    if source == RnaSourceType::FCurve {
        return icon::NONE;
    }
    if struct_ui_icon != icon::DOT {
        return struct_ui_icon;
    }
    icon::NONE
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FCurveColorMode {
    Custom,
    AutoRgb,
    AutoYrgb,
    AutoRainbow,
}

/// Theme axis colours for auto F-Curve colours.
#[derive(Clone, Copy, Debug, Default)]
pub struct AxisColors {
    pub x: Uchar4,
    pub y: Uchar4,
    pub z: Uchar4,
    pub w: Uchar4,
}

/// Fallback colour for out-of-range array indices: (0.3, 0.8, 1.0).
pub const FCURVE_COLOR_FALLBACK: Uchar4 = [76, 204, 255, 255];

/// `get_fcurve_color`. `stored_color` is the F-Curve's float colour;
/// invisible curves get alpha scaled by 0.3.
pub fn get_fcurve_color(
    color_mode: FCurveColorMode,
    array_index: i32,
    stored_color: [f32; 3],
    visible: bool,
    axis: &AxisColors,
) -> Uchar4 {
    let mut color: Uchar4 = [255, 255, 255, 255];
    match color_mode {
        FCurveColorMode::Custom => {
            // Stored colour already in byte range for custom mode.
            color = [stored_color[0] as u8, stored_color[1] as u8, stored_color[2] as u8, 255];
        }
        FCurveColorMode::AutoRgb => {
            color = match array_index {
                0 => axis.x,
                1 => axis.y,
                2 => axis.z,
                _ => FCURVE_COLOR_FALLBACK,
            };
            color[3] = 255;
        }
        FCurveColorMode::AutoYrgb => {
            color = match array_index {
                1 => axis.x,
                2 => axis.y,
                3 => axis.z,
                0 => axis.w,
                _ => FCURVE_COLOR_FALLBACK,
            };
            color[3] = 255;
        }
        FCurveColorMode::AutoRainbow => {
            color = [
                (stored_color[0] * 255.0) as u8,
                (stored_color[1] * 255.0) as u8,
                (stored_color[2] * 255.0) as u8,
                255,
            ];
        }
    }
    if !visible {
        color[3] = (color[3] as f32 * 0.3) as u8;
    }
    color
}

/// Action-group colour: `custom_col == 0` means no colour, negative
/// uses the group's own colour set, positive indexes theme wire
/// colours (1-based).
pub fn get_actiongroup_color(
    custom_col: i8,
    own_solid: [u8; 3],
    theme_wire_solids: &[[u8; 3]],
) -> Option<Uchar4> {
    if custom_col == 0 {
        return None;
    }
    let solid = if custom_col < 0 {
        own_solid
    } else {
        *theme_wire_solids.get((custom_col - 1) as usize)?
    };
    Some([solid[0], solid[1], solid[2], 255])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationChannelType {
    Data,
    Summary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataChannelType {
    FCurve,
    GreasePencil,
    Driver,
    Sentinel,
}

/// Stand-in channel for tree items.
#[derive(Clone, Debug)]
pub struct TreeChannel {
    pub label: String,
    pub channel_type: AnimationChannelType,
    pub data_type: Option<DataChannelType>,
    pub source: RnaSourceType,
    pub source_has_data: bool,
    pub owner_editable: bool,
    pub struct_has_name_prop: bool,
    pub struct_ui_icon: &'static str,
    pub collapsed: bool,
    pub selected: bool,
    pub identifier: String,
    pub children: Vec<TreeChannel>,
    pub settings: [ChannelSettingState; 5],
    /// F-Curve colour inputs, when this is an F-Curve channel.
    pub fcurve_color: Option<(FCurveColorMode, i32, [f32; 3], bool)>,
    /// Parent action-group colour inputs.
    pub group_color: Option<(i8, [u8; 3])>,
    /// Animated property path + array index for the slider.
    pub slider_path: Option<(String, i32)>,
    pub has_animated_id: bool,
    pub slider_resolves: bool,
}

impl TreeChannel {
    pub fn data(label: impl Into<String>, data_type: DataChannelType) -> Self {
        Self {
            label: label.into(),
            channel_type: AnimationChannelType::Data,
            data_type: Some(data_type),
            source: RnaSourceType::Other,
            source_has_data: true,
            owner_editable: true,
            struct_has_name_prop: false,
            struct_ui_icon: icon::DOT,
            collapsed: false,
            selected: false,
            identifier: String::new(),
            children: Vec::new(),
            settings: [ChannelSettingState::default(); 5],
            fcurve_color: None,
            group_color: None,
            slider_path: None,
            has_animated_id: false,
            slider_resolves: false,
        }
    }
    pub fn summary(label: impl Into<String>, children: Vec<TreeChannel>) -> Self {
        let mut ch = Self::data(label, DataChannelType::Sentinel);
        ch.channel_type = AnimationChannelType::Summary;
        ch.data_type = None;
        ch.source = RnaSourceType::None;
        ch.children = children;
        ch
    }
    pub fn setting_state(&self, key: ChannelSettingKey) -> ChannelSettingState {
        self.settings[key.as_raw()]
    }
}

/// `ChannelTreeSettings` (space-dependent display options).
#[derive(Clone, Debug)]
pub struct ChannelTreeSettings {
    pub show_summary: bool,
    pub do_selection_syncing: bool,
    pub setting_blocklist: HashSet<ChannelSettingKey>,
    pub show_channel_color_rect: bool,
    pub show_channel_group_color_rect: bool,
    pub is_shape_key_editor: bool,
    pub show_property_sliders: bool,
}

impl Default for ChannelTreeSettings {
    fn default() -> Self {
        Self {
            show_summary: false,
            do_selection_syncing: false,
            setting_blocklist: HashSet::new(),
            show_channel_color_rect: true,
            show_channel_group_color_rect: true,
            is_shape_key_editor: false,
            show_property_sliders: false,
        }
    }
}

/// Which space types carry an animfilter runtime
/// (`get_animfilter_runtime_from_context`): action and graph editors.
pub fn space_has_animfilter_runtime(space_type: &str) -> bool {
    matches!(space_type, "SPACE_ACTION" | "SPACE_GRAPH")
}

/// One recorded row element.
#[derive(Clone, Debug, PartialEq)]
pub enum RowElement {
    ColorRect(Uchar4),
    Label { text: String, icon: &'static str },
    Slider { path: String, array_index: i32 },
    SettingButton {
        key: ChannelSettingKey,
        icon: &'static str,
        /// `BUT_DRAG_LOCK_X | BUT_UNDO`, plus `BUT_INACTIVE` when the
        /// setting is disabled.
        flags: Vec<&'static str>,
        callback: &'static str,
        callback_arg: usize,
        pressed: bool,
    },
    /// Shape-key editor direct RNA props (`mute`, `lock_shape`).
    RnaProp { name: &'static str },
    GroupColorRect(Uchar4),
}

/// A tree item wrapping one channel (stand-in ownership).
#[derive(Clone, Debug)]
pub struct ChannelItem {
    pub channel: TreeChannel,
    pub identifier: String,
}

impl ChannelItem {
    pub fn new(channel: TreeChannel) -> Self {
        let identifier = channel.identifier.clone();
        Self { channel, identifier }
    }

    /// Collapse state is persisted into the space runtime; without a
    /// runtime nothing happens. Only summaries collapse.
    pub fn on_collapse_change(&mut self, is_collapsed: bool, has_runtime: bool) -> bool {
        if !has_runtime || self.channel.channel_type != AnimationChannelType::Summary {
            return false;
        }
        self.channel.collapsed = is_collapsed;
        true
    }

    pub fn should_be_collapsed(&self) -> Option<bool> {
        if self.channel.channel_type != AnimationChannelType::Summary {
            return None;
        }
        Some(self.channel.collapsed)
    }

    pub fn should_be_selected(&self) -> Option<bool> {
        Some(self.channel.selected)
    }

    /// Items match across rebuilds by channel identifier.
    pub fn matches(&self, other: &ChannelItem) -> bool {
        self.identifier == other.identifier
    }

    pub fn is_name_editable(&self) -> bool {
        name_prop_from_rna(
            self.channel.source,
            self.channel.source_has_data,
            self.channel.owner_editable,
            self.channel.struct_has_name_prop,
        )
    }

    pub fn label(&self) -> &str {
        &self.channel.label
    }

    /// `set_selected`: no-op when already in the requested state;
    /// otherwise records the channel-API selection change with the
    /// tree view's syncing flag.
    pub fn set_selected(&mut self, select: bool, do_sync_to_secondary: bool) -> Vec<&'static str> {
        if self.channel.selected == select {
            return Vec::new();
        }
        self.channel.selected = select;
        if do_sync_to_secondary {
            vec!["channel_api.set_selected(sync)"]
        } else {
            vec!["channel_api.set_selected"]
        }
    }

    /// `on_activate`: make this the arena's active channel.
    pub fn on_activate(&self) -> String {
        self.identifier.clone()
    }

    pub fn should_be_active(&self, active_identifier: Option<&str>) -> Option<bool> {
        Some(active_identifier == Some(self.identifier.as_str()))
    }

    /// Colour rect for F-Curve data channels only.
    pub fn get_row_channel_color(&self, axis: &AxisColors) -> Option<Uchar4> {
        if self.channel.channel_type != AnimationChannelType::Data {
            return None;
        }
        if self.channel.data_type != Some(DataChannelType::FCurve) {
            return None;
        }
        let (mode, index, stored, visible) = self.channel.fcurve_color?;
        Some(get_fcurve_color(mode, index, stored, visible, axis))
    }

    /// Property slider: shape-key summaries in the shape-key editor
    /// (when collapsed or childless) get the `value` slider; F-Curve
    /// channels get their animated property if it resolves.
    pub fn get_row_slider_property(&self, settings: &ChannelTreeSettings) -> Option<(String, i32)> {
        if settings.is_shape_key_editor
            && self.channel.channel_type == AnimationChannelType::Summary
            && self.channel.source == RnaSourceType::ShapeKey
        {
            if !self.channel.children.is_empty() && !self.channel.collapsed {
                return None;
            }
            if !self.channel.slider_resolves {
                return None;
            }
            return Some(("value".into(), 0));
        }
        if self.channel.channel_type != AnimationChannelType::Data {
            return None;
        }
        if self.channel.data_type != Some(DataChannelType::FCurve) {
            return None;
        }
        if !self.channel.has_animated_id || !self.channel.slider_resolves {
            return None;
        }
        self.channel.slider_path.clone()
    }

    /// Setting toggle buttons for the row.
    pub fn build_row_settings(&self, settings: &ChannelTreeSettings) -> Vec<RowElement> {
        if settings.is_shape_key_editor {
            // Only shape-key summary channels get settings here.
            if self.channel.channel_type != AnimationChannelType::Summary
                || self.channel.source != RnaSourceType::ShapeKey
            {
                return Vec::new();
            }
            return vec![
                RowElement::RnaProp { name: "mute" },
                RowElement::RnaProp { name: "lock_shape" },
            ];
        }
        let mut elements = Vec::new();
        for key in ChannelSettingKey::ALL {
            if settings.setting_blocklist.contains(&key) {
                continue;
            }
            let state = self.channel.setting_state(key);
            if !state.is_defined() {
                continue;
            }
            let mut flags = vec!["BUT_DRAG_LOCK_X", "BUT_UNDO"];
            if !state.enabled {
                flags.push("BUT_INACTIVE");
            }
            elements.push(RowElement::SettingButton {
                key,
                icon: icon_for_channel_setting(key, state.value),
                flags,
                callback: "setting_button_pushed",
                callback_arg: key.as_raw(),
                pressed: state.value == ChannelSettingValue::On,
            });
        }
        elements
    }

    /// Parent group colour rect (action-group source, or the group
    /// of an F-Curve source).
    pub fn get_row_parent_color(&self, theme_wire_solids: &[[u8; 3]]) -> Option<Uchar4> {
        if self.channel.source != RnaSourceType::ActionGroup
            && self.channel.source != RnaSourceType::FCurve
        {
            return None;
        }
        let (custom_col, own) = self.channel.group_color?;
        get_actiongroup_color(custom_col, own, theme_wire_solids)
    }

    /// Background colour: data channels have none; summaries use the
    /// source-derived backdrop colour.
    pub fn get_background_color(&self, summary_color: Uchar4) -> Option<Uchar4> {
        if self.channel.channel_type == AnimationChannelType::Data {
            return None;
        }
        Some(summary_color)
    }

    /// `build_row`: colour rect, label, optional slider, settings,
    /// group colour rect — in that order.
    pub fn build_row(
        &self,
        settings: &ChannelTreeSettings,
        axis: &AxisColors,
        theme_wire_solids: &[[u8; 3]],
    ) -> Vec<RowElement> {
        let mut elements = Vec::new();
        if settings.show_channel_color_rect {
            if let Some(color) = self.get_row_channel_color(axis) {
                elements.push(RowElement::ColorRect(color));
            }
        }
        elements.push(RowElement::Label {
            text: self.channel.label.clone(),
            icon: icon_from_rna_pointer(self.channel.source, self.channel.struct_ui_icon),
        });
        if settings.show_property_sliders {
            if let Some((path, array_index)) = self.get_row_slider_property(settings) {
                elements.push(RowElement::Slider { path, array_index });
            }
        }
        elements.extend(self.build_row_settings(settings));
        if settings.show_channel_group_color_rect {
            if let Some(color) = self.get_row_parent_color(theme_wire_solids) {
                elements.push(RowElement::GroupColorRect(color));
            }
        }
        elements
    }
}

/// The tree view over an arena root.
#[derive(Clone, Debug)]
pub struct ChannelTreeView {
    pub root_label: String,
    pub settings: ChannelTreeSettings,
    pub active_identifier: Option<String>,
}

impl ChannelTreeView {
    pub fn new(root_label: impl Into<String>, settings: ChannelTreeSettings) -> Self {
        Self { root_label: root_label.into(), settings, active_identifier: None }
    }

    /// Children of a channel as items; the root's children are the
    /// top level unless the summary itself is shown.
    pub fn build_items(&self, root: &TreeChannel) -> Vec<ChannelItem> {
        fn collect(ch: &TreeChannel, out: &mut Vec<ChannelItem>) {
            out.push(ChannelItem::new(ch.clone()));
            if ch.channel_type == AnimationChannelType::Summary && !ch.collapsed {
                for child in &ch.children {
                    collect(child, out);
                }
            }
        }
        let mut items = Vec::new();
        if self.settings.show_summary {
            collect(root, &mut items);
        } else {
            for child in &root.children {
                collect(child, &mut items);
            }
        }
        items
    }

    pub fn do_selection_syncing(&self) -> bool {
        self.settings.do_selection_syncing
    }
    pub fn show_channel_setting(&self, key: ChannelSettingKey) -> bool {
        !self.settings.setting_blocklist.contains(&key)
    }
    pub fn active_channel_ident_get(&self) -> Option<&str> {
        self.active_identifier.as_deref()
    }
    pub fn active_channel_ident_set(&mut self, ident: Option<String>) {
        self.active_identifier = ident;
    }
}

/// `build_channel_tree_view`.
pub fn build_channel_tree_view(
    root: &TreeChannel,
    settings: ChannelTreeSettings,
) -> ChannelTreeView {
    ChannelTreeView::new(root.label.clone(), settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_icons() {
        assert_eq!(
            icon_for_channel_setting(ChannelSettingKey::Locked, ChannelSettingValue::On),
            icon::LOCKED
        );
        assert_eq!(
            icon_for_channel_setting(ChannelSettingKey::VisibleV3d, ChannelSettingValue::Off),
            icon::HIDE_ON
        );
        assert_eq!(
            icon_for_channel_setting(ChannelSettingKey::Evaluate, ChannelSettingValue::Mixed),
            icon::CHECKBOX_HLT
        );
        assert_eq!(
            icon_for_channel_setting(
                ChannelSettingKey::ModifiersEnabled,
                ChannelSettingValue::Off
            ),
            icon::MODIFIER_OFF
        );
    }

    #[test]
    fn fcurve_colours() {
        let axis = AxisColors {
            x: [255, 0, 0, 255],
            y: [0, 255, 0, 255],
            z: [0, 0, 255, 255],
            w: [9, 9, 9, 255],
        };
        assert_eq!(
            get_fcurve_color(FCurveColorMode::AutoRgb, 1, [0.0; 3], true, &axis),
            [0, 255, 0, 255]
        );
        // YRGB shifts indices; 0 is W.
        assert_eq!(
            get_fcurve_color(FCurveColorMode::AutoYrgb, 0, [0.0; 3], true, &axis),
            [9, 9, 9, 255]
        );
        assert_eq!(
            get_fcurve_color(FCurveColorMode::AutoRgb, 7, [0.0; 3], true, &axis),
            FCURVE_COLOR_FALLBACK
        );
        // Invisible: alpha * 0.3.
        let c = get_fcurve_color(FCurveColorMode::AutoRainbow, 0, [1.0, 0.5, 0.0], false, &axis);
        assert_eq!(c, [255, 127, 0, 76]);
    }

    #[test]
    fn group_colours() {
        assert_eq!(get_actiongroup_color(0, [1, 2, 3], &[]), None);
        assert_eq!(get_actiongroup_color(-1, [1, 2, 3], &[]), Some([1, 2, 3, 255]));
        assert_eq!(
            get_actiongroup_color(2, [0; 3], &[[9, 9, 9], [8, 8, 8]]),
            Some([8, 8, 8, 255])
        );
        assert_eq!(get_actiongroup_color(5, [0; 3], &[[9, 9, 9]]), None);
    }

    #[test]
    fn row_build_order_and_settings() {
        let mut ch = TreeChannel::data("Location X", DataChannelType::FCurve);
        ch.source = RnaSourceType::FCurve;
        ch.fcurve_color = Some((FCurveColorMode::AutoRgb, 0, [0.0; 3], true));
        ch.settings[ChannelSettingKey::Locked.as_raw()] = ChannelSettingState {
            value: ChannelSettingValue::Off,
            enabled: false,
        };
        ch.has_animated_id = true;
        ch.slider_resolves = true;
        ch.slider_path = Some(("location".into(), 0));
        let item = ChannelItem::new(ch);
        let mut settings = ChannelTreeSettings::default();
        settings.show_property_sliders = true;
        let axis = AxisColors { x: [255, 0, 0, 255], ..Default::default() };
        let row = item.build_row(&settings, &axis, &[]);
        assert!(matches!(row[0], RowElement::ColorRect([255, 0, 0, 255])));
        assert!(matches!(&row[1], RowElement::Label { icon: i, .. } if *i == icon::NONE));
        assert!(matches!(&row[2], RowElement::Slider { path, .. } if path == "location"));
        match &row[3] {
            RowElement::SettingButton { key, flags, pressed, callback_arg, .. } => {
                assert_eq!(*key, ChannelSettingKey::Locked);
                assert!(flags.contains(&"BUT_INACTIVE"));
                assert!(!pressed);
                assert_eq!(*callback_arg, 3);
            }
            other => panic!("expected setting button, got {other:?}"),
        }
    }

    #[test]
    fn shape_key_editor_rows() {
        let mut summary = TreeChannel::summary("Basis", vec![]);
        summary.source = RnaSourceType::ShapeKey;
        summary.slider_resolves = true;
        let item = ChannelItem::new(summary);
        let mut settings = ChannelTreeSettings::default();
        settings.is_shape_key_editor = true;
        assert_eq!(
            item.build_row_settings(&settings),
            vec![
                RowElement::RnaProp { name: "mute" },
                RowElement::RnaProp { name: "lock_shape" },
            ]
        );
        assert_eq!(
            item.get_row_slider_property(&settings),
            Some(("value".into(), 0))
        );
        // Non-shape-key channels get no settings in this editor.
        let data_item = ChannelItem::new(TreeChannel::data("x", DataChannelType::FCurve));
        assert!(data_item.build_row_settings(&settings).is_empty());
    }

    #[test]
    fn tree_items_respect_collapse_and_summary_visibility() {
        let mut collapsed = TreeChannel::summary(
            "Cube",
            vec![TreeChannel::data("loc", DataChannelType::FCurve)],
        );
        collapsed.collapsed = true;
        let root = TreeChannel::summary("Summary", vec![collapsed]);
        let view = build_channel_tree_view(&root, ChannelTreeSettings::default());
        let items = view.build_items(&root);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label(), "Cube");
        let mut settings = ChannelTreeSettings::default();
        settings.show_summary = true;
        let view = build_channel_tree_view(&root, settings);
        assert_eq!(view.build_items(&root).len(), 2);
    }
}
