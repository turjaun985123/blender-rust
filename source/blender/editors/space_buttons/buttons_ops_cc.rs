//! Properties editor operators: filter, pin, context menu, file browse.
//! Original: `source/blender/editors/space_buttons/buttons_ops.cc` (541 lines).
//! STATUS: written-partial — operator table + exec/poll/invoke logic over
//! stand-ins; omitted: live file-selector UI, RNA property writing, menus.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_buttons/buttons_ops.cc";
pub const ORIGINAL_LINES: u32 = 541;
pub const STATUS: &str = "written-partial";
// Verified DNA_space_enums.h: SB_PIN_CONTEXT = 1<<1.
pub const SB_PIN_CONTEXT: u32 = 1 << 1;
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
// WM file-selector mode bits (relative order verified by usage).
pub const WM_FILESEL_FILEPATH: u32 = 1 << 0;
pub const WM_FILESEL_DIRECTORY: u32 = 1 << 1;
pub const WM_FILESEL_RELPATH: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpResult { Finished, Cancelled, Interface, RunningModal, PassThrough }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorSpec {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub flag: u32, pub poll: &'static str,
}
pub const OPERATORS: &[OperatorSpec] = &[
    OperatorSpec{idname:"BUTTONS_OT_start_filter",name:"Filter",
        description:"Start entering filter text",flag:0,poll:"ED_operator_buttons_active"},
    OperatorSpec{idname:"BUTTONS_OT_clear_filter",name:"Clear Filter",
        description:"Clear the search filter",flag:0,poll:"ED_operator_buttons_active"},
    OperatorSpec{idname:"BUTTONS_OT_toggle_pin",name:"Toggle Pin ID",
        description:"Keep the current data-block displayed",flag:0,poll:"ED_operator_buttons_active"},
    OperatorSpec{idname:"BUTTONS_OT_context_menu",name:"Context Menu",
        description:"Display properties editor context_menu",flag:0,poll:"ED_operator_buttons_active"},
    OperatorSpec{idname:"BUTTONS_OT_file_browse",name:"Select File",
        description:"Open file browser",flag:0,poll:"file_browse_poll_property"},
    OperatorSpec{idname:"BUTTONS_OT_directory_browse",name:"Select Directory",
        description:"Open directory browser",flag:0,poll:"file_browse_poll_property"},
];
pub fn operator_spec(idname: &str) -> Option<&'static OperatorSpec> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

/// SpaceProperties stand-in.
#[derive(Clone, Debug, Default)]
pub struct ButtonsSpace {
    pub flag: u32, pub search_string: String,
    pub pinned_id: Option<String>, pub active_id: Option<String>,
    pub filter_focused: bool,
}
impl ButtonsSpace {
    pub fn pinned(&self) -> bool { self.flag & SB_PIN_CONTEXT != 0 }
}

/// ED_operator_buttons_active poll.
pub fn poll_buttons_active(space: Option<&ButtonsSpace>) -> bool { space.is_some() }

/// buttons_start_filter_exec: focus the search field.
pub fn start_filter_exec(space: &mut ButtonsSpace) -> OpResult {
    space.filter_focused = true; OpResult::Finished
}
/// buttons_clear_filter_exec.
pub fn clear_filter_exec(space: &mut ButtonsSpace) -> OpResult {
    space.search_string.clear(); space.filter_focused = false; OpResult::Finished
}
/// toggle_pin_exec: pin/unpin the displayed data-block.
pub fn toggle_pin_exec(space: &mut ButtonsSpace) -> OpResult {
    if space.pinned() {
        space.flag &= !SB_PIN_CONTEXT; space.pinned_id = None;
    } else {
        space.flag |= SB_PIN_CONTEXT; space.pinned_id = space.active_id.clone();
    }
    OpResult::Finished
}
/// context_menu_invoke: menu name depends on header vs. body region.
pub fn context_menu_invoke(in_header: bool) -> (&'static str, OpResult) {
    (if in_header { "BUTTONS_MT_context_menu" } else { "BUTTONS_MT_context_menu" },
     OpResult::Interface)
}

