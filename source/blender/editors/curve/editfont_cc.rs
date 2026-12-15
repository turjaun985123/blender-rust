//! Text (font) edit-mode operators: cursor, selection, insertion,
//! deletion, style/case, clipboard, text boxes and font data actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editfont.cc";
pub const ORIGINAL_LINES: u32 = 2695;
pub const STATUS: &str = "written-partial: clipboard/file/IME/UI popup and depsgraph recorded as actions; accent table covers common Latin-1";
pub const MAXTEXT: usize = 32766;

pub const CU_CHINFO_BOLD: u16 = 1;
pub const CU_CHINFO_ITALIC: u16 = 2;
pub const CU_CHINFO_UNDERLINE: u16 = 4;
pub const CU_CHINFO_SMALLCAPS: u16 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharInfo {
    pub flag: u16, pub mat_nr: i16, pub size: f32, pub kern: f32,
    pub color: [f32; 4],
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextBox { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

#[derive(Clone, Debug, Default)]
pub struct EditFont {
    pub text: Vec<char>,
    pub info: Vec<CharInfo>,
    /// Cursor position (between characters), selection start/end.
    pub pos: usize, pub selstart: usize, pub selend: usize,
    pub textboxes: Vec<TextBox>,
    pub actbox: usize,
}
impl EditFont {
    pub fn new(text: &str) -> Self {
        let text: Vec<char> = text.chars().collect();
        let len = text.len();
        Self { info: vec![CharInfo::default(); len], text, pos: len,
               ..Default::default() }
    }
    pub fn len(&self) -> usize { self.text.len() }
    pub fn text_string(&self) -> String { self.text.iter().collect() }
    /// Selection range as (start, end) with end exclusive; `None` when
    /// empty. Upstream stores selend inclusive-ish via `BKE_vfont_select_get`
    /// returning start..end where end is the last selected index; here the
    /// stored pair is normalized to a half-open range.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let (a, b) = (self.selstart.min(self.len()), self.selend.min(self.len()));
        if a == b { None } else { Some((a.min(b), a.max(b))) }
    }
    pub fn set_selection(&mut self, start: usize, end: usize) {
        self.selstart = start.min(self.len());
        self.selend = end.min(self.len());
    }
    pub fn clear_selection(&mut self) {
        self.selstart = self.pos;
        self.selend = self.pos;
    }
    fn clamp_pos(&mut self) {
        self.pos = self.pos.min(self.len());
        self.selstart = self.selstart.min(self.len());
        self.selend = self.selend.min(self.len());
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FontAction {
    TextEdited, NotifyTextEdit, TagGeometryRecalc, UpdateClipboard { text: String },
    SetPrimaryClipboard { text: String }, ReadClipboard, ReadFile { filepath: String },
    ShowInsertUnicodePopup, LoadFont { filepath: String, relative: bool },
    UnlinkFont, CreateTextObject { text: String, location: [f32; 3] },
    ReportError { message: String },
}

/// Accent composition (`findaccent`): base letter + accent code key.
/// Codes follow the upstream dead-key mapping for common Latin-1 letters.
pub fn findaccent(char1: char, code: char) -> Option<char> {
    // code: '`' grave, '\'' acute, '^' circumflex, '~' tilde,
    // '"' diaeresis, 'o' ring, ',' cedilla, '/' slash, 'e' ligature...
    let table: &[(char, char, u32)] = &[
        ('a', '`', 224), ('a', '\'', 225), ('a', '^', 226), ('a', '~', 227),
        ('a', '"', 228), ('a', 'o', 229), ('a', 'e', 230),
        ('c', ',', 231), ('c', 'c', 162), ('c', 'o', 169),
        ('e', '`', 232), ('e', '\'', 233), ('e', '^', 234), ('e', '"', 235),
        ('i', '`', 236), ('i', '\'', 237), ('i', '^', 238), ('i', '"', 239),
        ('n', '~', 241),
        ('o', '`', 242), ('o', '\'', 243), ('o', '^', 244), ('o', '~', 245),
        ('o', '"', 246), ('o', '/', 248), ('o', 'e', 339),
        ('s', 's', 167), ('t', 'm', 8482),
        ('u', '`', 249), ('u', '\'', 250), ('u', '^', 251), ('u', '"', 252),
        ('y', '\'', 253), ('y', '"', 255),
        ('A', '`', 192), ('A', '\'', 193), ('A', '^', 194), ('A', '~', 195),
        ('A', '"', 196), ('A', 'o', 197), ('A', 'e', 198),
        ('C', ',', 199),
        ('E', '`', 200), ('E', '\'', 201), ('E', '^', 202), ('E', '"', 203),
        ('I', '`', 204), ('I', '\'', 205), ('I', '^', 206), ('I', '"', 207),
        ('N', '~', 209),
        ('O', '`', 210), ('O', '\'', 211), ('O', '^', 212), ('O', '~', 213),
        ('O', '"', 214), ('O', '/', 216),
        ('U', '`', 217), ('U', '\'', 218), ('U', '^', 219), ('U', '"', 220),
        ('Y', '\'', 221),
    ];
    table.iter().find(|&&(c, k, _)| c == char1 && k == code)
        .and_then(|&(_, _, cp)| char::from_u32(cp))
}

/// Delete the selection (`kill_selection`); returns characters removed.
/// `ins` is the incoming character count, used upstream for capacity.
pub fn kill_selection(ef: &mut EditFont, _ins: usize) -> usize {
    let Some((start, end)) = ef.selection() else { return 0 };
    ef.text.drain(start..end);
    ef.info.drain(start..end);
    ef.pos = start;
    ef.clear_selection();
    end - start
}

/// Insert one character at the cursor, replacing any selection.
/// Returns 1 when inserted, 0 at the MAXTEXT limit.
pub fn insert_into_textbuf(ef: &mut EditFont, c: char) -> usize {
    kill_selection(ef, 1);
    if ef.len() >= MAXTEXT { return 0; }
    let info = if ef.pos > 0 { ef.info[ef.pos - 1] } else { CharInfo::default() };
    ef.text.insert(ef.pos, c);
    ef.info.insert(ef.pos, info);
    ef.pos += 1;
    ef.clear_selection();
    1
}
pub fn insert_text(ef: &mut EditFont, text: &str) -> usize {
    text.chars().map(|c| insert_into_textbuf(ef, c)).sum()
}
pub fn line_break(ef: &mut EditFont) -> usize { insert_into_textbuf(ef, '\n') }

/// Paste wide/UTF-8 text; stops at MAXTEXT.
pub fn font_paste_utf8(ef: &mut EditFont, text: &str) -> bool {
    insert_text(ef, text) > 0
}
pub fn font_select_to_buffer(ef: &EditFont) -> Option<String> {
    ef.selection().map(|(a, b)| ef.text[a..b].iter().collect())
}
pub fn copy_selection(ef: &EditFont) -> Vec<FontAction> {
    match font_select_to_buffer(ef) {
        Some(text) => vec![FontAction::UpdateClipboard { text: text.clone() },
                           FontAction::SetPrimaryClipboard { text }],
        None => Vec::new(),
    }
}
pub fn cut_text(ef: &mut EditFont) -> Vec<FontAction> {
    let mut actions = copy_selection(ef);
    if kill_selection(ef, 0) > 0 { actions.push(FontAction::TextEdited); }
    actions
}
pub fn paste_text(ef: &mut EditFont, clipboard: Option<&str>, selection_only: bool)
    -> Vec<FontAction> {
    match clipboard {
        Some(text) if !selection_only || ef.selection().is_some() => {
            if font_paste_utf8(ef, text) { vec![FontAction::TextEdited] }
            else { vec![FontAction::ReportError { message: "Text buffer full".into() }] }
        }
        _ => vec![FontAction::ReadClipboard],
    }
}
/// Paste file contents (caller reads the file).
pub fn paste_from_file(ef: &mut EditFont, contents: Option<&str>) -> Vec<FontAction> {
    match contents {
        Some(text) => {
            font_paste_utf8(ef, text);
            vec![FontAction::TextEdited]
        }
        None => vec![FontAction::ReportError {
            message: "Unable to open file".into() }],
    }
}

pub fn select_all(ef: &mut EditFont) {
    ef.set_selection(0, ef.len());
    ef.pos = ef.len();
}
/// Select the word under the cursor (alphanumeric/underscore run).
pub fn select_word(ef: &mut EditFont) -> bool {
    if ef.len() == 0 { return false; }
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut start = ef.pos.min(ef.len() - 1);
    if !is_word(ef.text[start]) && start > 0 && is_word(ef.text[start - 1]) {
        start -= 1;
    }
    if !is_word(ef.text[start]) { return false; }
    let mut end = start;
    while start > 0 && is_word(ef.text[start - 1]) { start -= 1; }
    while end < ef.len() && is_word(ef.text[end]) { end += 1; }
    ef.set_selection(start, end);
    ef.pos = end;
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveType {
    LineBegin, LineEnd, TextBegin, TextEnd, PreviousCharacter, NextCharacter,
    PreviousWord, NextWord, PreviousLine, NextLine, PreviousPage, NextPage,
}
fn line_start(ef: &EditFont, pos: usize) -> usize {
    let mut i = pos.min(ef.len());
    while i > 0 && ef.text[i - 1] != '\n' { i -= 1; }
    i
}
fn line_end(ef: &EditFont, pos: usize) -> usize {
    let mut i = pos.min(ef.len());
    while i < ef.len() && ef.text[i] != '\n' { i += 1; }
    i
}
fn prev_word(ef: &EditFont, pos: usize) -> usize {
    let mut i = pos.min(ef.len());
    while i > 0 && ef.text[i - 1].is_whitespace() { i -= 1; }
    while i > 0 && !ef.text[i - 1].is_whitespace() { i -= 1; }
    i
}
fn next_word(ef: &EditFont, pos: usize) -> usize {
    let mut i = pos.min(ef.len());
    while i < ef.len() && !ef.text[i].is_whitespace() { i += 1; }
    while i < ef.len() && ef.text[i].is_whitespace() { i += 1; }
    i
}
/// Horizontal motion drops the selection to its bound (GUI convention).
fn move_cursor_drop_select(ef: &mut EditFont, dir: i32) -> bool {
    let Some((start, end)) = ef.selection() else { return false };
    ef.pos = if dir < 0 { start } else { end };
    true
}
pub const PAGE_LINES: usize = 10;
pub fn move_cursor(ef: &mut EditFont, ty: MoveType, select: bool) {
    let anchor = if select {
        if ef.selection().is_none() { ef.selstart = ef.pos; }
        ef.selstart
    } else { ef.pos };
    let dropped = !select && matches!(ty,
        MoveType::PreviousCharacter | MoveType::NextCharacter)
        && move_cursor_drop_select(ef, if ty == MoveType::PreviousCharacter { -1 } else { 1 });
    if !dropped {
        ef.pos = match ty {
            MoveType::LineBegin => line_start(ef, ef.pos),
            MoveType::LineEnd => line_end(ef, ef.pos),
            MoveType::TextBegin => 0,
            MoveType::TextEnd => ef.len(),
            MoveType::PreviousCharacter => ef.pos.saturating_sub(1),
            MoveType::NextCharacter => (ef.pos + 1).min(ef.len()),
            MoveType::PreviousWord => prev_word(ef, ef.pos),
            MoveType::NextWord => next_word(ef, ef.pos),
            MoveType::PreviousLine | MoveType::NextLine
            | MoveType::PreviousPage | MoveType::NextPage => {
                let lines = match ty {
                    MoveType::PreviousPage | MoveType::NextPage => PAGE_LINES,
                    _ => 1,
                };
                let column = ef.pos - line_start(ef, ef.pos);
                let mut pos = ef.pos;
                for _ in 0..lines {
                    if matches!(ty, MoveType::PreviousLine | MoveType::PreviousPage) {
                        let start = line_start(ef, pos);
                        if start == 0 { pos = 0; break; }
                        let prev_end = start - 1;
                        let prev_start = line_start(ef, prev_end);
                        pos = (prev_start + column).min(prev_end);
                    } else {
                        let end = line_end(ef, pos);
                        if end >= ef.len() { pos = ef.len(); break; }
                        let next_start = end + 1;
                        let next_end = line_end(ef, next_start);
                        pos = (next_start + column).min(next_end);
                    }
                }
                pos
            }
        };
    }
    ef.clamp_pos();
    if select {
        ef.selstart = anchor;
        ef.selend = ef.pos;
    } else {
        ef.clear_selection();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteType {
    NextCharacter, PreviousCharacter, NextWord, PreviousWord,
    Selection, NextOrSelection, PreviousOrSelection,
}
pub fn delete_text(ef: &mut EditFont, ty: DeleteType) -> bool {
    let has_selection = ef.selection().is_some();
    let range = match ty {
        DeleteType::Selection => ef.selection(),
        DeleteType::NextOrSelection if has_selection => ef.selection(),
        DeleteType::PreviousOrSelection if has_selection => ef.selection(),
        DeleteType::NextCharacter | DeleteType::NextOrSelection => {
            (ef.pos < ef.len()).then_some((ef.pos, ef.pos + 1))
        }
        DeleteType::PreviousCharacter | DeleteType::PreviousOrSelection => {
            (ef.pos > 0).then_some((ef.pos - 1, ef.pos))
        }
        DeleteType::NextWord => {
            let end = next_word(ef, ef.pos);
            (end > ef.pos).then_some((ef.pos, end))
        }
        DeleteType::PreviousWord => {
            let start = prev_word(ef, ef.pos);
            (start < ef.pos).then_some((start, ef.pos))
        }
    };
    let Some((start, end)) = range else { return false };
    ef.text.drain(start..end);
    ef.info.drain(start..end);
    ef.pos = start;
    ef.clear_selection();
    true
}

fn style_range(ef: &EditFont) -> Option<(usize, usize)> {
    ef.selection().or_else(|| {
        (ef.pos > 0).then_some((ef.pos - 1, ef.pos))
    })
}
/// Set/clear a style flag on the selection (or char before cursor).
pub fn set_style(ef: &mut EditFont, style: u16, clear: bool) -> bool {
    let Some((start, end)) = style_range(ef) else { return false };
    for info in &mut ef.info[start..end] {
        if clear { info.flag &= !style; } else { info.flag |= style; }
    }
    true
}
pub fn toggle_style(ef: &mut EditFont, style: u16) -> bool {
    let Some((start, end)) = style_range(ef) else { return false };
    let all_set = ef.info[start..end].iter().all(|i| i.flag & style != 0);
    set_style(ef, style, all_set)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseType { Lower, Upper }
pub fn set_case(ef: &mut EditFont, case: CaseType) -> bool {
    let Some((start, end)) = ef.selection() else { return false };
    for c in &mut ef.text[start..end] {
        *c = match case {
            CaseType::Lower => c.to_lowercase().next().unwrap_or(*c),
            CaseType::Upper => c.to_uppercase().next().unwrap_or(*c),
        };
    }
    true
}
pub fn toggle_case(ef: &mut EditFont) -> bool {
    let Some((start, end)) = ef.selection() else { return false };
    let any_lower = ef.text[start..end].iter().any(|c| c.is_lowercase());
    set_case(ef, if any_lower { CaseType::Upper } else { CaseType::Lower })
}

/// Adjust kerning of selected characters (or char before cursor).
pub fn change_spacing(ef: &mut EditFont, delta: f32) -> bool {
    let Some((start, end)) = style_range(ef) else { return false };
    let mut changed = false;
    for info in &mut ef.info[start..end] {
        let kern = info.kern + delta;
        if info.kern != kern { info.kern = kern; changed = true; }
    }
    changed
}
/// Shift the character code before the cursor, clamped to 0..=255;
/// zero and unchanged results are rejected.
pub fn change_character(ef: &mut EditFont, delta: i32) -> bool {
    if ef.pos == 0 { return false; }
    let old = ef.text[ef.pos - 1] as i32;
    let character = (old + delta).clamp(0, 255);
    if character == 0 || character == old { return false; }
    ef.text[ef.pos - 1] = char::from_u32(character as u32).unwrap_or('\0');
    true
}

pub fn textbox_add(ef: &mut EditFont) {
    ef.textboxes.push(TextBox::default());
    ef.actbox = ef.textboxes.len() - 1;
}
pub fn textbox_remove(ef: &mut EditFont, index: usize) -> bool {
    if ef.textboxes.len() <= 1 || index >= ef.textboxes.len() { return false; }
    ef.textboxes.remove(index);
    ef.actbox = ef.actbox.min(ef.textboxes.len() - 1);
    true
}

/// `ED_text_to_object`: one text object, or one per line when splitting.
pub fn text_to_object(text: &str, split_lines: bool, line_height: f32)
    -> Vec<FontAction> {
    if split_lines {
        text.lines().enumerate().map(|(i, line)| FontAction::CreateTextObject {
            text: line.to_string(),
            location: [0.0, -(i as f32) * line_height, 0.0],
        }).collect()
    } else {
        vec![FontAction::CreateTextObject {
            text: text.to_string(), location: [0.0; 3] }]
    }
}

/// Insert-unicode popup confirm: parse a hex codepoint string.
pub fn insert_unicode_confirm(ef: &mut EditFont, hex: &str) -> bool {
    let Ok(code) = u32::from_str_radix(hex.trim().trim_start_matches("U+"), 16)
    else { return false };
    char::from_u32(code).map(|c| insert_into_textbuf(ef, c) == 1).unwrap_or(false)
}

/// Selection-set modal: click places cursor, drag extends selection.
pub fn selection_set(ef: &mut EditFont, index: usize, extend: bool) {
    let index = index.min(ef.len());
    if extend {
        if ef.selection().is_none() { ef.selstart = ef.pos; }
        ef.pos = index;
        ef.selend = index;
    } else {
        ef.pos = index;
        ef.clear_selection();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flags: &'static [&'static str],
    pub callbacks: &'static [&'static str], pub properties: &'static [&'static str],
}
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];
const EDITFONT: &str = "ED_operator_editfont";
macro_rules! op {
    ($name:expr, $id:expr, $desc:expr, $cb:expr, $props:expr) => {
        OperatorDef { name: $name, idname: $id, description: $desc, poll: EDITFONT,
                      flags: REG_UNDO, callbacks: $cb, properties: $props }
    };
}
pub const OPERATORS: &[OperatorDef] = &[
    op!("Paste File", "FONT_OT_text_paste_from_file", "Paste contents from file",
        &["exec", "invoke"], &["filepath", "filter_glob"]),
    op!("Insert Unicode", "FONT_OT_text_insert_unicode", "Insert Unicode Character",
        &["invoke"], &[]),
    op!("Set Style", "FONT_OT_style_set", "Set font style", &["exec"], &["style"]),
    op!("Toggle Style", "FONT_OT_style_toggle", "Toggle font style", &["exec"], &["style"]),
    op!("Select All", "FONT_OT_select_all", "Select all text", &["exec"], &[]),
    OperatorDef { name: "Copy Text", idname: "FONT_OT_text_copy",
        description: "Copy selected text to clipboard", poll: EDITFONT,
        flags: &["OPTYPE_REGISTER"], callbacks: &["exec"], properties: &[] },
    op!("Cut Text", "FONT_OT_text_cut", "Cut selected text to clipboard", &["exec"], &[]),
    op!("Paste Text", "FONT_OT_text_paste", "Paste text from clipboard",
        &["exec"], &["selection"]),
    op!("Move Cursor", "FONT_OT_move", "Move cursor to position type",
        &["exec"], &["type"]),
    op!("Move Select", "FONT_OT_move_select", "Move the cursor while selecting",
        &["exec"], &["type"]),
    op!("Change Spacing", "FONT_OT_change_spacing", "Change font spacing",
        &["exec"], &["delta"]),
    op!("Change Character", "FONT_OT_change_character", "Change font character code",
        &["exec"], &["delta"]),
    op!("Line Break", "FONT_OT_line_break", "Insert line break at cursor position",
        &["exec"], &[]),
    op!("Delete", "FONT_OT_delete", "Delete text by cursor position",
        &["exec"], &["type"]),
    OperatorDef { name: "Insert Text", idname: "FONT_OT_text_insert",
        description: "Insert text at cursor position", poll: EDITFONT,
        flags: &["OPTYPE_UNDO"], callbacks: &["exec", "invoke"], properties: &["text"] },
    OperatorDef { name: "Set Selection", idname: "FONT_OT_selection_set",
        description: "Set cursor selection", poll: EDITFONT, flags: &[],
        callbacks: &["invoke", "modal"], properties: &[] },
    OperatorDef { name: "Select Word", idname: "FONT_OT_select_word",
        description: "Select word under cursor", poll: EDITFONT, flags: &[],
        callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "Add Text Box", idname: "FONT_OT_textbox_add",
        description: "Add a new text box",
        poll: "ED_operator_object_active_editable_font", flags: REG_UNDO,
        callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "Remove Text Box", idname: "FONT_OT_textbox_remove",
        description: "Remove the text box",
        poll: "ED_operator_object_active_editable_font", flags: REG_UNDO,
        callbacks: &["exec"], properties: &["index"] },
    op!("Set Case", "FONT_OT_case_set", "Set font case", &["exec"], &["case"]),
    op!("Toggle Case", "FONT_OT_case_toggle", "Toggle font case", &["exec"], &[]),
    OperatorDef { name: "Open Font", idname: "FONT_OT_open",
        description: "Load a new font from a file", poll: "ED_operator_object_active_font",
        flags: REG_UNDO, callbacks: &["exec", "invoke", "cancel"],
        properties: &["filepath", "relative_path"] },
    OperatorDef { name: "Unlink", idname: "FONT_OT_unlink",
        description: "Unlink active font data-block", poll: "ED_operator_object_active_font",
        flags: REG_UNDO, callbacks: &["exec"], properties: &[] },
];
pub const STYLE_ITEMS: &[(u16, &str, &str)] = &[
    (CU_CHINFO_BOLD, "BOLD", "Bold"), (CU_CHINFO_ITALIC, "ITALIC", "Italic"),
    (CU_CHINFO_UNDERLINE, "UNDERLINE", "Underline"),
    (CU_CHINFO_SMALLCAPS, "SMALL_CAPS", "Small Caps"),
];
pub const MOVE_TYPE_ITEMS: &[(&str, &str)] = &[
    ("LINE_BEGIN", "Line Begin"), ("LINE_END", "Line End"),
    ("TEXT_BEGIN", "Text Begin"), ("TEXT_END", "Text End"),
    ("PREVIOUS_CHARACTER", "Previous Character"),
    ("NEXT_CHARACTER", "Next Character"), ("PREVIOUS_WORD", "Previous Word"),
    ("NEXT_WORD", "Next Word"), ("PREVIOUS_LINE", "Previous Line"),
    ("NEXT_LINE", "Next Line"), ("PREVIOUS_PAGE", "Previous Page"),
    ("NEXT_PAGE", "Next Page"),
];
pub const DELETE_TYPE_ITEMS: &[(&str, &str)] = &[
    ("NEXT_CHARACTER", "Next Character"), ("PREVIOUS_CHARACTER", "Previous Character"),
    ("NEXT_WORD", "Next Word"), ("PREVIOUS_WORD", "Previous Word"),
    ("SELECTION", "Selection"), ("NEXT_OR_SELECTION", "Next or Selection"),
    ("PREVIOUS_OR_SELECTION", "Previous or Selection"),
];
pub const CASE_ITEMS: &[(&str, &str)] = &[("LOWER", "Lower"), ("UPPER", "Upper")];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_flow() {
        let mut ef = EditFont::new("hello world");
        select_word(&mut ef);
        assert_eq!(font_select_to_buffer(&ef).as_deref(), Some("world"));
        assert!(set_style(&mut ef, CU_CHINFO_BOLD, false));
        assert!(ef.info[6].flag & CU_CHINFO_BOLD != 0);
        insert_text(&mut ef, "there");
        assert_eq!(ef.text_string(), "hello there");
        move_cursor(&mut ef, MoveType::PreviousWord, false);
        assert_eq!(ef.pos, 6);
        assert!(delete_text(&mut ef, DeleteType::NextWord));
        assert_eq!(ef.text_string(), "hello ");
        assert_eq!(findaccent('e', '\''), Some('é'));
    }
    #[test]
    fn move_select_and_case() {
        let mut ef = EditFont::new("ab\ncd");
        ef.pos = 1;
        move_cursor(&mut ef, MoveType::NextLine, true);
        assert_eq!(ef.selection(), Some((1, 4)));
        assert!(set_case(&mut ef, CaseType::Upper));
        assert_eq!(ef.text_string(), "aB\nCd");
        assert!(insert_unicode_confirm(&mut ef, "41"));
        assert_eq!(OPERATORS.len(), 23);
    }
}
