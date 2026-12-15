//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/utility_io.cpp`.
//! Upstream commit: 7d892b4e. EatSpace with # and // /* */ comments, Eat/EatWord/EatEnd.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/utility_io.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 209;
/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct IoError { pub type_nr: i32, pub description: &'static str }
fn err(type_nr: i32, description: &'static str) -> IoError {
    IoError { type_nr, description } }

#[derive(Clone, Debug)]
pub struct Scanner {
    pub data: Vec<u8>, pub pos: usize, pub putback: Option<u8>,
}
impl Scanner {
    pub fn new(s: &str) -> Self {
        Self { data: s.as_bytes().to_vec(), pos: 0, putback: None } }
    pub fn get(&mut self) -> Option<u8> {
        if let Some(c) = self.putback.take() { return Some(c); }
        let c = self.data.get(self.pos).cloned();
        if c.is_some() { self.pos += 1; }
        c }
    pub fn putback(&mut self, c: u8) { self.putback = Some(c); }
    fn check(&self) -> Result<(), IoError> {
        // _check_istream: throws only when stream is bad AND at eof.
        if self.putback.is_none() && self.pos >= self.data.len() {
            Err(err(1, "Error while reading stream"))
        } else { Ok(()) } }
    fn eat_until_end_of_line(&mut self, count: &mut usize)
        -> Result<u8, IoError> {
        loop {
            let ch = self.get().ok_or_else(||
                err(1, "Error while reading stream"))?;
            *count += 1;
            if ch == b'\n' { return Ok(ch); }
            self.check()?;
        } }
    fn eat_until_end_of_comment(&mut self, count: &mut usize)
        -> Result<u8, IoError> {
        let mut prev = 0u8;
        loop {
            let ch = self.get().ok_or_else(||
                err(1, "Error while reading stream"))?;
            *count += 1;
            if prev == b'*' && ch == b'/' { break; }
            prev = ch;
            self.check()?;
        }
        self.get().ok_or_else(|| err(1, "Error while reading stream")) }
    /// Skip space/tab/newline and comments; return first other char
    /// and how many whitespace chars were eaten.
    pub fn eat_space(&mut self) -> Result<(u8, usize), IoError> {
        let mut count: i64 = -1;
        loop {
            self.check()?;
            let mut ch = self.get().ok_or_else(||
                err(1, "Error while reading stream"))?;
            count += 1;
            if ch == b'#' {
                let mut c = count as usize;
                ch = self.eat_until_end_of_line(&mut c)?;
                count = c as i64;
            }
            if ch == b'/' {
                let next = self.get().ok_or_else(||
                    err(1, "Error while reading stream"))?;
                if next == b'/' {
                    let mut c = count as usize;
                    ch = self.eat_until_end_of_line(&mut c)?;
                    count = c as i64;
                } else if next == b'*' {
                    let mut c = count as usize;
                    ch = self.eat_until_end_of_comment(&mut c)?;
                    count = c as i64;
                } else {
                    self.putback(next);
                    ch = b'/';
                }
            }
            if ch != b' ' && ch != b'\n' && ch != b'\t' {
                return Ok((ch, count.max(0) as usize));
            }
        } }
    /// Eat whitespace, expect delim, eat trailing whitespace (put back
    /// the first non-space char).
    pub fn eat(&mut self, delim: u8) -> Result<(), IoError> {
        let (ch, _) = self.eat_space()?;
        if ch != delim {
            return Err(err(2, "Expected Delimiter not encountered")); }
        let (ch, _) = self.eat_space()?;
        self.putback(ch);
        Ok(()) }
    pub fn eat_end(&mut self, delim: u8) -> Result<(), IoError> {
        let (ch, _) = self.eat_space()?;
        if ch != delim {
            return Err(err(2, "Expected Delimiter not encountered")); }
        Ok(()) }
    /// Match a description word case-insensitively; each space in the
    /// description requires at least one whitespace char.
    pub fn eat_word_desc(&mut self, descript: &str) -> Result<(), IoError> {
        let (ch, _) = self.eat_space()?;
        self.putback(ch);
        for p in descript.bytes() {
            let chdescr = p.to_ascii_uppercase();
            if chdescr == b' ' {
                let (ch, count) = self.eat_space()?;
                self.putback(ch);
                if count == 0 {
                    return Err(err(3,
                        "Expected space,tab or newline not encountered")); }
            } else {
                let ch = self.get().ok_or_else(||
                    err(1, "Error while reading stream"))?;
                if chdescr != ch.to_ascii_uppercase() {
                    return Err(err(4, "Unexpected character")); }
            }
        }
        Ok(()) }
    /// Read an uppercased word up to a delimiter or whitespace.
    pub fn eat_word(&mut self, delim: &[u8], maxsize: usize)
        -> Result<String, IoError> {
        let (mut ch, _) = self.eat_space()?;
        let mut storage = String::new();
        let mut size = 0usize;
        let mut count = 0usize;
        while count == 0 && !delim.contains(&ch) {
            storage.push(ch.to_ascii_uppercase() as char);
            if size == maxsize {
                return Err(err(5,
                    "Word that is read out of stream is bigger than maxsize")); }
            size += 1;
            let (next, c) = self.eat_space()?;
            ch = next; count = c;
        }
        self.putback(ch);
        Ok(storage) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn eat_delim_and_comments() {
        let mut s = Scanner::new("  # comment\n [ 1 ]");
        assert!(s.eat(b'[').is_ok());
        let mut s2 = Scanner::new("/* x */ ZERO");
        assert_eq!(s2.eat_word(b"[]", 10).unwrap(), "ZERO");
        let mut s3 = Scanner::new("x");
        assert_eq!(s3.eat(b'[').unwrap_err().type_nr, 2);
    }
    #[test] fn eat_description() {
        let mut s = Scanner::new("euler zyx");
        assert!(s.eat_word_desc("EULER ZYX").is_ok());
    }
}
