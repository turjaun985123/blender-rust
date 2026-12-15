//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bake_items_paths.hh` (commit 7d892b4e).
//! On-disk paths and file naming for baked frames.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bake_items_paths.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: SubFrame duplicated as frame+subframe; meta-file scan uses std::fs";

use std::path::Path;
/// Frame with sub-frame fraction (duplicated minimal `SubFrame`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubFrame { pub frame: i32, pub subframe: f32 }
impl SubFrame {
    pub fn new(frame: i32, subframe: f32) -> Self { Self { frame, subframe } }
    pub fn as_float(&self) -> f32 { self.frame as f32 + self.subframe }
}
/// One meta file found in a bake meta directory.
#[derive(Clone, Debug, PartialEq)]
pub struct MetaFile { pub frame: SubFrame, pub path: String }
/// Directory layout of a bake on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BakePath {
    /// Directory containing the meta data per frame.
    pub meta_dir: String,
    /// Directory containing the binary data; may be shared between
    /// multiple bakes to reduce memory consumption.
    pub blobs_dir: String,
    /// Folder allowed to be deleted with the bake when it contains
    /// nothing else; typically contains the meta and blob directories.
    pub bake_dir: Option<String>,
}
impl BakePath {
    pub fn from_single_root(root_dir: &str) -> Self {
        let root = root_dir.trim_end_matches('/');
        Self {
            meta_dir: format!("{root}/meta"),
            blobs_dir: format!("{root}/blobs"),
            bake_dir: Some(root.to_owned()),
        }
    }
}
/// File name for a frame's meta file, e.g. `000123_500.meta` for
/// frame 123.5 (subframe in thousandths).
pub fn frame_to_file_name(frame: &SubFrame) -> String {
    let milli = (frame.subframe * 1000.0).round() as i32;
    format!("{:06}_{:03}.meta", frame.frame, milli)
}
pub fn file_name_to_frame(file_name: &str) -> Option<SubFrame> {
    let stem = Path::new(file_name).file_stem()?.to_str()?;
    let (frame, milli) = stem.split_once('_')?;
    Some(SubFrame::new(frame.parse().ok()?, milli.parse::<i32>().ok()? as f32 / 1000.0))
}
/// List meta files in `meta_dir`, sorted by frame. Unreadable
/// directories and unparsable names are skipped.
pub fn find_sorted_meta_files(meta_dir: &str) -> Vec<MetaFile> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(meta_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(frame) = file_name_to_frame(&name) {
                out.push(MetaFile { frame, path: entry.path().to_string_lossy().into_owned() });
            }
        }
    }
    out.sort_by(|a, b| a.frame.as_float().total_cmp(&b.frame.as_float()));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn naming_round_trip() {
        let name = frame_to_file_name(&SubFrame::new(123, 0.5));
        assert_eq!(name, "000123_500.meta");
        assert_eq!(file_name_to_frame(&name), Some(SubFrame::new(123, 0.5)));
        assert_eq!(file_name_to_frame("readme.txt"), None);
        let path = BakePath::from_single_root("/tmp/bake/");
        assert_eq!(path.meta_dir, "/tmp/bake/meta");
        assert!(find_sorted_meta_files("/nonexistent-dir-xyz").is_empty());
    }
}
