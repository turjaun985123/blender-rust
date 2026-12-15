//! Rust port of upstream Blender file `source/blender/blendthumb/src/blender_thumbnailer.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/src/blender_thumbnailer.cc";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written-partial: file open/read/write/close recorded as actions; extraction and PNG encoding live in sibling modules";


use std::path::PathBuf;

// ThumbStatus codes mirror blendthumb.hh.
pub const BT_OK: i32 = 0;
pub const BT_FILE_ERR: i32 = 1;
pub const BT_ERROR: i32 = 9;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    OpenRead { path: PathBuf },                 // BLI_open(O_BINARY|O_RDONLY)
    NewFileReader,                              // BLI_filereader_new_file (owns fd)
    CloseFd,
    ExtractThumb,                               // blendthumb_create_thumb_from_file
    OpenWriteTrunc { path: PathBuf, mode: u32 }, // O_WRONLY|O_CREAT|O_TRUNC, 0666
    CreatePngData,                              // blendthumb_create_png_data_from_thumb
    WriteAll { len: usize },
    CloseDst,
    PrintUsage,
}

/// Outcome of each host step, fed back to drive the same control flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step { Ok, Fail, Status(i32), PngLen(Option<usize>), Wrote(usize) }

/// State machine for extract_png_from_blend_file: returns next action or final status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flow { Act(Action), Done(i32) }

pub struct ExtractFlow { src: PathBuf, dst: PathBuf, stage: u8, png_len: usize, err: i32 }
impl ExtractFlow {
    pub fn new(src: impl Into<PathBuf>, dst: impl Into<PathBuf>) -> Self {
        Self { src: src.into(), dst: dst.into(), stage: 0, png_len: 0, err: BT_OK }
    }
    pub fn advance(&mut self, step: Option<Step>) -> Flow {
        match (self.stage, step) {
            (0, _) => { self.stage = 1; Flow::Act(Action::OpenRead { path: self.src.clone() }) }
            (1, Some(Step::Fail)) => Flow::Done(BT_FILE_ERR),
            (1, _) => { self.stage = 2; Flow::Act(Action::NewFileReader) }
            (2, Some(Step::Fail)) => { self.stage = 90; Flow::Act(Action::CloseFd) }
            (2, _) => { self.stage = 3; Flow::Act(Action::ExtractThumb) }
            // Extraction owns and closes the reader/fd in all paths.
            (3, Some(Step::Status(c))) if c != BT_OK => Flow::Done(c),
            (3, _) => { self.stage = 4; Flow::Act(Action::OpenWriteTrunc { path: self.dst.clone(), mode: 0o666 }) }
            (4, Some(Step::Fail)) => Flow::Done(BT_FILE_ERR),
            (4, _) => { self.stage = 5; Flow::Act(Action::CreatePngData) }
            (5, Some(Step::PngLen(None))) => { self.err = BT_ERROR; self.stage = 7; Flow::Act(Action::CloseDst) }
            (5, Some(Step::PngLen(Some(n)))) => { self.png_len = n; self.stage = 6; Flow::Act(Action::WriteAll { len: n }) }
            (6, Some(Step::Wrote(n))) => {
                self.err = if n == self.png_len { BT_OK } else { BT_FILE_ERR };
                self.stage = 7; Flow::Act(Action::CloseDst)
            }
            (90, _) => Flow::Done(BT_FILE_ERR),
            _ => Flow::Done(self.err),
        }
    }
}

pub const USAGE: &str = "Usage: blender-thumbnailer <input.blend> <output.png>";

/// main(): argc < 3 prints usage to stderr and returns -1.
pub fn main_flow(args: &[String]) -> Result<ExtractFlow, (Action, i32)> {
    if args.len() < 3 { return Err((Action::PrintUsage, -1)); }
    Ok(ExtractFlow::new(args[1].clone(), args[2].clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn usage_and_happy_path() {
        assert_eq!(main_flow(&["x".into()]).err().unwrap().1, -1);
        let mut f = main_flow(&["x".into(), "a.blend".into(), "o.png".into()]).unwrap();
        assert!(matches!(f.advance(None), Flow::Act(Action::OpenRead { .. })));
        f.advance(Some(Step::Ok)); f.advance(Some(Step::Ok));
        assert!(matches!(f.advance(Some(Step::Status(0))), Flow::Act(Action::OpenWriteTrunc { .. })));
        f.advance(Some(Step::Ok));
        assert!(matches!(f.advance(Some(Step::PngLen(Some(10)))), Flow::Act(Action::WriteAll { len: 10 })));
        f.advance(Some(Step::Wrote(10)));
        assert_eq!(f.advance(Some(Step::Ok)), Flow::Done(BT_OK));
    }
    #[test] fn short_write_is_file_err() {
        let mut f = ExtractFlow::new("a", "b");
        f.advance(None); f.advance(Some(Step::Ok)); f.advance(Some(Step::Ok));
        f.advance(Some(Step::Status(0))); f.advance(Some(Step::Ok));
        f.advance(Some(Step::PngLen(Some(10)))); f.advance(Some(Step::Wrote(3)));
        assert_eq!(f.advance(Some(Step::Ok)), Flow::Done(BT_FILE_ERR));
    }
}
