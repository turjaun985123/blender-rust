//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_text.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Text datablock editing operations (cursor/selection/indent/find).
//! Omissions: file I/O, undo buffer storage and DNA Text; the editing
//! model over lines is implemented.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_text.h";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug, Default)]
pub struct TextLine { pub line: String }
#[derive(Clone, Debug)]
pub struct Text {
    pub name: String, pub lines: Vec<TextLine>,
    pub cur_line: usize, pub cur_char: usize,
    pub sel_line: usize, pub sel_char: usize,
    pub filepath: String, pub modified: bool,
}
impl Default for Text {
    fn default() -> Self { Self { name: String::new(), lines: vec![TextLine::default()],
        cur_line: 0, cur_char: 0, sel_line: 0, sel_char: 0,
        filepath: String::new(), modified: false } }
}
pub const TXT_MOVE_LINE_UP: i32 = -1;
pub const TXT_MOVE_LINE_DOWN: i32 = 1;
impl Text {
    pub fn new(name: &str) -> Self { Self { name: name.into(), ..Default::default() } }
    pub fn clear(&mut self) { self.lines = vec![TextLine::default()];
        self.cur_line = 0; self.cur_char = 0; self.sel_line = 0; self.sel_char = 0; }
    pub fn write(&mut self, s: &str) {
        self.clear();
        self.lines = s.split('\n').map(|l| TextLine { line: l.into() }).collect();
        if self.lines.is_empty() { self.lines.push(TextLine::default()); }
    }
    pub fn to_buf(&self) -> String {
        self.lines.iter().map(|l| l.line.as_str()).collect::<Vec<_>>().join("\n")
    }
    pub fn has_sel(&self) -> bool {
        self.cur_line != self.sel_line || self.cur_char != self.sel_char
    }
    fn order(&self) -> ((usize, usize), (usize, usize)) {
        let a = (self.cur_line, self.cur_char); let b = (self.sel_line, self.sel_char);
        if a <= b { (a, b) } else { (b, a) }
    }
    pub fn sel_to_buf(&self) -> String {
        let ((sl, sc), (el, ec)) = self.order();
        if sl == el { return self.lines[sl].line.chars().skip(sc).take(ec - sc).collect(); }
        let mut out: String = self.lines[sl].line.chars().skip(sc).collect();
        for l in sl + 1..el { out.push('\n'); out.push_str(&self.lines[l].line); }
        out.push('\n');
        out.extend(self.lines[el].line.chars().take(ec));
        out
    }
    pub fn move_up(&mut self, sel: bool) { if self.cur_line > 0 { self.cur_line -= 1; } self.finish_move(sel); }
    pub fn move_down(&mut self, sel: bool) {
        if self.cur_line + 1 < self.lines.len() { self.cur_line += 1; } self.finish_move(sel);
    }
    pub fn move_left(&mut self, sel: bool) {
        if self.cur_char > 0 { self.cur_char -= 1; }
        else if self.cur_line > 0 { self.cur_line -= 1;
            self.cur_char = self.lines[self.cur_line].line.chars().count(); }
        self.finish_move(sel);
    }
    pub fn move_right(&mut self, sel: bool) {
        let len = self.lines[self.cur_line].line.chars().count();
        if self.cur_char < len { self.cur_char += 1; }
        else if self.cur_line + 1 < self.lines.len() { self.cur_line += 1; self.cur_char = 0; }
        self.finish_move(sel);
    }
    fn finish_move(&mut self, sel: bool) {
        let len = self.lines[self.cur_line].line.chars().count();
        self.cur_char = self.cur_char.min(len);
        if !sel { self.sel_line = self.cur_line; self.sel_char = self.cur_char; }
    }
    pub fn move_bof(&mut self, sel: bool) { self.cur_line = 0; self.cur_char = 0; self.finish_move(sel); }
    pub fn move_eof(&mut self, sel: bool) {
        self.cur_line = self.lines.len() - 1;
        self.cur_char = self.lines[self.cur_line].line.chars().count();
        self.finish_move(sel);
    }
    pub fn move_bol(&mut self, sel: bool) { self.cur_char = 0; self.finish_move(sel); }
    pub fn move_eol(&mut self, sel: bool) {
        self.cur_char = self.lines[self.cur_line].line.chars().count(); self.finish_move(sel);
    }
    pub fn move_to(&mut self, line: usize, ch: usize, sel: bool) {
        self.cur_line = line.min(self.lines.len() - 1); self.cur_char = ch; self.finish_move(sel);
    }
    pub fn sel_all(&mut self) {
        self.sel_line = 0; self.sel_char = 0; self.move_eof(true);
    }
    pub fn sel_clear(&mut self) { self.sel_line = self.cur_line; self.sel_char = self.cur_char; }
    pub fn sel_line(&mut self) {
        self.sel_line = self.cur_line; self.sel_char = 0; self.move_eol(true);
    }
    pub fn delete_selected(&mut self) {
        if !self.has_sel() { return; }
        let ((sl, sc), (el, ec)) = self.order();
        let head: String = self.lines[sl].line.chars().take(sc).collect();
        let tail: String = self.lines[el].line.chars().skip(ec).collect();
        self.lines[sl].line = head + &tail;
        self.lines.drain(sl + 1..=el);
        self.cur_line = sl; self.cur_char = sc; self.sel_clear(); self.modified = true;
    }
    pub fn add_char(&mut self, ch: char) -> bool {
        self.delete_selected();
        if ch == '\n' { self.split_curline(); return true; }
        let line = &mut self.lines[self.cur_line].line;
        let byte = line.char_indices().nth(self.cur_char).map(|(b, _)| b).unwrap_or(line.len());
        line.insert(byte, ch);
        self.cur_char += 1; self.sel_clear(); self.modified = true; true
    }
    pub fn split_curline(&mut self) {
        let tail: String = self.lines[self.cur_line].line.chars().skip(self.cur_char).collect();
        let head: String = self.lines[self.cur_line].line.chars().take(self.cur_char).collect();
        self.lines[self.cur_line].line = head;
        self.lines.insert(self.cur_line + 1, TextLine { line: tail });
        self.cur_line += 1; self.cur_char = 0; self.sel_clear(); self.modified = true;
    }
    pub fn backspace_char(&mut self) {
        if self.has_sel() { self.delete_selected(); return; }
        if self.cur_char == 0 && self.cur_line > 0 {
            let tail = self.lines.remove(self.cur_line).line;
            self.cur_line -= 1;
            self.cur_char = self.lines[self.cur_line].line.chars().count();
            self.lines[self.cur_line].line.push_str(&tail);
        } else if self.cur_char > 0 {
            self.move_left(false);
            let line = &mut self.lines[self.cur_line].line;
            if let Some((b, _)) = line.char_indices().nth(self.cur_char) { line.remove(b); }
        }
        self.sel_clear(); self.modified = true;
    }
    pub fn delete_char(&mut self) {
        if self.has_sel() { self.delete_selected(); return; }
        let len = self.lines[self.cur_line].line.chars().count();
        if self.cur_char < len {
            let line = &mut self.lines[self.cur_line].line;
            if let Some((b, _)) = line.char_indices().nth(self.cur_char) { line.remove(b); }
        } else if self.cur_line + 1 < self.lines.len() {
            let tail = self.lines.remove(self.cur_line + 1).line;
            self.lines[self.cur_line].line.push_str(&tail);
        }
        self.modified = true;
    }
    pub fn find_string(&mut self, find: &str, wrap: bool, match_case: bool) -> bool {
        let hay = self.to_buf();
        let (h, n) = if match_case { (hay.clone(), find.to_string()) }
            else { (hay.to_lowercase(), find.to_lowercase()) };
        let start: usize = self.lines[..self.cur_line].iter()
            .map(|l| l.line.chars().count() + 1).sum::<usize>() + self.cur_char;
        let byte_start = h.char_indices().nth(start).map(|(b, _)| b).unwrap_or(h.len());
        let found = h[byte_start..].find(&n).map(|o| byte_start + o)
            .or_else(|| if wrap { h.find(&n) } else { None });
        match found {
            Some(byte) => {
                let chars = h[..byte].chars().count();
                let mut acc = 0;
                for (i, l) in self.lines.iter().enumerate() {
                    let len = l.line.chars().count();
                    if chars <= acc + len { self.sel_line = i; self.sel_char = chars - acc;
                        self.cur_line = i; self.cur_char = self.sel_char + find.chars().count();
                        return true; }
                    acc += len + 1;
                }
                false
            }
            None => false,
        }
    }
    pub fn indent(&mut self) {
        let ((sl, _), (el, _)) = self.order();
        for l in sl..=el { self.lines[l].line.insert(0, '\t'); }
        self.modified = true;
    }
    pub fn unindent(&mut self) -> bool {
        let ((sl, _), (el, _)) = self.order();
        let mut done = false;
        for l in sl..=el {
            if self.lines[l].line.starts_with('\t') { self.lines[l].line.remove(0); done = true; }
            else if self.lines[l].line.starts_with("    ") {
                self.lines[l].line.drain(..4); done = true;
            }
        }
        self.modified |= done; done
    }
    pub fn comment(&mut self, prefix: &str) {
        let ((sl, _), (el, _)) = self.order();
        for l in sl..=el { self.lines[l].line.insert_str(0, prefix); }
        self.modified = true;
    }
    pub fn uncomment(&mut self, prefix: &str) -> bool {
        let ((sl, _), (el, _)) = self.order();
        let mut done = false;
        for l in sl..=el {
            if self.lines[l].line.starts_with(prefix) {
                self.lines[l].line.drain(..prefix.len()); done = true;
            }
        }
        self.modified |= done; done
    }
    pub fn move_lines(&mut self, direction: i32) {
        let ((sl, _), (el, _)) = self.order();
        if direction == TXT_MOVE_LINE_UP && sl > 0 {
            let block: Vec<TextLine> = self.lines.drain(sl..=el).collect();
            for (i, l) in block.into_iter().enumerate() { self.lines.insert(sl - 1 + i, l); }
            self.cur_line -= 1; self.sel_line -= 1;
        } else if direction == TXT_MOVE_LINE_DOWN && el + 1 < self.lines.len() {
            let block: Vec<TextLine> = self.lines.drain(sl..=el).collect();
            for (i, l) in block.into_iter().enumerate() { self.lines.insert(sl + 1 + i, l); }
            self.cur_line += 1; self.sel_line += 1;
        }
        self.modified = true;
    }
    pub fn duplicate_line(&mut self) {
        let line = self.lines[self.cur_line].clone();
        self.lines.insert(self.cur_line + 1, line);
        self.modified = true;
    }
    pub fn cursor_is_line_start(&self) -> bool { self.cur_char == 0 }
    pub fn cursor_is_line_end(&self) -> bool {
        self.cur_char >= self.lines[self.cur_line].line.chars().count()
    }
}
pub fn get_span(from: usize, to: usize) -> i32 { to as i32 - from as i32 }
pub fn calc_tab_left(line: &str, ch: usize, tab_width: usize) -> usize {
    let _ = line; ch - ch % tab_width.max(1)
}
pub fn calc_tab_right(line: &str, ch: usize, tab_width: usize) -> usize {
    let _ = line; ch + tab_width.max(1) - ch % tab_width.max(1)
}
pub fn check_bracket(ch: char) -> i32 {
    match ch { '(' | '[' | '{' => 1, ')' | ']' | '}' => -1, _ => 0 }
}
pub fn check_delim(ch: char) -> bool { "()[]{}<>,.;:+-*/%=!&|^~".contains(ch) }
pub fn check_digit(ch: char) -> bool { ch.is_ascii_digit() }
pub fn check_identifier(ch: char) -> bool { ch == '_' || ch.is_alphanumeric() }
pub fn check_identifier_nodigit(ch: char) -> bool { ch == '_' || ch.is_alphabetic() }
pub fn check_whitespace(ch: char) -> bool { ch == ' ' || ch == '\t' }
pub fn find_identifier_start(s: &str, i: usize) -> usize {
    let chars: Vec<char> = s.chars().collect();
    let mut start = i.min(chars.len());
    while start > 0 && check_identifier(chars[start - 1]) { start -= 1; }
    start
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn editing() {
        let mut t = Text::new("t");
        t.write("hello\nworld");
        t.move_eof(false);
        for c in "!".chars() { t.add_char(c); }
        assert_eq!(t.to_buf(), "hello\nworld!");
        t.move_bof(false);
        assert!(t.find_string("world", true, true));
        assert_eq!(t.sel_to_buf(), "world");
        t.delete_selected();
        assert_eq!(t.to_buf(), "hello\n!");
    }
}
