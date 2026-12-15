//! Rust port of `source/blender/editors/animation/anim_filter_draw_intern.hh`.
//!
//! Internal declaration shared between the channel drawing code and the
//! tree view: the backdrop colour for a channel, derived from the RNA
//! type of its source pointer. Theme lookup itself is recorded as a
//! theme-colour action; resolving it to RGBA belongs to the UI layer.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_draw_intern.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

/// RGBA colour, the `uchar4` of the original.
pub type Uchar4 = [u8; 4];

/// Theme colour slots the original queries via `get_color_4ubv`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeColor {
    /// `TH_ANIM_ACTIVE` — summary channels (no valid pointer).
    AnimActive,
    /// `TH_DOPESHEET_CHANNELOB` — channels whose source is an ID.
    DopesheetChannelOb,
    /// `TH_DOPESHEET_CHANNELSUBOB` — action slots and layers.
    DopesheetChannelSubOb,
    /// `TH_GROUP` — pose bones, action groups, GP layer groups,
    /// shape keys.
    Group,
    /// `TH_CHANNEL` — data channels (applied by the caller, not here).
    Channel,
}

impl ThemeColor {
    pub fn theme_id(self) -> &'static str {
        match self {
            Self::AnimActive => "TH_ANIM_ACTIVE",
            Self::DopesheetChannelOb => "TH_DOPESHEET_CHANNELOB",
            Self::DopesheetChannelSubOb => "TH_DOPESHEET_CHANNELSUBOB",
            Self::Group => "TH_GROUP",
            Self::Channel => "TH_CHANNEL",
        }
    }
}

/// Stand-in for the RNA struct type of a `PointerRNA` source, covering
/// the types the colour rule distinguishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RnaSourceType {
    /// Null pointer: a summary channel.
    None,
    /// Any ID type (`RNA_struct_is_ID`).
    Id,
    ActionSlot,
    ActionLayer,
    PoseBone,
    ActionGroup,
    GreasePencilLayerGroup,
    ShapeKey,
    /// Anything else (F-Curves, drivers, ...): no backdrop colour.
    Other,
}

/// Declaration of `channel_color_from_rna_pointer`, as the theme slot
/// to resolve. `None` means the original returns transparent black
/// `(0, 0, 0, 0)` without touching the theme.
pub fn channel_color_theme(source: RnaSourceType) -> Option<ThemeColor> {
    match source {
        RnaSourceType::None => Some(ThemeColor::AnimActive),
        RnaSourceType::Id => Some(ThemeColor::DopesheetChannelOb),
        RnaSourceType::ActionSlot | RnaSourceType::ActionLayer => {
            Some(ThemeColor::DopesheetChannelSubOb)
        }
        RnaSourceType::PoseBone
        | RnaSourceType::ActionGroup
        | RnaSourceType::GreasePencilLayerGroup
        | RnaSourceType::ShapeKey => Some(ThemeColor::Group),
        RnaSourceType::Other => None,
    }
}

/// `channel_color_from_rna_pointer` with a caller-supplied theme
/// resolver, mirroring `get_color_4ubv` writing into the colour.
pub fn channel_color_from_rna_pointer(
    source: RnaSourceType,
    resolve_theme: impl Fn(ThemeColor) -> Uchar4,
) -> Uchar4 {
    match channel_color_theme(source) {
        Some(slot) => resolve_theme(slot),
        None => [0, 0, 0, 0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_rule_matches_original_branches() {
        assert_eq!(channel_color_theme(RnaSourceType::None), Some(ThemeColor::AnimActive));
        assert_eq!(channel_color_theme(RnaSourceType::Id), Some(ThemeColor::DopesheetChannelOb));
        assert_eq!(
            channel_color_theme(RnaSourceType::ActionSlot),
            Some(ThemeColor::DopesheetChannelSubOb)
        );
        assert_eq!(
            channel_color_theme(RnaSourceType::ActionLayer),
            Some(ThemeColor::DopesheetChannelSubOb)
        );
        for t in [
            RnaSourceType::PoseBone,
            RnaSourceType::ActionGroup,
            RnaSourceType::GreasePencilLayerGroup,
            RnaSourceType::ShapeKey,
        ] {
            assert_eq!(channel_color_theme(t), Some(ThemeColor::Group));
        }
        assert_eq!(channel_color_theme(RnaSourceType::Other), None);
    }

    #[test]
    fn unresolved_source_is_transparent_black() {
        let color = channel_color_from_rna_pointer(RnaSourceType::Other, |_| [9, 9, 9, 9]);
        assert_eq!(color, [0, 0, 0, 0]);
        let color = channel_color_from_rna_pointer(RnaSourceType::Id, |slot| {
            assert_eq!(slot.theme_id(), "TH_DOPESHEET_CHANNELOB");
            [1, 2, 3, 4]
        });
        assert_eq!(color, [1, 2, 3, 4]);
    }
}
