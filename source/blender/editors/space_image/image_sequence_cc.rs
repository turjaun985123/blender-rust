//! Sequence/UDIM detection for file-select image operators: group the
//! selected files by their numeric pattern, then compute the contiguous
//! frame range (or UDIM tile range) of each group.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/image_sequence.cc";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str =
    "written-partial: UDIM filesystem probing and RNA operator property access are caller-supplied callbacks/values";

use std::cmp::Ordering;

/// One decoded frame of a sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageFrame {
    pub framenr: i32,
}

/// A group of files sharing one naming pattern.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageFrameRange {
    /// Path of the lowest-numbered frame (the representative file).
    pub filepath: String,
    pub frames: Vec<ImageFrame>,
    /// First frame number of the contiguous run.
    pub offset: i32,
    /// Length of the contiguous run starting at `offset`.
    pub length: i32,
    pub max_framenr: i32,
    pub udims_detected: bool,
    pub udim_tiles: Vec<i32>,
}

/// Split a file name into head / frame number / tail. The frame number is
/// the last run of decimal digits in the stem; without digits the frame
/// is 0 and the whole name is the head.
pub fn sequence_decode(filename: &str) -> (String, i32, String, u16) {
    let bytes = filename.as_bytes();
    // Find last digit run, not crossing the final extension dot handling:
    // digits after the last dot belong to the extension, so scan the stem.
    let stem_end = filename.rfind('.').unwrap_or(filename.len());
    let mut end = stem_end;
    while end > 0 && !bytes[end - 1].is_ascii_digit() {
        end -= 1;
    }
    if end == 0 {
        return (filename.to_string(), 0, String::new(), 0);
    }
    let mut start = end;
    while start > 0 && bytes[start - 1].is_ascii_digit() {
        start -= 1;
    }
    // A leading '-' directly before the digits is part of the number only
    // when it is not itself preceded by a digit/letter separator ambiguity;
    // upstream treats the sign as part of the head, so keep it there.
    let digits = (end - start) as u16;
    let framenr: i32 = filename[start..end].parse().unwrap_or(0);
    (
        filename[..start].to_string(),
        framenr,
        filename[end..].to_string(),
        digits,
    )
}

pub fn image_cmp_frame(a: &ImageFrame, b: &ImageFrame) -> Ordering {
    a.framenr.cmp(&b.framenr)
}

fn join_path(dir: &str, file: &str) -> String {
    if dir.is_empty() {
        file.to_string()
    } else if dir.ends_with('/') {
        format!("{dir}{file}")
    } else {
        format!("{dir}/{file}")
    }
}

pub fn path_is_relative(path: &str) -> bool {
    path.starts_with("//")
}

/// Operator properties relevant to detection, supplied by the caller.
#[derive(Debug, Clone, Default)]
pub struct FileselProps {
    pub directory: Option<String>,
    pub files: Option<Vec<String>>,
    pub filepath: String,
    pub use_sequence_detection: bool,
    pub relative_path: bool,
}

/// Group selected files into ranges. Consecutive files with equal
/// head/tail share a range when sequence detection is enabled; the
/// representative path tracks the lowest frame seen.
pub fn get_frame_ranges(
    dir: &str,
    files: &[String],
    do_frame_range: bool,
) -> Vec<ImageFrameRange> {
    let mut ranges: Vec<ImageFrameRange> = Vec::new();
    let mut base: Option<(String, String)> = None;
    let mut range_first_frame = 0i32;
    for filename in files {
        let (head, framenr, tail, _digits) = sequence_decode(filename);
        let same = do_frame_range
            && !ranges.is_empty()
            && base.as_ref().map(|(h, t)| h == &head && t == &tail).unwrap_or(false);
        if same {
            if framenr < range_first_frame {
                ranges.last_mut().unwrap().filepath = join_path(dir, filename);
                range_first_frame = framenr;
            }
        } else {
            ranges.push(ImageFrameRange {
                filepath: join_path(dir, filename),
                ..Default::default()
            });
            base = Some((head, tail));
            range_first_frame = framenr;
        }
        ranges.last_mut().unwrap().frames.push(ImageFrame { framenr });
    }
    ranges
}

/// UDIM probe supplied by the caller: given a representative path, return
/// (tiles, start, count) when UDIM tiles are found on disk.
pub type UdimProbe<'a> = dyn Fn(&str) -> Option<(Vec<i32>, i32, i32)> + 'a;

