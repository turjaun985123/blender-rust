//! Rust equivalent of Blender `space_file.cc`: File/Asset Browser space
//! type registration — regions, operator types, keymap groups, drop boxes,
//! subtype (Files/Assets) handling and lifecycle callbacks.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/space_file.cc";
pub const ORIGINAL_LINES: u32 = 1183;
pub const STATUS: &str = "written-partial: region drawing, keymap event binding and blend read/write omitted; registration tables and lifecycle over stand-ins";

/// Space type id (DNA SPACE_FILE).
pub const SPACE_FILE: i32 = 6;

/// Browse modes / space subtypes (DNA eFileBrowse_Mode).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum FileBrowseMode {
    Files = 0,
    Assets = 1,
}

impl FileBrowseMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Files => "File Browser",
            Self::Assets => "Asset Browser",
        }
    }
    pub fn from_subtype(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Files),
            1 => Some(Self::Assets),
            _ => None,
        }
    }
}

/// Region types present in the space (DNA eRegion_Type subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionType {
    Window,
    Header,
    Tools,
    Ui,
    Execute,
    ToolProps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionDef {
    pub region_type: RegionType,
    /// Poll name gating visibility, when conditional.
    pub poll: Option<&'static str>,
}

pub const REGIONS: &[RegionDef] = &[
    RegionDef { region_type: RegionType::Window, poll: None },
    RegionDef { region_type: RegionType::Header, poll: None },
    RegionDef { region_type: RegionType::Tools, poll: Some("file_region_poll") },
    RegionDef { region_type: RegionType::Ui, poll: Some("file_region_poll") },
    RegionDef { region_type: RegionType::Execute, poll: Some("file_execution_region_poll") },
    RegionDef { region_type: RegionType::ToolProps, poll: Some("file_tool_props_region_poll") },
];

/// Operator types registered by the space, in registration order.
/// Idnames follow Blender's FILE_OT_* -> "file.*" convention.
pub const OPERATOR_TYPES: &[&str] = &[
    "file.select",
    "file.select_walk",
    "file.select_all",
    "file.select_box",
    "file.select_bookmark",
    "file.highlight",
    "file.sort_column_ui_context",
    "file.execute",
    "file.mouse_execute",
    "file.cancel",
    "file.parent",
    "file.previous",
    "file.next",
    "file.refresh",
    "file.bookmark_add",
    "file.bookmark_delete",
    "file.bookmark_cleanup",
    "file.bookmark_move",
    "file.reset_recent",
    "file.hidedot",
    "file.filenum",
    "file.directory_new",
    "file.delete",
    "file.rename",
    "file.smoothscroll",
    "file.filepath_drop",
    "file.start_filter",
    "file.edit_directory_path",
    "file.view_selected",
    "file.external_operation",
];

