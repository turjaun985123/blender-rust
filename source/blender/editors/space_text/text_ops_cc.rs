//! Text editor operators: buffer editing (insert, delete, move,
//! select, indent, comment, find/replace), file operators, scrolling
//! and cursor placement, plus the full operator definition table.
//! Positions are character offsets within a line. Modal event
//! handling, clipboard/file/Python execution and word-wrap geometry
//! are modeled as state machines and decisions over local types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_ops.cc";
pub const ORIGINAL_LINES: u32 = 4498;
pub const STATUS: &str = "written-partial: modal mouse/timer handling, clipboard, file I/O, Python run-script, IME, external-editor and shader-update execution, and exact word-wrap geometry are modeled, not executed";

// DNA text flags / space flags.
pub const TXT_ISDIRTY: i32 = 1 << 0;
pub const TXT_ISMEM: i32 = 1 << 2;
pub const TXT_TABSTOSPACES: i32 = 1 << 10;
pub const TXT_TABSIZE: usize = 4;
pub const ST_SCROLL_SELECT: i32 = 1 << 0;
pub const ST_FIND_WRAP: i32 = 1 << 5;
pub const ST_FIND_ALL: i32 = 1 << 6;
pub const ST_MATCH_CASE: i32 = 1 << 8;
pub const TXT_MOVE_LINE_UP: i32 = -1;
pub const TXT_MOVE_LINE_DOWN: i32 = 1;
// Operator flags.
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_BLOCKING: u32 = 1 << 2;
pub const OPTYPE_GRAB_CURSOR_XY: u32 = 1 << 4;
pub const OPTYPE_INTERNAL: u32 = 1 << 8;
pub const FILE_MAX: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MoveType {
    LineBegin = 0,
    LineEnd = 1,
    FileTop = 2,
    FileBottom = 3,
    PrevChar = 4,
    NextChar = 5,
    PrevWord = 6,
    NextWord = 7,
    PrevLine = 8,
    NextLine = 9,
    PrevPage = 10,
    NextPage = 11,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DeleteType {
    NextChar = 0,
    PrevChar = 1,
    NextWord = 2,
    PrevWord = 3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub name: String,
    pub filepath: Option<String>,
    pub flags: i32,
    pub lines: Vec<String>,
    pub cursor_line: usize,
    pub cursor_char: usize,
    pub select_line: usize,
    pub select_char: usize,
    pub mtime: i64,
}

impl Text {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            filepath: None,
            flags: TXT_ISMEM,
            lines: vec![String::new()],
            cursor_line: 0,
            cursor_char: 0,
            select_line: 0,
            select_char: 0,
            mtime: 0,
        }
    }
    pub fn from_str(name: &str, content: &str) -> Self {
        let mut text = Self::new(name);
        text.lines = content.split('\n').map(str::to_string).collect();
        if text.lines.is_empty() {
            text.lines.push(String::new());
        }
        text
    }
    pub fn content(&self) -> String {
        self.lines.join("\n")
    }
    pub fn has_selection(&self) -> bool {
        self.cursor_line != self.select_line || self.cursor_char != self.select_char
    }
    pub fn cursor(&self) -> (usize, usize) {
        (self.cursor_line, self.cursor_char)
    }
    pub fn selection(&self) -> (usize, usize) {
        (self.select_line, self.select_char)
    }
    /// Ordered (start, end) of cursor/selection.
    pub fn ordered_range(&self) -> ((usize, usize), (usize, usize)) {
        let a = self.cursor();
        let b = self.selection();
        if a <= b { (a, b) } else { (b, a) }
    }
    pub fn pop_selection(&mut self) {
        self.select_line = self.cursor_line;
        self.select_char = self.cursor_char;
    }
    pub fn clear_selection(&mut self) {
        self.pop_selection();
    }
    /// Order cursors: `to_end` puts the cursor at the range end
    /// (selection at the start), otherwise cursor at the start.
    pub fn order_cursors(&mut self, to_end: bool) {
        let (start, end) = self.ordered_range();
        if to_end {
            self.cursor_line = end.0;
            self.cursor_char = end.1;
            self.select_line = start.0;
            self.select_char = start.1;
        } else {
            self.cursor_line = start.0;
            self.cursor_char = start.1;
            self.select_line = end.0;
            self.select_char = end.1;
        }
    }
    pub fn selected_text(&self) -> String {
        if !self.has_selection() {
            return String::new();
        }
        let (start, end) = self.ordered_range();
        if start.0 == end.0 {
            return slice_chars(&self.lines[start.0], start.1, end.1);
        }
        let mut out = slice_from(&self.lines[start.0], start.1);
        for line in &self.lines[start.0 + 1..end.0] {
            out.push('\n');
            out.push_str(line);
        }
        out.push('\n');
        out.push_str(&slice_to(&self.lines[end.0], end.1));
        out
    }
    pub fn delete_selected(&mut self) {
        if !self.has_selection() {
            return;
        }
        let (start, end) = self.ordered_range();
        if start.0 == end.0 {
            let line = self.lines[start.0].clone();
            self.lines[start.0] =
                format!("{}{}", slice_to(&line, start.1), slice_from(&line, end.1));
        } else {
            let head = slice_to(&self.lines[start.0], start.1);
            let tail = slice_from(&self.lines[end.0], end.1);
            self.lines[start.0] = format!("{head}{tail}");
            self.lines.drain(start.0 + 1..=end.0);
        }
        self.cursor_line = start.0;
        self.cursor_char = start.1;
        self.pop_selection();
        self.flags |= TXT_ISDIRTY;
    }
    /// Insert a buffer at the cursor, replacing any selection.
    pub fn insert_buf(&mut self, buf: &str) {
        self.delete_selected();
        let parts: Vec<&str> = buf.split('\n').collect();
        let line = self.lines[self.cursor_line].clone();
        let head = slice_to(&line, self.cursor_char);
        let tail = slice_from(&line, self.cursor_char);
        if parts.len() == 1 {
            self.lines[self.cursor_line] = format!("{head}{}{tail}", parts[0]);
            self.cursor_char += parts[0].chars().count();
        } else {
            self.lines[self.cursor_line] = format!("{head}{}", parts[0]);
            let mut insert_at = self.cursor_line + 1;
            for part in &parts[1..parts.len() - 1] {
                self.lines.insert(insert_at, part.to_string());
                insert_at += 1;
            }
            let last = parts[parts.len() - 1];
            self.lines.insert(insert_at, format!("{last}{tail}"));
            self.cursor_line = insert_at;
            self.cursor_char = last.chars().count();
        }
        self.pop_selection();
        self.flags |= TXT_ISDIRTY;
    }
    pub fn add_char(&mut self, c: char) -> bool {
        if c == '\n' {
            self.insert_buf("\n");
        } else {
            self.insert_buf(&c.to_string());
        }
        true
    }
    /// Overwrite-mode insertion: replace the character at the cursor
    /// (appending at line end), without touching the selection first
    /// beyond deleting it.
    pub fn replace_char(&mut self, c: char) -> bool {
        self.delete_selected();
        let line = self.lines[self.cursor_line].clone();
        let len = line.chars().count();
        if self.cursor_char < len {
            self.lines[self.cursor_line] = format!(
                "{}{}{}",
                slice_to(&line, self.cursor_char),
                c,
                slice_from(&line, self.cursor_char + 1)
            );
            self.cursor_char += 1;
        } else {
            self.add_char(c);
            return true;
        }
        self.pop_selection();
        self.flags |= TXT_ISDIRTY;
        true
    }
    pub fn duplicate_line(&mut self) {
        let line = self.lines[self.cursor_line].clone();
        self.lines.insert(self.cursor_line + 1, line);
        self.flags |= TXT_ISDIRTY;
    }
    fn select_prefix(&mut self, prefix: &str, skip_blank_lines: bool) {
        self.order_cursors(false);
        let start = self.cursor_line;
        let end = self.select_line;
        let plen = prefix.chars().count();
        for i in start..=end {
            if self.lines[i].is_empty() && skip_blank_lines {
                continue;
            }
            self.lines[i] = format!("{prefix}{}", self.lines[i]);
            if i == start {
                self.cursor_char += plen;
            }
            if i == end && !self.lines[i].is_empty() {
                self.select_char += plen;
            }
        }
        self.flags |= TXT_ISDIRTY;
    }
    fn select_unprefix(&mut self, prefix: &str, require_all: bool) -> bool {
        self.order_cursors(false);
        let start = self.cursor_line;
        let end = self.select_line;
        if require_all {
            for i in start..=end {
                if !self.lines[i].starts_with(prefix)
                    && self.lines[i].chars().any(|c| c != '\t' && c != ' ')
                {
                    return false;
                }
            }
        }
        let plen = prefix.chars().count();
        let mut changed = false;
        for i in start..=end {
            if let Some(rest) = self.lines[i].strip_prefix(prefix) {
                self.lines[i] = rest.to_string();
                changed = true;
                if i == start {
                    self.cursor_char = self.cursor_char.saturating_sub(plen);
                }
                if i == end {
                    self.select_char = self.select_char.saturating_sub(plen);
                }
            }
        }
        if changed {
            self.flags |= TXT_ISDIRTY;
        }
        changed
    }
    pub fn indent(&mut self) {
        let prefix = if self.flags & TXT_TABSTOSPACES != 0 { "    " } else { "\t" };
        self.select_prefix(prefix, true);
    }
    pub fn unindent(&mut self) -> bool {
        let prefix = if self.flags & TXT_TABSTOSPACES != 0 { "    " } else { "\t" };
        self.select_unprefix(prefix, false)
    }
    pub fn comment(&mut self, prefix: &str) {
        let skip_blank = self.has_selection();
        self.select_prefix(prefix, skip_blank);
    }
    pub fn uncomment(&mut self, prefix: &str) -> bool {
        self.select_unprefix(prefix, true)
    }
    /// Move the selected line block up (-1) or down (+1).
    pub fn move_lines(&mut self, direction: i32) {
        let (start, end) = {
            let (s, e) = self.ordered_range();
            (s.0, e.0)
        };
        if direction == TXT_MOVE_LINE_UP && start > 0 {
            let block: Vec<String> = self.lines.drain(start..=end).collect();
            for (offset, line) in block.into_iter().enumerate() {
                self.lines.insert(start - 1 + offset, line);
            }
            self.cursor_line -= 1;
            self.select_line -= 1;
            self.flags |= TXT_ISDIRTY;
        } else if direction == TXT_MOVE_LINE_DOWN && end + 1 < self.lines.len() {
            let block: Vec<String> = self.lines.drain(start..=end).collect();
            for (offset, line) in block.into_iter().enumerate() {
                self.lines.insert(start + 1 + offset, line);
            }
            self.cursor_line += 1;
            self.select_line += 1;
            self.flags |= TXT_ISDIRTY;
        }
    }
    pub fn select_all(&mut self) {
        self.cursor_line = 0;
        self.cursor_char = 0;
        self.select_line = self.lines.len() - 1;
        self.select_char = self.lines[self.select_line].chars().count();
    }
    pub fn select_line(&mut self) {
        self.cursor_char = 0;
        self.select_line = self.cursor_line;
        self.select_char = self.lines[self.cursor_line].chars().count();
    }
    /// Select the word (identifier run) around the selection end.
    pub fn select_word(&mut self) {
        let line: Vec<char> = self.lines[self.cursor_line].chars().collect();
        let mut pos = self.select_char.min(line.len());
        if pos == line.len() && pos > 0 {
            pos -= 1;
        }
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        if line.is_empty() || !is_word(line[pos]) {
            self.cursor_char = pos;
            self.select_line = self.cursor_line;
            self.select_char = pos;
            return;
        }
        let mut start = pos;
        while start > 0 && is_word(line[start - 1]) {
            start -= 1;
        }
        let mut end = pos;
        while end < line.len() && is_word(line[end]) {
            end += 1;
        }
        self.cursor_char = start;
        self.select_line = self.cursor_line;
        self.select_char = end;
    }
    pub fn move_to_line(&mut self, line: usize, select: bool) {
        self.cursor_line = line.min(self.lines.len() - 1);
        self.cursor_char = self.cursor_char.min(self.lines[self.cursor_line].chars().count());
        if !select {
            self.pop_selection();
        }
    }
    pub fn move_to(&mut self, line: usize, column: usize, select: bool) {
        self.cursor_line = line.min(self.lines.len() - 1);
        self.cursor_char = column.min(self.lines[self.cursor_line].chars().count());
        if !select {
            self.pop_selection();
        }
    }
}

