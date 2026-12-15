//! Text editor space type: creation, regions, listeners, drop boxes, registration.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/space_text.cc";
pub const ORIGINAL_LINES: u32 = 580;
pub const STATUS: &str = "written-partial: ScrArea/region allocation, IME, drag-and-drop payloads and blend IO replaced by stand-in records";

pub const SPACE_TEXT: i32 = 12;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 2;
pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_TYPE_FOOTER: i32 = 9;
pub const RGN_ALIGN_TOP: i32 = 1;
pub const RGN_ALIGN_BOTTOM: i32 = 2;
pub const RGN_ALIGN_RIGHT: i32 = 3;
pub const RGN_FLAG_HIDDEN: u32 = 1 << 0;
pub const ST_MAX_FIND_STR: usize = 256;

/// Region stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub region_type: i32,
    pub alignment: i32,
    pub flag: u32,
    pub redraw_tagged: bool,
    pub cursor: &'static str,
}

/// SpaceText stand-in (DNA fields that this file touches).
#[derive(Clone, Debug, PartialEq)]
pub struct SpaceText {
    pub space_type: i32,
    pub regions: Vec<Region>,
    pub text_name: Option<String>,
    pub top: i32,
    pub left: i32,
    pub flags: u32,
    pub line_height: i16,
    pub tab_number: i32,
    pub wordwrap: bool,
    pub show_line_numbers: bool,
    pub show_syntax: bool,
    pub line_highlight: bool,
    pub overwrite: bool,
    pub find_string: String,
    pub replace_string: String,
}
impl Default for SpaceText {
    fn default() -> Self {
        Self {
            space_type: SPACE_TEXT, regions: Vec::new(), text_name: None,
            top: 0, left: 0, flags: 0, line_height: 0, tab_number: 4,
            wordwrap: false, show_line_numbers: true, show_syntax: true,
            line_highlight: true, overwrite: false,
            find_string: String::new(), replace_string: String::new(),
        }
    }
}

/// Create: main window region, header, properties (UI) region hidden by
/// default, footer region.
pub fn text_create() -> SpaceText {
    let mut space = SpaceText::default();
    space.regions = vec![
        Region { region_type: RGN_TYPE_WINDOW, alignment: 0, ..Default::default() },
        Region { region_type: RGN_TYPE_HEADER, alignment: RGN_ALIGN_TOP,
                 ..Default::default() },
        Region { region_type: RGN_TYPE_UI, alignment: RGN_ALIGN_RIGHT,
                 flag: RGN_FLAG_HIDDEN, ..Default::default() },
        Region { region_type: RGN_TYPE_FOOTER, alignment: RGN_ALIGN_BOTTOM,
                 ..Default::default() },
    ];
    space
}
pub fn text_free(space: &mut SpaceText) {
    space.regions.clear();
    space.text_name = None;
}
pub fn text_duplicate(space: &SpaceText) -> SpaceText { space.clone() }

/// Cursor for the main region: text-edit I-beam over the body.
pub fn text_cursor(over_body: bool) -> &'static str {
    if over_body { "WM_CURSOR_TEXT_EDIT" } else { "WM_CURSOR_DEFAULT" }
}

/// Notifier handling for the main region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextNotifier {
    CursorMoved, DisplayChanged, TextEdited, TextAdded, TextRemoved,
    TextSelected, Other,
}
pub fn text_listener(region: &mut Region, notifier: TextNotifier) {
    if notifier != TextNotifier::Other {
        region.redraw_tagged = true;
    }
}

/// Operator types registered by the text space (full set lives in
/// text_ops; this file registers them and the keymap).
pub const TEXT_OPERATORS: &[&str] = &[
    "TEXT_OT_autocomplete",
];
pub fn text_operatortypes() -> &'static [&'static str] { TEXT_OPERATORS }
/// Keymap name for the text editor.
pub const TEXT_KEYMAP: &str = "Text Generic";
pub fn text_keymap() -> &'static str { TEXT_KEYMAP }