/// Compute offset/length for one range. UDIM detection (when enabled and
/// successful) wins; otherwise frames are sorted and the contiguous run
/// from the first frame is measured. Empty ranges get length 1, offset 0.
pub fn detect_frame_range(
    range: &mut ImageFrameRange,
    detect_udim: bool,
    udim_probe: Option<&UdimProbe>,
) {
    if detect_udim {
        if let Some(probe) = udim_probe {
            if let Some((tiles, start, count)) = probe(&range.filepath) {
                range.udims_detected = true;
                range.udim_tiles = tiles;
                range.offset = start;
                range.length = count;
                return;
            }
        }
    }
    range.frames.sort_by(image_cmp_frame);
    match range.frames.first() {
        Some(first) => {
            let mut curr = first.framenr;
            range.offset = curr;
            for frame in &range.frames {
                if frame.framenr != curr {
                    break;
                }
                curr += 1;
            }
            range.length = curr - range.offset;
        }
        None => {
            range.length = 1;
            range.offset = 0;
        }
    }
    if let Some(last) = range.frames.last() {
        range.max_framenr = last.framenr;
    }
}

/// Entry point mirroring the file-select detection: use directory+files
/// when both are set, otherwise treat `filepath` as a single selection.
/// `make_abs`/`make_rel` convert between `//`-relative and absolute paths.
pub fn filesel_detect_sequences(
    props: &FileselProps,
    detect_udim: bool,
    udim_probe: Option<&UdimProbe>,
    make_abs: &dyn Fn(&str) -> String,
    make_rel: &dyn Fn(&str) -> String,
) -> Vec<ImageFrameRange> {
    let (mut ranges, was_relative) = match (&props.directory, &props.files) {
        (Some(dir), Some(files)) => {
            let abs_dir = make_abs(dir);
            let effective = if props.relative_path {
                make_rel(&abs_dir)
            } else {
                abs_dir
            };
            let rel = path_is_relative(&effective);
            (
                get_frame_ranges(&effective, files, props.use_sequence_detection),
                rel,
            )
        }
        _ => {
            let mut ranges = Vec::new();
            let filename = props.filepath.rsplit('/').next().unwrap_or("");
            if !filename.is_empty() {
                let (_, framenr, _, _) = sequence_decode(filename);
                ranges.push(ImageFrameRange {
                    filepath: props.filepath.clone(),
                    frames: vec![ImageFrame { framenr }],
                    ..Default::default()
                });
            }
            (ranges, path_is_relative(&props.filepath))
        }
    };
    for range in &mut ranges {
        if was_relative {
            range.filepath = make_abs(&range.filepath);
        }
        detect_frame_range(range, detect_udim, udim_probe);
        if was_relative {
            range.filepath = make_rel(&range.filepath);
        }
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_names() {
        assert_eq!(
            sequence_decode("render_0001.png"),
            ("render_".into(), 1, ".png".into(), 4)
        );
        assert_eq!(sequence_decode("plain.png").1, 0);
        assert_eq!(sequence_decode("a1b22.exr").1, 22);
    }

    #[test]
    fn grouping_and_contiguous_range() {
        let files: Vec<String> =
            ["f_0003.png", "f_0001.png", "f_0002.png", "f_0005.png", "g_0001.png"]
                .iter()
                .map(|s| s.to_string())
                .collect();
        let mut ranges = get_frame_ranges("/tmp", &files, true);
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].filepath, "/tmp/f_0001.png");
        detect_frame_range(&mut ranges[0], false, None);
        assert_eq!((ranges[0].offset, ranges[0].length, ranges[0].max_framenr), (1, 3, 5));
    }

    #[test]
    fn no_detection_means_singletons() {
        let files = vec!["f_1.png".to_string(), "f_2.png".to_string()];
        assert_eq!(get_frame_ranges("", &files, false).len(), 2);
    }

    #[test]
    fn udim_probe_wins_and_empty_range() {
        let mut r = ImageFrameRange { filepath: "tex.1001.png".into(), ..Default::default() };
        let probe = |_: &str| Some((vec![1001, 1002], 1001, 2));
        detect_frame_range(&mut r, true, Some(&probe));
        assert!(r.udims_detected);
        assert_eq!((r.offset, r.length), (1001, 2));
        let mut empty = ImageFrameRange::default();
        detect_frame_range(&mut empty, false, None);
        assert_eq!((empty.offset, empty.length), (0, 1));
    }

    #[test]
    fn single_filepath_fallback() {
        let props = FileselProps { filepath: "/a/b_0042.png".into(), ..Default::default() };
        let ranges = filesel_detect_sequences(&props, false, None, &|s| s.into(), &|s| s.into());
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].offset, 42);
    }
}
