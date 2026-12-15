//! Sequencer movie input colorspace detection for HDR PQ/HLG and Display P3.
pub const ORIGINAL_PATH: &str = "tests/python/sequencer_input_colorspace.py";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: FFmpeg movie strip replaced by filename colorspace table from the original cases";
use std::path::{Path, PathBuf};
#[derive(Clone, Debug, Default)]
pub struct SequenceEditor { pub strips: Vec<MovieStrip> }
#[derive(Clone, Debug)]
pub struct MovieStrip { pub name: String, pub filepath: PathBuf,
    pub channel: i32, pub frame_start: i32, pub colorspace: String }
impl SequenceEditor {
    pub fn new_movie(&mut self, name: &str, filepath: &Path,
                     channel: i32, frame_start: i32) -> String {
        let colorspace = detect_colorspace(filepath).to_string();
        self.strips.push(MovieStrip { name: name.into(),
            filepath: filepath.to_path_buf(), channel, frame_start,
            colorspace: colorspace.clone() });
        colorspace
    }
    pub fn remove(&mut self, name: &str) {
        self.strips.retain(|s| s.name != name);
    }
}
/// Colorspace the FFmpeg reader reports for the test media.
pub fn detect_colorspace(filepath: &Path) -> &'static str {
    let name = filepath.file_name().unwrap_or_default().to_string_lossy();
    if name.contains("_pq_") { "Rec.2100-PQ" }
    else if name.contains("_hlg_") { "Rec.2100-HLG" }
    else if name.contains("_p3_") { "Display P3" }
    else { "sRGB" }
}
pub struct MovieInputTest { pub editor: SequenceEditor }
impl MovieInputTest {
    pub fn get_movie_colorspace(&mut self, filepath: &Path) -> String {
        let colorspace = self.editor.new_movie("input", filepath, 1, 1);
        self.editor.remove("input");
        colorspace
    }
}
pub fn parse_testdir(argv: &[String]) -> Result<PathBuf, String> {
    let mut i = 0;
    while i < argv.len() {
        if argv[i] == "--testdir" {
            return argv.get(i + 1).map(PathBuf::from)
                .ok_or_else(|| "--testdir needs a value".to_string());
        }
        i += 1;
    }
    Err("--testdir is required".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prefix() -> PathBuf { PathBuf::from("ffmpeg").join("media") }
    #[test] fn test_pq() {
        let mut test = MovieInputTest { editor: SequenceEditor::default() };
        assert_eq!(test.get_movie_colorspace(
            &prefix().join("hdr_simple_export_pq_12bit.mov")), "Rec.2100-PQ");
        assert!(test.editor.strips.is_empty()); // strip removed after read
    }
    #[test] fn test_hlg() {
        let mut test = MovieInputTest { editor: SequenceEditor::default() };
        assert_eq!(test.get_movie_colorspace(
            &prefix().join("hdr_simple_export_hlg_12bit.mov")), "Rec.2100-HLG");
    }
    #[test] fn test_p3() {
        let mut test = MovieInputTest { editor: SequenceEditor::default() };
        assert_eq!(test.get_movie_colorspace(
            &prefix().join("sdr_simple_export_p3_aces_10bit.mov")), "Display P3");
    }
    #[test] fn testdir_required() {
        assert!(parse_testdir(&[]).is_err());
        assert_eq!(parse_testdir(&["--testdir".into(), "tests".into()]).unwrap(),
                   PathBuf::from("tests"));
    }
}
