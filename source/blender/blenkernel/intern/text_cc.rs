// Text data-block and text-editor operations: line storage, cursor
// movement (UTF-8 aware, tab-aware), selection, insertion/deletion,
// word operations, find, comment/indent, line moving, buffer
// import/export with cleanup, and identifier classification.
//
// Cursor model mirrors the original: `cur` is one end of the
// selection, `sel` is the active end that moves when extending.
// Offsets are byte offsets into the line, always on char boundaries.
// Flag values verified against DNA_text_types.h.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/text.cc";
pub const ORIGINAL_LINES: u32 = 2400;
pub const STATUS: &str = "written-partial: blend IO, ID library/fake-user, Python compiled-code cache and filepath absolutisation against blend path omitted; file load/reload reduced to byte-buffer + mtime inputs";

pub const TXT_ISDIRTY: i32 = 1 << 0;
pub const TXT_ISMEM: i32 = 1 << 2;
pub const TXT_ISEXT: i32 = 1 << 3;
pub const TXT_ISSCRIPT: i32 = 1 << 4;
pub const TXT_TABSTOSPACES: i32 = 1 << 10;
pub const TXT_TABSIZE: usize = 4;
pub const TXT_MOVE_LINE_UP: i32 = -1;
pub const TXT_MOVE_LINE_DOWN: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cursor {
    pub line: usize,
    pub ch: usize, // byte offset
}
impl Cursor {
    pub fn new(line: usize, ch: usize) -> Self {
        Self { line, ch }
    }
}

#[derive(Clone, Debug)]
pub struct Text {
    pub name: String,
    pub filepath: Option<String>,
    pub flags: i32,
    pub lines: Vec<String>,
    pub cur: Cursor,
    pub sel: Cursor,
    pub mtime: f64,
    pub fake_user: bool,
}

impl Default for Text {
    fn default() -> Self {
        Self::new("")
    }
}

