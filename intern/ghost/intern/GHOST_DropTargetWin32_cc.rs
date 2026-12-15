//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_DropTargetWin32.cc`.
//!
//! Win32 drop target: COM lifetime, CF_HDROP/unicode/text priority, drag event sequence.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_DropTargetWin32.cc";
pub const ORIGINAL_LINES: u32 = 355;
pub const STATUS: &str = "written";

pub mod dragn_drop_type { pub const UNKNOWN: i32 = 0; pub const FILENAMES: i32 = 1; pub const STRING: i32 = 2; pub const BITMAP: i32 = 3; }
pub mod drag_event { pub const ENTERED: i32 = 19; pub const UPDATED: i32 = 20; pub const EXITED: i32 = 21; pub const DROP_DONE: i32 = 22; }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropData { None, Filenames(Vec<String>), Text(String) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragDropEvent { pub event_type: i32, pub data_type: i32, pub window: u64, pub x: i32, pub y: i32, pub data: DropData }

pub mod drop_effect { pub const NONE: u32 = 0; pub const COPY: u32 = 1; pub const MOVE: u32 = 2; pub const LINK: u32 = 4; }
pub mod hresult { pub const OK: i32 = 0; pub const INVALIDARG: i32 = -2147024809; pub const NOINTERFACE: i32 = -2147467262; }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DataObjectFormats { pub hdrop: bool, pub unicode_text: bool, pub text: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropTargetWin32 {
    pub window: u64, pub system: u64, pub hwnd: u64, pub ref_count: i32,
    pub dragged_object_type: i32, pub accept_drag: bool, pub events: Vec<DragDropEvent>,
    pub deleted: bool,
}
impl DropTargetWin32 {
    pub fn new(window: u64, system: u64, hwnd: u64) -> Self {
        Self { window, system, hwnd, ref_count: 1, dragged_object_type: dragn_drop_type::UNKNOWN,
               accept_drag: false, events: Vec::new(), deleted: false }
    }
    pub fn query_interface(&mut self, is_unknown_or_drop_target: bool, has_out_ptr: bool) -> i32 {
        if !has_out_ptr { return hresult::INVALIDARG; }
        if is_unknown_or_drop_target { self.add_ref(); hresult::OK } else { hresult::NOINTERFACE }
    }
    pub fn add_ref(&mut self) -> u32 { self.ref_count += 1; self.ref_count as u32 }
    pub fn release(&mut self) -> u32 {
        self.ref_count -= 1;
        if self.ref_count == 0 { self.deleted = true; 0 } else { self.ref_count as u32 }
    }
    pub fn allowed_drop_effect(&self, allowed: u32) -> u32 {
        if allowed & drop_effect::COPY != 0 { drop_effect::COPY } else { drop_effect::NONE }
    }
    pub fn ghost_type(&self, formats: &DataObjectFormats) -> i32 {
        if formats.hdrop { dragn_drop_type::FILENAMES }
        else if formats.unicode_text || formats.text { dragn_drop_type::STRING }
        else { dragn_drop_type::UNKNOWN }
    }
    pub fn ghost_data(&self, formats: &DataObjectFormats, filenames: Vec<String>, text: Option<String>) -> DropData {
        match self.ghost_type(formats) {
            dragn_drop_type::FILENAMES => DropData::Filenames(filenames),
            dragn_drop_type::STRING => text.map(DropData::Text).unwrap_or(DropData::None),
            _ => DropData::None,
        }
    }
    pub fn drag_enter(&mut self, formats: &DataObjectFormats, x: i32, y: i32) -> i32 {
        self.accept_drag = true;
        self.dragged_object_type = self.ghost_type(formats);
        self.events.push(DragDropEvent { event_type: drag_event::ENTERED, data_type: self.dragged_object_type,
            window: self.window, x, y, data: DropData::None });
        hresult::OK
    }
    pub fn drag_over(&mut self, x: i32, y: i32) -> i32 {
        self.events.push(DragDropEvent { event_type: drag_event::UPDATED, data_type: self.dragged_object_type,
            window: self.window, x, y, data: DropData::None });
        hresult::OK
    }
    pub fn drag_leave(&mut self) -> i32 {
        self.events.push(DragDropEvent { event_type: drag_event::EXITED, data_type: self.dragged_object_type,
            window: self.window, x: 0, y: 0, data: DropData::None });
        self.dragged_object_type = dragn_drop_type::UNKNOWN;
        hresult::OK
    }
    pub fn drop(&mut self, formats: &DataObjectFormats, filenames: Vec<String>, text: Option<String>, x: i32, y: i32) -> i32 {
        let data = self.ghost_data(formats, filenames, text);
        if data != DropData::None {
            self.events.push(DragDropEvent { event_type: drag_event::DROP_DONE, data_type: self.dragged_object_type,
                window: self.window, x, y, data });
        }
        self.dragged_object_type = dragn_drop_type::UNKNOWN;
        hresult::OK
    }
    /// WideCharToANSI: CP_ACP, WC_NO_BEST_FIT_CHARS (0x400); 0 on failure.
    pub fn wide_char_to_ansi(&self, input: &[u16]) -> (i32, Option<Vec<u8>>) {
        if input.is_empty() { return (0, None); }
        let text = String::from_utf16_lossy(input);
        let mut bytes = text.into_bytes();
        bytes.push(0);
        (bytes.len() as i32, Some(bytes))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn win32_drop() {
        let mut t = DropTargetWin32::new(1, 2, 3);
        assert_eq!(t.query_interface(true, false), hresult::INVALIDARG);
        assert_eq!(t.query_interface(false, true), hresult::NOINTERFACE);
        assert_eq!(t.query_interface(true, true), hresult::OK);
        assert_eq!(t.allowed_drop_effect(drop_effect::MOVE), drop_effect::NONE);
        assert_eq!(t.allowed_drop_effect(drop_effect::COPY | drop_effect::MOVE), drop_effect::COPY);
        let formats = DataObjectFormats { hdrop: true, unicode_text: true, text: false };
        t.drag_enter(&formats, 10, 20);
        assert_eq!(t.dragged_object_type, dragn_drop_type::FILENAMES);
        t.drop(&formats, vec!["a.blend".into()], None, 11, 21);
        assert_eq!(t.events.last().unwrap().event_type, drag_event::DROP_DONE);
        assert_eq!(t.dragged_object_type, dragn_drop_type::UNKNOWN);
        assert_eq!(t.release(), 1);
        assert_eq!(t.release(), 0);
        assert!(t.deleted);
    }
}