pub fn slice_to(s: &str, chars: usize) -> String {
    s.chars().take(chars).collect()
}
pub fn slice_from(s: &str, chars: usize) -> String {
    s.chars().skip(chars).collect()
}
pub fn slice_chars(s: &str, start: usize, end: usize) -> String {
    s.chars().skip(start).take(end.saturating_sub(start)).collect()
}

/// Track whether a position is at line start / in indentation.
pub fn test_line_start(c: char, last_state: &mut bool) {
    if c == '\n' {
        *last_state = true;
    } else if c != '\t' && c != ' ' {
        *last_state = false;
    }
}

pub fn text_closing_character_pair_get(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        _ => None,
    }
}

/// Is the span between two positions only spaces/tabs/newlines?
pub fn text_span_is_blank(
    lines: &[String],
    line1: usize,
    char1: usize,
    line2: usize,
    char2: usize,
) -> bool {
    let ((sl, sc), (el, ec)) = if (line1, char1) <= (line2, char2) {
        ((line1, char1), (line2, char2))
    } else {
        ((line2, char2), (line1, char1))
    };
    for (i, line) in lines.iter().enumerate().take(el + 1).skip(sl) {
        let start = if i == sl { sc } else { 0 };
        let end = if i == el { ec } else { line.chars().count() };
        for c in line.chars().skip(start).take(end.saturating_sub(start)) {
            if !matches!(c, ' ' | '\t' | '\n') {
                return false;
            }
        }
    }
    true
}

/// Convert indentation tabs (only at line start) to spaces aligned
/// to the tab size; other tabs are kept.
pub fn buf_tabs_to_spaces(input: &str, tab_size: usize) -> String {
    let mut out = String::new();
    let mut line_start = true;
    let mut spaces_until_tab = 0usize;
    for c in input.chars() {
        test_line_start(c, &mut line_start);
        if c == '\t' && line_start {
            let n = tab_size - (spaces_until_tab % tab_size);
            spaces_until_tab = 0;
            out.extend(std::iter::repeat_n(' ', n));
        } else {
            match c {
                ' ' => spaces_until_tab += 1,
                '\n' => spaces_until_tab = 0,
                _ => {}
            }
            out.push(c);
        }
    }
    out
}

pub fn space_text_pixel_x_to_column(char_width_px: i32, x: i32) -> i32 {
    (x + char_width_px / 2) / char_width_px
}

/// Primary-clipboard update happens only with a selection, outside
/// background mode, when the capability exists.
pub fn text_select_update_primary_clipboard(
    text: &Text,
    background: bool,
    clipboard_primary_capable: bool,
) -> Option<String> {
    if background || !clipboard_primary_capable || !text.has_selection() {
        None
    } else {
        Some(text.selected_text())
    }
}

// Polls.
pub fn text_new_poll() -> bool { true }
pub fn text_data_poll(has_text: bool) -> bool { has_text }
pub fn text_edit_poll(has_text: bool, editable: bool) -> bool { has_text && editable }
pub fn text_space_edit_poll(has_space: bool, has_text: bool, editable: bool) -> bool {
    has_space && has_text && editable
}
pub fn text_region_edit_poll(
    has_space: bool,
    has_text: bool,
    region_type: Option<i32>,
    editable: bool,
) -> bool {
    has_space && has_text && region_type == Some(0) && editable
}
pub fn text_unlink_poll(has_text: bool) -> bool { has_text }
pub fn text_scroll_poll(has_text: bool) -> bool { has_text }
pub fn text_region_scroll_poll(has_space: bool, has_text: bool, region_type: Option<i32>) -> bool {
    has_space && has_text && region_type == Some(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus {
    Finished,
    Cancelled,
    RunningModal,
    PassThrough,
    Interface,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceText {
    pub text_index: Option<usize>,
    pub top: i32,
    pub left: i32,
    pub scroll_ofs_px: [i32; 2],
    pub flags: i32,
    pub tabnumber: i32,
    pub wordwrap: bool,
    pub show_line_numbers: bool,
    pub overwrite: bool,
    pub live_edit: bool,
    pub findstr: String,
    pub replacestr: String,
    pub viewlines: i32,
    pub char_width_px: i32,
    pub line_height_px: i32,
    pub scroll_px_per_line: f32,
    pub scroll_handle: [i32; 4],
}

// ---- File / data-block operators (effects modeled) ----

/// New text: hook into the template-ID property when present, else
/// make it the space's text and reset scroll.
pub fn text_new_exec(
    space: &mut SpaceText,
    new_text_index: usize,
    has_template_id_prop: bool,
) -> OpStatus {
    if !has_template_id_prop {
        space.text_index = Some(new_text_index);
        space.left = 0;
        space.top = 0;
        space.scroll_ofs_px = [0, 0];
    }
    OpStatus::Finished
}

pub fn text_open_exec(
    space: &mut SpaceText,
    loaded_index: Option<usize>,
    has_template_id_prop: bool,
) -> OpStatus {
    match loaded_index {
        None => OpStatus::Cancelled,
        Some(index) => {
            if !has_template_id_prop {
                space.text_index = Some(index);
                space.left = 0;
                space.top = 0;
                space.scroll_ofs_px = [0, 0];
            }
            OpStatus::Finished
        }
    }
}

/// Open invoke: direct exec when filepath is set, else file select
/// seeded from the current text / blend file path.
pub fn text_open_invoke(filepath_is_set: bool) -> OpStatus {
    if filepath_is_set { OpStatus::Finished } else { OpStatus::RunningModal }
}

pub fn text_reload_exec(
    space: &mut SpaceText,
    text: &mut Text,
    reloaded_content: Option<&str>,
    total_lines: i32,
) -> Result<OpStatus, &'static str> {
    if text.filepath.is_none() {
        return Err("This text has not been saved");
    }
    let orig_top = space.top;
    let orig_cursor = text.cursor();
    let Some(content) = reloaded_content else {
        return Err("Could not reopen file");
    };
    text.lines = content.split('\n').map(str::to_string).collect();
    text.flags &= !TXT_ISDIRTY;
    space.top = orig_top;
    space_text_screen_clamp(space, total_lines);
    text.move_to(orig_cursor.0, orig_cursor.1, false);
    Ok(OpStatus::Finished)
}

pub fn confirm_invoke() -> OpStatus {
    OpStatus::Interface
}

/// Unlink: previous text becomes active, else the next.
pub fn text_unlink_exec(space: &mut SpaceText, prev: Option<usize>, next: Option<usize>) -> OpStatus {
    if let Some(p) = prev {
        space.text_index = Some(p);
    } else if let Some(n) = next {
        space.text_index = Some(n);
    }
    OpStatus::Finished
}

pub fn text_make_internal_exec(text: &mut Text) -> OpStatus {
    text.flags |= TXT_ISMEM | TXT_ISDIRTY;
    text.filepath = None;
    OpStatus::Finished
}

/// Serialize for saving: lines joined, no trailing newline.
pub fn txt_write_file(text: &Text) -> Result<String, String> {
    match &text.filepath {
        None => Err(format!("No file path for \"{}\"", text.name)),
        Some(_) => Ok(text.content()),
    }
}

pub fn text_save_exec(text: &mut Text, written_mtime: Option<i64>) -> OpStatus {
    // The write itself is the caller's; dirty clears either way
    // once the file was opened, mtime records stat success.
    text.mtime = written_mtime.unwrap_or(0);
    text.flags &= !TXT_ISDIRTY;
    OpStatus::Finished
}

/// Save invoke redirects internal / path-less texts to Save As.
pub fn text_save_invoke(text: &Text) -> &'static str {
    if text.filepath.is_none() || text.flags & TXT_ISMEM != 0 {
        "TEXT_OT_save_as"
    } else {
        "TEXT_OT_save"
    }
}

pub fn text_save_as_exec(text: &mut Text, filepath: &str, written_mtime: Option<i64>) -> OpStatus {
    text.filepath = Some(filepath.to_string());
    text.flags &= !TXT_ISMEM;
    text_save_exec(text, written_mtime)
}

pub fn text_save_as_invoke(filepath_is_set: bool) -> OpStatus {
    if filepath_is_set { OpStatus::Finished } else { OpStatus::RunningModal }
}

/// Run script needs Python; live editing suppresses error reports.
pub fn text_run_script(python_enabled: bool, run_succeeded: bool, live: bool) -> OpStatus {
    if !python_enabled {
        return OpStatus::Cancelled;
    }
    if run_succeeded || !live {
        OpStatus::Finished
    } else {
        OpStatus::Cancelled
    }
}

// ---- Clipboard / basic editing ----

pub fn text_paste_exec(
    text: &mut Text,
    clipboard: Option<&str>,
    selection_clipboard: bool,
) -> OpStatus {
    let _ = selection_clipboard;
    let Some(buf) = clipboard else {
        return OpStatus::Cancelled;
    };
    let buf = if text.flags & TXT_TABSTOSPACES != 0 {
        buf_tabs_to_spaces(buf, TXT_TABSIZE)
    } else {
        buf.to_string()
    };
    text.insert_buf(&buf);
    OpStatus::Finished
}

pub fn text_duplicate_line_exec(text: &mut Text) -> OpStatus {
    text.duplicate_line();
    OpStatus::Finished
}

pub fn text_copy_exec(text: &Text) -> Option<String> {
    if text.has_selection() {
        Some(text.selected_text())
    } else {
        None
    }
}

pub fn text_cut_exec(text: &mut Text) -> (OpStatus, Option<String>) {
    let copied = text_copy_exec(text);
    text.delete_selected();
    (OpStatus::Finished, copied)
}

/// Tab key: autocomplete after non-space text without a selection,
/// indent otherwise.
pub fn text_indent_or_autocomplete_exec(text: &Text) -> &'static str {
    let line: Vec<char> = text.lines[text.cursor_line].chars().collect();
    let before = text.cursor_char != 0
        && !matches!(line.get(text.cursor_char - 1), Some(' ') | Some('\t'));
    if before && !text.has_selection() {
        "TEXT_OT_autocomplete"
    } else {
        "TEXT_OT_indent"
    }
}

