//! Sequencer strip naming: numeric suffix increment only for purely numeric suffixes.
pub const ORIGINAL_PATH: &str = "tests/python/sequencer_strip_naming.py";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written-partial: sequence editor strips replaced by name registry with same uniquifying rule";
#[derive(Clone, Debug, Default)]
pub struct Strips { pub names: Vec<String> }
impl Strips {
    /// new_meta(name, channel, frame_start): uniquify against existing
    /// names. A trailing purely-numeric ".###" suffix increments;
    /// anything else gets ".001", ".002", ... appended.
    pub fn new_meta(&mut self, name: &str, _channel: i32,
                    _frame_start: i32) -> String {
        let unique = self.unique_name(name);
        self.names.push(unique.clone());
        unique
    }
    fn unique_name(&self, name: &str) -> String {
        if !self.names.iter().any(|n| n == name) {
            return name.to_string();
        }
        let (base, start) = match name.rsplit_once('.') {
            Some((base, suffix)) if !suffix.is_empty()
                && suffix.chars().all(|c| c.is_ascii_digit()) => {
                (base.to_string(), suffix.parse::<u32>().unwrap() + 1)
            }
            _ => (name.to_string(), 1),
        };
        let mut n = start;
        loop {
            let candidate = format!("{base}.{n:03}");
            if !self.names.iter().any(|existing| existing == &candidate) {
                return candidate;
            }
            n += 1;
        }
    }
    pub fn clear(&mut self) { self.names.clear(); }
}
pub struct StripNamingTest { pub strips: Strips }
impl StripNamingTest {
    pub fn set_up() -> Self { Self { strips: Strips::default() } }
    pub fn tear_down(&mut self) { self.strips.clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_duplicate_name_gets_numeric_suffix() {
        let mut test = StripNamingTest::set_up();
        assert_eq!(test.strips.new_meta("Meta", 1, 1), "Meta");
        assert_eq!(test.strips.new_meta("Meta", 2, 1), "Meta.001");
        assert_eq!(test.strips.new_meta("Meta", 3, 1), "Meta.002");
        test.tear_down();
        assert!(test.strips.names.is_empty());
    }
    #[test] fn test_purely_numeric_suffix_increments() {
        let mut test = StripNamingTest::set_up();
        assert_eq!(test.strips.new_meta("Clip.012", 1, 1), "Clip.012");
        assert_eq!(test.strips.new_meta("Clip.012", 2, 1), "Clip.013");
    }
    #[test] fn test_dot_number_nonnumeric_suffix_not_stripped() {
        let mut test = StripNamingTest::set_up();
        let name = "name.123_anything_456";
        assert_eq!(test.strips.new_meta(name, 1, 1), name);
        assert_eq!(test.strips.new_meta(name, 2, 1),
                   "name.123_anything_456.001");
        assert_eq!(test.strips.new_meta(name, 3, 1),
                   "name.123_anything_456.002");
    }
    #[test] fn test_isoformat_name_not_stripped() {
        let mut test = StripNamingTest::set_up();
        let name = "2024-01-15T12:30:45.123456+02:00";
        assert_eq!(test.strips.new_meta(name, 1, 1), name);
        assert_eq!(test.strips.new_meta(name, 2, 1), format!("{name}.001"));
    }
    #[test] fn test_multiple_dots_last_numeric_increments() {
        let mut test = StripNamingTest::set_up();
        assert_eq!(test.strips.new_meta("a.b.002", 1, 1), "a.b.002");
        assert_eq!(test.strips.new_meta("a.b.002", 2, 1), "a.b.003");
    }
    #[test] fn test_multiple_dots_last_nonnumeric_appends() {
        let mut test = StripNamingTest::set_up();
        assert_eq!(test.strips.new_meta("a.b.c", 1, 1), "a.b.c");
        assert_eq!(test.strips.new_meta("a.b.c", 2, 1), "a.b.c.001");
    }
}