impl Text {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            filepath: None,
            flags: 0,
            lines: vec![String::new()],
            cur: Cursor::default(),
            sel: Cursor::default(),
            mtime: 0.0,
            fake_user: true, // BKE_text_add sets fake user
        }
    }
    pub fn from_buffer(name: &str, buffer: &[u8]) -> Self {
        let mut t = Self::new(name);
        t.lines = text_from_buf(buffer);
        t.cur = Cursor::default();
        t.sel = Cursor::default();
        t
    }
    pub fn make_dirty(&mut self) {
        self.flags |= TXT_ISDIRTY;
    }
    pub fn is_dirty(&self) -> bool {
        self.flags & TXT_ISDIRTY != 0
    }
    fn clamp_cursor(&self, c: Cursor) -> Cursor {
        let line = c.line.min(self.lines.len().saturating_sub(1));
        let mut ch = c.ch.min(self.lines[line].len());
        while ch > 0 && !self.lines[line].is_char_boundary(ch) {
            ch -= 1;
        }
        Cursor::new(line, ch)
    }
    pub fn clean_text(&mut self) {
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.cur = self.clamp_cursor(self.cur);
        self.sel = self.clamp_cursor(self.sel);
    }
    pub fn free_lines(&mut self) {
        self.lines.clear();
        self.cur = Cursor::default();
        self.sel = Cursor::default();
    }
    pub fn clear(&mut self) {
        self.sel_all();
        self.delete_sel();
        self.make_dirty();
    }
    pub fn write(&mut self, s: &str) {
        self.insert_buf(s);
        self.move_eof(false);
        self.make_dirty();
    }
    pub fn reload_from_buffer(&mut self, buffer: &[u8], mtime: f64) -> bool {
        self.free_lines();
        self.make_dirty();
        self.mtime = mtime;
        self.lines = text_from_buf(buffer);
        self.cur = Cursor::default();
        self.sel = Cursor::default();
        true
    }
    /// BKE_text_file_modified_check result codes given filesystem facts:
    /// 0 unmodified/no filepath, 1 modified, 2 missing, -1 error.
    pub fn file_modified_check(&self, exists: bool, is_regular: bool, mtime: Option<f64>) -> i32 {
        if self.filepath.is_none() {
            return 0;
        }
        if !exists {
            return 2;
        }
        match mtime {
            None => -1,
            Some(_) if !is_regular => -1,
            Some(m) if m > self.mtime => 1,
            Some(_) => 0,
        }
    }
    pub fn file_modified_ignore(&mut self, exists: bool, is_regular: bool, mtime: Option<f64>) {
        if self.filepath.is_none() || !exists || !is_regular {
            return;
        }
        if let Some(m) = mtime {
            self.mtime = m;
        }
    }

    // --- Selection ordering helpers ---
    pub fn has_sel(&self) -> bool {
        self.cur != self.sel
    }
    fn ordered(&self) -> (Cursor, Cursor) {
        if self.cur <= self.sel {
            (self.cur, self.sel)
        } else {
            (self.sel, self.cur)
        }
    }
    pub fn order_cursors(&mut self, reverse: bool) {
        let (first, last) = self.ordered();
        if reverse {
            self.cur = last;
            self.sel = first;
        } else {
            self.cur = first;
            self.sel = last;
        }
    }
    fn pop_first(&mut self) {
        let (first, _) = self.ordered();
        self.cur = first;
        self.sel = first;
    }
    fn pop_last(&mut self) {
        let (_, last) = self.ordered();
        self.cur = last;
        self.sel = last;
    }
    pub fn pop_sel(&mut self) {
        // Upstream txt_pop_sel: sell = curl, selc = curc.
        self.sel = self.cur;
    }
    fn curs_swap(&mut self) {
        std::mem::swap(&mut self.cur, &mut self.sel);
    }
    pub fn cursor_is_line_start(&self) -> bool {
        self.sel.ch == 0
    }
    pub fn cursor_is_line_end(&self) -> bool {
        self.sel.ch == self.lines[self.sel.line].len()
    }
    pub fn get_span(&self, from: usize, to: usize) -> i32 {
        to as i32 - from as i32
    }

    // --- Movement ---
    fn column_of(&self, cursor: Cursor) -> usize {
        column_with_tabs(&self.lines[cursor.line], cursor.ch)
    }
    fn offset_from_column(&self, line: usize, column: usize) -> usize {
        offset_from_column_with_tabs(&self.lines[line], column)
    }
    pub fn move_up(&mut self, sel: bool) {
        if !sel {
            self.pop_first();
        }
        let active = if sel { self.sel } else { self.cur };
        let moved = if active.line > 0 {
            let column = self.column_of(active);
            Cursor::new(active.line - 1, self.offset_from_column(active.line - 1, column))
        } else {
            Cursor::new(active.line, 0)
        };
        if sel {
            self.sel = moved;
        } else {
            self.cur = moved;
            self.pop_sel();
        }
    }
    pub fn move_down(&mut self, sel: bool) {
        if !sel {
            self.pop_last();
        }
        let active = if sel { self.sel } else { self.cur };
        let moved = if active.line + 1 < self.lines.len() {
            let column = self.column_of(active);
            Cursor::new(active.line + 1, self.offset_from_column(active.line + 1, column))
        } else {
            Cursor::new(active.line, self.lines[active.line].len())
        };
        if sel {
            self.sel = moved;
        } else {
            self.cur = moved;
            self.pop_sel();
        }
    }
    pub fn move_left(&mut self, sel: bool) {
        if !sel {
            self.pop_first();
        }
        let mut active = if sel { self.sel } else { self.cur };
        if active.ch == 0 {
            if active.line > 0 {
                active.line -= 1;
                active.ch = self.lines[active.line].len();
            }
        } else {
            let tab = if self.flags & TXT_TABSTOSPACES != 0 {
                calc_tab_left(&self.lines[active.line], active.ch)
            } else {
                0
            };
            if tab > 0 {
                active.ch -= tab;
            } else {
                active.ch = prev_char_boundary(&self.lines[active.line], active.ch);
            }
        }
        if sel {
            self.sel = active;
        } else {
            self.cur = active;
            self.pop_sel();
        }
    }
    pub fn move_right(&mut self, sel: bool) {
        if !sel {
            self.pop_last();
        }
        let mut active = if sel { self.sel } else { self.cur };
        if active.ch == self.lines[active.line].len() {
            if active.line + 1 < self.lines.len() {
                active.line += 1;
                active.ch = 0;
            }
        } else {
            let tab = if self.flags & TXT_TABSTOSPACES != 0 {
                calc_tab_right(&self.lines[active.line], active.ch)
            } else {
                0
            };
            if tab > 0 {
                active.ch += tab;
            } else {
                active.ch = next_char_boundary(&self.lines[active.line], active.ch);
            }
        }
        if sel {
            self.sel = active;
        } else {
            self.cur = active;
            self.pop_sel();
        }
    }
    pub fn jump_left(&mut self, sel: bool, use_init_step: bool) {
        if !sel {
            self.pop_first();
        }
        let mut active = if sel { self.sel } else { self.cur };
        active.ch = jump_delim_prev(&self.lines[active.line], active.ch, use_init_step);
        if sel {
            self.sel = active;
        } else {
            self.cur = active;
            self.pop_sel();
        }
    }
    pub fn jump_right(&mut self, sel: bool, use_init_step: bool) {
        if !sel {
            self.pop_last();
        }
        let mut active = if sel { self.sel } else { self.cur };
        active.ch = jump_delim_next(&self.lines[active.line], active.ch, use_init_step);
        if sel {
            self.sel = active;
        } else {
            self.cur = active;
            self.pop_sel();
        }
    }
    pub fn move_bol(&mut self, sel: bool) {
        if sel {
            self.sel.ch = 0;
        } else {
            self.cur.ch = 0;
            self.pop_sel();
        }
    }
    pub fn move_eol(&mut self, sel: bool) {
        if sel {
            self.sel.ch = self.lines[self.sel.line].len();
        } else {
            self.cur.ch = self.lines[self.cur.line].len();
            self.pop_sel();
        }
    }
    pub fn move_bof(&mut self, sel: bool) {
        if sel {
            self.sel = Cursor::default();
        } else {
            self.cur = Cursor::default();
            self.pop_sel();
        }
    }
    pub fn move_eof(&mut self, sel: bool) {
        let last = self.lines.len() - 1;
        let end = Cursor::new(last, self.lines[last].len());
        if sel {
            self.sel = end;
        } else {
            self.cur = end;
            self.pop_sel();
        }
    }
    pub fn move_toline(&mut self, line: usize, sel: bool) {
        self.move_to(line, 0, sel);
    }
    pub fn move_to(&mut self, line: usize, ch: usize, sel: bool) {
        let line = line.min(self.lines.len() - 1);
        let ch = ch.min(self.lines[line].len());
        let target = self.clamp_cursor(Cursor::new(line, ch));
        if sel {
            self.sel = target;
        } else {
            self.cur = target;
            self.pop_sel();
        }
    }

    // --- Selection ---
    pub fn sel_all(&mut self) {
        self.cur = Cursor::default();
        let last = self.lines.len() - 1;
        self.sel = Cursor::new(last, self.lines[last].len());
    }
    pub fn sel_clear(&mut self) {
        self.sel = self.cur;
    }
    pub fn sel_line(&mut self) {
        let line = self.cur.line;
        self.cur = Cursor::new(line, 0);
        self.sel = Cursor::new(line, self.lines[line].len());
    }
    pub fn sel_set(&mut self, startl: i32, startc: i32, endl: i32, endc: i32) {
        let clamp_line = |l: i32| (l.max(0) as usize).min(self.lines.len() - 1);
        self.cur = self.clamp_cursor(Cursor::new(
            clamp_line(startl),
            startc.max(0) as usize,
        ));
        self.sel = self.clamp_cursor(Cursor::new(clamp_line(endl), endc.max(0) as usize));
    }

    pub fn delete_sel(&mut self) {
        if !self.has_sel() {
            return;
        }
        let (first, last) = self.ordered();
        if first.line == last.line {
            self.lines[first.line].replace_range(first.ch..last.ch, "");
        } else {
            let tail = self.lines[last.line][last.ch..].to_string();
            self.lines[first.line].truncate(first.ch);
            self.lines[first.line].push_str(&tail);
            self.lines.drain(first.line + 1..=last.line);
        }
        self.cur = first;
        self.sel = first;
        self.make_dirty();
    }
    pub fn delete_selected(&mut self) {
        self.delete_sel();
    }

    // --- Buffer conversion ---
    pub fn to_buf(&self) -> String {
        self.lines.join("\n")
    }
    pub fn to_buf_for_undo(&self) -> String {
        let mut out = String::new();
        for line in &self.lines {
            out.push_str(line);
            out.push('\n');
        }
        out
    }
    pub fn from_buf_for_undo(&mut self, buf: &str) {
        // Undo buffers always end each line with '\n'.
        let mut lines: Vec<String> = buf.split('\n').map(|s| s.to_string()).collect();
        if buf.ends_with('\n') {
            lines.pop();
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        self.lines = lines;
        self.cur = Cursor::default();
        self.sel = Cursor::default();
        self.make_dirty();
    }
    pub fn sel_to_buf(&self) -> String {
        let (first, last) = self.ordered();
        if first.line == last.line {
            return self.lines[first.line][first.ch..last.ch].to_string();
        }
        let mut out = String::new();
        out.push_str(&self.lines[first.line][first.ch..]);
        for line in &self.lines[first.line + 1..last.line] {
            out.push('\n');
            out.push_str(line);
        }
        out.push('\n');
        out.push_str(&self.lines[last.line][..last.ch]);
        out
    }

    pub fn insert_buf(&mut self, buffer: &str) {
        self.delete_sel();
        let cleaned = extended_ascii_as_utf8(buffer.as_bytes());
        let mut parts = cleaned.split('\n');
        if let Some(first) = parts.next() {
            for ch in first.chars() {
                self.add_raw_char(ch);
            }
        }
        for part in parts {
            self.split_curline();
            for ch in part.chars() {
                self.add_raw_char(ch);
            }
        }
    }

    pub fn find_string(&mut self, find: &str, wrap: bool, match_case: bool) -> bool {
        if find.is_empty() {
            return false;
        }
        let hay = self.to_buf();
        let (hay_cmp, find_cmp) = if match_case {
            (hay.clone(), find.to_string())
        } else {
            (hay.to_lowercase(), find.to_lowercase())
        };
        // Byte offset of selection end in the joined buffer.
        let start = self
            .lines
            .iter()
            .take(self.sel.line)
            .map(|l| l.len() + 1)
            .sum::<usize>()
            + self.sel.ch;
        let found = hay_cmp[start..]
            .find(&find_cmp)
            .map(|i| start + i)
            .or_else(|| {
                if wrap {
                    hay_cmp.find(&find_cmp)
                } else {
                    None
                }
            });
        match found {
            Some(byte) => {
                let begin = self.cursor_from_byte(byte);
                let end = self.cursor_from_byte(byte + find.len());
                self.cur = begin;
                self.sel = end;
                true
            }
            None => false,
        }
    }
    fn cursor_from_byte(&self, mut byte: usize) -> Cursor {
        for (i, line) in self.lines.iter().enumerate() {
            if byte <= line.len() {
                return self.clamp_cursor(Cursor::new(i, byte));
            }
            byte -= line.len() + 1;
        }
        let last = self.lines.len() - 1;
        Cursor::new(last, self.lines[last].len())
    }

    // --- Editing ---
    pub fn split_curline(&mut self) {
        self.delete_sel();
        let at = self.cur;
        let tail = self.lines[at.line].split_off(at.ch);
        self.lines.insert(at.line + 1, tail);
        self.cur = Cursor::new(at.line + 1, 0);
        self.sel = self.cur;
        self.make_dirty();
    }
    fn delete_line(&mut self, line: usize) {
        if self.lines.len() == 1 {
            self.lines[0].clear();
        } else {
            self.lines.remove(line);
        }
        self.clean_text();
        self.make_dirty();
    }
    fn combine_lines(&mut self, a: usize, b: usize) {
        // Join b onto a (a immediately before b).
        let tail = self.lines.remove(b);
        self.lines[a].push_str(&tail);
        self.make_dirty();
    }
    pub fn duplicate_line(&mut self) {
        let line = self.cur.line;
        let copy = self.lines[line].clone();
        self.lines.insert(line + 1, copy);
        self.cur.line += 1;
        self.sel.line += 1;
        self.make_dirty();
    }
    pub fn delete_char(&mut self) {
        if self.has_sel() {
            self.delete_sel();
            return;
        }
        let at = self.cur;
        if at.ch < self.lines[at.line].len() {
            let end = next_char_boundary(&self.lines[at.line], at.ch);
            self.lines[at.line].replace_range(at.ch..end, "");
        } else if at.line + 1 < self.lines.len() {
            self.combine_lines(at.line, at.line + 1);
        }
        self.sel = self.cur;
        self.make_dirty();
    }
    pub fn backspace_char(&mut self) {
        if self.has_sel() {
            self.delete_sel();
            return;
        }
        let at = self.cur;
        if at.ch > 0 {
            // Tab-to-spaces: delete a whole indent step at line start.
            let tab = if self.flags & TXT_TABSTOSPACES != 0 {
                calc_tab_left(&self.lines[at.line], at.ch)
            } else {
                0
            };
            if tab > 0 {
                self.lines[at.line].replace_range(at.ch - tab..at.ch, "");
                self.cur.ch -= tab;
            } else {
                let start = prev_char_boundary(&self.lines[at.line], at.ch);
                self.lines[at.line].replace_range(start..at.ch, "");
                self.cur.ch = start;
            }
        } else if at.line > 0 {
            let prev_len = self.lines[at.line - 1].len();
            self.combine_lines(at.line - 1, at.line);
            self.cur = Cursor::new(at.line - 1, prev_len);
        }
        self.sel = self.cur;
        self.make_dirty();
    }
    pub fn delete_word(&mut self) {
        if self.has_sel() {
            self.delete_sel();
            return;
        }
        self.jump_right(true, true);
        self.delete_sel();
    }
    pub fn backspace_word(&mut self) {
        if self.has_sel() {
            self.delete_sel();
            return;
        }
        self.curs_swap();
        self.jump_left(true, true);
        self.delete_sel();
    }
    fn convert_tab_to_spaces(&mut self) {
        let pad = TXT_TABSIZE - (self.cur.ch % TXT_TABSIZE);
        for _ in 0..pad {
            self.add_raw_char(' ');
        }
    }
    fn add_char_intern(&mut self, add: char, replace_tabs: bool) -> bool {
        if add == '\n' {
            self.split_curline();
            return true;
        }
        if add == '\t' && replace_tabs && self.flags & TXT_TABSTOSPACES != 0 {
            self.delete_sel();
            self.convert_tab_to_spaces();
            return true;
        }
        self.delete_sel();
        let at = self.cur;
        self.lines[at.line].insert(at.ch, add);
        self.cur.ch += add.len_utf8();
        self.sel = self.cur;
        self.make_dirty();
        true
    }
    pub fn add_char(&mut self, add: char) -> bool {
        self.add_char_intern(add, true)
    }
    pub fn add_raw_char(&mut self, add: char) -> bool {
        self.add_char_intern(add, false)
    }
    pub fn replace_char(&mut self, add: char) -> bool {
        if self.has_sel() {
            self.delete_sel();
            return self.add_char(add);
        }
        let at = self.cur;
        if at.ch < self.lines[at.line].len() {
            let end = next_char_boundary(&self.lines[at.line], at.ch);
            self.lines[at.line].replace_range(at.ch..end, &add.to_string());
            self.cur.ch += add.len_utf8();
            self.sel = self.cur;
            self.make_dirty();
            true
        } else {
            self.add_char(add)
        }
    }

    // --- Prefix operations (comment / indent) ---
    fn selected_line_range(&self) -> (usize, usize) {
        let (first, last) = self.ordered();
        // Selection ending at column 0 of a later line does not
        // include that line (standard editor behaviour upstream).
        let end = if last.ch == 0 && last.line > first.line {
            last.line - 1
        } else {
            last.line
        };
        (first.line, end)
    }
    fn select_prefix(&mut self, add: &str, skip_blank_lines: bool) {
        let (first, last) = self.selected_line_range();
        for line in first..=last {
            if !self.lines[line].is_empty() || !skip_blank_lines {
                self.lines[line].insert_str(0, add);
            }
        }
        // Keep selection covering the affected lines.
        self.cur = Cursor::new(first, 0);
        self.sel = Cursor::new(last, self.lines[last].len());
        self.make_dirty();
    }
    fn select_unprefix(&mut self, remove: &str, require_all: bool) -> bool {
        let (first, last) = self.selected_line_range();
        if require_all {
            for line in first..=last {
                let text = &self.lines[line];
                if !text.trim().is_empty() && !text.starts_with(remove) {
                    return false;
                }
            }
        }
        let mut changed = false;
        for line in first..=last {
            if self.lines[line].starts_with(remove) {
                self.lines[line].drain(..remove.len());
                changed = true;
            } else if !require_all {
                // Unindent also removes a partial indent.
                let spaces = self.lines[line]
                    .chars()
                    .take_while(|&c| c == ' ')
                    .count()
                    .min(remove.len());
                if spaces > 0 {
                    self.lines[line].drain(..spaces);
                    changed = true;
                }
            }
        }
        if changed {
            self.cur = Cursor::new(first, 0);
            self.sel = Cursor::new(last, self.lines[last].len());
            self.make_dirty();
        }
        changed
    }
    pub fn comment(&mut self, prefix: &str) {
        let skip_blank = self.has_sel();
        self.select_prefix(prefix, skip_blank);
    }
    pub fn uncomment(&mut self, prefix: &str) -> bool {
        self.select_unprefix(prefix, true)
    }
    pub fn indent(&mut self) {
        let prefix = if self.flags & TXT_TABSTOSPACES != 0 {
            "    "
        } else {
            "\t"
        };
        self.select_prefix(prefix, true);
    }
    pub fn unindent(&mut self) -> bool {
        let prefix = if self.flags & TXT_TABSTOSPACES != 0 {
            "    "
        } else {
            "\t"
        };
        self.select_unprefix(prefix, false)
    }

    pub fn move_lines(&mut self, direction: i32) {
        let (first, last) = self.selected_line_range();
        if direction == TXT_MOVE_LINE_DOWN {
            if last + 1 >= self.lines.len() {
                return;
            }
            let line = self.lines.remove(last + 1);
            self.lines.insert(first, line);
            self.cur.line += 1;
            self.sel.line += 1;
        } else if direction == TXT_MOVE_LINE_UP {
            if first == 0 {
                return;
            }
            let line = self.lines.remove(first - 1);
            self.lines.insert(last, line);
            self.cur.line -= 1;
            self.sel.line -= 1;
        } else {
            return;
        }
        self.make_dirty();
    }

    /// Adjust leading indentation of current line by `space` columns
    /// (positive adds, negative removes); returns columns changed.
    pub fn setcurr_tab_spaces(&mut self, space: i32) -> i32 {
        let line = self.cur.line;
        let indent: usize = self.lines[line]
            .chars()
            .take_while(|&c| c == ' ' || c == '\t')
            .map(|c| if c == '\t' { TXT_TABSIZE } else { 1 })
            .sum();
        if space > 0 {
            for _ in 0..space {
                self.lines[line].insert(0, ' ');
            }
            self.cur.ch += space as usize;
            self.sel.ch += space as usize;
            self.make_dirty();
            space
        } else {
            let remove = (-space as usize).min(indent);
            let mut removed_cols = 0;
            let mut byte = 0;
            while removed_cols < remove && byte < self.lines[line].len() {
                let c = self.lines[line][byte..].chars().next().unwrap();
                if c != ' ' && c != '\t' {
                    break;
                }
                removed_cols += if c == '\t' { TXT_TABSIZE } else { 1 };
                byte += c.len_utf8();
            }
            self.lines[line].drain(..byte);
            self.cur.ch = self.cur.ch.saturating_sub(byte);
            self.sel.ch = self.sel.ch.saturating_sub(byte);
            self.make_dirty();
            -(removed_cols as i32)
        }
    }
}