pub fn text_indent_exec(text: &mut Text) -> OpStatus {
    if text.has_selection() {
        text.indent();
    } else {
        text.add_char('\t');
    }
    OpStatus::Finished
}

pub fn text_unindent_exec(text: &mut Text) -> OpStatus {
    text.unindent();
    OpStatus::Finished
}

/// Indentation level of the current line, in tab units (spaces
/// counted in tabnumber groups when tabs-to-spaces is on).
pub fn txt_setcurr_tab_spaces(text: &Text, space: i32) -> i32 {
    let line = &text.lines[text.cursor_line];
    let mut count = 0i32;
    let mut units = 0i32;
    for c in line.chars() {
        match c {
            '\t' => units += 1,
            ' ' => {
                count += 1;
                if space > 0 && count >= space {
                    units += 1;
                    count = 0;
                }
            }
            _ => break,
        }
    }
    units
}

/// Line break splits at the cursor and re-indents the new line to
/// the current level; a selection is deleted by the split first
/// through the caller's undo step in the original flow.
pub fn text_line_break_exec(space: &SpaceText, text: &mut Text) -> OpStatus {
    let space_unit = if text.flags & TXT_TABSTOSPACES != 0 { space.tabnumber } else { 1 };
    let level = txt_setcurr_tab_spaces(text, space_unit);
    text.delete_selected();
    text.insert_buf("\n");
    let indent_char = if text.flags & TXT_TABSTOSPACES != 0 { ' ' } else { '\t' };
    let count = if indent_char == ' ' {
        level * space.tabnumber.max(1)
    } else {
        level
    };
    for _ in 0..count {
        text.add_char(indent_char);
    }
    OpStatus::Finished
}

pub fn text_comment_exec(text: &mut Text, comment_type: i32, prefix: &str) -> OpStatus {
    match comment_type {
        1 => text.comment(prefix),
        -1 => {
            text.uncomment(prefix);
        }
        _ => {
            if !text.uncomment(prefix) {
                text.comment(prefix);
            }
        }
    }
    OpStatus::Finished
}

/// Expand tabs to tab stops (flatten), then optionally fold leading
/// space groups back into tabs. Cursor columns are preserved.
pub fn text_convert_whitespace_exec(
    space: &SpaceText,
    text: &mut Text,
    to_tabs: bool,
) -> OpStatus {
    let tab = if space.tabnumber > 0 { space.tabnumber as usize } else { TXT_TABSIZE };
    let cursor_col = column_with_tabs(&text.lines[text.cursor_line], text.cursor_char);
    let select_col = column_with_tabs(&text.lines[text.select_line], text.select_char);
    for line in text.lines.iter_mut() {
        *line = flatten_tabs(line, tab);
    }
    if to_tabs {
        for line in text.lines.iter_mut() {
            *line = spaces_to_tabs(line, tab);
        }
    }
    text.cursor_char = offset_from_column(&text.lines[text.cursor_line], cursor_col);
    text.select_char = offset_from_column(&text.lines[text.select_line], select_col);
    text.flags |= TXT_ISDIRTY;
    OpStatus::Finished
}

pub fn flatten_tabs(line: &str, tab: usize) -> String {
    let mut out = String::new();
    let mut col = 0usize;
    for c in line.chars() {
        if c == '\t' {
            let n = tab - (col % tab);
            out.extend(std::iter::repeat_n(' ', n));
            col += n;
        } else {
            out.push(c);
            col += 1;
        }
    }
    out
}

