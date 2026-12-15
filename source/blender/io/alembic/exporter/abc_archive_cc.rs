//! Rust mirror of upstream Blender
//! `source/blender/io/alembic/exporter/abc_archive.cc`.
//!
//! The original builds the Alembic `OArchive` for export: archive metadata
//! (application, user description, Blender version, FPS, date), shutter
//! sampling / time-sampling construction for transforms and shapes, the
//! merged set of frames to export, and the archive bounding-box property.
//! All of that logic is implemented here over stand-ins; actually opening
//! the Ogawa archive file through the external Alembic library is the named
//! omission in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_archive.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 253;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: external Alembic library not linked (Ogawa OArchive creation/writing and OBox3dProperty archive-bounds are stand-ins; Windows UTF-16 path encoding and ctime date generation are caller-supplied)";

use std::collections::BTreeSet;

/// Subset of `AlembicExportParams` (ABC_alembic.h) this file reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlembicExportParams {
    pub frame_start: f64,
    pub frame_end: f64,
    pub frame_samples_xform: u32,
    pub frame_samples_shape: u32,
    pub shutter_open: f64,
    pub shutter_close: f64,
}

impl Default for AlembicExportParams {
    fn default() -> Self {
        Self {
            frame_start: 0.0,
            frame_end: 0.0,
            frame_samples_xform: 1,
            frame_samples_shape: 1,
            shutter_open: 0.0,
            shutter_close: 0.0,
        }
    }
}

/// Alembic metadata keys used by `create_abc_metadata`
/// (`Alembic::Abc::kApplicationNameKey` etc. plus Blender's own keys).
pub mod metadata_keys {
    pub const APPLICATION_NAME: &str = "applicationName";
    pub const USER_DESCRIPTION: &str = "userDescription";
    pub const DATE_WRITTEN: &str = "dateWritten";
    pub const BLENDER_VERSION: &str = "blender_version";
    pub const FRAMES_PER_TIME_UNIT: &str = "FramesPerTimeUnit";
}

/// Ordered key/value stand-in for `Alembic::Abc::MetaData`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MetaData {
    entries: Vec<(String, String)>,
}

impl MetaData {
    pub fn new() -> Self {
        Self::default()
    }

    /// `MetaData::set`: replaces an existing key, else appends.
    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(entry) = self.entries.iter_mut().find(|(k, _)| k == key) {
            entry.1 = value;
        } else {
            self.entries.push((key.to_string(), value));
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn entries(&self) -> &[(String, String)] {
        &self.entries
    }
}

/// C++ `std::to_string(double)`: fixed notation with six decimals.
fn cpp_to_string(value: f64) -> String {
    format!("{value:.6}")
}

/// `create_abc_metadata`: `main_filepath` is `bmain->filepath` (empty when
/// the file was never saved), `blender_version` is
/// `BKE_blender_version_string()`, and `date_written` is the `ctime`
/// output (a trailing newline is stripped, as in the original).
pub fn create_abc_metadata(
    main_filepath: &str,
    scene_fps: f64,
    blender_version: &str,
    date_written: &str,
) -> MetaData {
    let user_description = if main_filepath.is_empty() {
        "unknown"
    } else {
        main_filepath
    };

    let mut metadata = MetaData::new();
    metadata.set(metadata_keys::APPLICATION_NAME, "Blender");
    metadata.set(metadata_keys::USER_DESCRIPTION, user_description);
    metadata.set(
        metadata_keys::BLENDER_VERSION,
        format!("v{blender_version}"),
    );
    metadata.set(
        metadata_keys::FRAMES_PER_TIME_UNIT,
        cpp_to_string(scene_fps),
    );
    metadata.set(
        metadata_keys::DATE_WRITTEN,
        date_written.strip_suffix('\n').unwrap_or(date_written),
    );
    metadata
}

/// Construct the list of shutter samples (`get_shutter_samples`): taken
/// from the interval [shutter_open, shutter_close), uniformly sampled with
/// `nr_of_samples` samples. With `time_relative`, samples are time in
/// seconds from `params.frame_start`; otherwise fractional frames from 0.
pub fn get_shutter_samples(
    scene_fps: f64,
    params: &AlembicExportParams,
    nr_of_samples: i32,
    time_relative: bool,
) -> Vec<f64> {
    let frame_offset = if time_relative { params.frame_start } else { 0.0 };
    let time_factor = if time_relative { scene_fps } else { 1.0 };
    let time_inc = (params.shutter_close - params.shutter_open) / f64::from(nr_of_samples);

    let mut samples = Vec::new();
    for sample in 0..nr_of_samples {
        let sample_time = params.shutter_open + time_inc * f64::from(sample);
        samples.push((frame_offset + sample_time) / time_factor);
    }
    samples
}

/// Stand-in for `Alembic::Abc::TimeSampling`: samples per cycle, cycle
/// duration in seconds, and the sample times within one cycle.
#[derive(Debug, Clone, PartialEq)]
pub struct TimeSampling {
    pub samples_per_cycle: u32,
    pub cycle_time: f64,
    pub samples: Vec<f64>,
}

impl Default for TimeSampling {
    /// Alembic's default-constructed `TimeSampling` (identity sampling:
    /// one sample per cycle at time 0).
    fn default() -> Self {
        Self {
            samples_per_cycle: 1,
            cycle_time: 1.0,
            samples: vec![0.0],
        }
    }
}

/// `create_time_sampling`: a single-frame export gets the default time
/// sampling; otherwise shutter samples relative to the frame start, with
/// one cycle per frame (`1.0 / scene_fps` seconds).
pub fn create_time_sampling(
    scene_fps: f64,
    params: &AlembicExportParams,
    nr_of_samples: i32,
) -> TimeSampling {
    if params.frame_start == params.frame_end {
        return TimeSampling::default();
    }
    let samples = get_shutter_samples(scene_fps, params, nr_of_samples, true);
    TimeSampling {
        samples_per_cycle: samples.len() as u32,
        cycle_time: 1.0 / scene_fps,
        samples,
    }
}

/// Ordered set of (fractional) frames: the original's `std::set<double>`.
/// Stored sorted and deduplicated; membership is exact, like
/// `std::set::contains`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Frames {
    sorted: Vec<f64>,
}