// --- Free functions / helpers ---

pub fn bke_text_add(name: &str) -> Text {
    Text::new(name)
}

/// Convert invalid UTF-8 bytes (extended ASCII) to their Unicode
/// codepoints, returning the repaired string. Valid UTF-8 passes
/// through unchanged.
pub fn extended_ascii_as_utf8(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match std::str::from_utf8(&bytes[i..]) {
            Ok(s) => {
                out.push_str(s);
                break;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                out.push_str(std::str::from_utf8(&bytes[i..i + valid]).unwrap());
                i += valid;
                if i < bytes.len() {
                    // One bad byte -> codepoint of same value.
                    out.push(bytes[i] as char);
                    i += 1;
                }
            }
        }
    }
    out
}

/// Strip control characters (except tab) and repair UTF-8.
pub fn cleanup_textline(line: &[u8]) -> String {
    let filtered: Vec<u8> = line
        .iter()
        .copied()
        .filter(|&b| b >= b' ' || b == b'\t')
        .collect();
    extended_ascii_as_utf8(&filtered)
}

pub fn text_from_buf(buffer: &[u8]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut start = 0;
    for i in 0..buffer.len() {
        if buffer[i] == b'\n' {
            lines.push(cleanup_textline(&buffer[start..i]));
            start = i + 1;
        }
    }
    if start < buffer.len() || lines.is_empty() || buffer.last() == Some(&b'\n') {
        lines.push(cleanup_textline(&buffer[start..]));
    }
    lines
}

