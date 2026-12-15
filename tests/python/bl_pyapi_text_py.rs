//! Rust port of upstream Blender test `tests/python/bl_pyapi_text.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_text.py";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: live bpy.data.texts omitted; Text data-block modelled in memory";
/// Stand-in `bpy.types.Text`: region access by (line, char), negative char =
/// end of line, out-of-range coordinates clamp to the document.
#[derive(Clone, Debug)]
pub struct Text { pub name: String, lines: Vec<String> }
impl Text {
    pub fn new(name: &str) -> Self { Self { name: name.into(), lines: vec![String::new()] } }
    pub fn as_string(&self) -> String { self.lines.join("\n") }
    pub fn clear(&mut self) { self.lines = vec![String::new()]; }
    pub fn write(&mut self, s: &str) {
        let combined = if self.as_string().is_empty() { s.to_string() } else { format!("{}{s}", self.as_string()) };
        self.lines = combined.split('\n').map(str::to_string).collect();
    }
    fn offset(&self, line: i64, ch: i64) -> usize {
        if line < 0 { return 0; }
        if line as usize >= self.lines.len() { return self.as_string().len(); }
        let line = line as usize;
        let len = self.lines[line].chars().count() as i64;
        let ch = if ch < 0 { len } else { ch.min(len) } as usize;
        let mut off = 0;
        for l in &self.lines[..line] { off += l.len() + 1; }
        off + self.lines[line].char_indices().nth(ch).map_or(self.lines[line].len(), |(i, _)| i)
    }
    pub fn region_as_string(&self, range: ((i64, i64), (i64, i64))) -> String {
        let s = self.as_string();
        let (a, b) = (self.offset(range.0.0, range.0.1), self.offset(range.1.0, range.1.1));
        s[a.min(b)..a.max(b)].to_string()
    }
    pub fn region_from_string(&mut self, replacement: &str, range: ((i64, i64), (i64, i64))) {
        let s = self.as_string();
        let (a, b) = (self.offset(range.0.0, range.0.1), self.offset(range.1.0, range.1.1));
        let (a, b) = (a.min(b), a.max(b));
        let combined = format!("{}{replacement}{}", &s[..a], &s[b..]);
        self.lines = combined.split('\n').map(str::to_string).collect();
    }
}
#[derive(Default, Debug)]
pub struct Texts { items: Vec<Text> }
impl Texts {
    pub fn new(&mut self, name: &str) -> usize { self.items.push(Text::new(name)); self.items.len() - 1 }
    pub fn remove(&mut self, i: usize) { self.items.remove(i); }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn get_mut(&mut self, i: usize) -> &mut Text { &mut self.items[i] }
}
#[cfg(test)]
mod tests {
    use super::*;
    const TMP: &str = "Line 1: Test line 1\nLine 2: test line 2\nLine 3: test line 3";
    fn set_up() -> (Texts, usize) { let mut t = Texts::default(); let i = t.new("test_text"); (t, i) }
    #[test] fn test_text_new() {
        let (mut texts, i) = set_up();
        assert_eq!(texts.len(), 1);
        assert_eq!(texts.get_mut(i).name, "test_text");
        assert_eq!(texts.get_mut(i).as_string(), "");
        texts.remove(i); assert!(texts.is_empty()); // tearDown
    }
    #[test] fn test_text_clear() {
        let (mut texts, i) = set_up();
        texts.get_mut(i).clear();
        assert_eq!(texts.get_mut(i).as_string(), "");
    }
    #[test] fn test_text_fill() {
        let (mut texts, i) = set_up();
        texts.get_mut(i).write(TMP);
        assert_eq!(texts.get_mut(i).as_string(), TMP);
    }
    #[test] fn test_text_region_as_string() {
        let (mut texts, i) = set_up();
        texts.get_mut(i).write(TMP);
        assert_eq!(texts.get_mut(i).region_as_string(((1, 0), (1, -1))), "Line 2: test line 2");
        assert_eq!(texts.get_mut(i).region_as_string(((-10000, -10000), (10000, 10000))), TMP);
    }
    #[test] fn test_text_region_from_string() {
        let (mut texts, i) = set_up();
        texts.get_mut(i).write(TMP);
        texts.get_mut(i).region_from_string("line 2", ((1, 0), (1, -1)));
        assert_eq!(texts.get_mut(i).as_string(), TMP.replace("Line 2: test line 2", "line 2"));
        texts.get_mut(i).region_from_string("New Text", ((-10000, -10000), (10000, 10000)));
        assert_eq!(texts.get_mut(i).as_string(), "New Text");
    }
}
