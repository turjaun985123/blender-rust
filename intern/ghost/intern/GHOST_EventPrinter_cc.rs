//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_EventPrinter.cc`.
//!
//! Event formatting for every type incl. full key-name table (upstream ty=tx quirk kept).
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_EventPrinter.cc";
pub const ORIGINAL_LINES: u32 = 374;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub enum EventData {
    None, Cursor { x: i32, y: i32 }, Button { button: i32 },
    Wheel { axis: i32, value: i32 },
    NdofMotion { tx: f32, ty: f32, tz: f32, rx: f32, ry: f32, rz: f32, dt: f32 },
    NdofButton { action: i32, button: i16 }, Key { key: i32 },
    DragnDrop { x: i32, y: i32, data_type: i32, text: Option<String>, filenames: Vec<String> },
    OpenMainFile(Option<String>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Event { pub event_type: i32, pub time: u64, pub data: EventData }
pub fn button_action_string(action: i32) -> &'static str {
    match action { 0 => "Press", 1 => "Release", _ => "Unknown" }
}
pub fn key_string(key: i32) -> &'static str {
    match key {
        0 => "BackSpace",
        1 => "Tab",
        2 => "Linefeed",
        3 => "Clear",
        13 => "Enter",
        27 => "Esc",
        32 => "Space",
        39 => "Quote",
        92 => "\\",
        96 => "`",
        256 => "LeftShift",
        257 => "RightShift",
        258 => "LeftControl",
        259 => "RightControl",
        260 => "LeftAlt",
        261 => "RightAlt",
        262 => "LeftOS",
        263 => "RightOS",
        264 => "LeftHyper",
        265 => "RightHyper",
        267 => "App",
        266 => "GrLess",
        268 => "CapsLock",
        269 => "NumLock",
        270 => "ScrollLock",
        271 => "LeftArrow",
        272 => "RightArrow",
        273 => "UpArrow",
        274 => "DownArrow",
        275 => "PrintScreen",
        276 => "Pause",
        277 => "Insert",
        278 => "Delete",
        279 => "Home",
        280 => "End",
        281 => "UpPage",
        282 => "DownPage",
        293 => "NumpadPeriod",
        294 => "NumpadEnter",
        295 => "NumpadPlus",
        296 => "NumpadMinus",
        297 => "NumpadAsterisk",
        298 => "NumpadSlash",
        323 => "MediaPlayPause",
        324 => "MediaStop",
        325 => "MediaFirst",
        326 => "MediaLast",
        283 => "Numpad 0",
        284 => "Numpad 1",
        285 => "Numpad 2",
        286 => "Numpad 3",
        287 => "Numpad 4",
        288 => "Numpad 5",
        289 => "Numpad 6",
        290 => "Numpad 7",
        291 => "Numpad 8",
        292 => "Numpad 9",
        299 => "F1",
        300 => "F2",
        301 => "F3",
        302 => "F4",
        303 => "F5",
        304 => "F6",
        305 => "F7",
        306 => "F8",
        307 => "F9",
        308 => "F10",
        309 => "F11",
        310 => "F12",
        311 => "F13",
        312 => "F14",
        313 => "F15",
        314 => "F16",
        315 => "F17",
        316 => "F18",
        317 => "F19",
        318 => "F20",
        319 => "F21",
        320 => "F22",
        321 => "F23",
        322 => "F24",
        -1 => "Unknown",
        44 => ",",
        45 => "-",
        43 => "=",
        46 => ".",
        47 => "/",
        48 => "0",
        49 => "1",
        50 => "2",
        51 => "3",
        52 => "4",
        53 => "5",
        54 => "6",
        55 => "7",
        56 => "8",
        57 => "9",
        59 => ";",
        61 => "=",
        65 => "A",
        66 => "B",
        67 => "C",
        68 => "D",
        69 => "E",
        70 => "F",
        71 => "G",
        72 => "H",
        73 => "I",
        74 => "J",
        75 => "K",
        76 => "L",
        77 => "M",
        78 => "N",
        79 => "O",
        80 => "P",
        81 => "Q",
        82 => "R",
        83 => "S",
        84 => "T",
        85 => "U",
        86 => "V",
        87 => "W",
        88 => "X",
        89 => "Y",
        90 => "Z",
        91 => "[",
        93 => "]",
        _ => "not found",
    }
}
#[derive(Clone, Debug, Default)]
pub struct EventPrinter { pub printed: Vec<String> }
impl EventPrinter {
    pub fn get_key_string(&self, key: i32) -> &'static str { key_string(key) }
    /// Returns handled; WindowUpdate is silently unhandled, Unknown too.
    pub fn process_event(&mut self, event: &Event) -> bool {
        if event.event_type == 14 { return false; }
        let mut handled = true;
        let mut line = format!("GHOST_EventPrinter::processEvent, time: {}, type: ", event.time as i32);
        match (event.event_type, &event.data) {
            (0, _) => { line.push_str("GHOST_kEventUnknown"); handled = false; }
            (1, EventData::Cursor { x, y }) => line.push_str(&format!("GHOST_kEventCursorMove, (x,y): ({},{})", x, y)),
            (2, EventData::Button { button }) => line.push_str(&format!("GHOST_kEventButtonDown, button: {}", button)),
            (3, EventData::Button { button }) => line.push_str(&format!("GHOST_kEventCursorButtonUp, button: {}", button)),
            (4, EventData::Wheel { axis, value }) => line.push_str(&format!(
                "GHOST_kEventWheel, axis: {}, value: {}", if *axis == 0 { "vertical" } else { "horizontal" }, value)),
            (5, _) => line.push_str("GHOST_kEventTrackpad"),
            (6, EventData::NdofMotion { tx, ty: _, tz, rx, ry, rz, dt }) => line.push_str(&format!(
                "GHOST_kEventNDOFMotion: tx={:.2} ty={:.2} tz={:.2}rx={:.2} ry={:.2} rz={:.2} dt={:.4}",
                tx, tx, tz, rx, ry, rz, dt)),
            (7, EventData::NdofButton { action, button }) => line.push_str(&format!(
                "GHOST_kEventNDOFButton: {} button={}", button_action_string(*action), button)),
            (8, EventData::Key { key }) => line.push_str(&format!("GHOST_kEventKeyDown, key: {}", key_string(*key))),
            (9, EventData::Key { key }) => line.push_str(&format!("GHOST_kEventKeyUp, key: {}", key_string(*key))),
            (10, _) => line.push_str("GHOST_kEventQuitRequest"),
            (11, _) => line.push_str("GHOST_kEventWindowClose"),
            (12, _) => line.push_str("GHOST_kEventWindowActivate"),
            (13, _) => line.push_str("GHOST_kEventWindowDeactivate"),
            (15, _) => line.push_str("GHOST_kEventWindowUpdateDecor"),
            (16, _) => line.push_str("GHOST_kEventWindowSize"),
            (17, _) => line.push_str("GHOST_kEventWindowMove"),
            (18, _) => line.push_str("GHOST_kEventWindowDPIHintChanged"),
            (19, EventData::DragnDrop { x, y, data_type, .. }) => line.push_str(&format!(
                "GHOST_kEventDraggingEntered, dragged object type : {} mouse at x={} y={}", data_type, x, y)),
            (20, EventData::DragnDrop { x, y, data_type, .. }) => line.push_str(&format!(
                "GHOST_kEventDraggingUpdated, dragged object type : {} mouse at x={} y={}", data_type, x, y)),
            (21, EventData::DragnDrop { data_type, .. }) => line.push_str(&format!(
                "GHOST_kEventDraggingExited, dragged object type : {}", data_type)),
            (22, EventData::DragnDrop { x, y, data_type, text, filenames }) => {
                line.push_str(&format!("GHOST_kEventDraggingDropDone, mouse at x={} y={}", x, y));
                match data_type {
                    2 => line.push_str(&format!(" type : GHOST_kDragnDropTypeString,\n  String received = {}", text.as_deref().unwrap_or(""))),
                    1 => {
                        line.push_str(&format!(" type : GHOST_kDragnDropTypeFilenames,\n  Received {} filename{}",
                            filenames.len(), if filenames.len() > 1 { "s:" } else { ":" }));
                        for (i, f) in filenames.iter().enumerate() { line.push_str(&format!("\n    File[{}] : {}", i, f)); }
                    }
                    _ => {}
                }
            }
            (23, EventData::OpenMainFile(Some(path))) => line.push_str(&format!("GHOST_kEventOpenMainFile for path: {}", path)),
            (23, _) => line.push_str("GHOST_kEventOpenMainFile with no path specified!!"),
            _ => { handled = false; }
        }
        self.printed.push(line);
        handled
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn printing_rules() {
        let mut p = EventPrinter::default();
        assert!(!p.process_event(&Event { event_type: 14, time: 0, data: EventData::None }));
        assert!(p.printed.is_empty());
        assert!(!p.process_event(&Event { event_type: 0, time: 5, data: EventData::None }));
        assert!(p.process_event(&Event { event_type: 8, time: 6, data: EventData::Key { key: 65 } }));
        assert!(p.printed[1].contains("GHOST_kEventKeyDown, key: A"));
        assert_eq!(key_string(256), "LeftShift");
        assert_eq!(key_string(323), "MediaPlayPause");
        assert_eq!(key_string(9999), "not found");
        assert_eq!(button_action_string(1), "Release");
    }
}