fn spaces_to_tabs(line: &str, tab: usize) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut changed = false;
    while i < chars.len() {
        if i % tab == 0 && chars[i] == ' ' {
            let mut j = 1usize;
            while j < tab && i + j < chars.len() && chars[i + j] == ' ' {
                j += 1;
            }
            if j == tab {
                out.push('\t');
                i += j;
                changed = true;
                continue;
            }
            out.extend(&chars[i..i + j]);
            i += j;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    if changed { out } else { line.to_string() }
}

pub fn column_with_tabs(line: &str, char_offset: usize) -> usize {
    let mut col = 0usize;
    for c in line.chars().take(char_offset) {
        if c == '\t' {
            col += TXT_TABSIZE - (col % TXT_TABSIZE);
        } else {
            col += 1;
        }
    }
    col
}

pub fn offset_from_column(line: &str, column: usize) -> usize {
    let mut col = 0usize;
    for (i, c) in line.chars().enumerate() {
        let width = if c == '\t' { TXT_TABSIZE - (col % TXT_TABSIZE) } else { 1 };
        if col + width > column {
            return i;
        }
        col += width;
    }
    line.chars().count()
}

pub fn text_select_all_exec(text: &mut Text) -> OpStatus {
    text.select_all();
    OpStatus::Finished
}
pub fn text_select_line_exec(text: &mut Text) -> OpStatus {
    text.select_line();
    OpStatus::Finished
}
pub fn text_select_word_exec(text: &mut Text) -> OpStatus {
    text.select_word();
    OpStatus::Finished
}
pub fn move_lines_exec(text: &mut Text, direction: i32) -> OpStatus {
    text.move_lines(direction);
    OpStatus::Finished
}

// ---- Cursor movement ----

fn active_pos(text: &Text, select: bool) -> (usize, usize) {
    if select { text.selection() } else { text.cursor() }
}
fn set_active_pos(text: &mut Text, select: bool, pos: (usize, usize)) {
    if select {
        text.select_line = pos.0;
        text.select_char = pos.1;
    } else {
        text.cursor_line = pos.0;
        text.cursor_char = pos.1;
        text.pop_selection();
    }
}

fn move_left(text: &mut Text, select: bool) {
    let (mut line, mut col) = active_pos(text, select);
    if col > 0 {
        col -= 1;
    } else if line > 0 {
        line -= 1;
        col = text.lines[line].chars().count();
    }
    set_active_pos(text, select, (line, col));
}
fn move_right(text: &mut Text, select: bool) {
    let (mut line, mut col) = active_pos(text, select);
    if col < text.lines[line].chars().count() {
        col += 1;
    } else if line + 1 < text.lines.len() {
        line += 1;
        col = 0;
    }
    set_active_pos(text, select, (line, col));
}
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
fn jump_left(text: &mut Text, select: bool) {
    move_left(text, select);
    loop {
        let (line, col) = active_pos(text, select);
        if col == 0 {
            break;
        }
        let chars: Vec<char> = text.lines[line].chars().collect();
        if is_word_char(chars[col - 1]) {
            let mut start = col;
            while start > 0 && is_word_char(chars[start - 1]) {
                start -= 1;
            }
            set_active_pos(text, select, (line, start));
            break;
        }
        move_left(text, select);
        if active_pos(text, select) == (0, 0) {
            break;
        }
    }
}
fn jump_right(text: &mut Text, select: bool) {
    loop {
        let (line, col) = active_pos(text, select);
        let chars: Vec<char> = text.lines[line].chars().collect();
        if col >= chars.len() {
            break;
        }
        if is_word_char(chars[col]) {
            let mut end = col;
            while end < chars.len() && is_word_char(chars[end]) {
                end += 1;
            }
            set_active_pos(text, select, (line, end));
            break;
        }
        move_right(text, select);
    }
}

/// Vertical skip by whole lines (word-wrap variant is modeled by
/// the caller supplying wrapped line counts).
pub fn space_text_cursor_skip(text: &mut Text, lines: i32, select: bool) {
    let (mut line, col) = active_pos(text, select);
    if lines > 0 {
        line = (line + lines as usize).min(text.lines.len() - 1);
    } else {
        line = line.saturating_sub((-lines) as usize);
    }
    let col = col.min(text.lines[line].chars().count());
    set_active_pos(text, select, (line, col));
}

pub fn text_move_cursor(
    space: Option<&SpaceText>,
    text: &mut Text,
    move_type: MoveType,
    select: bool,
) -> OpStatus {
    match move_type {
        MoveType::LineBegin => {
            if !select {
                text.clear_selection();
            }
            let (line, _) = active_pos(text, select);
            set_active_pos(text, select, (line, 0));
        }
        MoveType::LineEnd => {
            if !select {
                text.clear_selection();
            }
            let (line, _) = active_pos(text, select);
            let end = text.lines[line].chars().count();
            set_active_pos(text, select, (line, end));
        }
        MoveType::FileTop => set_active_pos(text, select, (0, 0)),
        MoveType::FileBottom => {
            let last = text.lines.len() - 1;
            let end = text.lines[last].chars().count();
            set_active_pos(text, select, (last, end));
        }
        MoveType::PrevWord => {
            if active_pos(text, select).1 == 0 {
                move_left(text, select);
            }
            jump_left(text, select);
        }
        MoveType::NextWord => {
            let (line, col) = active_pos(text, select);
            if col >= text.lines[line].chars().count() {
                move_right(text, select);
            }
            jump_right(text, select);
        }
        MoveType::PrevChar => {
            if text.has_selection() && !select {
                text.order_cursors(false);
                text.pop_selection();
            } else {
                move_left(text, select);
            }
        }
        MoveType::NextChar => {
            if text.has_selection() && !select {
                text.order_cursors(true);
                text.pop_selection();
            } else {
                move_right(text, select);
            }
        }
        MoveType::PrevLine => space_text_cursor_skip(text, -1, select),
        MoveType::NextLine => space_text_cursor_skip(text, 1, select),
        MoveType::PrevPage => {
            let page = space.map(|s| s.viewlines).unwrap_or(10);
            space_text_cursor_skip(text, -page, select);
        }
        MoveType::NextPage => {
            let page = space.map(|s| s.viewlines).unwrap_or(10);
            space_text_cursor_skip(text, page, select);
        }
    }
    OpStatus::Finished
}

pub fn text_move_exec(space: Option<&SpaceText>, text: &mut Text, t: MoveType) -> OpStatus {
    text_move_cursor(space, text, t, false)
}
pub fn text_move_select_exec(space: Option<&SpaceText>, text: &mut Text, t: MoveType) -> OpStatus {
    text_move_cursor(space, text, t, true)
}

/// Jump to a 1-based line, clamped; note the original's upper clamp
/// lands on the second-to-last line index for out-of-range input.
pub fn text_jump_exec(text: &mut Text, line: i32) -> OpStatus {
    let nlines = text.lines.len() as i32;
    if line < 1 {
        text.move_to_line(1.min(text.lines.len() - 1), false);
    } else if line > nlines {
        text.move_to_line((nlines - 1).max(0) as usize, false);
    } else {
        text.move_to_line((line - 1) as usize, false);
    }
    OpStatus::Finished
}

// ---- Delete ----

/// Spaces of the tab stop immediately left/right of the cursor,
/// when the surrounding run is all spaces aligned to a tab stop.
pub fn txt_calc_tab_left(line: &str, col: usize) -> usize {
    let chars: Vec<char> = line.chars().collect();
    let column = column_with_tabs(line, col);
    let rem = column % TXT_TABSIZE;
    let want = if rem == 0 { TXT_TABSIZE } else { rem };
    if col >= want && chars[col - want..col].iter().all(|&c| c == ' ') {
        want
    } else {
        0
    }
}
pub fn txt_calc_tab_right(line: &str, col: usize) -> usize {
    let chars: Vec<char> = line.chars().collect();
    let column = column_with_tabs(line, col);
    let want = TXT_TABSIZE - (column % TXT_TABSIZE);
    if col + want <= chars.len() && chars[col..col + want].iter().all(|&c| c == ' ') {
        want
    } else {
        0
    }
}

fn backspace_char(text: &mut Text) {
    if text.has_selection() {
        text.delete_selected();
        return;
    }
    if text.cursor_char > 0 {
        text.select_line = text.cursor_line;
        text.select_char = text.cursor_char - 1;
        text.delete_selected();
    } else if text.cursor_line > 0 {
        let prev_len = text.lines[text.cursor_line - 1].chars().count();
        let current = text.lines.remove(text.cursor_line);
        text.cursor_line -= 1;
        text.lines[text.cursor_line].push_str(&current);
        text.cursor_char = prev_len;
        text.pop_selection();
        text.flags |= TXT_ISDIRTY;
    }
}
fn delete_char(text: &mut Text) {
    if text.has_selection() {
        text.delete_selected();
        return;
    }
    let len = text.lines[text.cursor_line].chars().count();
    if text.cursor_char < len {
        text.select_line = text.cursor_line;
        text.select_char = text.cursor_char + 1;
        text.delete_selected();
    } else if text.cursor_line + 1 < text.lines.len() {
        let next = text.lines.remove(text.cursor_line + 1);
        text.lines[text.cursor_line].push_str(&next);
        text.pop_selection();
        text.flags |= TXT_ISDIRTY;
    }
}

pub fn text_delete_exec(
    text: &mut Text,
    mut delete_type: DeleteType,
    auto_close_enabled: bool,
) -> OpStatus {
    if text.has_selection() {
        delete_type = match delete_type {
            DeleteType::PrevWord => DeleteType::PrevChar,
            DeleteType::NextWord => DeleteType::NextChar,
            other => other,
        };
    }
    match delete_type {
        DeleteType::PrevWord => {
            if text.cursor_char == 0 {
                backspace_char(text);
            }
            // Delete back to the previous word start.
            let start = text.cursor();
            jump_left(text, true);
            text.cursor_line = start.0;
            text.cursor_char = start.1;
            text.delete_selected();
        }
        DeleteType::PrevChar => {
            if text.flags & TXT_TABSTOSPACES != 0
                && !text.has_selection()
                && text.cursor_char != 0
            {
                let tab = txt_calc_tab_left(&text.lines[text.cursor_line], text.cursor_char);
                if tab > 0 {
                    text.select_line = text.cursor_line;
                    text.select_char = text.cursor_char - tab;
                    text.order_cursors(false);
                }
            }
            if auto_close_enabled {
                let chars: Vec<char> = text.lines[text.cursor_line].chars().collect();
                if text.cursor_char > 0 && text.cursor_char < chars.len() {
                    let prev = chars[text.cursor_char - 1];
                    if text_closing_character_pair_get(prev) == Some(chars[text.cursor_char]) {
                        move_right(text, false);
                        backspace_char(text);
                    }
                }
            }
            backspace_char(text);
        }
        DeleteType::NextWord => {
            let len = text.lines[text.cursor_line].chars().count();
            if text.cursor_char >= len {
                delete_char(text);
            }
            let start = text.cursor();
            jump_right(text, true);
            text.cursor_line = start.0;
            text.cursor_char = start.1;
            text.delete_selected();
        }
        DeleteType::NextChar => {
            if text.flags & TXT_TABSTOSPACES != 0 && !text.has_selection() {
                let len = text.lines[text.cursor_line].chars().count();
                if text.cursor_char < len {
                    let tab = txt_calc_tab_right(&text.lines[text.cursor_line], text.cursor_char);
                    if tab > 0 {
                        text.select_line = text.cursor_line;
                        text.select_char = text.cursor_char + tab;
                        text.order_cursors(true);
                    }
                }
            }
            delete_char(text);
        }
    }
    OpStatus::Finished
}

pub fn text_toggle_overwrite_exec(space: &mut SpaceText) -> OpStatus {
    space.overwrite = !space.overwrite;
    OpStatus::Finished
}

// ---- Scrolling ----

pub fn space_text_screen_clamp(space: &mut SpaceText, total_lines: i32) {
    if space.top <= 0 {
        space.top = 0;
    } else {
        let last = total_lines - space.viewlines / 2;
        if last > 0 && space.top > last {
            space.top = last;
        }
    }
}

pub fn space_text_screen_skip(space: &mut SpaceText, total_lines: i32, lines: i32) {
    space.top += lines;
    space_text_screen_clamp(space, total_lines);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ScrollZone {
    InvalidOutside = -1,
    Bar = 0,
    MinOutside = 1,
    MaxOutside = 2,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextScroll {
    pub mval_prev: [i32; 2],
    pub mval_delta: [i32; 2],
    pub is_first: bool,
    pub is_scrollbar: bool,
    pub zone: ScrollZone,
    pub ofs_init: [i32; 2],
    pub ofs_max: [i32; 2],
    pub size_px: [i32; 2],
    pub ofs_delta: [i32; 2],
    pub ofs_delta_px: [i32; 2],
}
impl Default for ScrollZone {
    fn default() -> Self {
        ScrollZone::InvalidOutside
    }
}

pub fn text_scroll_state_init(scroll: &mut TextScroll, space: &SpaceText, total_lines: i32) {
    scroll.ofs_init = [space.left, space.top];
    scroll.ofs_max = [
        i32::MAX,
        (total_lines - space.viewlines / 2).max(0),
    ];
    scroll.size_px = [space.char_width_px, txt_line_height_px(space.line_height_px)];
}

pub fn txt_line_height_px(line_height_px: i32) -> i32 {
    (1.3 * line_height_px as f32) as i32
}

/// Wheel/keyboard scroll: three lines per unit, zero is cancelled.
pub fn text_scroll_exec(space: &mut SpaceText, total_lines: i32, lines: i32) -> OpStatus {
    if lines == 0 {
        return OpStatus::Cancelled;
    }
    space_text_screen_skip(space, total_lines, lines * 3);
    OpStatus::Finished
}

/// Apply a mouse move to the scroll state, accumulating sub-line
/// pixel offsets and clamping to the scrollable range.
pub fn text_scroll_apply(
    space: &mut SpaceText,
    scroll: &mut TextScroll,
    mval: [i32; 2],
    is_mouse_pan: bool,
) {
    if scroll.is_first {
        scroll.mval_prev = mval;
        scroll.is_first = false;
    }
    if !is_mouse_pan {
        scroll.mval_delta = [mval[0] - scroll.mval_prev[0], mval[1] - scroll.mval_prev[1]];
    }
    if !scroll.is_scrollbar {
        scroll.ofs_delta_px[0] -= scroll.mval_delta[0];
        scroll.ofs_delta_px[1] += scroll.mval_delta[1];
    } else {
        scroll.ofs_delta_px[1] -=
            (scroll.mval_delta[1] as f32 * space.scroll_px_per_line) as i32 * scroll.size_px[1];
    }
    for i in 0..2 {
        if scroll.size_px[i] != 0 {
            let lines = scroll.ofs_delta_px[i] / scroll.size_px[i];
            scroll.ofs_delta[i] += lines;
            scroll.ofs_delta_px[i] -= lines * scroll.size_px[i];
        }
    }
    let mut ofs = [
        scroll.ofs_init[0] + scroll.ofs_delta[0],
        scroll.ofs_init[1] + scroll.ofs_delta[1],
    ];
    let mut ofs_px = scroll.ofs_delta_px;
    for i in 0..2 {
        while ofs_px[i] < 0 && scroll.size_px[i] > 0 {
            ofs_px[i] += scroll.size_px[i];
            ofs[i] -= 1;
        }
        if ofs[i] < 0 {
            ofs[i] = 0;
            ofs_px[i] = 0;
        } else if ofs[i] >= scroll.ofs_max[i] {
            ofs[i] = scroll.ofs_max[i];
            ofs_px[i] = 0;
        }
    }
    if space.wordwrap {
        ofs[0] = 0;
        ofs_px[0] = 0;
    }
    space.left = ofs[0];
    space.top = ofs[1];
    space.scroll_ofs_px = ofs_px;
    scroll.mval_prev = mval;
}

pub fn scroll_exit(space: &mut SpaceText, scroll: &TextScroll) {
    space.flags &= !ST_SCROLL_SELECT;
    if space.scroll_ofs_px[1] > scroll.size_px[1] / 2 {
        space.top += 1;
    }
    space.scroll_ofs_px = [0, 0];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollEvent {
    MouseMove,
    MouseRelease,
    Other,
}

pub fn text_scroll_modal(
    space: &mut SpaceText,
    scroll: &mut TextScroll,
    event: ScrollEvent,
    mval: [i32; 2],
    total_lines: i32,
) -> OpStatus {
    match event {
        ScrollEvent::MouseMove => {
            if scroll.zone == ScrollZone::Bar {
                text_scroll_apply(space, scroll, mval, false);
            }
            OpStatus::RunningModal
        }
        ScrollEvent::MouseRelease => {
            if matches!(scroll.zone, ScrollZone::MinOutside | ScrollZone::MaxOutside) {
                let dir = if scroll.zone == ScrollZone::MinOutside { 1 } else { -1 };
                space_text_screen_skip(space, total_lines, space.viewlines * dir);
            }
            scroll_exit(space, scroll);
            OpStatus::Finished
        }
        ScrollEvent::Other => OpStatus::RunningModal,
    }
}

pub fn text_scroll_cancel(space: &mut SpaceText, scroll: &TextScroll) {
    scroll_exit(space, scroll);
}

/// Scroll invoke: with `lines` set it execs directly; mouse-pan
/// applies immediately at 4px-per-line sensitivity; otherwise the
/// modal handler starts.
pub fn text_scroll_invoke(
    space: &mut SpaceText,
    total_lines: i32,
    lines: Option<i32>,
    mouse_pan_delta: Option<[i32; 2]>,
) -> OpStatus {
    if let Some(lines) = lines {
        return text_scroll_exec(space, total_lines, lines);
    }
    let mut scroll = TextScroll { is_first: true, zone: ScrollZone::Bar, ..Default::default() };
    text_scroll_state_init(&mut scroll, space, total_lines);
    space.flags |= ST_SCROLL_SELECT;
    if let Some(delta) = mouse_pan_delta {
        scroll.mval_delta = [
            delta[0] * space.char_width_px / 4,
            delta[1] * space.line_height_px / 4,
        ];
        scroll.is_first = false;
        text_scroll_apply(space, &mut scroll, [0, 0], true);
        scroll_exit(space, &scroll);
        return OpStatus::Finished;
    }
    OpStatus::RunningModal
}

/// Scroll-bar zone for a mouse position, or pass-through outside.
pub fn text_scroll_bar_zone(space: &SpaceText, region_winy: i32, mval: [i32; 2], widget_unit: i32) -> ScrollZone {
    let handle = space.scroll_handle;
    let scroll_space = (0.1 * widget_unit as f32) as i32;
    if mval[0] > handle[0] && mval[0] < handle[2] {
        if mval[1] >= handle[1] && mval[1] <= handle[3] {
            return ScrollZone::Bar;
        }
        if mval[1] > scroll_space && mval[1] < region_winy - scroll_space {
            return if mval[1] < handle[1] {
                ScrollZone::MinOutside
            } else {
                ScrollZone::MaxOutside
            };
        }
    }
    ScrollZone::InvalidOutside
}

pub fn text_scroll_bar_invoke(
    space: &mut SpaceText,
    total_lines: i32,
    lines: Option<i32>,
    region_winy: i32,
    mval: [i32; 2],
    widget_unit: i32,
) -> OpStatus {
    if let Some(lines) = lines {
        return text_scroll_exec(space, total_lines, lines);
    }
    if text_scroll_bar_zone(space, region_winy, mval, widget_unit)
        == ScrollZone::InvalidOutside
    {
        return OpStatus::PassThrough;
    }
    space.flags |= ST_SCROLL_SELECT;
    OpStatus::RunningModal
}

// ---- Cursor placement / selection by mouse ----

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetSelection {
    pub selc: usize,
    pub sell: usize,
    pub mval_prev: [i16; 2],
    pub timer_active: bool,
}

/// Flattened column width of a line (tabs to tab stops).
pub fn flatten_width(tabnumber: i32, line: &str) -> i32 {
    let tab = if tabnumber > 0 { tabnumber as usize } else { TXT_TABSIZE };
    flatten_tabs(line, tab).chars().count() as i32
}

pub fn flatten_column_to_offset(tabnumber: i32, line: &str, index: i32) -> usize {
    let tab = if tabnumber > 0 { tabnumber as usize } else { TXT_TABSIZE };
    let mut col = 0i32;
    for (i, c) in line.chars().enumerate() {
        let width = if c == '\t' {
            (tab - (col as usize % tab)) as i32
        } else {
            1
        };
        if col + width > index {
            return i;
        }
        col += width;
    }
    line.chars().count()
}

/// Place cursor (or selection end) from region pixel coordinates,
/// without word-wrap. Returns false when over the scroll bar.
pub fn text_cursor_set_to_pos(
    space: &SpaceText,
    text: &mut Text,
    region_winy: i32,
    x: i32,
    y: i32,
    body_left_px: i32,
    sel: bool,
) {
    let line_height = txt_line_height_px(space.line_height_px).max(1);
    let mut row = (region_winy - 2 - y) / line_height;
    let col_px = (x - body_left_px).max(0);
    let col = space_text_pixel_x_to_column(space.char_width_px.max(1), col_px) + space.left;
    let (mut line, _) = active_pos(text, sel);
    row -= line as i32 - space.top;
    if row > 0 {
        line = (line + row as usize).min(text.lines.len() - 1);
    } else if row < 0 {
        line = line.saturating_sub((-row) as usize);
    }
    let width = flatten_width(space.tabnumber, &text.lines[line]);
    let offset = if col < width {
        flatten_column_to_offset(space.tabnumber, &text.lines[line], col)
    } else {
        text.lines[line].chars().count()
    };
    set_active_pos(text, sel, (line, offset));
}

pub fn text_selection_set_invoke(space: &SpaceText, text: &Text, mval: [i32; 2]) -> Option<SetSelection> {
    if mval[0] >= space.scroll_handle[0] {
        return None;
    }
    Some(SetSelection {
        selc: text.select_char,
        sell: text.select_line,
        mval_prev: [mval[0] as i16, mval[1] as i16],
        timer_active: false,
    })
}

/// Modal selection: mouse release finishes, move/timer applies.
pub fn text_selection_set_modal(event: ScrollEvent) -> OpStatus {
    match event {
        ScrollEvent::MouseRelease => OpStatus::Finished,
        _ => OpStatus::RunningModal,
    }
}

pub fn text_cursor_set_exec(
    space: &SpaceText,
    text: &mut Text,
    region_winy: i32,
    x: i32,
    y: i32,
    body_left_px: i32,
) -> OpStatus {
    text_cursor_set_to_pos(space, text, region_winy, x, y, body_left_px, false);
    OpStatus::PassThrough
}

pub fn text_cursor_set_invoke(
    space: &SpaceText,
    text: &mut Text,
    region_winy: i32,
    mval: [i32; 2],
    body_left_px: i32,
) -> OpStatus {
    if mval[0] >= space.scroll_handle[0] {
        return OpStatus::PassThrough;
    }
    text_cursor_set_exec(space, text, region_winy, mval[0], mval[1], body_left_px)
}

/// Typing digits over the line-number column jumps to that line;
/// digits typed within a second accumulate.
pub struct LineNumberJump {
    pub jump_to: i32,
    pub last_jump: f64,
}
impl Default for LineNumberJump {
    fn default() -> Self {
        Self { jump_to: 0, last_jump: 0.0 }
    }
}

pub fn text_line_number_invoke(
    space: &SpaceText,
    text: &mut Text,
    state: &mut LineNumberJump,
    mval: [i32; 2],
    region_winy: i32,
    numcol_width_px: f32,
    event_ascii: char,
    now_seconds: f64,
) -> OpStatus {
    if !space.show_line_numbers {
        return OpStatus::PassThrough;
    }
    let limit = numcol_width_px + space.char_width_px as f32;
    if !(mval[0] > 2 && (mval[0] as f32) < limit && mval[1] > 2 && mval[1] < region_winy - 2) {
        return OpStatus::PassThrough;
    }
    if !event_ascii.is_ascii_digit() {
        return OpStatus::PassThrough;
    }
    if state.last_jump < now_seconds - 1.0 {
        state.jump_to = 0;
    }
    state.jump_to = state.jump_to * 10 + (event_ascii as i32 - '0' as i32);
    text.move_to_line((state.jump_to - 1).max(0) as usize, false);
    state.last_jump = now_seconds;
    OpStatus::Finished
}

// ---- Insert with auto-close ----

pub fn text_insert_exec(space: &SpaceText, text: &mut Text, insert: &str) -> OpStatus {
    if insert.is_empty() {
        return OpStatus::Cancelled;
    }
    for c in insert.chars() {
        if space.overwrite {
            text.replace_char(c);
        } else {
            text.add_char(c);
        }
    }
    OpStatus::Finished
}

/// Insert from a key event, auto-closing brackets/quotes and
/// wrapping a non-blank selection when enabled.
pub fn text_insert_invoke(
    space: &SpaceText,
    text: &mut Text,
    insert: &str,
    auto_close_enabled: bool,
) -> OpStatus {
    let mut chars = insert.chars();
    let single = match (chars.next(), chars.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    };
    let closing = single.and_then(text_closing_character_pair_get);
    if !auto_close_enabled || closing.is_none() {
        return text_insert_exec(space, text, insert);
    }
    let closing = closing.unwrap();
    let wrap_selection = text.has_selection()
        && !text_span_is_blank(
            &text.lines,
            text.select_line,
            text.select_char,
            text.cursor_line,
            text.cursor_char,
        );
    if wrap_selection {
        let (start, end) = text.ordered_range();
        text.cursor_line = start.0;
        text.cursor_char = start.1;
        text.pop_selection();
        let status = text_insert_exec(space, text, insert);
        if status != OpStatus::Finished {
            text.cursor_line = start.0;
            text.cursor_char = start.1;
            text.select_line = end.0;
            text.select_char = end.1;
            return status;
        }
        // End of the original selection, shifted when on one line.
        let mut end = end;
        if end.0 == start.0 {
            end.1 += 1;
        }
        text.cursor_line = end.0;
        text.cursor_char = end.1;
        text.pop_selection();
        text.add_char(closing);
        move_left(text, false);
        text.cursor_line = start.0;
        text.cursor_char = start.1 + 1;
        text.select_line = end.0;
        text.select_char = end.1;
        status
    } else {
        let status = text_insert_exec(space, text, insert);
        if status == OpStatus::Finished {
            text.add_char(closing);
            move_left(text, false);
        }
        status
    }
}

// ---- Find / replace ----

fn find_in_line(line: &str, needle: &str, match_case: bool, from_char: usize) -> Option<usize> {
    let hay: Vec<char> = line.chars().collect();
    let needle_chars: Vec<char> = needle.chars().collect();
    if needle_chars.is_empty() || needle_chars.len() > hay.len() {
        return None;
    }
    (from_char..=hay.len() - needle_chars.len()).find(|&i| {
        hay[i..i + needle_chars.len()].iter().zip(&needle_chars).all(|(a, b)| {
            if match_case {
                a == b
            } else {
                a.eq_ignore_ascii_case(b)
            }
        })
    })
}

/// Find the next occurrence after the selection end, optionally
/// wrapping. On success the match becomes the selection with the
/// cursor at its end.
pub fn txt_find_string(text: &mut Text, needle: &str, wrap: bool, match_case: bool) -> bool {
    if needle.is_empty() {
        return false;
    }
    let start_line = text.select_line;
    let start_char = text.select_char;
    for pass in 0..2 {
        let (first_line, last_line) = if pass == 0 {
            (start_line, text.lines.len() - 1)
        } else {
            if !wrap {
                break;
            }
            (0, start_line)
        };
        for line_index in first_line..=last_line {
            let from = if pass == 0 && line_index == start_line { start_char } else { 0 };
            if let Some(col) = find_in_line(&text.lines[line_index], needle, match_case, from) {
                if pass == 1 && line_index == start_line && col >= start_char {
                    continue;
                }
                text.cursor_line = line_index;
                text.cursor_char = col;
                text.select_line = line_index;
                text.select_char = col + needle.chars().count();
                text.order_cursors(true);
                return true;
            }
        }
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindMode {
    Find,
    Replace,
}

/// Shared find/replace: replace a matching selection first, then
/// find the next match (or cycle to the next text for find-all).
pub fn text_find_and_replace(
    space: &mut SpaceText,
    text: &mut Text,
    mode: FindMode,
    next_text_index: Option<usize>,
    first_text_index: usize,
) -> (OpStatus, Option<String>) {
    if space.findstr.is_empty() {
        return (OpStatus::Cancelled, None);
    }
    let mut flags = space.flags;
    if flags & ST_FIND_ALL != 0 {
        flags &= !ST_FIND_WRAP;
    }
    let mut found = false;
    if mode != FindMode::Find && text.has_selection() {
        let selected = text.selected_text();
        found = if flags & ST_MATCH_CASE != 0 {
            selected == space.findstr
        } else {
            selected.eq_ignore_ascii_case(&space.findstr)
        };
        if found && mode == FindMode::Replace {
            let replacement = space.replacestr.clone();
            text.insert_buf(&replacement);
        }
    }
    let needle = space.findstr.clone();
    if txt_find_string(text, &needle, flags & ST_FIND_WRAP != 0, flags & ST_MATCH_CASE != 0) {
        (OpStatus::Finished, None)
    } else if flags & ST_FIND_ALL != 0 {
        space.text_index = Some(next_text_index.unwrap_or(first_text_index));
        text.move_to_line(0, false);
        (OpStatus::Finished, None)
    } else if !found {
        (OpStatus::Finished, Some(format!("Text not found: {}", space.findstr)))
    } else {
        (OpStatus::Finished, None)
    }
}

pub fn text_find_exec(
    space: &mut SpaceText,
    text: &mut Text,
) -> (OpStatus, Option<String>) {
    text_find_and_replace(space, text, FindMode::Find, None, 0)
}

pub fn text_replace_all(space: &SpaceText, text: &mut Text) -> OpStatus {
    if space.findstr.is_empty() {
        return OpStatus::Cancelled;
    }
    let orig_cursor = text.cursor();
    let orig_selection = text.selection();
    let had_selection = text.has_selection();
    text.move_to_line(0, false);
    text.cursor_char = 0;
    text.pop_selection();
    let match_case = space.flags & ST_MATCH_CASE != 0;
    if !txt_find_string(text, &space.findstr, false, match_case) {
        text.cursor_line = orig_cursor.0;
        text.cursor_char = orig_cursor.1;
        text.select_line = orig_selection.0;
        text.select_char = orig_selection.1;
        let _ = had_selection;
        return OpStatus::Cancelled;
    }
    loop {
        text.insert_buf(&space.replacestr);
        if !txt_find_string(text, &space.findstr, false, match_case) {
            break;
        }
    }
    OpStatus::Finished
}

pub fn text_replace_exec(
    space: &mut SpaceText,
    text: &mut Text,
    all: bool,
) -> (OpStatus, Option<String>) {
    if all {
        (text_replace_all(space, text), None)
    } else {
        text_find_and_replace(space, text, FindMode::Replace, None, 0)
    }
}

pub fn text_find_set_selected_exec(
    space: &mut SpaceText,
    text: &mut Text,
) -> (OpStatus, Option<String>) {
    space.findstr = truncate_to_find_str(&text.selected_text());
    if space.findstr.is_empty() {
        return (OpStatus::Finished, None);
    }
    text_find_and_replace(space, text, FindMode::Find, None, 0)
}

pub fn text_replace_set_selected_exec(space: &mut SpaceText, text: &Text) -> OpStatus {
    space.replacestr = truncate_to_find_str(&text.selected_text());
    OpStatus::Finished
}

fn truncate_to_find_str(s: &str) -> String {
    // ST_MAX_FIND_STR capacity including the terminator.
    let mut out = String::new();
    for c in s.chars() {
        if out.len() + c.len_utf8() > 255 {
            break;
        }
        out.push(c);
    }
    out
}

// ---- Jump to file / resolve conflict / 3D object / shader ----

/// External-editor Python expression for jump-to-file, with the
/// path hex-escaped byte by byte.
pub fn external_editor_expression(filepath: &str, line: i32, column: i32) -> String {
    let mut expr =
        "_bl_text_utils.external_editor.open_external_editor(os.fsdecode(b'".to_string();
    for byte in filepath.bytes() {
        expr.push_str(&format!("\\x{byte:02x}"));
    }
    expr.push_str(&format!("'), {line}, {column})"));
    expr
}

pub struct JumpToFileProps {
    pub filepath: Option<String>,
    pub line: i32,
    pub column: i32,
}

/// Resolve jump-to-file properties, defaulting from the active
/// text; the caller opens it internally or in the external editor.
pub fn text_jump_to_file_at_point_exec(
    props: &mut JumpToFileProps,
    active_text: Option<&Text>,
    external_editor_configured: bool,
) -> Result<&'static str, &'static str> {
    if props.filepath.is_none() {
        if let Some(text) = active_text {
            if let Some(path) = &text.filepath {
                props.filepath = Some(path.clone());
                props.line = text.cursor_line as i32;
                props.column = text.cursor_char as i32;
            }
        }
    }
    match &props.filepath {
        None => Err("File path property not set"),
        Some(path) if path.is_empty() => Err("File path property not set"),
        Some(_) => Ok(if external_editor_configured { "external" } else { "internal" }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ConflictResolution {
    Ignore = 0,
    Reload = 1,
    Save = 2,
    MakeInternal = 3,
}

pub fn text_resolve_conflict_poll(has_text: bool, editable: bool, text: Option<&Text>) -> bool {
    has_text
        && editable
        && text
            .map(|t| t.filepath.is_some() && t.flags & TXT_ISMEM == 0)
            .unwrap_or(false)
}

/// Which operator a resolution runs; ignore just marks the external
/// change as seen.
pub fn text_resolve_conflict_exec(resolution: ConflictResolution) -> &'static str {
    match resolution {
        ConflictResolution::Reload => "TEXT_OT_reload",
        ConflictResolution::Save => "TEXT_OT_save",
        ConflictResolution::MakeInternal => "TEXT_OT_make_internal",
        ConflictResolution::Ignore => "ignore",
    }
}

/// Popup offered for an external modification state:
/// 1 = modified outside, 2 = deleted outside.
pub fn text_resolve_conflict_invoke(
    modified_check: i32,
    locally_dirty: bool,
) -> Option<(&'static str, Vec<(&'static str, ConflictResolution)>)> {
    match modified_check {
        1 if locally_dirty => Some((
            "File Modified Outside and Inside Blender",
            vec![
                ("Reload from disk (ignore local changes)", ConflictResolution::Reload),
                ("Save to disk (ignore outside changes)", ConflictResolution::Save),
                ("Make text internal (separate copy)", ConflictResolution::MakeInternal),
            ],
        )),
        1 => Some((
            "File Modified Outside Blender",
            vec![
                ("Reload from disk", ConflictResolution::Reload),
                ("Make text internal (separate copy)", ConflictResolution::MakeInternal),
                ("Ignore", ConflictResolution::Ignore),
            ],
        )),
        2 => Some((
            "File Deleted Outside Blender",
            vec![
                ("Make text internal", ConflictResolution::MakeInternal),
                ("Recreate file", ConflictResolution::Save),
            ],
        )),
        _ => None,
    }
}

pub fn text_to_3d_object_exec(text: &Text, split_lines: bool) -> Vec<String> {
    if split_lines {
        text.lines.clone()
    } else {
        vec![text.content()]
    }
}

pub fn text_update_shader_poll(
    has_text: bool,
    engine_supports_script_node: bool,
    engine_supports_custom_camera: bool,
) -> bool {
    has_text && (engine_supports_script_node || engine_supports_custom_camera)
}

/// Shader update walks shader node trees (recursing into groups,
/// each tree once) and cameras using this text.
pub fn text_update_shader_exec(
    script_node_users: usize,
    custom_camera_users: usize,
) -> (OpStatus, Option<&'static str>) {
    if script_node_users + custom_camera_users == 0 {
        (
            OpStatus::Cancelled,
            Some("Text not used by any node or camera, no update done"),
        )
    } else {
        (OpStatus::Finished, None)
    }
}

// ---- Operator definitions ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
}
const fn item(value: i32, identifier: &'static str, name: &'static str) -> EnumItem {
    EnumItem { value, identifier, name }
}
pub const COMMENT_ITEMS: &[EnumItem] = &[
    item(0, "TOGGLE", "Toggle Comments"),
    item(1, "COMMENT", "Comment"),
    item(-1, "UNCOMMENT", "Un-Comment"),
];
pub const WHITESPACE_ITEMS: &[EnumItem] = &[
    item(0, "SPACES", "To Spaces"),
    item(1, "TABS", "To Tabs"),
];
pub const DIRECTION_ITEMS: &[EnumItem] = &[
    item(TXT_MOVE_LINE_UP, "UP", "Up"),
    item(TXT_MOVE_LINE_DOWN, "DOWN", "Down"),
];
pub const MOVE_ITEMS: &[EnumItem] = &[
    item(0, "LINE_BEGIN", "Line Begin"),
    item(1, "LINE_END", "Line End"),
    item(2, "FILE_TOP", "File Top"),
    item(3, "FILE_BOTTOM", "File Bottom"),
    item(4, "PREVIOUS_CHARACTER", "Previous Character"),
    item(5, "NEXT_CHARACTER", "Next Character"),
    item(6, "PREVIOUS_WORD", "Previous Word"),
    item(7, "NEXT_WORD", "Next Word"),
    item(8, "PREVIOUS_LINE", "Previous Line"),
    item(9, "NEXT_LINE", "Next Line"),
    item(10, "PREVIOUS_PAGE", "Previous Page"),
    item(11, "NEXT_PAGE", "Next Page"),
];
pub const DELETE_ITEMS: &[EnumItem] = &[
    item(0, "NEXT_CHARACTER", "Next Character"),
    item(1, "PREVIOUS_CHARACTER", "Previous Character"),
    item(2, "NEXT_WORD", "Next Word"),
    item(3, "PREVIOUS_WORD", "Previous Word"),
];
pub const RESOLUTION_ITEMS: &[EnumItem] = &[
    item(0, "IGNORE", "Ignore"),
    item(1, "RELOAD", "Reload"),
    item(2, "SAVE", "Save"),
    item(3, "MAKE_INTERNAL", "Make Internal"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    String,
    Enum,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Property {
    pub id: &'static str,
    pub kind: PropKind,
    pub label: &'static str,
    pub description: &'static str,
    pub default_int: i32,
    pub range: (i32, i32),
    pub soft_range: (i32, i32),
    pub max_length: usize,
    pub subtype: &'static str,
    pub hidden: bool,
    pub skip_save: bool,
    pub items: &'static [EnumItem],
}
const fn base_prop(id: &'static str, kind: PropKind, label: &'static str, desc: &'static str) -> Property {
    Property {
        id, kind, label, description: desc, default_int: 0,
        range: (0, 0), soft_range: (0, 0), max_length: 0, subtype: "",
        hidden: false, skip_save: false, items: &[],
    }
}
const fn bool_prop(
    id: &'static str, label: &'static str, desc: &'static str,
    hidden: bool, skip_save: bool,
) -> Property {
    Property { hidden, skip_save, ..base_prop(id, PropKind::Bool, label, desc) }
}
const fn int_prop(
    id: &'static str, label: &'static str, desc: &'static str, default_int: i32,
    range: (i32, i32), soft_range: (i32, i32), hidden: bool, skip_save: bool,
) -> Property {
    Property { default_int, range, soft_range, hidden, skip_save, ..base_prop(id, PropKind::Int, label, desc) }
}
const fn lines_prop() -> Property {
    int_prop("lines", "Lines", "Number of lines to scroll", 1,
             (i32::MIN, i32::MAX), (-100, 100), false, false)
}
const fn string_prop(
    id: &'static str, label: &'static str, desc: &'static str,
    max_length: usize, subtype: &'static str, hidden: bool, skip_save: bool,
) -> Property {
    Property { max_length, subtype, hidden, skip_save, ..base_prop(id, PropKind::String, label, desc) }
}
const fn enum_prop(
    id: &'static str, label: &'static str, desc: &'static str, default_int: i32,
    items: &'static [EnumItem], hidden: bool, skip_save: bool,
) -> Property {
    Property { default_int, items, hidden, skip_save, ..base_prop(id, PropKind::Enum, label, desc) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub exec: Option<&'static str>,
    pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub cancel: Option<&'static str>,
    pub poll: Option<&'static str>,
    pub flag: u32,
    pub properties: &'static [Property],
    pub filesel: Option<&'static str>,
}

pub const OPERATORS: &[OperatorType] = &[

    OperatorType { name: "New Text", idname: "TEXT_OT_new", description: "Create a new text data-block", exec: Some("text_new_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_new_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Open Text", idname: "TEXT_OT_open", description: "Open a new text data-block", exec: Some("text_open_exec"), invoke: Some("text_open_invoke"), modal: None, cancel: Some("text_open_cancel"), poll: Some("text_new_poll"), flag: OPTYPE_UNDO, properties: &[bool_prop("internal", "Make Internal", "Make text file internal after loading", false, false)], filesel: Some("FILE_TYPE_FOLDER | FILE_TYPE_TEXT | FILE_TYPE_PYSCRIPT, FILE_SPECIAL, FILE_OPENFILE, WM_FILESEL_FILEPATH | WM_FILESEL_RELPATH, FILE_DEFAULTDISPLAY, FILE_SORT_DEFAULT") },
    OperatorType { name: "Reload", idname: "TEXT_OT_reload", description: "Reload active text data-block from its file", exec: Some("text_reload_exec"), invoke: Some("text_reload_invoke"), modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Unlink", idname: "TEXT_OT_unlink", description: "Unlink active text data-block", exec: Some("text_unlink_exec"), invoke: Some("text_unlink_invoke"), modal: None, cancel: None, poll: Some("text_unlink_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Make Internal", idname: "TEXT_OT_make_internal", description: "Make active text file internal", exec: Some("text_make_internal_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Save", idname: "TEXT_OT_save", description: "Save active text data-block", exec: Some("text_save_exec"), invoke: Some("text_save_invoke"), modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Save As", idname: "TEXT_OT_save_as", description: "Save active text file with options", exec: Some("text_save_as_exec"), invoke: Some("text_save_as_invoke"), modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[], filesel: Some("FILE_TYPE_FOLDER | FILE_TYPE_TEXT | FILE_TYPE_PYSCRIPT, FILE_SPECIAL, FILE_SAVE, WM_FILESEL_FILEPATH, FILE_DEFAULTDISPLAY, FILE_SORT_DEFAULT") },
    OperatorType { name: "Run Script", idname: "TEXT_OT_run_script", description: "Run active script", exec: Some("text_run_script_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_data_poll"), flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Paste", idname: "TEXT_OT_paste", description: "Paste text from clipboard", exec: Some("text_paste_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[bool_prop("selection", "Selection", "Paste text selected elsewhere rather than copied (X11/Wayland only)", false, true)], filesel: None },
    OperatorType { name: "Duplicate Line", idname: "TEXT_OT_duplicate_line", description: "Duplicate the current line", exec: Some("text_duplicate_line_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Copy", idname: "TEXT_OT_copy", description: "Copy selected text to clipboard", exec: Some("text_copy_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Cut", idname: "TEXT_OT_cut", description: "Cut selected text to clipboard", exec: Some("text_cut_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Indent or Autocomplete", idname: "TEXT_OT_indent_or_autocomplete", description: "Indent selected text or autocomplete", exec: Some("text_indent_or_autocomplete_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Indent", idname: "TEXT_OT_indent", description: "Indent selected text", exec: Some("text_indent_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Unindent", idname: "TEXT_OT_unindent", description: "Unindent selected text", exec: Some("text_unindent_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Line Break", idname: "TEXT_OT_line_break", description: "Insert line break at cursor position", exec: Some("text_line_break_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Toggle Comments", idname: "TEXT_OT_comment_toggle", description: "", exec: Some("text_comment_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[enum_prop("type", "Type", "Add or remove comments", 0, COMMENT_ITEMS, true, true)], filesel: None },
    OperatorType { name: "Convert Whitespace", idname: "TEXT_OT_convert_whitespace", description: "Convert whitespaces by type", exec: Some("text_convert_whitespace_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[enum_prop("type", "Type", "Type of whitespace to convert to", 0, WHITESPACE_ITEMS, false, false)], filesel: None },
    OperatorType { name: "Select All", idname: "TEXT_OT_select_all", description: "Select all text", exec: Some("text_select_all_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Select Line", idname: "TEXT_OT_select_line", description: "Select text by line", exec: Some("text_select_line_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Select Word", idname: "TEXT_OT_select_word", description: "Select word under cursor", exec: Some("text_select_word_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Move Lines", idname: "TEXT_OT_move_lines", description: "Move the currently selected line(s) up/down", exec: Some("move_lines_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[enum_prop("direction", "Direction", "", 1, DIRECTION_ITEMS, false, false)], filesel: None },
    OperatorType { name: "Move Cursor", idname: "TEXT_OT_move", description: "Move cursor to position type", exec: Some("text_move_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[enum_prop("type", "Type", "Where to move cursor to", 0, MOVE_ITEMS, false, false)], filesel: None },
    OperatorType { name: "Move Select", idname: "TEXT_OT_move_select", description: "Move the cursor while selecting", exec: Some("text_move_select_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_space_edit_poll"), flag: 0, properties: &[enum_prop("type", "Type", "Where to move cursor to, to make a selection", 0, MOVE_ITEMS, false, false)], filesel: None },
    OperatorType { name: "Jump", idname: "TEXT_OT_jump", description: "Jump cursor to line", exec: Some("text_jump_exec"), invoke: Some("text_jump_invoke"), modal: None, cancel: None, poll: Some("text_edit_poll"), flag: 0, properties: &[int_prop("line", "Line", "Line number to jump to", 1, (1, i32::MAX), (1, 10000), false, false)], filesel: None },
    OperatorType { name: "Delete", idname: "TEXT_OT_delete", description: "Delete text by cursor position", exec: Some("text_delete_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[enum_prop("type", "Type", "Which part of the text to delete", 0, DELETE_ITEMS, true, true)], filesel: None },
    OperatorType { name: "Toggle Overwrite", idname: "TEXT_OT_overwrite_toggle", description: "Toggle overwrite while typing", exec: Some("text_toggle_overwrite_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_space_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Scroll", idname: "TEXT_OT_scroll", description: "", exec: Some("text_scroll_exec"), invoke: Some("text_scroll_invoke"), modal: Some("text_scroll_modal"), cancel: Some("text_scroll_cancel"), poll: Some("text_scroll_poll"), flag: OPTYPE_BLOCKING | OPTYPE_GRAB_CURSOR_XY | OPTYPE_INTERNAL, properties: &[lines_prop()], filesel: None },
    OperatorType { name: "Scrollbar", idname: "TEXT_OT_scroll_bar", description: "", exec: None, invoke: Some("text_scroll_bar_invoke"), modal: Some("text_scroll_modal"), cancel: Some("text_scroll_cancel"), poll: Some("text_region_scroll_poll"), flag: OPTYPE_BLOCKING | OPTYPE_INTERNAL, properties: &[lines_prop()], filesel: None },
    OperatorType { name: "Set Selection", idname: "TEXT_OT_selection_set", description: "Set text selection", exec: None, invoke: Some("text_selection_set_invoke"), modal: Some("text_selection_set_modal"), cancel: Some("text_selection_set_cancel"), poll: Some("text_region_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Set Cursor", idname: "TEXT_OT_cursor_set", description: "Set cursor position", exec: Some("text_cursor_set_exec"), invoke: Some("text_cursor_set_invoke"), modal: None, cancel: None, poll: Some("text_region_edit_poll"), flag: 0, properties: &[int_prop("x", "X", "", 0, (i32::MIN, i32::MAX), (0, 0), false, false), int_prop("y", "Y", "", 0, (i32::MIN, i32::MAX), (0, 0), false, false)], filesel: None },
    OperatorType { name: "Line Number", idname: "TEXT_OT_line_number", description: "The current line number", exec: None, invoke: Some("text_line_number_invoke"), modal: None, cancel: None, poll: Some("text_region_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Insert", idname: "TEXT_OT_insert", description: "Insert text at cursor position", exec: Some("text_insert_exec"), invoke: Some("text_insert_invoke"), modal: None, cancel: None, poll: Some("text_edit_poll"), flag: OPTYPE_UNDO, properties: &[string_prop("text", "Text", "Text to insert at the cursor position", 0, "", false, true)], filesel: None },
    OperatorType { name: "Find Next", idname: "TEXT_OT_find", description: "Find specified text", exec: Some("text_find_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_space_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Replace", idname: "TEXT_OT_replace", description: "Replace text with the specified text", exec: Some("text_replace_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_space_edit_poll"), flag: OPTYPE_UNDO, properties: &[bool_prop("all", "Replace All", "Replace all occurrences", true, true)], filesel: None },
    OperatorType { name: "Find & Set Selection", idname: "TEXT_OT_find_set_selected", description: "Find specified text and set as selected", exec: Some("text_find_set_selected_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_space_edit_poll"), flag: 0, properties: &[], filesel: None },
    OperatorType { name: "Replace & Set Selection", idname: "TEXT_OT_replace_set_selected", description: "Replace text with specified text and set as selected", exec: Some("text_replace_set_selected_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_space_edit_poll"), flag: OPTYPE_UNDO, properties: &[], filesel: None },
    OperatorType { name: "Jump to File at Point", idname: "TEXT_OT_jump_to_file_at_point", description: "Jump to a file for the text editor", exec: Some("text_jump_to_file_at_point_exec"), invoke: None, modal: None, cancel: None, poll: None, flag: 0, properties: &[string_prop("filepath", "Filepath", "", FILE_MAX, "FILEPATH", true, true), int_prop("line", "Line", "Line to jump to", 0, (0, i32::MAX), (1, 10000), true, true), int_prop("column", "Column", "Column to jump to", 0, (0, i32::MAX), (1, 10000), true, true)], filesel: None },
    OperatorType { name: "Resolve Conflict", idname: "TEXT_OT_resolve_conflict", description: "When external text is out of sync, resolve the conflict", exec: Some("text_resolve_conflict_exec"), invoke: Some("text_resolve_conflict_invoke"), modal: None, cancel: None, poll: Some("text_resolve_conflict_poll"), flag: 0, properties: &[enum_prop("resolution", "Resolution", "How to solve conflict due to differences in internal and external text", 0, RESOLUTION_ITEMS, false, false)], filesel: None },
    OperatorType { name: "To 3D Object", idname: "TEXT_OT_to_3d_object", description: "Create 3D text object from active text data-block", exec: Some("text_to_3d_object_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_data_poll"), flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[bool_prop("split_lines", "Split Lines", "Create one object per line in the text", false, false)], filesel: None },
    OperatorType { name: "Shader Update", idname: "TEXT_OT_update_shader", description: "Update users of this shader, such as custom cameras and script nodes, with its new sockets and options", exec: Some("text_update_shader_exec"), invoke: None, modal: None, cancel: None, poll: Some("text_update_shader_poll"), flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[], filesel: None },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn space() -> SpaceText {
        SpaceText {
            tabnumber: 4,
            viewlines: 10,
            char_width_px: 8,
            line_height_px: 16,
            ..Default::default()
        }
    }
    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 41);
        let insert = OPERATORS.iter().find(|o| o.idname == "TEXT_OT_insert").unwrap();
        assert_eq!(insert.flag, OPTYPE_UNDO);
        assert_eq!(insert.properties[0].id, "text");
        let scroll = OPERATORS.iter().find(|o| o.idname == "TEXT_OT_scroll").unwrap();
        assert_eq!(scroll.flag, OPTYPE_BLOCKING | OPTYPE_GRAB_CURSOR_XY | OPTYPE_INTERNAL);
        assert_eq!(MOVE_ITEMS.len(), 12);
    }
    #[test]
    fn utilities() {
        assert_eq!(text_closing_character_pair_get('('), Some(')'));
        assert_eq!(text_closing_character_pair_get('x'), None);
        assert_eq!(buf_tabs_to_spaces("\t\tx\n  \ty\nz\tw", 4), "        x\n    y\nz\tw");
        assert_eq!(space_text_pixel_x_to_column(10, 24), 2);
        let text = Text::from_str("T", "a b");
        assert!(text_span_is_blank(&text.lines, 0, 1, 0, 2));
        assert!(!text_span_is_blank(&text.lines, 0, 0, 0, 2));
    }
    #[test]
    fn editing() {
        let mut text = Text::from_str("T", "hello world\nsecond");
        text.cursor_char = 5;
        text.pop_selection();
        text_insert_exec(&space(), &mut text, "!");
        assert_eq!(text.lines[0], "hello! world");
        text.select_all();
        assert_eq!(text_copy_exec(&text).unwrap(), "hello! world\nsecond");
        let (_, copied) = text_cut_exec(&mut text);
        assert!(copied.is_some());
        assert_eq!(text.content(), "");
        text_paste_exec(&mut text, Some("\tindented"), false);
        assert_eq!(text.content(), "\tindented");
        text.flags |= TXT_TABSTOSPACES;
        text.select_all();
        text_paste_exec(&mut text, Some("\tindented"), false);
        assert_eq!(text.content(), "    indented");
    }
    #[test]
    fn indent_comment_convert() {
        let mut text = Text::from_str("T", "one\n\ntwo");
        text.select_all();
        text_indent_exec(&mut text);
        assert_eq!(text.content(), "\tone\n\n\ttwo");
        text_unindent_exec(&mut text);
        assert_eq!(text.content(), "one\n\ntwo");
        text_comment_exec(&mut text, 0, "#");
        assert_eq!(text.content(), "#one\n\n#two");
        text_comment_exec(&mut text, 0, "#");
        assert_eq!(text.content(), "one\n\ntwo");
        let mut text = Text::from_str("T", "\tx");
        text_convert_whitespace_exec(&space(), &mut text, false);
        assert_eq!(text.content(), "    x");
        text_convert_whitespace_exec(&space(), &mut text, true);
        assert_eq!(text.content(), "\tx");
    }
    #[test]
    fn move_and_delete() {
        let mut text = Text::from_str("T", "hello world\nsecond line");
        text.cursor_char = 11;
        text.pop_selection();
        text_move_exec(None, &mut text, MoveType::PrevWord);
        assert_eq!(text.cursor(), (0, 6));
        text_move_exec(None, &mut text, MoveType::NextWord);
        assert_eq!(text.cursor(), (0, 11));
        text_move_exec(None, &mut text, MoveType::NextLine);
        assert_eq!(text.cursor(), (1, 11));
        text_delete_exec(&mut text, DeleteType::PrevWord, false);
        assert_eq!(text.lines[1], "second ");
        // Auto-close pair deletion.
        let mut text = Text::from_str("T", "()");
        text.cursor_char = 1;
        text.pop_selection();
        text_delete_exec(&mut text, DeleteType::PrevChar, true);
        assert_eq!(text.content(), "");
        // Selection collapse on plain move.
        let mut text = Text::from_str("T", "abcdef");
        text.cursor_char = 2;
        text.select_char = 4;
        text_move_exec(None, &mut text, MoveType::PrevChar);
        assert_eq!(text.cursor(), (0, 2));
        assert!(!text.has_selection());
    }
    #[test]
    fn auto_close_insert() {
        let mut text = Text::from_str("T", "x");
        text.cursor_char = 1;
        text.pop_selection();
        text_insert_invoke(&space(), &mut text, "(", true);
        assert_eq!(text.content(), "x()");
        assert_eq!(text.cursor_char, 2);
        let mut text = Text::from_str("T", "hello");
        text.cursor_char = 0;
        text.select_char = 5;
        text_insert_invoke(&space(), &mut text, "[", true);
        assert_eq!(text.content(), "[hello]");
        assert_eq!(text.selected_text(), "hello");
    }
    #[test]
    fn find_replace() {
        let mut space = space();
        space.findstr = "cat".to_string();
        space.replacestr = "dog".to_string();
        space.flags = ST_FIND_WRAP | ST_MATCH_CASE;
        let mut text = Text::from_str("T", "cat and Cat and cat");
        let (status, _) = text_find_exec(&mut space, &mut text);
        assert_eq!(status, OpStatus::Finished);
        assert_eq!(text.selected_text(), "cat");
        text_replace_exec(&mut space, &mut text, false);
        assert_eq!(text.content(), "dog and Cat and cat");
        assert_eq!(text.selected_text(), "cat");
        space.flags = 0;
        text_replace_exec(&mut space, &mut text, true);
        assert_eq!(text.content(), "dog and Cat and dog");
        space.findstr = "zebra".to_string();
        let (_, report) = text_find_exec(&mut space, &mut text);
        assert_eq!(report.unwrap(), "Text not found: zebra");
    }
    #[test]
    fn scroll_and_cursor() {
        let mut space = space();
        assert_eq!(text_scroll_exec(&mut space, 100, 0), OpStatus::Cancelled);
        text_scroll_exec(&mut space, 100, 2);
        assert_eq!(space.top, 6);
        space.top = 1000;
        space_text_screen_clamp(&mut space, 100);
        assert_eq!(space.top, 95);
        let mut text = Text::from_str("T", "abcd\nefgh");
        text_cursor_set_to_pos(&space, &mut text, 200, 8, 200 - 2 - 20, 0, false);
        assert_eq!(text.cursor_line, 1);
        assert_eq!(text_scroll_bar_zone(&space, 200, [0, 0], 20), ScrollZone::InvalidOutside);
    }
    #[test]
    fn file_and_misc_ops() {
        let mut text = Text::new("Text");
        assert_eq!(text_save_invoke(&text), "TEXT_OT_save_as");
        text_save_as_exec(&mut text, "/tmp/a.py", Some(42));
        assert_eq!(text.mtime, 42);
        assert_eq!(text.flags & TXT_ISMEM, 0);
        text_make_internal_exec(&mut text);
        assert!(text.filepath.is_none());
        assert_eq!(text_run_script(false, true, false), OpStatus::Cancelled);
        assert_eq!(text_run_script(true, false, false), OpStatus::Finished);
        assert_eq!(text_to_3d_object_exec(&text, true).len(), 1);
        assert_eq!(text_update_shader_exec(0, 0).0, OpStatus::Cancelled);
        let popup = text_resolve_conflict_invoke(1, true).unwrap();
        assert_eq!(popup.1.len(), 3);
        assert!(external_editor_expression("/tmp/a b.py", 3, 4).contains("\\x2f"));
        let mut jump = LineNumberJump::default();
        let mut space = space();
        space.show_line_numbers = true;
        let mut text = Text::from_str("T", "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl");
        text_line_number_invoke(&space, &mut text, &mut jump, [5, 50], 200, 40.0, '1', 100.0);
        text_line_number_invoke(&space, &mut text, &mut jump, [5, 50], 200, 40.0, '2', 100.5);
        assert_eq!(text.cursor_line, 11);
    }
}