pub fn calc_tab_left(line: &str, ch: usize) -> usize {
    let mut tabsize = ch.min(TXT_TABSIZE);
    if line[..ch].bytes().any(|b| b != b' ') {
        tabsize = 0;
    }
    if tabsize > 0 && ch % TXT_TABSIZE != 0 {
        tabsize = ch % TXT_TABSIZE;
    }
    tabsize
}
pub fn calc_tab_right(line: &str, ch: usize) -> usize {
    let bytes = line.as_bytes();
    if ch < bytes.len() && bytes[ch] == b' ' {
        if bytes[..ch].iter().any(|&b| b != b' ') {
            return 0;
        }
        let mut tabsize = ch % TXT_TABSIZE + 1;
        let mut i = ch + 1;
        while i < bytes.len() && bytes[i] == b' ' && tabsize < TXT_TABSIZE {
            tabsize += 1;
            i += 1;
        }
        return i - ch;
    }
    0
}

fn prev_char_boundary(line: &str, ch: usize) -> usize {
    let mut i = ch.saturating_sub(1);
    while i > 0 && !line.is_char_boundary(i) {
        i -= 1;
    }
    i
}
fn next_char_boundary(line: &str, ch: usize) -> usize {
    let mut i = (ch + 1).min(line.len());
    while i < line.len() && !line.is_char_boundary(i) {
        i += 1;
    }
    i
}
pub fn column_with_tabs(line: &str, ch: usize) -> usize {
    let mut col = 0;
    for c in line[..ch.min(line.len())].chars() {
        if c == '\t' {
            col += TXT_TABSIZE - (col % TXT_TABSIZE);
        } else {
            col += 1;
        }
    }
    col
}
pub fn offset_from_column_with_tabs(line: &str, column: usize) -> usize {
    let mut col = 0;
    for (i, c) in line.char_indices() {
        if col >= column {
            return i;
        }
        if c == '\t' {
            col += TXT_TABSIZE - (col % TXT_TABSIZE);
        } else {
            col += 1;
        }
    }
    line.len()
}