/// Keymap groups installed for the space.
pub const KEYMAPS: &[&str] = &["File Browser", "File Browser Main", "File Browser Buttons"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropBoxDef {
    pub name: &'static str,
    pub poll: &'static str,
    pub copy: &'static str,
}

pub const DROPBOXES: &[DropBoxDef] = &[DropBoxDef {
    name: "File Browser",
    poll: "filepath_drop_poll",
    copy: "filepath_drop_copy",
}];

/// A filepath drop is accepted when the drag carries a file path.
pub fn filepath_drop_poll(drag_has_filepath: bool) -> bool {
    drag_has_filepath
}

/// Space instance state (stand-in for SpaceFile).
#[derive(Clone, Debug)]
pub struct SpaceFile {
    pub browse_mode: FileBrowseMode,
    pub dir: String,
    pub showing_main_data: bool,
    pub needs_refresh: bool,
    pub reload_callbacks: Vec<String>,
    pub freed: bool,
}

impl Default for SpaceFile {
    fn default() -> Self {
        Self::create()
    }
}

impl SpaceFile {
    pub fn create() -> Self {
        Self {
            browse_mode: FileBrowseMode::Files,
            dir: String::new(),
            showing_main_data: false,
            needs_refresh: true,
            reload_callbacks: Vec::new(),
            freed: false,
        }
    }
    pub fn duplicate(&self) -> Self {
        let mut copy = self.clone();
        copy.reload_callbacks.clear();
        copy
    }
    pub fn free(&mut self) {
        self.freed = true;
        self.reload_callbacks.clear();
    }
    pub fn init(&mut self) {
        self.needs_refresh = true;
    }
    pub fn exit(&mut self) {
        self.reload_callbacks.clear();
    }
    pub fn refresh(&mut self) {
        self.needs_refresh = false;
    }
    pub fn subtype_get(&self) -> i32 {
        self.browse_mode as i32
    }
    pub fn subtype_set(&mut self, value: i32) -> bool {
        match FileBrowseMode::from_subtype(value) {
            Some(mode) => {
                if mode != self.browse_mode {
                    self.browse_mode = mode;
                    self.needs_refresh = true;
                }
                true
            }
            None => false,
        }
    }
    pub fn name_get(&self) -> &'static str {
        self.browse_mode.name()
    }
    pub fn on_reload_callback_register(&mut self, name: &str) {
        self.reload_callbacks.push(name.to_string());
    }
    /// Fire and clear one-shot reload callbacks; returns how many ran.
    pub fn on_reload_callback_call(&mut self) -> usize {
        let count = self.reload_callbacks.len();
        self.reload_callbacks.clear();
        self.needs_refresh = true;
        count
    }
    /// After the main file changes, a list showing main data must reset.
    pub fn reset_filelist_showing_main_data(&mut self) {
        if self.showing_main_data {
            self.showing_main_data = false;
            self.needs_refresh = true;
        }
    }
    pub fn main_region_needs_refresh_before_draw(&self) -> bool {
        self.needs_refresh
    }
}

/// Region visibility polls.
pub fn file_region_poll(browse_mode: FileBrowseMode) -> bool {
    // Tools/UI regions show in both modes; kept as a named poll for parity.
    matches!(browse_mode, FileBrowseMode::Files | FileBrowseMode::Assets)
}

pub fn file_execution_region_poll(is_file_select_dialog: bool) -> bool {
    is_file_select_dialog
}

pub fn file_tool_props_region_poll(hide_tool_props: bool) -> bool {
    !hide_tool_props
}

/// Whole space-type registration record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceTypeDef {
    pub space_id: i32,
    pub name: &'static str,
    pub regions: &'static [RegionDef],
    pub operators: &'static [&'static str],
    pub keymaps: &'static [&'static str],
    pub dropboxes: &'static [DropBoxDef],
}

pub fn ed_spacetype_file() -> SpaceTypeDef {
    SpaceTypeDef {
        space_id: SPACE_FILE,
        name: "File",
        regions: REGIONS,
        operators: OPERATOR_TYPES,
        keymaps: KEYMAPS,
        dropboxes: DROPBOXES,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_tables() {
        let def = ed_spacetype_file();
        assert_eq!(def.space_id, SPACE_FILE);
        assert_eq!(def.regions.len(), 6);
        assert_eq!(def.operators.len(), 30);
        assert!(def.operators.contains(&"file.execute"));
        assert!(def.operators.contains(&"file.external_operation"));
        assert_eq!(def.dropboxes[0].poll, "filepath_drop_poll");
    }
    #[test]
    fn subtype_switching() {
        let mut s = SpaceFile::create();
        assert_eq!(s.name_get(), "File Browser");
        s.refresh();
        assert!(s.subtype_set(1));
        assert_eq!(s.name_get(), "Asset Browser");
        assert!(s.main_region_needs_refresh_before_draw());
        assert!(!s.subtype_set(9));
    }
    #[test]
    fn reload_callbacks_one_shot() {
        let mut s = SpaceFile::create();
        s.on_reload_callback_register("activate_by_id");
        s.on_reload_callback_register("select_by_relpath");
        assert_eq!(s.on_reload_callback_call(), 2);
        assert_eq!(s.on_reload_callback_call(), 0);
        let dup = s.duplicate();
        assert!(dup.reload_callbacks.is_empty());
    }
    #[test]
    fn polls() {
        assert!(file_execution_region_poll(true));
        assert!(!file_execution_region_poll(false));
        assert!(!file_tool_props_region_poll(true));
        assert!(filepath_drop_poll(true));
    }
}