impl Frames {
    fn from_set(set: BTreeSet<u64>) -> Self {
        // Frames are inserted through `insert`, keyed by bit pattern after
        // normalizing -0.0; reconstruct in numeric order.
        let mut values: Vec<f64> = set.into_iter().map(f64::from_bits).collect();
        values.sort_by(f64::total_cmp);
        Self { sorted: values }
    }

    pub fn contains(&self, frame: f64) -> bool {
        self.sorted
            .binary_search_by(|v| v.total_cmp(&frame))
            .is_ok()
    }

    pub fn len(&self) -> usize {
        self.sorted.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sorted.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, f64> {
        self.sorted.iter()
    }
}

fn frame_key(frame: f64) -> u64 {
    // std::set<double> treats -0.0 and 0.0 as the same key.
    if frame == 0.0 {
        0.0f64.to_bits()
    } else {
        frame.to_bits()
    }
}

/// `get_frames`: one set of shutter samples, added around each frame from
/// `frame_start` to `frame_end` inclusive.
pub fn get_frames(scene_fps: f64, params: &AlembicExportParams, nr_of_samples: u32) -> Frames {
    let shutter_samples =
        get_shutter_samples(scene_fps, params, nr_of_samples as i32, false);
    let mut set = BTreeSet::new();
    let mut frame = params.frame_start;
    while frame <= params.frame_end {
        for sample in &shutter_samples {
            set.insert(frame_key(frame + sample));
        }
        frame += 1.0;
    }
    Frames::from_set(set)
}

fn merge_frames(a: &Frames, b: &Frames) -> Frames {
    let set: BTreeSet<u64> = a.iter().chain(b.iter()).map(|f| frame_key(*f)).collect();
    Frames::from_set(set)
}

/// `ExportSubset` (IO_abstract_hierarchy_iterator.h): which parts of the
/// scene a given frame exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExportSubset {
    pub transforms: bool,
    pub shapes: bool,
}

/// `Imath::Box3d` stand-in for the archive bounds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Box3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// `ABCArchive`: owns the (stand-in) output archive plus the time-sampling
/// indices and frame sets the constructor computes. Index 0 is Alembic's
/// built-in default time sampling, so added samplings start at 1, matching
/// `OArchive::addTimeSampling`.
#[derive(Debug, Clone)]
pub struct AbcArchive {
    /// Output filepath the Ogawa writer would open (binary, throw policy).
    pub filepath: String,
    pub metadata: MetaData,
    time_sampling_transforms: TimeSampling,
    time_sampling_shapes: TimeSampling,
    time_sampling_index_transforms: u32,
    time_sampling_index_shapes: u32,
    xform_frames: Frames,
    shape_frames: Frames,
    export_frames: Frames,
    archive_bbox: Option<Box3d>,
}

