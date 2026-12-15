// Animation channel type definitions (`bAnimChannelType` table).
//
// Original: `source/blender/editors/animation/anim_channels_defines.cc`.
// Upstream defines one callback table per channel type (summary, scene,
// object, group, F-curve, NLA, every data-expander, shape key, grease
// pencil, mask, ...) plus generic setting get/set and channel-row
// drawing/widget layout. Here each table entry is a [`ChannelTypeDef`]
// row and callbacks become decision logic over stand-in elements; GPU
// backdrop drawing, RNA name properties and theme lookup are recorded
// as [`DrawAction`]s.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_channels_defines.cc";
pub const ORIGINAL_LINES: u32 = 6606;
pub const STATUS: &str = "written-partial: per-type RNA name properties, theme/GPU backdrop and widget drawing recorded as actions; exact per-datablock flag constants approximated by setting categories";

/// Channel types in `eAnim_ChannelType` order; the definition table is
/// indexed by the same order (`ANIMTYPE_*` <-> `ACF_*` synchronisation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum AnimChannelType {
    None = 0, AnimData, SpecialDataUnused, Summary, Scene, Object, Group,
    Fcurve, NlaControls, NlaCurve, FillActLayered, ActionSlot, FillActd,
    FillDrivers, DsMat, DsLam, DsCam, DsCacheFile, DsCur, DsSkey, DsWor,
    DsNtree, DsPart, DsMball, DsArm, DsMesh, DsTex, DsLat, DsLineStyle,
    DsSpk, DsGpencil, DsMclip, DsHair, DsPointCloud, DsVolume,
    DsLightProbe, ShapeKey, GpLayer, GreasePencilDatablock,
    GreasePencilLayerGroup, GreasePencilLayer, MaskDatablock, MaskLayer,
    NlaTrack, NlaAction, Palette,
}
pub const ANIMTYPE_NUM_TYPES: usize = 46;

