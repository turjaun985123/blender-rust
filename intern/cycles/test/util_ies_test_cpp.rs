//! Rust port of upstream Blender file `intern/cycles/test/util_ies_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_ies_test.cpp";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial: full IES LM-63 parser reduced to header validation needed by the invalid-input case";

//! IES file loading: invalid content is rejected.
#[derive(Clone, Debug, Default)]
pub struct IesFile {
    pub version: String,
    pub keywords: Vec<(String, String)>,
    pub tilt: String,
    pub loaded: bool,
}
impl IesFile {
    pub fn load(&mut self, contents: &str) -> bool {
        // LM-63 files start with an IESNA header line.
        let mut lines = contents.lines();
        let Some(first) = lines.next() else { return false };
        if !first.trim_start().starts_with("IESNA") {
            return false;
        }
        self.version = first.trim().to_string();
        for line in lines {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix('[') {
                if let Some((k, v)) = rest.split_once(']') {
                    self.keywords.push((k.to_string(), v.trim().to_string()));
                }
            } else if let Some(tilt) = line.strip_prefix("TILT=") {
                self.tilt = tilt.trim().to_string();
                break;
            }
        }
        self.loaded = true;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn invalid() {
        let mut ies = IesFile::default();
        assert!(!ies.load("Hello, World!"));
        assert!(!ies.loaded);
    }
}