impl AbcArchive {
    /// The constructor: metadata from the main file, time samplings for
    /// transforms and shapes (shapes reuse the transform sampling when
    /// there is no animation or the sample counts match), and the merged
    /// export frame set.
    pub fn new(
        main_filepath: &str,
        scene_fps: f64,
        params: AlembicExportParams,
        filepath: &str,
        blender_version: &str,
        date_written: &str,
    ) -> Self {
        let metadata = create_abc_metadata(main_filepath, scene_fps, blender_version, date_written);

        let mut next_index = 1u32;
        let time_sampling_transforms = create_time_sampling(
            scene_fps,
            &params,
            params.frame_samples_xform as i32,
        );
        let time_sampling_index_transforms = next_index;
        next_index += 1;

        let export_animation = params.frame_start != params.frame_end;
        let (time_sampling_shapes, time_sampling_index_shapes) =
            if !export_animation || params.frame_samples_shape == params.frame_samples_xform {
                (
                    time_sampling_transforms.clone(),
                    time_sampling_index_transforms,
                )
            } else {
                let sampling = create_time_sampling(
                    scene_fps,
                    &params,
                    params.frame_samples_shape as i32,
                );
                let index = next_index;
                (sampling, index)
            };

        let xform_frames = get_frames(scene_fps, &params, params.frame_samples_xform);
        let shape_frames = get_frames(scene_fps, &params, params.frame_samples_shape);
        let export_frames = merge_frames(&xform_frames, &shape_frames);

        Self {
            filepath: filepath.to_string(),
            metadata,
            time_sampling_transforms,
            time_sampling_shapes,
            time_sampling_index_transforms,
            time_sampling_index_shapes,
            xform_frames,
            shape_frames,
            export_frames,
            // CreateOArchiveBounds with the transform sampling index;
            // no bounds value until update_bounding_box is called.
            archive_bbox: None,
        }
    }

    pub fn time_sampling_index_transforms(&self) -> u32 {
        self.time_sampling_index_transforms
    }

    pub fn time_sampling_index_shapes(&self) -> u32 {
        self.time_sampling_index_shapes
    }

    pub fn time_sampling_transforms(&self) -> &TimeSampling {
        &self.time_sampling_transforms
    }

    pub fn time_sampling_shapes(&self) -> &TimeSampling {
        &self.time_sampling_shapes
    }