impl AnimChannelType {
    pub fn from_index(i: usize) -> Option<Self> {
        use AnimChannelType::*;
        Some(match i {
            0 => None, 1 => AnimData, 2 => SpecialDataUnused, 3 => Summary,
            4 => Scene, 5 => Object, 6 => Group, 7 => Fcurve,
            8 => NlaControls, 9 => NlaCurve, 10 => FillActLayered,
            11 => ActionSlot, 12 => FillActd, 13 => FillDrivers,
            14 => DsMat, 15 => DsLam, 16 => DsCam, 17 => DsCacheFile,
            18 => DsCur, 19 => DsSkey, 20 => DsWor, 21 => DsNtree,
            22 => DsPart, 23 => DsMball, 24 => DsArm, 25 => DsMesh,
            26 => DsTex, 27 => DsLat, 28 => DsLineStyle, 29 => DsSpk,
            30 => DsGpencil, 31 => DsMclip, 32 => DsHair,
            33 => DsPointCloud, 34 => DsVolume, 35 => DsLightProbe,
            36 => ShapeKey, 37 => GpLayer, 38 => GreasePencilDatablock,
            39 => GreasePencilLayerGroup, 40 => GreasePencilLayer,
            41 => MaskDatablock, 42 => MaskLayer, 43 => NlaTrack,
            44 => NlaAction, 45 => Palette, _ => return Option::None,
        })
    }
    pub fn is_data_expander(self) -> bool {
        use AnimChannelType::*;
        matches!(self, DsMat | DsLam | DsCam | DsCacheFile | DsCur | DsSkey
            | DsWor | DsNtree | DsPart | DsMball | DsArm | DsMesh | DsTex
            | DsLat | DsLineStyle | DsSpk | DsGpencil | DsMclip | DsHair
            | DsPointCloud | DsVolume | DsLightProbe)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelRole { Expander, Channel }

/// `eAnimChannel_Settings`, values as upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ChannelSetting {
    Select = 0, Protect = 1, Mute = 2, Expand = 3, Visible = 4,
    Solo = 5, Pinned = 6, ModOff = 7, AlwaysVisible = 8,
}
impl ChannelSetting {
    pub const ALL: [Self; 9] = [Self::Select, Self::Protect, Self::Mute,
        Self::Expand, Self::Visible, Self::Solo, Self::Pinned, Self::ModOff,
        Self::AlwaysVisible];
    pub fn name(self) -> &'static str {
        match self {
            Self::Select => "SELECT", Self::Protect => "PROTECT",
            Self::Mute => "MUTE", Self::Expand => "EXPAND",
            Self::Visible => "VISIBLE", Self::Solo => "SOLO",
            Self::Pinned => "PINNED", Self::ModOff => "MOD_OFF",
            Self::AlwaysVisible => "ALWAYS_VISIBLE",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceType { Action, Graph, Nla, DopeSheet, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndentKind { Fixed(i16), Flexible }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetKind { None, Basic, Group, Texture, NodeTree }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdropKind { Root, DataExpand, Channel, Summary, Group, NlaControls, Mask, NlaTrack, NlaAction }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingSource { Own, Owner, AnimData, None }

#[derive(Clone, Copy, Debug)]
pub struct ChannelTypeDef {
    pub channel_type: AnimChannelType,
    pub name: &'static str,
    pub role: ChannelRole,
    pub indent: IndentKind,
    pub offset: OffsetKind,
    pub backdrop: BackdropKind,
    pub has_channel_color: bool,
    pub has_icon: bool,
    pub has_name_prop: bool,
    pub has_post_update: bool,
}
const fn def(t: AnimChannelType, name: &'static str, role: ChannelRole,
             indent: IndentKind, offset: OffsetKind, backdrop: BackdropKind,
             color: bool, icon: bool, name_prop: bool) -> ChannelTypeDef {
    ChannelTypeDef { channel_type: t, name, role, indent, offset, backdrop,
                     has_channel_color: color, has_icon: icon,
                     has_name_prop: name_prop, has_post_update: false }
}
use AnimChannelType as T;
use BackdropKind as B;
use ChannelRole::{Channel, Expander};
use IndentKind::{Fixed, Flexible};
use OffsetKind as O;

/// Definition table in `ANIMTYPE_*` order; `None` = upstream null entries.
pub const CHANNEL_TYPE_DEFS: [Option<ChannelTypeDef>; ANIMTYPE_NUM_TYPES] = [
    None, None, None,
    Some(def(T::Summary, "Summary", Expander, Fixed(0), O::None, B::Summary, false, false, false)),
    Some(def(T::Scene, "Scene", Expander, Fixed(0), O::None, B::Root, false, true, true)),
    Some(def(T::Object, "Object", Expander, Fixed(0), O::None, B::Root, false, true, true)),
    Some(def(T::Group, "Group", Channel, Fixed(0), O::Group, B::Group, true, false, true)),
    Some(def(T::Fcurve, "F-Curve", Channel, Flexible, O::Group, B::Channel, true, false, true)),
    Some(def(T::NlaControls, "NLA Controls Expander", Expander, Fixed(0), O::Group, B::NlaControls, false, true, false)),
    Some(def(T::NlaCurve, "NLA Control F-Curve", Channel, Fixed(1), O::Group, B::Channel, false, false, true)),
    Some(def(T::FillActLayered, "Ob-Layered-Action Filler", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::ActionSlot, "Action Slot", Expander, Fixed(0), O::Group, B::Root, false, true, true)),
    Some(def(T::FillActd, "Ob-Action Filler", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::FillDrivers, "Drivers Filler", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, false)),
    Some(def(T::DsMat, "Material Data Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsLam, "Light Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsCam, "Camera Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsCacheFile, "Cache File Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsCur, "Curve Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsSkey, "Shape Key Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsWor, "World Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsNtree, "Node Tree Expander", Expander, Fixed(1), O::NodeTree, B::DataExpand, false, true, true)),
    Some(def(T::DsPart, "Particle Data Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsMball, "Metaball Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsArm, "Armature Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsMesh, "Mesh Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsTex, "Texture Data Expander", Expander, Fixed(1), O::Texture, B::DataExpand, false, true, true)),
    Some(def(T::DsLat, "Lattice Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsLineStyle, "Line Style Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsSpk, "Speaker Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsGpencil, "GPencil DS Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsMclip, "Movieclip Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsHair, "Curves Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsPointCloud, "PointCloud Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsVolume, "Volume Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::DsLightProbe, "LightProbe Expander", Expander, Fixed(1), O::Basic, B::DataExpand, false, true, true)),
    Some(def(T::ShapeKey, "Shape Key", Channel, Fixed(0), O::Basic, B::Channel, false, false, true)),
    Some(def(T::GpLayer, "GPencil Layer", Channel, Flexible, O::Group, B::Channel, true, false, true)),
    Some(def(T::GreasePencilDatablock, "Grease Pencil Datablock", Expander, Fixed(1), O::Basic, B::Group, false, true, true)),
    Some(def(T::GreasePencilLayerGroup, "Grease Pencil Layer Group", Expander, Fixed(0), O::Group, B::Group, true, true, true)),
    Some(def(T::GreasePencilLayer, "Grease Pencil Layer", Channel, Flexible, O::Group, B::Channel, true, false, true)),
    Some(def(T::MaskDatablock, "Mask Datablock", Expander, Fixed(0), O::Group, B::Mask, false, true, true)),
    Some(def(T::MaskLayer, "Mask Layer", Channel, Flexible, O::Group, B::Channel, false, false, true)),
    Some(ChannelTypeDef { has_post_update: true,
        ..def(T::NlaTrack, "NLA Track", Channel, Flexible, O::Group, B::NlaTrack, false, false, true) }),
    Some(def(T::NlaAction, "NLA Active Action", Channel, Flexible, O::Group, B::NlaAction, false, true, true)),
    None, // Palette
];

/// `ANIM_channel_get_typeinfo`.
pub fn channel_get_typeinfo(t: AnimChannelType) -> Option<&'static ChannelTypeDef> {
    CHANNEL_TYPE_DEFS.get(t as usize).and_then(|d| d.as_ref())
}

/// Stand-in for `bAnimListElem` plus the flag words its settings live in.
#[derive(Clone, Debug)]
pub struct ChannelElem {
    pub channel_type: AnimChannelType,
    pub name: String,
    pub owner_name: String,
    pub own_flags: i32,
    pub owner_flags: i32,
    pub adt_flags: i32,
    pub has_adt: bool,
    pub indent_level: i16,
    pub group_name: Option<String>,
    pub channel_color: Option<[u8; 3]>,
    pub action_name: Option<String>,
    pub fcurve_owner_is_action: bool,
}
impl ChannelElem {
    pub fn new(channel_type: AnimChannelType, name: &str) -> Self {
        Self { channel_type, name: name.to_string(), owner_name: String::new(),
               own_flags: 0, owner_flags: 0, adt_flags: 0, has_adt: true,
               indent_level: 0, group_name: None, channel_color: None,
               action_name: None, fcurve_owner_is_action: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawAction {
    Backdrop { kind: BackdropKind, expanded: bool, selected: bool, ymin: f32, ymax: f32 },
    ChannelColorStripe { color: [u8; 3] },
    Icon { channel_type: AnimChannelType },
    NameProp { editable: bool },
    SettingWidget { setting: ChannelSetting, on: bool },
    SettingPostUpdate { setting: ChannelSetting },
    RnaNamePropLookup,
}

/// Whether a setting exists for this type in this editor (`has_setting`):
/// mute is NLA-only for roots, visible Graph-only, expanders expose
/// expand, leaf channels expose protect/mute/visible.
pub fn has_setting(t: AnimChannelType, space: SpaceType, s: ChannelSetting) -> bool {
    use AnimChannelType::*;
    use ChannelSetting::*;
    if channel_get_typeinfo(t).is_none() { return false; }
    match s {
        AlwaysVisible => matches!(t, Fcurve | NlaCurve),
        Pinned => matches!(t, Fcurve),
        ModOff => matches!(t, DsMat | DsLam | DsTex | DsNtree),
        Solo => matches!(t, NlaTrack | GpLayer | GreasePencilLayer | MaskLayer),
        Protect => matches!(t, Group | Fcurve | NlaCurve | ShapeKey | GpLayer
            | GreasePencilLayer | MaskLayer | NlaTrack | NlaAction),
        Expand => channel_get_typeinfo(t).map(|d| d.role == Expander).unwrap_or(false)
            || matches!(t, Group | NlaTrack),
        Mute => match t { Scene | Object | Summary => space == SpaceType::Nla, _ => true },
        Visible => match t {
            Scene | Object => space == SpaceType::Graph,
            Summary => false, _ => true,
        },
        Select => true,
    }
}

/// Flag bit + negation (`setting_flag`); negation mirrors upstream
/// "collapsed"/"not visible" inverted flags.
pub fn setting_flag(t: AnimChannelType, s: ChannelSetting) -> (i32, bool) {
    use ChannelSetting::*;
    let neg = match s {
        Expand => t != AnimChannelType::Summary,
        Visible => matches!(t, AnimChannelType::Scene | AnimChannelType::Object)
            || t.is_data_expander(),
        _ => false,
    };
    (1i32 << (s as i32), neg)
}

/// Which flag word holds the setting (`setting_ptr`).
pub fn setting_source(elem: &ChannelElem, s: ChannelSetting) -> SettingSource {
    use AnimChannelType::*;
    use ChannelSetting::*;
    match (elem.channel_type, s) {
        (Summary, _) => SettingSource::Owner,
        (Scene | Object, Mute | Visible) =>
            if elem.has_adt { SettingSource::AnimData } else { SettingSource::None },
        (Scene | Object, _) => SettingSource::Owner,
        (_, Mute | Visible) if elem.channel_type.is_data_expander() =>
            if elem.has_adt { SettingSource::AnimData } else { SettingSource::None },
        _ => SettingSource::Own,
    }
}
fn flag_word(elem: &ChannelElem, src: SettingSource) -> i32 {
    match src {
        SettingSource::Own => elem.own_flags,
        SettingSource::Owner => elem.owner_flags,
        SettingSource::AnimData => elem.adt_flags,
        SettingSource::None => 0,
    }
}
fn flag_word_mut(elem: &mut ChannelElem, src: SettingSource) -> Option<&mut i32> {
    match src {
        SettingSource::Own => Some(&mut elem.own_flags),
        SettingSource::Owner => Some(&mut elem.owner_flags),
        SettingSource::AnimData => Some(&mut elem.adt_flags),
        SettingSource::None => None,
    }
}

/// `ANIM_channel_setting_get`: -1 unsupported, else 0/1.
pub fn channel_setting_get(elem: &ChannelElem, space: SpaceType, s: ChannelSetting) -> i16 {
    if !has_setting(elem.channel_type, space, s) { return -1; }
    let src = setting_source(elem, s);
    if src == SettingSource::None { return -1; }
    let (flag, neg) = setting_flag(elem.channel_type, s);
    i16::from(((flag_word(elem, src) & flag) != 0) != neg)
}

/// `ANIM_channel_setting_set`; returns recorded post-update actions.
pub fn channel_setting_set(elem: &mut ChannelElem, space: SpaceType,
                           s: ChannelSetting, value: bool) -> Vec<DrawAction> {
    if !has_setting(elem.channel_type, space, s) { return Vec::new(); }
    let src = setting_source(elem, s);
    let (flag, neg) = setting_flag(elem.channel_type, s);
    match flag_word_mut(elem, src) {
        Some(word) => if value != neg { *word |= flag } else { *word &= !flag },
        None => return Vec::new(),
    }
    match channel_get_typeinfo(elem.channel_type) {
        Some(d) if d.has_post_update => vec![DrawAction::SettingPostUpdate { setting: s }],
        _ => Vec::new(),
    }
}

pub fn indent_level(elem: &ChannelElem) -> i16 {
    match channel_get_typeinfo(elem.channel_type) {
        Some(d) => match d.indent {
            IndentKind::Fixed(n) => n,
            IndentKind::Flexible => elem.indent_level.max(0),
        },
        None => 0,
    }
}
pub fn offset_pixels(elem: &ChannelElem, unit: f32) -> f32 {
    let Some(d) = channel_get_typeinfo(elem.channel_type) else { return 0.0 };
    match d.offset {
        OffsetKind::None => 0.0,
        OffsetKind::Basic => unit,
        OffsetKind::Group => if elem.group_name.is_some() { unit } else { 0.0 },
        OffsetKind::Texture => unit * 0.5,
        OffsetKind::NodeTree => unit * 1.5,
    }
}

/// Display name (`name` callback).
pub fn channel_name(elem: &ChannelElem) -> String {
    use AnimChannelType::*;
    match elem.channel_type {
        Summary => "Summary".to_string(),
        FillDrivers => "Drivers".to_string(),
        NlaControls => "NLA Controls".to_string(),
        t if t.is_data_expander()
            || matches!(t, Scene | Object | FillActLayered | FillActd) =>
            if elem.owner_name.is_empty() { elem.name.clone() } else { elem.owner_name.clone() },
        _ => elem.name.clone(),
    }
}

/// `ANIM_channel_action_get`.
pub fn channel_action_get(elem: &ChannelElem) -> Option<&str> {
    use AnimChannelType::*;
    let ok = (matches!(elem.channel_type, Group | Fcurve) && elem.fcurve_owner_is_action)
        || matches!(elem.channel_type, FillActLayered | FillActd | NlaAction);
    if ok { elem.action_name.as_deref() } else { Option::None }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeColors {
    pub root_expanded: [f32; 3], pub root_collapsed: [f32; 3],
    pub data_expand: [f32; 3], pub group: [f32; 3],
    pub channel: [f32; 3], pub selected: [f32; 3],
}
impl Default for ThemeColors {
    fn default() -> Self {
        Self { root_expanded: [0.25; 3], root_collapsed: [0.2; 3],
               data_expand: [0.22; 3], group: [0.24; 3],
               channel: [0.18; 3], selected: [0.35, 0.45, 0.6] }
    }
}

pub fn backdrop_color(elem: &ChannelElem, space: SpaceType,
                      show_channel_colors: bool, theme: &ThemeColors) -> [f32; 3] {
    if channel_setting_get(elem, space, ChannelSetting::Select) == 1 {
        return theme.selected;
    }
    let Some(d) = channel_get_typeinfo(elem.channel_type) else { return theme.channel };
    match d.backdrop {
        BackdropKind::Root | BackdropKind::Summary | BackdropKind::Mask => {
            if channel_setting_get(elem, space, ChannelSetting::Expand) == 1 {
                theme.root_expanded
            } else { theme.root_collapsed }
        }
        BackdropKind::DataExpand => theme.data_expand,
        BackdropKind::Group | BackdropKind::NlaControls => theme.group,
        BackdropKind::Channel | BackdropKind::NlaTrack | BackdropKind::NlaAction => {
            if show_channel_colors {
                if let Some(c) = channel_color(elem) {
                    return [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0];
                }
            }
            theme.channel
        }
    }
}

/// `ANIM_channel_draw` + `ANIM_channel_draw_widgets` as an action plan.
pub fn channel_draw_plan(elem: &ChannelElem, space: SpaceType, ymin: f32, ymax: f32,
                         show_channel_colors: bool) -> Vec<DrawAction> {
    let Some(d) = channel_get_typeinfo(elem.channel_type) else { return Vec::new() };
    let mut out = vec![DrawAction::Backdrop {
        kind: d.backdrop,
        expanded: channel_setting_get(elem, space, ChannelSetting::Expand) == 1,
        selected: channel_setting_get(elem, space, ChannelSetting::Select) == 1,
        ymin, ymax,
    }];
    if show_channel_colors && d.has_channel_color {
        if let Some(color) = channel_color(elem) {
            out.push(DrawAction::ChannelColorStripe { color });
        }
    }
    if d.has_icon { out.push(DrawAction::Icon { channel_type: elem.channel_type }); }
    if d.has_name_prop {
        out.push(DrawAction::RnaNamePropLookup);
        out.push(DrawAction::NameProp { editable: true });
    }
    for s in ChannelSetting::ALL {
        if s == ChannelSetting::Select { continue; }
        let v = channel_setting_get(elem, space, s);
        if v >= 0 { out.push(DrawAction::SettingWidget { setting: s, on: v == 1 }); }
    }
    out
}

/// `ANIM_channel_debug_print_info` rendered to a string.
pub fn channel_debug_info(elem: &ChannelElem, space: SpaceType, indent: usize) -> String {
    let pad = "  ".repeat(indent);
    let Some(d) = channel_get_typeinfo(elem.channel_type) else {
        return format!("{pad}ChanType: <Unknown - {}>\n", elem.channel_type as usize);
    };
    let mut out = format!("{pad}ChanType: <{:25}> Name: {:?}\n{pad}", d.name, channel_name(elem));
    for s in ChannelSetting::ALL {
        let v = channel_setting_get(elem, space, s);
        if v < 0 { continue; }
        let label = if v == 1 { s.name().to_string() } else { s.name().to_lowercase() };
        out.push_str(&format!("{label:15}"));
    }
    out.push('\n');
    out
}

pub fn channel_color(elem: &ChannelElem) -> Option<[u8; 3]> {
    let d = channel_get_typeinfo(elem.channel_type)?;
    if !d.has_channel_color { return None; }
    elem.channel_color.filter(|c| *c != [0, 0, 0])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_order_and_nulls() {
        assert_eq!(CHANNEL_TYPE_DEFS.len(), ANIMTYPE_NUM_TYPES);
        assert!(channel_get_typeinfo(AnimChannelType::None).is_none());
        assert!(channel_get_typeinfo(AnimChannelType::Palette).is_none());
        assert_eq!(channel_get_typeinfo(AnimChannelType::Fcurve).unwrap().name, "F-Curve");
        for (i, d) in CHANNEL_TYPE_DEFS.iter().enumerate() {
            if let Some(d) = d { assert_eq!(d.channel_type as usize, i); }
        }
    }
    #[test]
    fn scene_settings_are_space_gated() {
        let mut e = ChannelElem::new(AnimChannelType::Scene, "Scene");
        assert_eq!(channel_setting_get(&e, SpaceType::Graph, ChannelSetting::Mute), -1);
        assert_eq!(channel_setting_get(&e, SpaceType::Nla, ChannelSetting::Visible), -1);
        channel_setting_set(&mut e, SpaceType::Graph, ChannelSetting::Expand, true);
        assert_eq!(channel_setting_get(&e, SpaceType::Graph, ChannelSetting::Expand), 1);
        e.has_adt = false;
        assert_eq!(channel_setting_get(&e, SpaceType::Nla, ChannelSetting::Mute), -1);
    }
    #[test]
    fn draw_plan_and_debug() {
        let e = ChannelElem::new(AnimChannelType::Fcurve, "Location X");
        let plan = channel_draw_plan(&e, SpaceType::Graph, 0.0, 20.0, true);
        assert!(matches!(plan[0], DrawAction::Backdrop { .. }));
        assert!(plan.iter().any(|a| matches!(a,
            DrawAction::SettingWidget { setting: ChannelSetting::Protect, .. })));
        let g = ChannelElem::new(AnimChannelType::Group, "Bone");
        assert!(channel_debug_info(&g, SpaceType::Action, 1).contains("select"));
    }
}