fn is_delim_char(c: char) -> bool {
    !(c.is_alphanumeric() || c == '_')
}
/// Word-jump: skip delimiters then word characters (or reverse).
pub fn jump_delim_next(line: &str, ch: usize, use_init_step: bool) -> usize {
    let mut i = ch;
    if use_init_step && i < line.len() {
        i = next_char_boundary(line, i);
    }
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut idx = chars.iter().position(|&(b, _)| b >= i).unwrap_or(chars.len());
    while idx < chars.len() && is_delim_char(chars[idx].1) {
        idx += 1;
    }
    while idx < chars.len() && !is_delim_char(chars[idx].1) {
        idx += 1;
    }
    if idx < chars.len() {
        chars[idx].0
    } else {
        line.len()
    }
}
pub fn jump_delim_prev(line: &str, ch: usize, use_init_step: bool) -> usize {
    let mut i = ch;
    if use_init_step && i > 0 {
        i = prev_char_boundary(line, i);
    }
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut idx = chars.iter().filter(|&&(b, _)| b < i).count();
    while idx > 0 && is_delim_char(chars[idx - 1].1) {
        idx -= 1;
    }
    while idx > 0 && !is_delim_char(chars[idx - 1].1) {
        idx -= 1;
    }
    if idx < chars.len() {
        chars[idx].0
    } else {
        line.len()
    }
}

