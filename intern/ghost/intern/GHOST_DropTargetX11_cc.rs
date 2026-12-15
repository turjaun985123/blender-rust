//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_DropTargetX11.cc`.
//!
//! XDND init/refcount, URI-list parsing, file:// percent-decoding, drop event.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_DropTargetX11.cc";
pub const ORIGINAL_LINES: u32 = 232;
pub const STATUS: &str = "written";

pub mod dragn_drop_type { pub const UNKNOWN: i32 = 0; pub const FILENAMES: i32 = 1; pub const STRING: i32 = 2; pub const BITMAP: i32 = 3; }
pub mod drag_event { pub const ENTERED: i32 = 19; pub const UPDATED: i32 = 20; pub const EXITED: i32 = 21; pub const DROP_DONE: i32 = 22; }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropData { None, Filenames(Vec<String>), Text(String) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragDropEvent { pub event_type: i32, pub data_type: i32, pub window: u64, pub x: i32, pub y: i32, pub data: DropData }

pub const DND_MIME_TYPES: [&str; 4] = ["url/url", "text/uri-list", "text/plain", "application/octet-stream"];
pub mod dnd_type_id { pub const URL: usize = 0; pub const URI_LIST: usize = 1; pub const PLAIN_TEXT: usize = 2; pub const OCTET_STREAM: usize = 3; }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XdndGlobal { pub initialized: bool, pub ref_counter: i32, pub actions: Vec<String> }
impl XdndGlobal {
    pub fn initialize(&mut self) {
        self.actions.push("xdnd_init".into());
        self.actions.push("XInternAtoms:url/url,text/uri-list,text/plain,application/octet-stream".into());
        self.actions.push("dnd_actions:Copy,Move".into());
        self.initialized = true;
    }
    pub fn uninitialize(&mut self) {
        self.actions.push("xdnd_shut".into());
        self.initialized = false;
    }
}
pub fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) { out.push(v); i += 3; continue; }
        }
        out.push(bytes[i]); i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
pub fn file_url_decode(url: &str) -> Option<String> {
    url.strip_prefix("file://").map(url_decode)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropTargetX11 {
    pub window: u64, pub system: u64, pub dragged_object_type: i32, pub events: Vec<DragDropEvent>,
}
impl DropTargetX11 {
    pub fn new(window: u64, system: u64, global: &mut XdndGlobal) -> Self {
        if !global.initialized { global.initialize(); }
        global.actions.push("xdnd_set_dnd_aware".into());
        global.actions.push("xdnd_set_type_list".into());
        global.ref_counter += 1;
        Self { window, system, dragged_object_type: dragn_drop_type::UNKNOWN, events: Vec::new() }
    }
    pub fn destroy(&self, global: &mut XdndGlobal) {
        global.ref_counter -= 1;
        if global.ref_counter == 0 { global.uninitialize(); }
    }
    pub fn uri_list_data(&self, buffer: &[u8]) -> Vec<String> {
        let text = String::from_utf8_lossy(buffer);
        text.split(|c| c == '\n' || c == '\r' || c == '\0')
            .filter(|line| !line.is_empty())
            .filter_map(file_url_decode)
            .collect()
    }
    pub fn ghost_data(&mut self, type_id: usize, buffer: &[u8]) -> DropData {
        match type_id {
            dnd_type_id::URI_LIST => {
                self.dragged_object_type = dragn_drop_type::FILENAMES;
                DropData::Filenames(self.uri_list_data(buffer))
            }
            dnd_type_id::URL => {
                match file_url_decode(&String::from_utf8_lossy(buffer)) {
                    Some(path) => { self.dragged_object_type = dragn_drop_type::STRING; DropData::Text(path) }
                    None => DropData::None,
                }
            }
            dnd_type_id::PLAIN_TEXT | dnd_type_id::OCTET_STREAM => {
                self.dragged_object_type = dragn_drop_type::STRING;
                DropData::Text(String::from_utf8_lossy(buffer).into_owned())
            }
            _ => { self.dragged_object_type = dragn_drop_type::UNKNOWN; DropData::None }
        }
    }
    pub fn handle_client_message(&mut self, got_drop: bool, type_id: usize, buffer: &[u8], x: i32, y: i32) -> bool {
        if !got_drop { return false; }
        let data = self.ghost_data(type_id, buffer);
        if data != DropData::None {
            self.events.push(DragDropEvent { event_type: drag_event::DROP_DONE,
                data_type: self.dragged_object_type, window: self.window, x, y, data });
        }
        self.dragged_object_type = dragn_drop_type::UNKNOWN;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn x11_drop() {
        let mut global = XdndGlobal::default();
        let mut t = DropTargetX11::new(1, 2, &mut global);
        assert!(global.initialized && global.ref_counter == 1);
        assert_eq!(file_url_decode("file:///tmp/a%20b.blend").as_deref(), Some("/tmp/a b.blend"));
        assert_eq!(file_url_decode("https://x"), None);
        let list = b"file:///tmp/a.blend\r\nfile:///tmp/b.blend\nhttps://skip\n";
        assert!(t.handle_client_message(true, dnd_type_id::URI_LIST, list, 3, 4));
        match &t.events[0].data {
            DropData::Filenames(names) => assert_eq!(names.len(), 2),
            other => panic!("unexpected {other:?}"),
        }
        assert!(!t.handle_client_message(false, 0, b"", 0, 0));
        t.destroy(&mut global);
        assert!(!global.initialized);
    }
}
