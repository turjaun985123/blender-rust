// Rust port of `source/blender/editors/space_console/console_ops.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_console/console_ops.cc";
pub const ORIGINAL_LINES: u32 = 1557;
pub const STATUS: &str = "written-partial: clipboard/IME/autocomplete callbacks external; all 16 operator logics and history/scrollback management ported";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LineType { #[default] Output = 0, Input = 1, Info = 2, Error = 3 }
pub const OPERATORS: &[(&str, &str)] = &[
 ("CONSOLE_OT_move","Move Cursor"),("CONSOLE_OT_insert","Insert"),
 ("CONSOLE_OT_indent_or_autocomplete","Indent or Autocomplete"),
 ("CONSOLE_OT_indent","Indent"),("CONSOLE_OT_unindent","Unindent"),
 ("CONSOLE_OT_delete","Delete"),("CONSOLE_OT_clear_line","Clear Line"),
 ("CONSOLE_OT_clear","Clear All"),("CONSOLE_OT_history_cycle","History Cycle"),
 ("CONSOLE_OT_history_append","History Append"),
 ("CONSOLE_OT_scrollback_append","Scrollback Append"),("CONSOLE_OT_copy","Copy to Clipboard"),
 ("CONSOLE_OT_paste","Paste from Clipboard"),("CONSOLE_OT_select_set","Set Selection"),
 ("CONSOLE_OT_select_all","Select All"),("CONSOLE_OT_select_word","Select Word")];
pub const MOVE_ITEMS: &[(i32,&str)] = &[(0,"LINE_BEGIN"),(1,"LINE_END"),
 (2,"PREVIOUS_CHARACTER"),(3,"NEXT_CHARACTER"),(4,"PREVIOUS_WORD"),(5,"NEXT_WORD")];
pub const DELETE_ITEMS: &[(i32,&str)] = &[(0,"NEXT_CHARACTER"),(1,"PREVIOUS_CHARACTER"),
 (2,"NEXT_WORD"),(3,"PREVIOUS_WORD")];
pub const LINE_TYPE_ITEMS: &[(i32,&str)] = &[(0,"OUTPUT"),(1,"INPUT"),(2,"INFO"),(3,"ERROR")];
/// Scrollback is capped upstream (CONSOLE_SCROLLBACK_LIMIT-ish); keep bounded.
pub const SCROLLBACK_LIMIT: usize = 256;
#[derive(Clone, Debug, Default)]
pub struct ConsoleLine { pub text: String, pub cursor: usize, pub ty: LineType }
#[derive(Clone, Debug, Default)]
pub struct SpaceConsole { pub scrollback: Vec<ConsoleLine>, pub history: Vec<ConsoleLine>,
    pub prompt: String, pub language: String, pub history_index: i32,
    pub sel_start: i32, pub sel_end: i32 }
impl SpaceConsole {
    pub fn new(prompt: &str, language: &str) -> Self { Self {
        prompt: prompt.to_string(), language: language.to_string(),
        history: vec![ConsoleLine::default()], ..Default::default() } }
    /// Current edited line is history[0]; verify creates it when missing.
    pub fn console_history_verify(&mut self) -> &mut ConsoleLine {
        if self.history.is_empty() { self.history.push(ConsoleLine::default()); }
        &mut self.history[0] }
    pub fn console_scrollback_limit(&mut self) {
        while self.scrollback.len() > SCROLLBACK_LIMIT { self.scrollback.remove(0); } }
    pub fn console_scrollback_add_str(&mut self, text: &str, ty: LineType) {
        for part in text.split('\n') {
            self.scrollback.push(ConsoleLine { text: part.to_string(), cursor: 0, ty }); }
        self.console_scrollback_limit(); }
    /// Append executed line to history (below the editable line), dedup optional.
    pub fn console_history_add_str(&mut self, text: &str, remove_duplicates: bool) {
        if text.is_empty() { return; }
        if remove_duplicates { self.history.retain(|l| l.text != text || l.text.is_empty()); }
        let pos = if self.history.is_empty() { 0 } else { 1 };
        self.history.insert(pos, ConsoleLine { text: text.to_string(),
            cursor: text.len(), ty: LineType::Input });
        self.history_index = 0;
    }
    pub fn console_history_free(&mut self) { self.history.clear(); }
    pub fn console_scrollback_free(&mut self) { self.scrollback.clear(); }
    pub fn selection(&self) -> Option<(usize, usize)> {
        if self.sel_start == self.sel_end { None }
        else { Some((self.sel_start.min(self.sel_end).max(0) as usize,
                     self.sel_start.max(self.sel_end).max(0) as usize)) } }
    pub fn console_select_to_buffer(&self) -> String {
        match self.selection() { None => String::new(), Some((a, b)) => {
            let line = &self.history[0].text;
            line.get(a.min(line.len())..b.min(line.len())).unwrap_or("").to_string() } } }
    pub fn console_delete_editable_selection(&mut self) -> bool {
        let Some((a, b)) = self.selection() else { return false };
        let line = self.console_history_verify();
        let (a, b) = (a.min(line.text.len()), b.min(line.text.len()));
        line.text.replace_range(a..b, ""); line.cursor = a;
        self.sel_start = a as i32; self.sel_end = a as i32; true
    }
}
fn prev_word(text: &str, mut i: usize) -> usize {
    let b = text.as_bytes();
    while i > 0 && b[i - 1] == b' ' { i -= 1; }
    while i > 0 && b[i - 1] != b' ' { i -= 1; } i
}
fn next_word(text: &str, mut i: usize) -> usize {
    let b = text.as_bytes();
    while i < b.len() && b[i] != b' ' { i += 1; }
    while i < b.len() && b[i] == b' ' { i += 1; } i
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveType { LineBegin, LineEnd, PrevChar, NextChar, PrevWord, NextWord }
pub fn console_move_exec(sc: &mut SpaceConsole, ty: MoveType, select: bool) {
    let line = sc.console_history_verify();
    let old = line.cursor;
    line.cursor = match ty { MoveType::LineBegin => 0,
        MoveType::LineEnd => line.text.len(),
        MoveType::PrevChar => line.cursor.saturating_sub(1),
        MoveType::NextChar => (line.cursor + 1).min(line.text.len()),
        MoveType::PrevWord => prev_word(&line.text, line.cursor),
        MoveType::NextWord => next_word(&line.text, line.cursor) };
    let cur = line.cursor;
    if select { if sc.sel_start == sc.sel_end { sc.sel_start = old as i32; }
        sc.sel_end = cur as i32; }
    else { sc.sel_start = cur as i32; sc.sel_end = cur as i32; }
}
pub fn console_line_insert(sc: &mut SpaceConsole, text: &str) {
    sc.console_delete_editable_selection();
    let cursor = {
        let line = sc.console_history_verify();
        let at = line.cursor.min(line.text.len());
        line.text.insert_str(at, text); line.cursor = at + text.len();
        line.cursor
    };
    sc.sel_start = cursor as i32; sc.sel_end = cursor as i32;
}
pub fn console_insert_exec(sc: &mut SpaceConsole, text: &str) { console_line_insert(sc, text); }
/// Indent inserts 4 spaces at line start (or at cursor for empty line).
pub fn console_indent_exec(sc: &mut SpaceConsole) {
    let line = sc.console_history_verify();
    line.text.insert_str(0, "    "); line.cursor += 4;
}
/// Autocomplete when there is a word before cursor, else indent.
/// Returns Some(completion) when the external completer should run.
pub fn console_indent_or_autocomplete_exec(sc: &mut SpaceConsole) -> Option<String> {
    let line = sc.console_history_verify();
    let before = &line.text[..line.cursor.min(line.text.len())];
    if before.is_empty() || before.ends_with(' ') { console_indent_exec(sc); None }
    else { Some(before.rsplit(' ').next().unwrap_or("").to_string()) }
}
pub fn console_unindent_exec(sc: &mut SpaceConsole) {
    let line = sc.console_history_verify();
    let strip = line.text.chars().take(4).take_while(|c| *c == ' ').count();
    line.text.drain(..strip); line.cursor = line.cursor.saturating_sub(strip);
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeleteType { NextChar, PrevChar, NextWord, PrevWord }
pub fn console_delete_exec(sc: &mut SpaceConsole, ty: DeleteType) {
    if sc.console_delete_editable_selection() { return; }
    let line = sc.console_history_verify();
    let (a, b) = match ty {
        DeleteType::NextChar => (line.cursor, (line.cursor + 1).min(line.text.len())),
        DeleteType::PrevChar => (line.cursor.saturating_sub(1), line.cursor),
        DeleteType::NextWord => (line.cursor, next_word(&line.text, line.cursor)),
        DeleteType::PrevWord => (prev_word(&line.text, line.cursor), line.cursor) };
    if a < b { line.text.replace_range(a..b, ""); line.cursor = a; }
}
pub fn console_clear_line_exec(sc: &mut SpaceConsole) {
    let line = sc.console_history_verify(); line.text.clear(); line.cursor = 0;
    sc.sel_start = 0; sc.sel_end = 0;
}
pub fn console_clear_exec(sc: &mut SpaceConsole, scrollback: bool, history: bool) {
    if scrollback { sc.console_scrollback_free(); }
    if history { sc.console_history_free(); sc.console_history_verify(); }
}
/// Cycle through history; reverse = older. Current edit is stashed at [0].
pub fn console_history_cycle_exec(sc: &mut SpaceConsole, reverse: bool) -> bool {
    if sc.history.len() < 2 { return false; }
    let next = if reverse { sc.history_index + 1 } else { sc.history_index - 1 };
    if next < 0 || next as usize >= sc.history.len() { return false; }
    sc.history_index = next;
    if next > 0 {
        let text = sc.history[next as usize].text.clone();
        let line = sc.console_history_verify();
        line.text = text; line.cursor = line.text.len();
    }
    true
}
pub fn console_history_append_exec(sc: &mut SpaceConsole, text: &str, current_character: i32,
    remove_duplicates: bool) {
    sc.console_history_add_str(text, remove_duplicates);
    if current_character >= 0 {
        let line = sc.console_history_verify();
        line.cursor = (current_character as usize).min(line.text.len()); }
}
pub fn console_scrollback_append_exec(sc: &mut SpaceConsole, text: &str, ty: LineType) {
    sc.console_scrollback_add_str(text, ty); }
pub fn console_copy_poll(sc: &SpaceConsole) -> bool { sc.selection().is_some() }
pub fn console_copy_exec(sc: &SpaceConsole) -> String { sc.console_select_to_buffer() }
pub fn console_paste_exec(sc: &mut SpaceConsole, clipboard: &str) {
    // Paste takes the first line only for the editable line.
    console_line_insert(sc, clipboard.lines().next().unwrap_or(""));
}
pub fn console_select_set_exec(sc: &mut SpaceConsole, start: i32, end: i32) {
    sc.sel_start = start; sc.sel_end = end;
    let line = sc.console_history_verify();
    line.cursor = (end.max(0) as usize).min(line.text.len());
}
pub fn console_select_all_exec(sc: &mut SpaceConsole) {
    let len = sc.console_history_verify().text.len() as i32;
    sc.sel_start = 0; sc.sel_end = len;
}
/// Select word at byte offset; returns the selected range.
pub fn console_select_word_exec(sc: &mut SpaceConsole, offset: usize) -> Option<(usize, usize)> {
    let text = sc.console_history_verify().text.clone();
    if text.is_empty() { return None; }
    let at = offset.min(text.len().saturating_sub(1));
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    if !is_word(text.as_bytes()[at]) { return None; }
    let mut a = at; while a > 0 && is_word(text.as_bytes()[a - 1]) { a -= 1; }
    let mut b = at; while b < text.len() && is_word(text.as_bytes()[b]) { b += 1; }
    sc.sel_start = a as i32; sc.sel_end = b as i32;
    Some((a, b))
}
pub fn console_line_column_from_index(text: &str, index: usize) -> usize {
    text[..index.min(text.len())].chars().count() }
pub fn console_scroll_bottom() -> i32 { 0 } // view offset reset marker
#[cfg(test)]
mod tests { use super::*;
    #[test] fn edit_cycle_select() {
        let mut sc = SpaceConsole::new(">>> ", "python");
        console_insert_exec(&mut sc, "print hello");
        console_move_exec(&mut sc, MoveType::PrevWord, false);
        assert_eq!(sc.history[0].cursor, 6);
        console_delete_exec(&mut sc, DeleteType::NextWord);
        assert_eq!(sc.history[0].text, "print ");
        console_history_add_str(&mut sc, "x = 1", false);
        assert!(console_history_cycle_exec(&mut sc, true));
        assert_eq!(sc.history[0].text, "x = 1");
        console_select_word_exec(&mut sc, 0);
        assert_eq!(console_copy_exec(&sc), "x");
        console_paste_exec(&mut sc, "y\nz");
        assert_eq!(sc.history[0].text, "y = 1");
        console_indent_exec(&mut sc); assert!(sc.history[0].text.starts_with("    "));
        console_unindent_exec(&mut sc); assert!(!sc.history[0].text.starts_with(' '));
        console_clear_exec(&mut sc, true, true);
        assert!(sc.scrollback.is_empty() && sc.history.len() == 1);
    }
    #[test] fn scrollback_limit() {
        let mut sc = SpaceConsole::default();
        for i in 0..300 { sc.console_scrollback_add_str(&format!("line {i}"), LineType::Output); }
        assert_eq!(sc.scrollback.len(), SCROLLBACK_LIMIT);
    }
}