// --- Character classification ---

/// +1 opening bracket, -1 closing, 0 otherwise.
pub fn text_check_bracket(ch: char) -> i32 {
    match ch {
        '(' | '[' | '{' => 1,
        ')' | ']' | '}' => -1,
        _ => 0,
    }
}
pub fn text_check_delim(ch: char) -> bool {
    matches!(
        ch,
        ' ' | '\t' | '\n' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ':' | ';' | '.' | '+'
            | '-' | '*' | '/' | '%' | '=' | '<' | '>' | '!' | '&' | '|' | '^' | '~' | '?'
            | '#' | '@' | '$' | '\\' | '\'' | '"' | '`'
    )
}
pub fn text_check_digit(ch: char) -> bool {
    ch.is_ascii_digit()
}
pub fn text_check_identifier(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}
pub fn text_check_identifier_nodigit(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}
pub fn text_check_identifier_unicode(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}
pub fn text_check_identifier_nodigit_unicode(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}
pub fn text_check_whitespace(ch: char) -> bool {
    ch == ' ' || ch == '\t'
}
/// Byte index of the start of the identifier containing/before `i`.
pub fn text_find_identifier_start(s: &str, i: usize) -> usize {
    let mut start = i.min(s.len());
    while start > 0 {
        let prev = prev_char_boundary(s, start);
        let c = s[prev..start].chars().next().unwrap();
        if text_check_identifier_unicode(c) {
            start = prev;
        } else {
            break;
        }
    }
    start
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_buf_cleanup_and_round_trip() {
        let t = Text::from_buffer("t", b"hello\x01 world\nsecond\xe9line\n");
        assert_eq!(t.lines.len(), 3);
        assert_eq!(t.lines[0], "hello world");
        assert_eq!(t.lines[1], "second\u{e9}line");
        assert_eq!(t.to_buf(), "hello world\nsecond\u{e9}line\n");
        let empty = Text::from_buffer("e", b"");
        assert_eq!(empty.lines, vec!["".to_string()]);
    }

    #[test]
    fn editing_flow() {
        let mut t = Text::from_buffer("t", b"hello world");
        t.move_eof(false);
        t.add_char('!');
        assert_eq!(t.to_buf(), "hello world!");
        t.backspace_word();
        assert_eq!(t.to_buf(), "hello ");
        t.insert_buf("brave\nnew world");
        assert_eq!(t.to_buf(), "hello brave\nnew world");
        t.sel_all();
        assert_eq!(t.sel_to_buf(), "hello brave\nnew world");
        t.delete_sel();
        assert_eq!(t.to_buf(), "");
        assert!(t.is_dirty());
    }

    #[test]
    fn movement_and_selection() {
        let mut t = Text::from_buffer("t", b"abc\ndefgh\nij");
        t.move_to(0, 2, false);
        t.move_down(false);
        assert_eq!(t.cur, Cursor::new(1, 2));
        t.move_down(false);
        assert_eq!(t.cur, Cursor::new(2, 2));
        t.move_right(true);
        assert_eq!(t.sel, Cursor::new(2, 2)); // at line end, stays? sel extends from cur
        t.move_bof(false);
        t.jump_right(false, false);
        assert_eq!(t.cur.ch, 3);
    }

    #[test]
    fn comment_indent_move_lines() {
        let mut t = Text::from_buffer("t", b"one\n\ntwo");
        t.flags |= TXT_TABSTOSPACES;
        t.sel_all();
        t.comment("# ");
        assert_eq!(t.lines[0], "# one");
        assert_eq!(t.lines[1], ""); // blank skipped with selection
        assert_eq!(t.lines[2], "# two");
        t.sel_all();
        assert!(t.uncomment("# "));
        assert_eq!(t.lines[0], "one");
        t.move_to(0, 0, false);
        t.move_lines(TXT_MOVE_LINE_DOWN);
        assert_eq!(t.lines[0], "");
        assert_eq!(t.lines[1], "one");
        t.sel_all();
        t.indent();
        assert_eq!(t.lines[1], "    one");
        t.sel_all();
        assert!(t.unindent());
        assert_eq!(t.lines[1], "one");
    }

    #[test]
    fn find_and_classify() {
        let mut t = Text::from_buffer("t", b"foo bar Foo");
        assert!(t.find_string("foo", false, false));
        assert_eq!(t.sel_to_buf(), "foo");
        assert!(t.find_string("foo", true, false));
        assert_eq!(t.sel_to_buf(), "Foo");
        assert!(!t.find_string("zzz", true, true));
        assert_eq!(text_check_bracket('('), 1);
        assert_eq!(text_check_bracket(']'), -1);
        assert!(text_check_identifier_nodigit('_'));
        assert!(!text_check_identifier_nodigit('3'));
        assert_eq!(text_find_identifier_start("foo bar_baz", 11), 4);
    }

    #[test]
    fn tab_handling() {
        let mut t = Text::from_buffer("t", b"");
        t.flags |= TXT_TABSTOSPACES;
        t.add_char('\t');
        assert_eq!(t.to_buf(), "    ");
        t.backspace_char();
        assert_eq!(t.to_buf(), "");
        assert_eq!(calc_tab_left("    x", 4), 4);
        assert_eq!(column_with_tabs("\tx", 1), 4);
    }
}