    /// `frames_begin` / `frames_end`: iteration over the merged frames.
    pub fn frames(&self) -> std::slice::Iter<'_, f64> {
        self.export_frames.iter()
    }

    pub fn total_frame_count(&self) -> usize {
        self.export_frames.len()
    }

    pub fn is_xform_frame(&self, frame: f64) -> bool {
        self.xform_frames.contains(frame)
    }

    pub fn is_shape_frame(&self, frame: f64) -> bool {
        self.shape_frames.contains(frame)
    }

    pub fn export_subset_for_frame(&self, frame: f64) -> ExportSubset {
        ExportSubset {
            transforms: self.is_xform_frame(frame),
            shapes: self.is_shape_frame(frame),
        }
    }

    /// `update_bounding_box`: sets the archive-bounds property value.
    pub fn update_bounding_box(&mut self, bounds: Box3d) {
        self.archive_bbox = Some(bounds);
    }

    pub fn bounding_box(&self) -> Option<Box3d> {
        self.archive_bbox
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> AlembicExportParams {
        AlembicExportParams {
            frame_start: 1.0,
            frame_end: 3.0,
            frame_samples_xform: 2,
            frame_samples_shape: 1,
            shutter_open: 0.0,
            shutter_close: 0.5,
        }
    }

    #[test]
    fn metadata_contents() {
        let meta = create_abc_metadata("", 24.0, "5.0.0", "Tue Dec 15 2026\n");
        assert_eq!(meta.get(metadata_keys::APPLICATION_NAME), Some("Blender"));
        assert_eq!(meta.get(metadata_keys::USER_DESCRIPTION), Some("unknown"));
        assert_eq!(meta.get(metadata_keys::BLENDER_VERSION), Some("v5.0.0"));
        assert_eq!(
            meta.get(metadata_keys::FRAMES_PER_TIME_UNIT),
            Some("24.000000")
        );
        assert_eq!(
            meta.get(metadata_keys::DATE_WRITTEN),
            Some("Tue Dec 15 2026")
        );

        let meta = create_abc_metadata("/tmp/scene.blend", 29.97, "5.0.0", "date");
        assert_eq!(
            meta.get(metadata_keys::USER_DESCRIPTION),
            Some("/tmp/scene.blend")
        );
        assert_eq!(
            meta.get(metadata_keys::FRAMES_PER_TIME_UNIT),
            Some("29.970000")
        );
    }

    #[test]
    fn shutter_samples_half_open_interval() {
        let p = params();
        // Fractional frames: [0, 0.25) steps over [0, 0.5).
        assert_eq!(get_shutter_samples(24.0, &p, 2, false), vec![0.0, 0.25]);
        // Relative time: (frame_start + sample) / fps.
        assert_eq!(
            get_shutter_samples(24.0, &p, 2, true),
            vec![1.0 / 24.0, 1.25 / 24.0]
        );
        assert!(get_shutter_samples(24.0, &p, 0, false).is_empty());
    }

    #[test]
    fn time_sampling_single_frame_and_animated() {
        let mut p = params();
        p.frame_end = p.frame_start;
        assert_eq!(create_time_sampling(24.0, &p, 2), TimeSampling::default());

        let ts = create_time_sampling(24.0, &params(), 2);
        assert_eq!(ts.samples_per_cycle, 2);
        assert_eq!(ts.cycle_time, 1.0 / 24.0);
        assert_eq!(ts.samples, vec![1.0 / 24.0, 1.25 / 24.0]);
    }

    #[test]
    fn frames_and_subsets() {
        let archive = AbcArchive::new("", 24.0, params(), "/tmp/out.abc", "5.0.0", "date");
        // xform: 1, 1.25, 2, 2.25, 3, 3.25; shapes: 1, 2, 3 -> merged 6.
        assert_eq!(archive.total_frame_count(), 6);
        let frames: Vec<f64> = archive.frames().copied().collect();
        assert_eq!(frames, vec![1.0, 1.25, 2.0, 2.25, 3.0, 3.25]);
        assert!(archive.is_xform_frame(1.25));
        assert!(!archive.is_shape_frame(1.25));
        assert_eq!(
            archive.export_subset_for_frame(2.0),
            ExportSubset {
                transforms: true,
                shapes: true
            }
        );
        assert_eq!(
            archive.export_subset_for_frame(2.25),
            ExportSubset {
                transforms: true,
                shapes: false
            }
        );
        assert_eq!(
            archive.export_subset_for_frame(9.0),
            ExportSubset::default()
        );
        // Different sample counts: separate time samplings.
        assert_eq!(archive.time_sampling_index_transforms(), 1);
        assert_eq!(archive.time_sampling_index_shapes(), 2);
    }

    #[test]
    fn shape_sampling_reused_when_counts_match_or_single_frame() {
        let mut p = params();
        p.frame_samples_shape = p.frame_samples_xform;
        let archive = AbcArchive::new("", 24.0, p, "/tmp/out.abc", "5.0.0", "date");
        assert_eq!(
            archive.time_sampling_index_shapes(),
            archive.time_sampling_index_transforms()
        );

        let mut p = params();
        p.frame_end = p.frame_start;
        let archive = AbcArchive::new("", 24.0, p, "/tmp/out.abc", "5.0.0", "date");
        assert_eq!(
            archive.time_sampling_index_shapes(),
            archive.time_sampling_index_transforms()
        );
        assert_eq!(
            archive.time_sampling_transforms(),
            &TimeSampling::default()
        );
    }

    #[test]
    fn bounding_box_update() {
        let mut archive = AbcArchive::new("", 24.0, params(), "/tmp/out.abc", "5.0.0", "date");
        assert_eq!(archive.bounding_box(), None);
        let bounds = Box3d {
            min: [-1.0, -2.0, -3.0],
            max: [1.0, 2.0, 3.0],
        };
        archive.update_bounding_box(bounds);
        assert_eq!(archive.bounding_box(), Some(bounds));
    }
}
