//! Status bar space type: creation, header region, notifier handling.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_statusbar/space_statusbar.cc";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written-partial: ScrArea/ARegion allocation and message-bus subscription replaced by stand-in records";

pub const SPACE_STATUSBAR: i32 = 20;
pub const RGN_TYPE_HEADER: i32 = 2;
pub const RGN_ALIGN_NONE: i32 = 0;
pub const RGN_ALIGN_RIGHT: i32 = 3;
pub const RGN_FLAG_DYNAMIC_SIZE: u32 = 1 << 0;

/// Region stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub region_type: i32,
    pub alignment: i32,
    pub flag: u32,
    pub redraw_tagged: bool,
}
/// Space stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceStatusBar {
    pub space_type: i32,
    pub regions: Vec<Region>,
}

/// Create: one header region, no alignment.
pub fn statusbar_create() -> SpaceStatusBar {
    SpaceStatusBar {
        space_type: SPACE_STATUSBAR,
        regions: vec![Region {
            region_type: RGN_TYPE_HEADER, alignment: RGN_ALIGN_NONE,
            flag: 0, redraw_tagged: false,
        }],
    }
}
/// Free/init/operatortypes/keymap are empty in the original.
pub fn statusbar_free(_space: &SpaceStatusBar) {}
pub fn statusbar_init() {}
pub fn statusbar_operatortypes() {}
pub fn statusbar_keymap() {}
pub fn statusbar_duplicate(space: &SpaceStatusBar) -> SpaceStatusBar {
    space.clone()
}

/// Header init: right-aligned header gets dynamic size, then generic
/// header initialisation (recorded as a flag here).
pub fn statusbar_header_region_init(region: &mut Region) {
    if region.alignment == RGN_ALIGN_RIGHT {
        region.flag |= RGN_FLAG_DYNAMIC_SIZE;
    }
}

/// Notifier categories/data the listener reacts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notifier {
    ScreenLayer, ScreenAnimPlay, WmJob, SceneRenderResult,
    SpaceInfo, IdRename, Other,
}
/// Listener: tag redraw for the notifier combinations above.
pub fn statusbar_header_region_listener(region: &mut Region, notifier: Notifier) {
    if notifier != Notifier::Other {
        region.redraw_tagged = true;
    }
}

/// Message-bus subscriptions registered for the header region
/// (owner = region, callback tags redraw).
pub const MESSAGE_SUBSCRIPTIONS: &[&str] = &[
    "RNA: Scene.render", "RNA: wm job", "region tag redraw",
];
pub fn statusbar_header_region_message_subscribe() -> &'static [&'static str] {
    MESSAGE_SUBSCRIPTIONS
}

/// Blend write: nothing extra is stored for this space.
pub fn statusbar_space_blend_write(_space: &SpaceStatusBar) -> Vec<u8> {
    Vec::new()
}

/// Space type registration record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpaceTypeDef {
    pub name: &'static str,
    pub space_id: i32,
    pub icon: &'static str,
    pub create: &'static str,
    pub free: &'static str,
    pub init: &'static str,
    pub duplicate: &'static str,
    pub operatortypes: &'static str,
    pub keymap: &'static str,
    pub blend_write: &'static str,
    pub header_region_init: &'static str,
    pub header_listener: &'static str,
    pub header_message_subscribe: &'static str,
}
pub fn ed_spacetype_statusbar() -> SpaceTypeDef {
    SpaceTypeDef {
        name: "Status Bar",
        space_id: SPACE_STATUSBAR,
        icon: "NONE",
        create: "statusbar_create",
        free: "statusbar_free",
        init: "statusbar_init",
        duplicate: "statusbar_duplicate",
        operatortypes: "statusbar_operatortypes",
        keymap: "statusbar_keymap",
        blend_write: "statusbar_space_blend_write",
        header_region_init: "statusbar_header_region_init",
        header_listener: "statusbar_header_region_listener",
        header_message_subscribe: "statusbar_header_region_message_subscribe",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_has_one_header_region() {
        let space = statusbar_create();
        assert_eq!(space.regions.len(), 1);
        assert_eq!(space.regions[0].region_type, RGN_TYPE_HEADER);
        assert_eq!(statusbar_duplicate(&space), space);
    }
    #[test]
    fn right_aligned_header_is_dynamic() {
        let mut region = Region { alignment: RGN_ALIGN_RIGHT, ..Default::default() };
        statusbar_header_region_init(&mut region);
        assert_ne!(region.flag & RGN_FLAG_DYNAMIC_SIZE, 0);
        let mut plain = Region::default();
        statusbar_header_region_init(&mut plain);
        assert_eq!(plain.flag, 0);
    }
    #[test]
    fn listener_tags_redraw() {
        let mut region = Region::default();
        statusbar_header_region_listener(&mut region, Notifier::Other);
        assert!(!region.redraw_tagged);
        statusbar_header_region_listener(&mut region, Notifier::WmJob);
        assert!(region.redraw_tagged);
        assert_eq!(ed_spacetype_statusbar().name, "Status Bar");
    }
}