/// Drag-and-drop boxes: path, ID and string drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropKind { Path, Id, String }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropBoxDef {
    pub kind: DropKind,
    pub poll: &'static str,
    pub copy: &'static str,
    pub operator: &'static str,
}
pub const DROP_BOXES: &[DropBoxDef] = &[
    DropBoxDef { kind: DropKind::Path, poll: "text_drop_path_poll",
                 copy: "text_drop_path_copy", operator: "TEXT_OT_open" },
    DropBoxDef { kind: DropKind::Id, poll: "text_drop_id_poll",
                 copy: "text_drop_id_copy", operator: "TEXT_OT_insert" },
    DropBoxDef { kind: DropKind::String, poll: "text_drop_string_poll",
                 copy: "text_drop_string_copy", operator: "TEXT_OT_insert" },
];
/// Path poll: only text/python script files are accepted.
pub fn text_drop_path_poll(filepath: &str) -> bool {
    let lower = filepath.to_ascii_lowercase();
    [".py", ".txt", ".glsl", ".osl", ".pov", ".ini"]
        .iter().any(|ext| lower.ends_with(ext))
}
pub fn text_drop_id_poll(id_type: &str) -> bool { id_type == "Text" }
pub fn text_drop_string_poll(text: &str) -> bool { !text.is_empty() }

/// ID remap / foreach: the space references its text data-block.
pub fn text_id_remap(space: &mut SpaceText, mappings: &[(String, String)]) {
    if let Some(name) = &space.text_name {
        if let Some((_, new)) = mappings.iter().find(|(old, _)| old == name) {
            space.text_name = Some(new.clone());
        }
    }
}
pub fn text_foreach_id(space: &SpaceText) -> Vec<String> {
    space.text_name.clone().into_iter().collect()
}

/// Blend read/write stand-ins: find/replace strings are truncated to the
/// DNA buffer size on read.
pub fn text_space_blend_write(space: &SpaceText) -> Vec<String> {
    vec![space.find_string.clone(), space.replace_string.clone()]
}
pub fn text_space_blend_read_data(space: &mut SpaceText) {
    space.find_string.truncate(ST_MAX_FIND_STR - 1);
    space.replace_string.truncate(ST_MAX_FIND_STR - 1);
    // Runtime caches are rebuilt on first draw.
    for region in &mut space.regions { region.redraw_tagged = true; }
}

/// Region init/draw entry points declared by this file.
pub const REGION_CALLBACKS: &[&str] = &[
    "text_main_region_init", "text_main_region_draw", "text_main_region_cursor_ime",
    "text_header_region_init", "text_header_region_draw",
    "text_properties_region_init", "text_properties_region_draw",
];

/// Space type registration record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpaceTypeDef {
    pub name: &'static str,
    pub space_id: i32,
    pub icon: &'static str,
    pub create: &'static str,
    pub free: &'static str,
    pub duplicate: &'static str,
    pub operatortypes: &'static str,
    pub keymap: &'static str,
    pub id_remap: &'static str,
    pub foreach_id: &'static str,
    pub blend_read: &'static str,
    pub blend_write: &'static str,
}
pub fn ed_spacetype_text() -> SpaceTypeDef {
    SpaceTypeDef {
        name: "Text", space_id: SPACE_TEXT, icon: "TEXT",
        create: "text_create", free: "text_free", duplicate: "text_duplicate",
        operatortypes: "text_operatortypes", keymap: "text_keymap",
        id_remap: "text_id_remap", foreach_id: "text_foreach_id",
        blend_read: "text_space_blend_read_data",
        blend_write: "text_space_blend_write",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_regions() {
        let space = text_create();
        assert_eq!(space.regions.len(), 4);
        assert_eq!(space.regions[0].region_type, RGN_TYPE_WINDOW);
        assert_ne!(space.regions[2].flag & RGN_FLAG_HIDDEN, 0);
    }
    #[test]
    fn drop_polls() {
        assert!(text_drop_path_poll("/tmp/script.py"));
        assert!(!text_drop_path_poll("/tmp/image.png"));
        assert!(text_drop_id_poll("Text"));
        assert!(!text_drop_string_poll(""));
        assert_eq!(DROP_BOXES.len(), 3);
    }
    #[test]
    fn remap_and_blend_read() {
        let mut space = text_create();
        space.text_name = Some("old".into());
        text_id_remap(&mut space, &[("old".into(), "new".into())]);
        assert_eq!(text_foreach_id(&space), vec!["new".to_string()]);
        space.find_string = "x".repeat(300);
        text_space_blend_read_data(&mut space);
        assert_eq!(space.find_string.len(), ST_MAX_FIND_STR - 1);
        assert_eq!(ed_spacetype_text().name, "Text");
    }
}
