//! Rust port of `source/blender/editors/space_console/space_console.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_console/space_console.cc";
pub const ORIGINAL_LINES: u32 = 454;
pub const STATUS: &str = "written-partial: header drawing and IME handling external; space lifecycle, regions, dropboxes, keymap and listener ported";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LineType { #[default] Output = 0, Input = 1, Info = 2, Error = 3 }
#[derive(Clone, Debug, Default)]
pub struct ConsoleLine { pub text: String, pub cursor: usize, pub ty: LineType }
#[derive(Clone, Debug)]
pub struct SpaceConsole { pub scrollback: Vec<ConsoleLine>, pub history: Vec<ConsoleLine>,
    pub prompt: String, pub language: String, pub line_height: i32,
    pub history_index: i32, pub sel_start: i32, pub sel_end: i32 }
impl Default for SpaceConsole { fn default() -> Self { Self {
    scrollback: Vec::new(), history: vec![ConsoleLine::default()], prompt: String::new(),
    language: String::new(), line_height: 0, history_index: 0, sel_start: 0, sel_end: 0 } } }
pub fn console_create() -> SpaceConsole { SpaceConsole::default() }
pub fn console_free(sc: &mut SpaceConsole) { *sc = SpaceConsole::default(); }
pub fn console_duplicate(sc: &SpaceConsole) -> SpaceConsole { sc.clone() }
/// Main region init derives line height from font size (stand-in metrics).
pub fn console_main_region_init(sc: &mut SpaceConsole, font_size_px: i32) {
    sc.line_height = (font_size_px * 5 / 4).max(1); }
pub fn console_header_region_init() -> &'static str { "CONSOLE_HT_header" }
/// Text cursor over the main region, default elsewhere.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CursorKind { Text, Default }
pub fn console_cursor(in_main_region: bool) -> CursorKind {
    if in_main_region { CursorKind::Text } else { CursorKind::Default } }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DropKind { Id, Path, String, Other }
pub fn console_drop_id_poll(kind: DropKind) -> bool { kind == DropKind::Id }
pub fn console_drop_path_poll(kind: DropKind) -> bool { kind == DropKind::Path }
pub fn console_drop_string_poll(kind: DropKind) -> bool { kind == DropKind::String }
fn insert_into_input(sc: &mut SpaceConsole, text: &str) {
    if sc.history.is_empty() { sc.history.push(ConsoleLine::default()); }
    let line = &mut sc.history[0];
    let at = line.cursor.min(line.text.len());
    line.text.insert_str(at, text); line.cursor = at + text.len();
}
/// Dropping an ID inserts its Python representation; path/string insert quoted/raw.
pub fn console_drop_id_copy(sc: &mut SpaceConsole, repr: &str) { insert_into_input(sc, repr); }
pub fn console_drop_path_copy(sc: &mut SpaceConsole, path: &str) {
    insert_into_input(sc, &format!("'{path}'")); }
pub fn console_drop_string_copy(sc: &mut SpaceConsole, s: &str) { insert_into_input(sc, s); }
pub const DROPBOXES: &[&str] = &["CONSOLE_OT_drop_id", "CONSOLE_OT_drop_path", "CONSOLE_OT_drop_string"];
pub fn console_dropboxes() -> &'static [&'static str] { DROPBOXES }
pub const OPERATOR_TYPES: &[&str] = &["CONSOLE_OT_move","CONSOLE_OT_delete","CONSOLE_OT_insert",
 "CONSOLE_OT_indent","CONSOLE_OT_indent_or_autocomplete","CONSOLE_OT_unindent",
 "CONSOLE_OT_history_append","CONSOLE_OT_scrollback_append","CONSOLE_OT_clear",
 "CONSOLE_OT_clear_line","CONSOLE_OT_history_cycle","CONSOLE_OT_copy","CONSOLE_OT_paste",
 "CONSOLE_OT_select_set","CONSOLE_OT_select_all","CONSOLE_OT_select_word"];
pub fn console_operatortypes() -> &'static [&'static str] { OPERATOR_TYPES }
pub const KEYMAP_ITEMS: &[(&str, &str)] = &[("Left","CONSOLE_OT_move"),
 ("Right","CONSOLE_OT_move"),("Up","CONSOLE_OT_history_cycle"),
 ("Down","CONSOLE_OT_history_cycle"),("BackSpace","CONSOLE_OT_delete"),
 ("Delete","CONSOLE_OT_delete"),("Tab","CONSOLE_OT_indent_or_autocomplete"),
 ("Ctrl+C","CONSOLE_OT_copy"),("Ctrl+V","CONSOLE_OT_paste"),
 ("Ctrl+A","CONSOLE_OT_select_all")];
pub fn console_keymap() -> &'static [(&'static str, &'static str)] { KEYMAP_ITEMS }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Notifier { ConsoleEdited, SpaceChanged, Other }
pub fn console_main_region_listener(note: Notifier) -> bool {
    matches!(note, Notifier::ConsoleEdited | Notifier::SpaceChanged) }
/// Header draw-plan: language label + clear/copy actions.
#[derive(Clone, Debug, PartialEq)]
pub struct HeaderPlan { pub language: String, pub actions: Vec<&'static str> }
pub fn console_header_region_draw(sc: &SpaceConsole) -> HeaderPlan { HeaderPlan {
    language: if sc.language.is_empty() { "Console".to_string() } else { sc.language.clone() },
    actions: vec!["CONSOLE_OT_clear", "CONSOLE_OT_copy"] } }
#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleBlendData { pub prompt: String, pub language: String,
    pub scrollback: Vec<String>, pub history: Vec<String> }
pub fn console_space_blend_write(sc: &SpaceConsole) -> ConsoleBlendData { ConsoleBlendData {
    prompt: sc.prompt.clone(), language: sc.language.clone(),
    scrollback: sc.scrollback.iter().map(|l| l.text.clone()).collect(),
    history: sc.history.iter().map(|l| l.text.clone()).collect() } }
pub fn console_blend_read_data(data: &ConsoleBlendData) -> SpaceConsole {
    let mut sc = SpaceConsole { prompt: data.prompt.clone(), language: data.language.clone(),
        ..Default::default() };
    sc.scrollback = data.scrollback.iter().map(|t| ConsoleLine {
        text: t.clone(), cursor: 0, ty: LineType::Output }).collect();
    if !data.history.is_empty() {
        sc.history = data.history.iter().map(|t| ConsoleLine {
            text: t.clone(), cursor: t.len(), ty: LineType::Input }).collect(); }
    sc
}
pub fn ed_spacetype_console() -> (&'static str, &'static [&'static str]) {
    ("Console", &["Main", "Header"]) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lifecycle_drop_blend() {
        let mut sc = console_create();
        console_main_region_init(&mut sc, 12); assert_eq!(sc.line_height, 15);
        assert_eq!(console_cursor(true), CursorKind::Text);
        assert!(console_drop_path_poll(DropKind::Path));
        console_drop_path_copy(&mut sc, "/tmp/a.py");
        assert_eq!(sc.history[0].text, "'/tmp/a.py'");
        let rt = console_blend_read_data(&console_space_blend_write(&sc));
        assert_eq!(rt.history[0].text, "'/tmp/a.py'");
        assert!(console_main_region_listener(Notifier::ConsoleEdited));
        console_free(&mut sc); assert!(sc.history[0].text.is_empty());
    }
}