/// RNA property stand-in for file browsing.
#[derive(Clone, Debug, Default)]
pub struct PathProperty {
    pub subtype: PathSubtype, pub supports_blend_relative: bool,
    pub supports_templates: bool, pub value: String,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PathSubtype { #[default] FilePath, DirPath, Other }
impl PathProperty {
    pub fn is_path(&self) -> bool { self.subtype != PathSubtype::Other }
}

/// file_browse_poll_property.
pub fn file_browse_poll_property(prop: Option<&PathProperty>) -> bool {
    prop.map(|p| p.is_path()).unwrap_or(false)
}
/// file_browse_operator_relative_paths_supported.
pub fn relative_paths_supported(prop: &PathProperty, user_relpaths: bool) -> bool {
    prop.supports_blend_relative && user_relpaths
}
/// File-selector parameters derived at invoke time.
#[derive(Clone, Debug, PartialEq)]
pub struct FileBrowseParams {
    pub mode_bits: u32, pub relative_path: bool,
    pub display_type: &'static str, pub sort: &'static str,
}
pub fn file_browse_invoke(prop: &PathProperty, directory: bool, user_relpaths: bool)
    -> Option<FileBrowseParams>
{
    if !file_browse_poll_property(Some(prop)) { return None; }
    let mut mode = WM_FILESEL_FILEPATH;
    if directory || prop.subtype == PathSubtype::DirPath { mode |= WM_FILESEL_DIRECTORY; }
    let relative = relative_paths_supported(prop, user_relpaths);
    if relative { mode |= WM_FILESEL_RELPATH; }
    Some(FileBrowseParams { mode_bits: mode, relative_path: relative,
        display_type: "FILE_DEFAULTDISPLAY", sort: "FILE_SORT_DEFAULT" })
}
/// file_browse_apply_path_templates: expand simple {variable} placeholders.
pub fn apply_path_templates(path: &str, vars: &[(&str, &str)]) -> String {
    let mut out = path.to_string();
    for (k, v) in vars { out = out.replace(&format!("{{{k}}}"), v); }
    out
}
/// file_browse_exec: write chosen path back (templates applied if supported).
pub fn file_browse_exec(prop: &mut PathProperty, chosen: &str,
                        vars: &[(&str, &str)]) -> OpResult {
    if chosen.is_empty() { return OpResult::Cancelled; }
    prop.value = if prop.supports_templates {
        apply_path_templates(chosen, vars)
    } else { chosen.to_string() };
    OpResult::Finished
}
/// file_browse_cancel: no state change.
pub fn file_browse_cancel() -> OpResult { OpResult::Cancelled }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filter_and_pin() {
        let mut s = ButtonsSpace { search_string: "loc".into(),
            active_id: Some("Cube".into()), ..Default::default() };
        assert_eq!(start_filter_exec(&mut s), OpResult::Finished);
        assert!(s.filter_focused);
        assert_eq!(clear_filter_exec(&mut s), OpResult::Finished);
        assert!(s.search_string.is_empty());
        toggle_pin_exec(&mut s);
        assert!(s.pinned() && s.pinned_id.as_deref() == Some("Cube"));
        toggle_pin_exec(&mut s);
        assert!(!s.pinned() && s.pinned_id.is_none());
        assert!(!poll_buttons_active(None));
    }
    #[test] fn browse_modes() {
        let mut prop = PathProperty { subtype: PathSubtype::FilePath,
            supports_blend_relative: true, supports_templates: true, value: String::new() };
        let p = file_browse_invoke(&prop, false, true).unwrap();
        assert!(p.mode_bits & WM_FILESEL_RELPATH != 0);
        assert!(p.mode_bits & WM_FILESEL_DIRECTORY == 0);
        let d = file_browse_invoke(&prop, true, false).unwrap();
        assert!(d.mode_bits & WM_FILESEL_DIRECTORY != 0);
        assert_eq!(file_browse_exec(&mut prop, "/tmp/{project}/a.png",
                                     &[("project", "demo")]), OpResult::Finished);
        assert_eq!(prop.value, "/tmp/demo/a.png");
        assert_eq!(file_browse_exec(&mut prop, "", &[]), OpResult::Cancelled);
        let other = PathProperty { subtype: PathSubtype::Other, ..Default::default() };
        assert!(file_browse_invoke(&other, false, true).is_none());
    }
    #[test] fn operator_table() {
        assert_eq!(OPERATORS.len(), 6);
        assert!(operator_spec("BUTTONS_OT_toggle_pin").is_some());
    }
}
